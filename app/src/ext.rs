// SPDX-License-Identifier: MIT
//! Probe extensions on top of the ZeroTag-derived ST25R3916 driver (chip.rs):
//! 7-bit short frames, generic ISO14443-4 transceive with a long no-response
//! timer, field on/off cycling and a diagnostic register dump.
//!
//! Short frames: ST25R3916 has direct commands only for REQA (0x26) / WUPA
//! (0x52). Arbitrary 7-bit commands (Huawei 0x7A / 0x7D) are sent by loading
//! one byte into the FIFO, programming the "number of transmitted bytes"
//! register with a bit count of 7, and issuing Transmit without CRC
//! (datasheet DS12484, registers 22h/23h hold the bit count).

use crate::chip::{Bus, Chip};
use crate::regs::*;
use std::io;
use std::thread::sleep;
use std::time::Duration;

pub struct Exchange {
    pub irq: u32,
    pub data: Option<Vec<u8>>,
}

/// ISO14443-A CRC (poly 0x8408 reflected, init 0x6363), low byte first.
/// Verified against the 2026-12-22 stage-0 log frames (D1 ...9000 CF1C,
/// D8 6985 982B).
pub fn crc_a(data: &[u8]) -> u16 {
    let mut crc: u16 = 0x6363;
    for &b in data {
        crc ^= b as u16;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0x8408 } else { crc >> 1 };
        }
    }
    crc
}

/// The ST25R3916 FIFO returns the frame including its 2 CRC-A bytes.
/// Strip them when they check out; otherwise return the frame untouched
/// so the caller sees the raw bytes in the log.
pub fn strip_crc_a(frame: &[u8]) -> Vec<u8> {
    if frame.len() >= 3 {
        let (body, tail) = frame.split_at(frame.len() - 2);
        if crc_a(body).to_le_bytes() == tail {
            return body.to_vec();
        }
    }
    frame.to_vec()
}

impl<B: Bus> Chip<B> {
    pub fn field_on(&mut self) {
        let _ = self.direct_command(CMD_NFC_INITIAL_FIELD_ON);
        sleep(Duration::from_millis(5));
        let _ = self.modify_reg(
            REG_OPERATION_CONTROL,
            0,
            OP_CONTROL_TX_EN | OP_CONTROL_RX_EN,
            false,
        );
        sleep(Duration::from_millis(10));
    }

    pub fn field_cycle(&mut self, off_ms: u64) {
        self.field_off();
        sleep(Duration::from_millis(off_ms));
        self.field_on();
    }

    /// Sends a 7-bit short frame (no CRC), returns (irq bits, ATQA if answered).
    pub fn short_frame(&mut self, cmd: u8) -> (u32, Option<u16>) {
        let setup = (|| -> io::Result<()> {
            self.set_nrt_ms(10)?;
            self.write_reg(REG_ISO14443A_SETTINGS, ANTCL, false)?;
            self.modify_reg(REG_AUXILIARY_DEFINITION, 0, NO_CRC_RX, false)?;
            self.clear_interrupts()?;
            self.direct_command(CMD_CLEAR_FIFO)?;
            self.write_fifo(&[cmd])?;
            // Bit count, not byte count: 7 bits.
            self.write_regs(REG_NUMBER_OF_TRANSMITTED_BYTES1, &7u16.to_be_bytes(), false)?;
            self.direct_command(CMD_TRANSMIT_WITHOUT_CRC)
        })();
        if setup.is_err() {
            return (0, None);
        }
        let irq = self.wait_interrupt(IRQ_RXE, 20);
        if irq & IRQ_RXE == 0 {
            return (irq, None);
        }
        let mut rx = [0u8; 8];
        match self.read_fifo(&mut rx) {
            Ok(n) if n >= 2 => (irq, Some(rx[0] as u16 | (rx[1] as u16) << 8)),
            Ok(_) => (irq, None),
            Err(_) => (irq, None),
        }
    }

    /// No-response timer in ms. Above ~300 ms the step size is switched to
    /// 4096/fc (302 us, timer/EMV control reg 12h bit0 nrt_step); below that
    /// the default 64/fc step (4.72 us) is restored so the ZeroTag
    /// anticollision timing assumptions hold.
    pub fn set_nrt_ms(&mut self, ms: u64) -> io::Result<()> {
        if ms > 300 {
            self.modify_reg(REG_TIMER_EMV_CONTROL, 0, 0x01, false)?;
            let steps = ((ms as f64) / 0.3021).ceil().clamp(1.0, 65535.0) as u16;
            self.write_regs(REG_NO_RESPONSE_TIMER1, &steps.to_be_bytes(), false)
        } else {
            self.modify_reg(REG_TIMER_EMV_CONTROL, 0x01, 0, false)?;
            self.set_no_response_timer_ms(ms)
        }
    }

    /// One ISO14443-4 frame exchange (CRC handled by the chip).
    /// `timeout_ms` is both the chip no-response timer and the host wait
    /// (host waits a little longer so the NRE interrupt can be observed).
    pub fn transceive(&mut self, frame: &[u8], timeout_ms: u64) -> Exchange {
        let setup = (|| -> io::Result<()> {
            self.write_reg(REG_ISO14443A_SETTINGS, 0x00, false)?;
            self.modify_reg(REG_AUXILIARY_DEFINITION, NO_CRC_RX, 0, false)?;
            self.set_nrt_ms(timeout_ms)
        })();
        if setup.is_err() {
            return Exchange { irq: 0, data: None };
        }
        let mut rx = [0u8; 512];
        let (irq, n) = self.transmit(frame, true, IRQ_RXE, timeout_ms + 100, &mut rx);
        Exchange {
            irq,
            data: n.map(|n| strip_crc_a(&rx[..n])),
        }
    }

    /// Anticollision + select for cascade levels 1..=3 after a wake-up.
    /// Returns (uid, sak) or an error string; mirrors ZeroTag detect_tag but
    /// without issuing its own WUPA (the caller chose the wake command).
    pub fn anticollision_select(&mut self) -> Result<(Vec<u8>, u8), String> {
        let mut uid = Vec::new();
        for level in 1..=3u8 {
            let id = self.anticollision(level)?;
            let sak = self.select_level(level, &id).ok_or("select failed")?;
            let cascade = id[0] == 0x88;
            uid.extend_from_slice(if cascade { &id[1..4] } else { &id[0..4] });
            if sak & 0x04 == 0 {
                if uid.iter().all(|&b| b == 0) {
                    return Err("all-zero UID (spurious answer)".into());
                }
                return Ok((uid, sak));
            }
        }
        Err("UID longer than 10 bytes".into())
    }

    /// Diagnostic snapshot for failure logs.
    pub fn reg_dump(&mut self) -> String {
        let names: [(u8, &str); 9] = [
            (REG_OPERATION_CONTROL, "op_ctrl"),
            (REG_MODE_DEFINITION, "mode"),
            (REG_ISO14443A_SETTINGS, "iso14443a"),
            (REG_AUXILIARY_DEFINITION, "aux_def"),
            (REG_AUXILIARY_DISPLAY, "aux_disp"),
            (REG_TX_DRIVER, "tx_driver"),
            (REG_ANTENNA_TUNING_CONTROL1, "aat1"),
            (REG_ANTENNA_TUNING_CONTROL2, "aat2"),
            (REG_TIMER_EMV_CONTROL, "timer_emv"),
        ];
        let mut parts = Vec::new();
        for (reg, name) in names {
            match self.read_register(reg) {
                Ok(v) => parts.push(format!("{name}(0x{reg:02X})=0x{v:02X}")),
                Err(e) => parts.push(format!("{name}(0x{reg:02X})=<{e}>")),
            }
        }
        if let Ok(fifo) = self.fifo_size() {
            parts.push(format!("fifo={fifo}"));
        }
        parts.join(" ")
    }
}

pub fn irq_str(irq: u32) -> String {
    let mut names = Vec::new();
    for (bit, name) in [
        (IRQ_RXE, "RXE"),
        (IRQ_TXE, "TXE"),
        (IRQ_COL, "COL"),
        (IRQ_RXS, "RXS"),
        (IRQ_NRE, "NRE"),
        (IRQ_EOF, "EOF"),
        (IRQ_CRC, "CRC_ERR"),
        (IRQ_PAR, "PAR_ERR"),
        (IRQ_ERR1, "ERR1"),
        (IRQ_ERR2, "ERR2"),
    ] {
        if irq & bit != 0 {
            names.push(name);
        }
    }
    if names.is_empty() {
        format!("0x{irq:08X} (none)")
    } else {
        format!("0x{irq:08X} [{}]", names.join("|"))
    }
}
