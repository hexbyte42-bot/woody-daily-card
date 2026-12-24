// SPDX-License-Identifier: MIT
//! nova-probe v0.1.1 — stage-0 READ-ONLY probe for the Huawei nova e-ink
//! case (FMSC) driven from a CardputerZero + Cap CC1101 (ST25R3916).
//!
//! What it does: wake scan (7-bit 0x7A/0x7D/0x26/0x52), anticollision +
//! select, RATS (ISO-DEP), D1 read (driver-board TLV), D8 permission check
//! (read-only; a 6985 answer is only logged, NO PIN is sent), then holds
//! the field for 30 s with a DE keep-alive every 5 s, then field off.
//!
//! What it NEVER does: DA/DB driver write, D2/D3 image write, D4 refresh,
//! PIN verify. The APDU sender enforces an INS whitelist {D1, D8, DE}.
//!
//! Driver layer (chip.rs / regs.rs / hw.rs) adapted from ZeroTag
//! (https://github.com/sukoshi1507/zerotag, MIT). Protocol facts from
//! solar2ain/ink-nfc-fmsc-by-pn532 docs/protocol.md (GPL project; only the
//! documented protocol facts are used, implementation is original).

mod chip;
mod ext;
mod hw;
mod regs;

use chip::Chip;
use ext::irq_str;
use hw::{open_cap, CapConfig, SpiBus};
use std::fs::File;
use std::io::Write;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const VERSION: &str = "0.1.1";

// ---------- logging ----------
struct Log {
    start: Instant,
    file: Option<File>,
}
impl Log {
    fn line(&mut self, msg: &str) {
        let t = self.start.elapsed().as_secs_f64();
        let s = format!("[{t:8.3}s] {msg}");
        println!("{s}");
        if let Some(f) = &mut self.file {
            let _ = writeln!(f, "{s}");
            let _ = f.flush();
        }
    }
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
}

fn hex_dump(log: &mut Log, label: &str, data: &[u8]) {
    for (i, chunk) in data.chunks(16).enumerate() {
        let ascii: String = chunk
            .iter()
            .map(|&b| if (0x20..0x7F).contains(&b) { b as char } else { '.' })
            .collect();
        log.line(&format!("  {label} {:04X}: {:<47} |{ascii}|", i * 16, hex(chunk)));
    }
}

// ---------- ISO-DEP ----------
struct IsoDep {
    block_num: u8, // our I-block number, toggles each I-block sent
    fsc: usize,    // max frame size the card can receive
    fwt_ms: u64,   // frame waiting time from ATS TB
}

const FSC_TABLE: [usize; 9] = [16, 24, 32, 40, 48, 64, 96, 128, 256];

#[derive(Debug, PartialEq)]
struct Ats {
    fsc: usize,
    fwi: u8,
    sfgi: u8,
    ta: Option<u8>,
    tc: Option<u8>,
    historical: Vec<u8>,
}

fn parse_ats(ats: &[u8]) -> Option<Ats> {
    if ats.len() < 2 {
        return None;
    }
    let t0 = ats[1];
    let fsci = (t0 & 0x0F) as usize;
    let fsc = *FSC_TABLE.get(fsci).unwrap_or(&256);
    let mut i = 2;
    let mut ta = None;
    let mut tc = None;
    let (mut fwi, mut sfgi) = (4u8, 0u8); // ISO default FWI=4 if TB absent
    if t0 & 0x10 != 0 {
        ta = ats.get(i).copied();
        i += 1;
    }
    if t0 & 0x20 != 0 {
        if let Some(tb) = ats.get(i) {
            fwi = tb >> 4;
            sfgi = tb & 0x0F;
        }
        i += 1;
    }
    if t0 & 0x40 != 0 {
        tc = ats.get(i).copied();
        i += 1;
    }
    let historical = if i < ats.len() { ats[i..].to_vec() } else { Vec::new() };
    Some(Ats { fsc, fwi, sfgi, ta, tc, historical })
}

fn fwt_ms(fwi: u8) -> u64 {
    // FWT = (256*16/fc) * 2^FWI = 302.1 us * 2^FWI
    (0.3021 * (1u64 << fwi.min(14)) as f64).ceil() as u64
}

/// APDU INS whitelist: the probe is read-only by construction.
fn apdu_allowed(apdu: &[u8]) -> bool {
    apdu.len() >= 2 && matches!(apdu[1], 0xD1 | 0xD8 | 0xDE)
}

impl IsoDep {
    /// Sends one APDU as I-block(s), handles chaining, R(ACK) and WTX.
    /// Returns the response APDU (data + SW1 SW2) or an error string.
    fn apdu<B: chip::Bus>(
        &mut self,
        chip: &mut Chip<B>,
        log: &mut Log,
        apdu: &[u8],
    ) -> Result<Vec<u8>, String> {
        if !apdu_allowed(apdu) {
            return Err(format!("REFUSED non-whitelisted APDU: {}", hex(apdu)));
        }
        // Our INF must fit the card's FSC (PCB + INF <= FSC).
        let max_inf = self.fsc.saturating_sub(1).max(1);
        let mut chunks: Vec<&[u8]> = apdu.chunks(max_inf).collect();
        if chunks.is_empty() {
            chunks.push(&[]);
        }
        let mut response: Vec<u8> = Vec::new();
        let mut timeout = self.fwt_ms.max(200) + 100;
        let mut idx = 0;
        loop {
            let last = idx + 1 == chunks.len();
            let mut pcb = 0x02 | self.block_num;
            if !last {
                pcb |= 0x10; // chaining
            }
            let mut frame = vec![pcb];
            frame.extend_from_slice(chunks[idx]);
            log.line(&format!("  TX I-block PCB=0x{pcb:02X}: {}", hex(&frame)));
            let ex = chip.transceive(&frame, timeout);
            let data = ex
                .data
                .ok_or_else(|| format!("no answer (irq {})", irq_str(ex.irq)))?;
            log.line(&format!("  RX (irq {}): {}", irq_str(ex.irq), hex(&data)));
            if data.is_empty() {
                return Err("empty frame".into());
            }
            let rpcb = data[0];
            match rpcb & 0xE2 {
                0x02 => {
                    // I-block from card
                    self.block_num ^= 1;
                    response.extend_from_slice(&data[1..]);
                    if rpcb & 0x10 != 0 {
                        // Card chains: acknowledge with R(ACK), keep receiving.
                        let rack = 0xA2 | (rpcb & 0x01);
                        log.line(&format!("  TX R(ACK) PCB=0x{rack:02X} (card chaining)"));
                        // Send R-block as its own exchange by looping with a
                        // pseudo-chunk: emulate by direct transceive here.
                        let ex2 = chip.transceive(&[rack], timeout);
                        let d2 = ex2
                            .data
                            .ok_or_else(|| format!("no answer after R(ACK) (irq {})", irq_str(ex2.irq)))?;
                        log.line(&format!("  RX (irq {}): {}", irq_str(ex2.irq), hex(&d2)));
                        // Treat d2 as the next frame: simplest is recursion-free
                        // handling via a small state push-back.
                        return self.continue_chain(chip, log, d2, response, timeout);
                    }
                    if last {
                        return Ok(response);
                    }
                    idx += 1;
                }
                0xA2 => {
                    // R(ACK) for our chained block
                    self.block_num ^= 1;
                    if last {
                        return Err("unexpected R(ACK) after final block".into());
                    }
                    idx += 1;
                }
                0xC2 => return Err(format!("R(NAK) PCB=0x{rpcb:02X}")),
                0xE2 => { // S(WTX): PCB 0xF2 masked with 0xE2
                    // S(WTX): echo WTXM, extend timeout
                    let wtxm = data.get(1).copied().unwrap_or(1).max(1);
                    timeout = (self.fwt_ms.max(200) * wtxm as u64) + 100;
                    log.line(&format!("  S(WTX) WTXM={wtxm}, timeout now {timeout} ms; echoing"));
                    let ex2 = chip.transceive(&[0xF2, wtxm], timeout);
                    let d2 = ex2
                        .data
                        .ok_or_else(|| format!("no answer after WTX echo (irq {})", irq_str(ex2.irq)))?;
                    log.line(&format!("  RX (irq {}): {}", irq_str(ex2.irq), hex(&d2)));
                    return self.continue_chain(chip, log, d2, response, timeout);
                }
                _ => return Err(format!("unexpected PCB=0x{rpcb:02X}")),
            }
        }
    }

    /// Continues receiving after an R(ACK)/WTX exchange already produced the
    /// next frame. Only card-side chaining is expected here (our APDUs are
    /// short), so this just accumulates I-blocks until chaining clears.
    fn continue_chain<B: chip::Bus>(
        &mut self,
        chip: &mut Chip<B>,
        log: &mut Log,
        mut frame: Vec<u8>,
        mut response: Vec<u8>,
        timeout: u64,
    ) -> Result<Vec<u8>, String> {
        loop {
            if frame.is_empty() {
                return Err("empty frame in chain".into());
            }
            let rpcb = frame[0];
            if rpcb & 0xE2 == 0xE2 {
                let wtxm = frame.get(1).copied().unwrap_or(1).max(1);
                log.line(&format!("  S(WTX) WTXM={wtxm}; echoing"));
                let ex = chip.transceive(&[0xF2, wtxm], timeout * wtxm as u64);
                frame = ex
                    .data
                    .ok_or_else(|| format!("no answer after WTX echo (irq {})", irq_str(ex.irq)))?;
                log.line(&format!("  RX (irq {}): {}", irq_str(ex.irq), hex(&frame)));
                continue;
            }
            if rpcb & 0xE2 != 0x02 {
                return Err(format!("unexpected PCB=0x{rpcb:02X} in chain"));
            }
            self.block_num ^= 1;
            response.extend_from_slice(&frame[1..]);
            if rpcb & 0x10 == 0 {
                return Ok(response);
            }
            let rack = 0xA2 | (rpcb & 0x01);
            log.line(&format!("  TX R(ACK) PCB=0x{rack:02X} (card chaining)"));
            let ex = chip.transceive(&[rack], timeout);
            frame = ex
                .data
                .ok_or_else(|| format!("no answer after R(ACK) (irq {})", irq_str(ex.irq)))?;
            log.line(&format!("  RX (irq {}): {}", irq_str(ex.irq), hex(&frame)));
        }
    }
}

// ---------- D1 TLV ----------
fn parse_tlv(log: &mut Log, data: &[u8]) {
    let mut i = 0;
    while i < data.len() {
        let tag = data[i];
        i += 1;
        if i >= data.len() {
            log.line(&format!("  TLV: tag=0x{tag:02X} truncated (no length)"));
            return;
        }
        let mut len = data[i] as usize;
        i += 1;
        if len == 0x81 {
            if i >= data.len() {
                log.line("  TLV: truncated 0x81 length");
                return;
            }
            len = data[i] as usize;
            i += 1;
        } else if len & 0x80 != 0 {
            log.line(&format!(
                "  TLV: tag=0x{tag:02X} length byte 0x{len:02X} not plain/0x81, stopping parse (raw dump above is authoritative)"
            ));
            return;
        }
        if i + len > data.len() {
            log.line(&format!(
                "  TLV: tag=0x{tag:02X} len={len} overruns buffer ({} left), value={}",
                data.len() - i,
                hex(&data[i..])
            ));
            return;
        }
        let value = &data[i..i + len];
        let ascii: String = value
            .iter()
            .map(|&b| if (0x20..0x7F).contains(&b) { b as char } else { '.' })
            .collect();
        log.line(&format!("  TLV: tag=0x{tag:02X} len={len} value={} |{ascii}|", hex(value)));
        i += len;
    }
}

// ---------- main ----------
struct Args {
    spi: String,
    hold_secs: u64,
    no_power: bool,
    log_path: Option<String>,
}

fn parse_args() -> Args {
    let mut a = Args { spi: "/dev/spidev0.2".into(), hold_secs: 30, no_power: false, log_path: None };
    let argv: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < argv.len() {
        match argv[i].as_str() {
            "--spi" => {
                i += 1;
                if let Some(v) = argv.get(i) {
                    a.spi = v.clone();
                }
            }
            "--hold-seconds" => {
                i += 1;
                if let Some(v) = argv.get(i) {
                    a.hold_secs = v.parse().unwrap_or(30);
                }
            }
            "--no-power" => a.no_power = true,
            "--log" => {
                i += 1;
                a.log_path = argv.get(i).cloned();
            }
            "--help" | "-h" => {
                println!(
                    "nova-probe v{VERSION} — stage-0 read-only probe (Huawei nova e-ink case via Cap ST25R3916)\n\
                     usage: nova-probe-v{VERSION} [--spi /dev/spidev0.2] [--hold-seconds 30] [--no-power] [--log PATH]\n\
                     --no-power: skip GPIO26/ext_5v_out power control (Cap already powered)"
                );
                std::process::exit(0);
            }
            other => eprintln!("unknown argument: {other} (try --help)"),
        }
        i += 1;
    }
    a
}

fn main() {
    let args = parse_args();
    let unix = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let log_path = args
        .log_path
        .clone()
        .unwrap_or_else(|| format!("nova-probe-v{VERSION}-{unix}.log"));
    let file = File::create(&log_path).ok();
    let mut log = Log { start: Instant::now(), file };
    log.line(&format!("nova-probe v{VERSION} stage-0 READ-ONLY probe, unix_time={unix}"));
    log.line("whitelist APDU INS = {D1 read, D8 check, DE status}; no DA/DB/D2/D3/D4/PIN in this program");
    log.line(&format!("log file: {log_path}"));
    log.line("position hint: case coil is in/around the camera frame; align the Cap antenna over that area, keep still");

    // --- open chip ---
    let cfg = CapConfig { spi_device: args.spi.clone(), ..CapConfig::default() };
    let mut chip = if args.no_power {
        log.line("--no-power: skipping GPIO26/ext_5v_out power control");
        match SpiBus::open(&cfg.spi_device, cfg.spi_speed_hz)
            .map_err(|e| format!("cannot open {}: {e}", cfg.spi_device))
            .and_then(|bus| Chip::open(bus, None).map_err(|e| e.message))
        {
            Ok(c) => c,
            Err(e) => {
                log.line(&format!("FATAL open: {e}"));
                std::process::exit(1);
            }
        }
    } else {
        match open_cap(&cfg) {
            Ok(c) => c,
            Err(e) => {
                log.line(&format!("FATAL open_cap: {} (kind={:?})", e.message, e.kind));
                log.line("hints: Cap installed with power OFF then booted? SPI overlay loaded (sudo /usr/lib/zerotag/cap-setup)? user in spi/gpio groups or run with sudo?");
                std::process::exit(1);
            }
        }
    };
    log.line(&format!(
        "ST25R3916 identity=0x{:02X} revision={}",
        chip.ic_identity(),
        chip.revision()
    ));
    if let Err(e) = chip.init_nfc_a() {
        log.line(&format!("FATAL init_nfc_a: {}", e.message));
        log.line(&format!("regs: {}", chip.reg_dump()));
        std::process::exit(2);
    }
    log.line("NFC-A reader init done, field ON");
    log.line(&format!("regs: {}", chip.reg_dump()));

    // --- phase 1: wake scan, repeated for up to 90 s so the user has time
    // to position the case (field cycled between attempts: IDLE each time) ---
    log.line("phase 1: wake scan 0x7A / 0x7D / 0x26 / 0x52, repeating up to 90s — position the case over the Cap antenna now, move slowly along the camera frame");
    let wakes: [(u8, &str); 4] = [
        (0x7A, "Huawei private, IDLE only"),
        (0x7D, "Huawei private, also after HLTA"),
        (0x26, "standard REQA"),
        (0x52, "standard WUPA"),
    ];
    let mut answered: Vec<u8> = Vec::new();
    let scan_start = Instant::now();
    let mut round = 0u32;
    while answered.is_empty() && scan_start.elapsed() < Duration::from_secs(90) {
        round += 1;
        for (idx, (cmd, desc)) in wakes.iter().enumerate() {
            if round > 1 || idx > 0 {
                chip.field_cycle(150);
            }
            sleep(Duration::from_millis(50));
            let (irq, atqa) = chip.short_frame(*cmd);
            if let Some(a) = atqa {
                log.line(&format!(
                    "  round {round} wake 0x{cmd:02X} ({desc}): ATQA=0x{a:04X} (bytes {:02X} {:02X}) irq {}",
                    a & 0xFF,
                    a >> 8,
                    irq_str(irq)
                ));
                if !answered.contains(cmd) {
                    answered.push(*cmd);
                }
            }
        }
        if answered.is_empty() && round % 5 == 0 {
            log.line(&format!(
                "  ...no answer yet after {round} rounds ({:.0}s), keep moving slowly along the camera frame",
                scan_start.elapsed().as_secs_f32()
            ));
        }
    }
    log.line(&format!("wake scan done after {round} rounds"));
    if answered.is_empty() {
        log.line("RESULT: WAKE_FAIL — nothing answered any wake command");
        log.line(&format!("regs: {}", chip.reg_dump()));
        log.line("check: alignment over camera-frame coil, distance, Cap antenna side, try other case / flip case over");
        chip.field_off();
        log.line("field OFF, done");
        std::process::exit(3);
    }
    // Prefer the Huawei private wake for the session (matches the FMSC flow).
    let chosen = [0x7A, 0x7D, 0x26, 0x52]
        .iter()
        .copied()
        .find(|c| answered.contains(c))
        .unwrap();
    log.line(&format!(
        "RESULT: WAKE_OK answered={} chosen=0x{chosen:02X}",
        answered.iter().map(|c| format!("0x{c:02X}")).collect::<Vec<_>>().join(",")
    ));

    // --- phase 2: session ---
    chip.field_cycle(150);
    sleep(Duration::from_millis(50));
    let (irq, atqa) = chip.short_frame(chosen);
    match atqa {
        Some(a) => log.line(&format!("session wake 0x{chosen:02X}: ATQA=0x{a:04X} irq {}", irq_str(irq))),
        None => {
            log.line(&format!("FATAL session wake 0x{chosen:02X} got no answer this time, irq {}", irq_str(irq)));
            log.line(&format!("regs: {}", chip.reg_dump()));
            chip.field_off();
            std::process::exit(4);
        }
    }
    let (uid, sak) = match chip.anticollision_select() {
        Ok(v) => v,
        Err(e) => {
            log.line(&format!("FATAL anticollision/select: {e}"));
            log.line(&format!("regs: {}", chip.reg_dump()));
            chip.field_off();
            std::process::exit(5);
        }
    };
    log.line(&format!("selected: UID({})={} SAK=0x{sak:02X}", uid.len(), hex(&uid)));
    if sak & 0x20 == 0 {
        log.line("WARNING: SAK bit 0x20 clear — card may not claim ISO14443-4; trying RATS anyway");
    }

    // RATS: E0 80 => FSDI=8 (FSD=256), CID=0
    log.line("TX RATS: E0 80");
    let ex = chip.transceive(&[0xE0, 0x80], 200);
    let ats = match ex.data {
        Some(d) => {
            log.line(&format!("RX ATS (irq {}): {}", irq_str(ex.irq), hex(&d)));
            d
        }
        None => {
            log.line(&format!("FATAL RATS no answer, irq {}", irq_str(ex.irq)));
            log.line(&format!("regs: {}", chip.reg_dump()));
            chip.field_off();
            std::process::exit(6);
        }
    };
    let parsed = parse_ats(&ats);
    let (fsc, fwt) = match &parsed {
        Some(p) => {
            log.line(&format!(
                "ATS parsed: FSC={} FWI={} (FWT={} ms) SFGI={} TA={} TC={} historical={}",
                p.fsc,
                p.fwi,
                fwt_ms(p.fwi),
                p.sfgi,
                p.ta.map(|v| format!("0x{v:02X}")).unwrap_or_else(|| "-".into()),
                p.tc.map(|v| format!("0x{v:02X}")).unwrap_or_else(|| "-".into()),
                hex(&p.historical)
            ));
            if let Some(ta) = p.ta {
                if ta & 0x77 != 0 {
                    log.line("note: TA advertises higher bit rates; PPS skipped, staying at 106 kbit/s (fine for probe)");
                }
            }
            (p.fsc, fwt_ms(p.fwi))
        }
        None => {
            log.line("WARNING: ATS too short to parse, assuming FSC=256 FWT=100 ms");
            (256, 100)
        }
    };
    // SFGT: give the card its start-up frame guard time.
    if let Some(p) = &parsed {
        if p.sfgi > 0 {
            let sfgt_ms = (0.3021 * (1u64 << p.sfgi.min(14)) as f64).ceil() as u64;
            log.line(&format!("waiting SFGT {sfgt_ms} ms"));
            sleep(Duration::from_millis(sfgt_ms));
        }
    }
    let mut iso = IsoDep { block_num: 0, fsc, fwt_ms: fwt };

    // --- D1 ---
    log.line("APDU D1 (read driver-board TLV): 00 D1 00 00 00");
    let d1_ok = match iso.apdu(&mut chip, &mut log, &[0x00, 0xD1, 0x00, 0x00, 0x00]) {
        Ok(resp) => {
            log.line(&format!("D1 response {} bytes:", resp.len()));
            hex_dump(&mut log, "D1", &resp);
            if resp.len() >= 2 {
                let (data, sw) = resp.split_at(resp.len() - 2);
                log.line(&format!("D1 SW={:02X}{:02X}, data {} bytes", sw[0], sw[1], data.len()));
                parse_tlv(&mut log, data);
                sw == [0x90, 0x00]
            } else {
                false
            }
        }
        Err(e) => {
            log.line(&format!("D1 FAILED: {e}"));
            log.line(&format!("regs: {}", chip.reg_dump()));
            false
        }
    };
    log.line(&format!("RESULT: D1_{}", if d1_ok { "OK" } else { "FAIL" }));

    // --- D8 (read-only check; never send PIN) ---
    log.line("APDU D8 (permission check, read-only): F0 D8 00 00 05 00 00 00 00 0E");
    match iso.apdu(&mut chip, &mut log, &[0xF0, 0xD8, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x00, 0x0E]) {
        Ok(resp) => {
            log.line(&format!("D8 response: {}", hex(&resp)));
            if resp.len() >= 2 {
                let sw = &resp[resp.len() - 2..];
                match sw {
                    [0x90, 0x00] => log.line("D8 SW=9000: access already granted (no PIN needed on this path)"),
                    [0x69, 0x85] => log.line(
                        "D8 SW=6985: PIN required on this wake path — recorded only, PIN NOT sent (stage 1)",
                    ),
                    _ => log.line(&format!("D8 SW={:02X}{:02X}", sw[0], sw[1])),
                }
            }
        }
        Err(e) => {
            log.line(&format!("D8 FAILED: {e}"));
            log.line(&format!("regs: {}", chip.reg_dump()));
        }
    }

    // --- phase 3: field hold with DE keep-alive ---
    log.line(&format!(
        "phase 3: holding field {} s, DE status query every 5 s (DE only feeds/keeps the field; value is not a busy flag)",
        args.hold_secs
    ));
    let hold_start = Instant::now();
    let mut tick = 0u64;
    let mut hold_ok = true;
    while hold_start.elapsed().as_secs() < args.hold_secs {
        sleep(Duration::from_secs(5));
        tick += 1;
        let elapsed = hold_start.elapsed().as_secs_f64();
        match iso.apdu(&mut chip, &mut log, &[0xF0, 0xDE, 0x00, 0x00, 0x01]) {
            Ok(resp) => log.line(&format!(
                "  hold t={elapsed:.1}s DE#{tick}: {} (link alive)",
                hex(&resp)
            )),
            Err(e) => {
                log.line(&format!("  hold t={elapsed:.1}s DE#{tick}: FAILED {e} — link lost"));
                log.line(&format!("regs: {}", chip.reg_dump()));
                hold_ok = false;
                break;
            }
        }
    }
    log.line(&format!(
        "RESULT: HOLD_{} ({} DE keep-alives answered)",
        if hold_ok { "OK" } else { "FAIL" },
        tick
    ));

    chip.field_off();
    log.line("field OFF, done. Please send back this whole log file.");
    if !(d1_ok && hold_ok) {
        std::process::exit(7);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ats_parse_full() {
        // TL=06 T0=0x75 (TA/TB/TC present, FSCI=5 -> FSC 64) TA=0x77 TB=0x71 TC=0x02 hist AA
        let p = parse_ats(&[0x06, 0x75, 0x77, 0x71, 0x02, 0xAA]).unwrap();
        assert_eq!(p.fsc, 64);
        assert_eq!((p.fwi, p.sfgi), (7, 1));
        assert_eq!(p.ta, Some(0x77));
        assert_eq!(p.tc, Some(0x02));
        assert_eq!(p.historical, vec![0xAA]);
        assert_eq!(fwt_ms(7), 39); // 0.3021*128 = 38.7 -> 39
    }

    #[test]
    fn ats_parse_minimal() {
        let p = parse_ats(&[0x02, 0x08]).unwrap(); // FSCI=8, no TA/TB/TC
        assert_eq!(p.fsc, 256);
        assert_eq!(p.fwi, 4);
    }

    #[test]
    fn whitelist_blocks_writes() {
        assert!(apdu_allowed(&[0x00, 0xD1, 0, 0, 0]));
        assert!(apdu_allowed(&[0xF0, 0xD8, 0, 0]));
        assert!(apdu_allowed(&[0xF0, 0xDE, 0, 0, 1]));
        for ins in [0xDA, 0xDB, 0xD2, 0xD3, 0xD4, 0x20] {
            assert!(!apdu_allowed(&[0xF0, ins, 0, 0]), "INS {ins:02X} must be refused");
        }
    }
}
