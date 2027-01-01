// SPDX-License-Identifier: MIT
//! nova-write v0.6.21 — write arbitrary images to the Huawei Nova 15 Pro
//! e-ink case (FMSC) via CardputerZero + Cap CC1101 (ST25R3916), plus
//! coupling scan. Without --image it sends the built-in Buzz card.
//! v0.6.12: AAT init sequence removed (AAT_A/AAT_B NC on Cap,
//! no varactors: AAT_EN + RESISTIVE_AM wrap + 0x26/0x27 tuning
//! writes were redundant). v0.6.11: SUP_3V cleared in chip init. Cap CC1101 schematic
//! (M5Stack SCH V0.3): ST25R3916 VDD/VDD_TX/VDD_RF/VDD_AM = +5V,
//! VDD_IO = 3V3, AAT_A/AAT_B unconnected. Datasheet: sup3V=1 only
//! for VDD 2.4-3.6V, must be 0 above 3.6V — we ran 5V in 3.3V
//! mode, likely clamping regulators. Regulator display (space B
//! 0x2C) now logged after init / after wake / after re-running
//! CMD_ADJUST_REGULATORS with the case coupled (scan + write).
//! APDU whitelist / PIN path unchanged.
//! v0.6.21: version bump only, bundled with nova-case-app
//! v0.14.14 (Daily poster edition); runtime unchanged.
//! v0.6.20: new hash-chain M2/M3 LZO (fewer D3 packets, hardware-
//! verified); default brick perturbation +-10 (brick-low stays +-8);
//! risk tiers led by edge/vAdj (OK edge<=16% & vAdj<=14%; HIGH
//! edge>24% or vAdj>20%, no peakVAdj-only HIGH).
//! v0.6.19: brick (1x4) becomes default; 1x4 low perturbation
//! (--dither brick-low, +-8) fallback; preset-scoped palette
//! weights + skin_strength (0/0.5/1) aligned with Web default
//! 人像/自然 (PAL_SAT 0,0,255,255, SAT_W 1.5,1.5,4.5,3.0, skin 1);
//! hdiff advanced fallback tuned to hyst 0.76 edgeDiff<80 and
//! .48/.22/.05 kernel; tighter peakVAdj 14/20, edge 22/28, vAdj
//! 14/18 risk thresholds. APDU/PIN/hold rules unchanged.
//! v0.6.18: final calibrated palette weights (PAL_SAT 0,0,230,220;
//! SAT_W 1.2,1.2,2.3,1.8), default edge-gated hdiff (hyst 0.86 on
//! source edgeDiff<60, kernel .44/.16/.10/.05) and 1x4 brick mode
//! (--dither brick); peakVAdj 64-row window + dual-axis risk
//! warning (non-white never warns); WTX heartbeat tot=0.
//! v0.6.17: colour-algorithm parameters for the web "均衡柔和"
//! (balanced) preset -- --sat-w Y,R overrides the yellow/red
//! saturation-penalty weights, --skin-protect applies the warm
//! low-saturation skin lift before dithering. Defaults unchanged
//! (SAT_W [2.0,2.0,3.6,2.2], no skin protect); balanced preset
//! uses 4.5,3.0 + skin protect (offline sunset crop: yellow
//! 31.6%->17.3%, face back to white). APDU/PIN path unchanged.
//! v0.6.16 (Gemini review of v0.14.7 + 2027-01-01 hardware data):
//! D4 byte4 default 0x00 (real power check; daily card and
//! clustered photo vAdj 6.9% verified SW=9000 at 5V full drive,
//! 0x80 kept as no-check fallback, 68CA never auto-retried);
//! hold after 0x00: Ok 5 s, explicit SW rejection (68CA/other)
//! 3 s discharge, no-answer full hold. Warning criterion is
//! now vAdj (vertical flip density), not non-white ratio:
//! non-white 69.6%+vAdj 6.9% passed, 40.2%+vAdj 16% failed.
//! Relative-saturation penalty replaces absolute chroma
//! (clustered warm skin/clothes flooded yellow); new hdiff
//! anisotropic low-vAdj diffusion (--dither hdiff). WTX
//! heartbeat tot=30 (cold daily card ran 29.7 s, GUI showed
//! 29/18s). APDU whitelist / PIN-once / no DA/DB unchanged.
//! v0.6.15 (Gemini review): S(WTX) timeout no longer re-multiplies
//! WTXM in continue_chain; wait_interrupt polls with a short sleep;
//! continuous chroma penalty (1.3*(s_px-s_pal)^2) replaces the
//! max-min<28 low-saturation lock; serpentine error diffusion with
//! per-channel error clamp [-64,64] and blue error halved, plus a
//! damped (0.80) Floyd-Steinberg mode (--dither floyd, Atkinson
//! stays default, --nearest unchanged); @EVT scan lines carry the
//! AGC gain register (gain=<decimal raw>, 0 = no answer).
//! v0.6.10 (Neno review): low-saturation lock in nearest_code
//! (max-min<28 matches B/W only; neutral grey was yellow under
//! redmean and fed yellow stripes); blocking D4 byte4=0x00 gets
//! 1/s WTX @EVT heartbeats and hold shrinks to 5 s after success
//! (waveform already done); pre-flush events split flush-send /
//! flush-hold so the GUI can label packets vs seconds.
//!
//! Flow: 90 s private wake scan (0x7A preferred) -> select -> RATS ->
//! D1 -> D8 -> one known-PIN verify if 6985 -> D8 again ->
//! [dry-run stops here] -> precharge (default 30 s) -> optional
//! --pre-flush all-white D3+D4+hold (same session, PIN verified
//! once; drives particles to white so ghosting / yellow stripes
//! from the previous picture do not carry into the target) ->
//! D3 compressed image -> D4 refresh with the stored factory driver -> field hold
//! (default sleep = silent; feed/sparse DE keep-alive proved harmful
//! on hardware 2026-12-22, see --help) -> field off.
//! --preview without --write-test/--scan only converts + exports a PNG
//! and exits without touching hardware.
//!
//! Safety: default is dry-run; sending the image requires --write-test.
//! DA/DB driver overwrite is not implemented and the APDU whitelist
//! refuses it. PIN/D3/D4 are never resent automatically; any
//! no-response stops the run.
//!
//! Protocol facts (PIN APDU/value, D3 packet framing, A1 packing) from
//! solar2ain/ink-nfc-fmsc-by-pn532 docs + source text (GPL project;
//! facts only, implementation original). Driver layer adapted from
//! ZeroTag (MIT).

#[path = "../chip.rs"]
mod chip;
#[path = "../ext.rs"]
mod ext;
#[path = "../hw.rs"]
mod hw;
#[path = "../lzo.rs"]
mod lzo;
#[path = "../regs.rs"]
mod regs;

use chip::Chip;
use ext::irq_str;
use hw::{open_cap, CapConfig, SpiBus};
use std::collections::VecDeque;
use std::fs::File;
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const VERSION: &str = "0.6.21";
/// Known Huawei FMSC PIN (5 bytes), verified once only when D8=6985.
const FACTORY_PIN: [u8; 5] = [0x52, 0x65, 0x69, 0x99, 0x19];
/// 552x768 A1 packed image: 2 bpp, codes black0/white1/yellow2/red3,
/// column scan (x forward, then y; x-reversed was disproved on
/// hardware 2026-12-22), 105984 bytes. Content: Buzz message card,
/// Noto Sans CJK Bold, non-white ratio ~13%.
const IMAGE_W: usize = 552;
const IMAGE_H: usize = 768;
const TEST_IMAGE: &[u8] = include_bytes!("../buzz_card.bin");

// ---------- logging ----------
struct Log {
    start: Instant,
    file: Option<File>,
    events: bool,
}
impl Log {
    /// Log-file only (scan mode refreshes one terminal line with \r).
    fn file_line(&mut self, msg: &str) {
        if let Some(f) = &mut self.file {
            let t = self.start.elapsed().as_secs_f64();
            let _ = writeln!(f, "[{t:8.3}s] {msg}");
            let _ = f.flush();
        }
    }
    fn line(&mut self, msg: &str) {
        let t = self.start.elapsed().as_secs_f64();
        let s = format!("[{t:8.3}s] {msg}");
        // Explicit flush: when stdout is a pipe (GUI subprocess) the
        // default buffering would otherwise batch lines and freeze
        // the on-screen progress (Gemini review P0, v0.6.2).
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "{s}");
        let _ = out.flush();
        drop(out);
        if let Some(f) = &mut self.file {
            let _ = writeln!(f, "{s}");
            let _ = f.flush();
        }
    }
    /// Structured event for the GUI (--events): "@EVT key=value ..."
    /// on stdout only, flushed immediately; human log unchanged.
    fn event(&mut self, msg: &str) {
        if !self.events {
            return;
        }
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "@EVT {msg}");
        let _ = out.flush();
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
    block_num: u8,
    fsc: usize,
    fwt_ms: u64,
    /// @EVT phase for S(WTX) heartbeats during a blocking D4
    /// (byte4=0x00 power-check, ~18 s of WTX): "d4" for target
    /// passes, "flush-hold" for the pre-flush frame; None = silent.
    wtx_phase: Option<&'static str>,
    wtx_start: Option<Instant>,
    wtx_last_emit: u64,
}

const FSC_TABLE: [usize; 9] = [16, 24, 32, 40, 48, 64, 96, 128, 256];
/// Error string marking an abort inside apdu()/continue_chain();
/// callers map it to exit code 130 (field already off).
const ABORT_SENTINEL: &str = "__ABORTED__";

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
    let (mut fwi, mut sfgi) = (4u8, 0u8);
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
    (0.3021 * (1u64 << fwi.min(14)) as f64).ceil() as u64
}

/// Host wait for the frame after an S(WTX): FWT (floored at
/// 200 ms) scaled by WTXM, plus 100 ms slack. Always computed
/// from the base FWT, never from an already WTX-scaled timeout:
/// continue_chain used to multiply its (already scaled) timeout
/// argument by WTXM again, squaring the wait on chained WTX
/// (v0.6.15 fix).
fn wtx_timeout_ms(fwt_ms: u64, wtxm: u8) -> u64 {
    fwt_ms.max(200) * wtxm.max(1) as u64 + 100
}

/// APDU INS whitelist. DA/DB (driver overwrite) deliberately absent.
fn apdu_allowed(apdu: &[u8]) -> bool {
    apdu.len() >= 2 && matches!(apdu[1], 0xD1 | 0xD8 | 0xDE | 0xD3 | 0xD4 | 0x20)
}

fn sw_of(resp: &[u8]) -> Option<u16> {
    if resp.len() >= 2 {
        Some(((resp[resp.len() - 2] as u16) << 8) | resp[resp.len() - 1] as u16)
    } else {
        None
    }
}

impl IsoDep {
    /// Throttled (1/s) @EVT heartbeat while a blocking D4
    /// (byte4=0x00) sits in S(WTX), so the GUI progress bar moves
    /// instead of looking frozen (Neno review v0.14.0).
    /// tot=0 marks an indeterminate-duration waveform (v0.6.18):
    /// cold/low-temperature refreshes can exceed 30 s. The GUI
    /// displays elapsed REFRESH Ns and caps its own bar at 30 s.
    fn wtx_heartbeat(&mut self, log: &mut Log) {
        let Some(phase) = self.wtx_phase else { return };
        let start = *self.wtx_start.get_or_insert_with(Instant::now);
        let cur = start.elapsed().as_secs();
        if cur != self.wtx_last_emit {
            self.wtx_last_emit = cur;
            log.event(&format!("phase={phase} cur={cur} tot=0"));
        }
    }

    /// Error for a transceive that returned no data. If the wait was
    /// cut short by an abort request (Chip::wait_interrupt returns
    /// early, data=None), this is an abort, not a comms timeout:
    /// field OFF + ABORT_SENTINEL so callers exit 130. Otherwise the
    /// plain no-answer message.
    fn no_answer<B: chip::Bus>(
        chip: &mut Chip<B>,
        log: &mut Log,
        label: &str,
        what: &str,
        irq: u32,
    ) -> String {
        if abort_requested() {
            log.event(&format!("phase=aborted at={label}"));
            log.line(&format!(
                "RESULT: ABORTED during {label} (SIGINT/SIGTERM) — turning RF field OFF"
            ));
            chip.field_off();
            ABORT_SENTINEL.to_string()
        } else {
            format!("{label}: no answer{what} (irq {})", irq_str(irq))
        }
    }

    fn apdu<B: chip::Bus>(
        &mut self,
        chip: &mut Chip<B>,
        log: &mut Log,
        apdu: &[u8],
        label: &str,
    ) -> Result<Vec<u8>, String> {
        if !apdu_allowed(apdu) {
            return Err(format!("REFUSED non-whitelisted APDU: {}", hex(apdu)));
        }
        // Cap INF at 240 bytes, matching the tested PN532-tool path;
        // the FMSC 250-byte image subpacket stride is unchanged and
        // ISO-DEP chaining carries the rest.
        let max_inf = (self.fsc.saturating_sub(1)).min(240).max(1);
        let mut chunks: Vec<&[u8]> = apdu.chunks(max_inf).collect();
        if chunks.is_empty() {
            chunks.push(&[]);
        }
        let mut response: Vec<u8> = Vec::new();
        let mut timeout = self.fwt_ms.max(200) + 100;
        let mut idx = 0;
        loop {
            if abort_requested() {
                log.event(&format!("phase=aborted at={label}"));
                log.line(&format!(
                    "RESULT: ABORTED during {label} (SIGINT/SIGTERM) — turning RF field OFF"
                ));
                chip.field_off();
                return Err(ABORT_SENTINEL.to_string());
            }
            let last = idx + 1 == chunks.len();
            let mut pcb = 0x02 | self.block_num;
            if !last {
                pcb |= 0x10;
            }
            let mut frame = vec![pcb];
            frame.extend_from_slice(chunks[idx]);
            if apdu.len() <= 32 && apdu[1] != 0x20 {
                log.line(&format!("  TX {label} I-block PCB=0x{pcb:02X}: {}", hex(&frame)));
            }
            let ex = chip.transceive(&frame, timeout);
            let irq = ex.irq;
            let data = ex
                .data
                .ok_or_else(|| Self::no_answer(chip, log, label, "", irq))?;
            if apdu.len() <= 32 {
                log.line(&format!("  RX {label} (irq {}): {}", irq_str(ex.irq), hex(&data)));
            }
            if data.is_empty() {
                return Err(format!("{label}: empty frame"));
            }
            let rpcb = data[0];
            match rpcb & 0xE2 {
                0x02 => {
                    self.block_num ^= 1;
                    response.extend_from_slice(&data[1..]);
                    if rpcb & 0x10 != 0 {
                        let rack = 0xA2 | (rpcb & 0x01);
                        let ex2 = chip.transceive(&[rack], timeout);
                        let irq2 = ex2.irq;
                        let d2 = ex2.data.ok_or_else(|| {
                            Self::no_answer(chip, log, label, " after R(ACK)", irq2)
                        })?;
                        return self.continue_chain(chip, log, d2, response, timeout, label);
                    }
                    if last {
                        return Ok(response);
                    }
                    idx += 1;
                }
                0xA2 => {
                    self.block_num ^= 1;
                    if last {
                        return Err(format!("{label}: unexpected R(ACK) after final block"));
                    }
                    idx += 1;
                }
                0xC2 => return Err(format!("{label}: R(NAK) PCB=0x{rpcb:02X}")),
                0xE2 => { // S(WTX): PCB 0xF2 masked with 0xE2
                    let wtxm = data.get(1).copied().unwrap_or(1).max(1);
                    timeout = wtx_timeout_ms(self.fwt_ms, wtxm);
                    self.wtx_heartbeat(log);
                    log.line(&format!("  {label}: S(WTX) WTXM={wtxm}, timeout now {timeout} ms; echoing"));
                    let ex2 = chip.transceive(&[0xF2, wtxm], timeout);
                    let irq2 = ex2.irq;
                    let d2 = ex2.data.ok_or_else(|| {
                        Self::no_answer(chip, log, label, " after WTX echo", irq2)
                    })?;
                    return self.continue_chain(chip, log, d2, response, timeout, label);
                }
                _ => return Err(format!("{label}: unexpected PCB=0x{rpcb:02X}")),
            }
        }
    }

    fn continue_chain<B: chip::Bus>(
        &mut self,
        chip: &mut Chip<B>,
        log: &mut Log,
        mut frame: Vec<u8>,
        mut response: Vec<u8>,
        timeout: u64,
        label: &str,
    ) -> Result<Vec<u8>, String> {
        loop {
            // WTX chains can spin for a long time; honour abort
            // between frames (the transceive wait itself is also
            // cut short via Chip::set_abort_check). The sentinel
            // error is mapped to exit 130 by callers.
            if abort_requested() {
                log.event("phase=aborted at=wtx");
                log.line("RESULT: ABORTED during WTX chain (SIGINT/SIGTERM) — turning RF field OFF");
                chip.field_off();
                return Err(ABORT_SENTINEL.to_string());
            }
            if frame.is_empty() {
                return Err(format!("{label}: empty frame in chain"));
            }
            let rpcb = frame[0];
            if rpcb & 0xE2 == 0xE2 {
                self.wtx_heartbeat(log);
                let wtxm = frame.get(1).copied().unwrap_or(1).max(1);
                // `timeout` here may already be WTX-scaled (entered
                // via apdu()'s S(WTX) branch); recompute from the
                // base FWT so WTXM is applied exactly once.
                let ex = chip.transceive(&[0xF2, wtxm], wtx_timeout_ms(self.fwt_ms, wtxm));
                let irq = ex.irq;
                frame = ex
                    .data
                    .ok_or_else(|| Self::no_answer(chip, log, label, " after WTX echo", irq))?;
                continue;
            }
            if rpcb & 0xE2 != 0x02 {
                return Err(format!("{label}: unexpected PCB=0x{rpcb:02X} in chain"));
            }
            self.block_num ^= 1;
            response.extend_from_slice(&frame[1..]);
            if rpcb & 0x10 == 0 {
                return Ok(response);
            }
            let rack = 0xA2 | (rpcb & 0x01);
            let ex = chip.transceive(&[rack], timeout);
            let irq = ex.irq;
            frame = ex
                .data
                .ok_or_else(|| Self::no_answer(chip, log, label, " after R(ACK)", irq))?;
        }
    }
}

// ---------- D1 TLV ----------
fn parse_tlv(log: &mut Log, data: &[u8]) {
    let mut i = 0;
    while i + 2 <= data.len() {
        let (tag, len) = (data[i], data[i + 1] as usize);
        i += 2;
        if i + len > data.len() {
            log.line(&format!("  TLV: tag=0x{tag:02X} len={len} overruns buffer"));
            return;
        }
        log.line(&format!("  TLV: tag=0x{tag:02X} len={len} value={}", hex(&data[i..i + len])));
        i += len;
    }
}

// ---------- D3 packets ----------
/// Build D3 APDUs for one image plane: raw split into independent
/// 2000-byte blocks, each LZO1X-compressed, stream split into
/// 250-byte subpackets. APDU: F0 D3 slot last Lc block sub + chunk,
/// Lc = chunk + 2. Every block is round-trip verified before sending.
fn build_d3_packets(raw: &[u8]) -> Result<(Vec<Vec<u8>>, usize), String> {
    let mut packets = Vec::new();
    let mut compressed_total = 0usize;
    for (block, part) in raw.chunks(2000).enumerate() {
        let stream = lzo::compress_block(part);
        if lzo::decompress(&stream, part.len()).as_deref() != Some(part) {
            return Err(format!("LZO round-trip failed on block {block}; not sending"));
        }
        compressed_total += stream.len();
        for (sub, chunk) in stream.chunks(250).enumerate() {
            let last = sub * 250 + chunk.len() == stream.len();
            let mut apdu = vec![
                0xF0,
                0xD3,
                0x00, // slot 0
                last as u8,
                (chunk.len() + 2) as u8,
                block as u8,
                sub as u8,
            ];
            apdu.extend_from_slice(chunk);
            packets.push(apdu);
        }
    }
    Ok((packets, compressed_total))
}

fn nonwhite_ratio(raw: &[u8]) -> f64 {
    let mut nonwhite = 0usize;
    for &b in raw {
        for shift in [6, 4, 2, 0] {
            if (b >> shift) & 3 != 1 {
                nonwhite += 1;
            }
        }
    }
    nonwhite as f64 / (IMAGE_W * IMAGE_H) as f64
}

/// All-white pre-flush frame (v0.6.9): every pixel code 1, packed
/// bytes all 0x55. Sent as a normal D3 image + D4 + hold before the
/// target image in the same session to reset particle positions.
fn white_frame_packed() -> Vec<u8> {
    pack_codes(&vec![1u8; IMAGE_W * IMAGE_H])
}

/// Unified supply-risk level: 0 OK, 1 WARN (hint only), 2 HIGH
/// (device confirmation). Non-white coverage never warns (v0.6.19).
/// Same thresholds in web.html riskLevel() and nova-case-app.
fn risk_warning_level(vadj: f64, hadj: f64, _peak_vadj: f64) -> u8 {
    const EPS: f64 = 1e-12;
    let edge = vadj + hadj;
    if edge > 0.24 + EPS || vadj > 0.20 + EPS {
        2
    } else if edge > 0.16 + EPS || vadj > 0.14 + EPS {
        1
    } else {
        0
    }
}

fn ratio_warning(vadj: f64, hadj: f64, peak_vadj: f64) -> Option<&'static str> {
    match risk_warning_level(vadj, hadj, peak_vadj) {
        2 => Some("STRONG WARNING (HIGH): refresh edge/vAdj exceeds power budget (edge>24% or vAdj>20%); lower perturbation or improve coupling"),
        1 => Some("WARNING (WARN): refresh edge/vAdj margin tight (edge>16% or vAdj>14%); 1x4 brick +-10 or low-perturbation brick-low +-8 helps"),
        _ => None,
    }
}

/// Maximum mean of rowVAdj over any 64-row window. rowVAdj[y] is
/// the fraction of pixels in columns 0..w whose code changes
/// between rows y and y+1. Identical to web.html adjRate().
fn peak_vadj(codes: &[u8], w: usize, h: usize) -> f64 {
    assert_eq!(codes.len(), w * h);
    if w == 0 || h < 2 {
        return 0.0;
    }
    let rows = h - 1;
    let win = rows.min(64);
    // Integer per-row flip counts + integer window sums avoid
    // floating-point accumulation drift over long windows.
    let row_vd: Vec<usize> = (0..rows)
        .map(|y| {
            let a = y * w;
            let b = (y + 1) * w;
            (0..w).filter(|&x| codes[a + x] != codes[b + x]).count()
        })
        .collect();
    let mut sum: usize = row_vd[..win].iter().sum();
    let mut best_sum = sum;
    for start in 1..=(rows - win) {
        sum += row_vd[start + win - 1] - row_vd[start - 1];
        best_sum = best_sum.max(sum);
    }
    best_sum as f64 / (win * w) as f64
}

/// Adjacent-colour-change rates of row-major codes, split by
/// direction: (vAdj, hAdj). Identical definition to web.html
/// adjRate(): vAdj over W*(H-1) vertical pairs, hAdj over
/// (W-1)*H horizontal pairs.
fn adj_rates(codes: &[u8], w: usize, h: usize) -> (f64, f64) {
    assert_eq!(codes.len(), w * h);
    let (mut vd, mut hd) = (0usize, 0usize);
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if x + 1 < w && codes[i] != codes[i + 1] {
                hd += 1;
            }
            if y + 1 < h && codes[i] != codes[i + w] {
                vd += 1;
            }
        }
    }
    (
        vd as f64 / (w * (h - 1)) as f64,
        hd as f64 / ((w - 1) * h) as f64,
    )
}

// ---------- arbitrary image -> A1 frame (--image / --preview) ----------
// Palette in code order (black0/white1/yellow2/red3), using typical
// perceived BWRY e-ink colours rather than saturated primaries, so
// error diffusion mixes toward what the panel actually shows:
//   black (0,0,0), white (255,255,255),
//   yellow (245,205,0), red (200,0,0) (v0.6.7 tweak, qpoll-lite).
// Nearest-colour matching uses the redmean weighted-RGB distance
// (v0.6.8, qpoll-lite conclusion): CIELAB judged light skin tones
// as red, filling portraits with red speckle and raising flip
// density (2026-12-28 portrait, score 18/26, protocol perfect,
// passes 2, still faded/striped; red was 42747 px). Redmean moves
// that energy to yellow/white.
// Relative-saturation penalty with physical palette saturation
// anchors (v0.6.19): sat_px=(hi-lo)*255/max(hi,32),
// PALETTE_SAT=[0,0,255,255] (pure yellow/red are physically 255).
// Default SAT_WEIGHT [1.5,1.5,4.5,3.0] matches Web preset
// 人像/自然; hand-drawn/pastel overrides yellow/red to 2.3,1.8
// via --sat-w. Skin protection strength is preset-scoped
// (default 1.0, scenic 0.5, hand-drawn/ink 0.0) so skin tones
// and pastel orange/scarf saturation are never fought globally.
//
// Error diffusion (Atkinson default, damped Floyd-Steinberg via
// --dither floyd) runs serpentine (alternate rows scan
// right-to-left with the kernel mirrored in x), spreads the
// per-channel error clamped to [-64, 64] (so one saturated pixel
// cannot shove its neighbours across the palette), and halves
// the blue-channel error before spreading (the palette has no
// blue; full blue error only manufactures yellow/red speckle).
// Definition, identical in web.html dither(): err_c =
// clamp(old_c - pal_c, -64, 64) per channel, then err_blue *= 0.5,
// then each neighbour gains err * kernel_weight. Atkinson weights
// are 1/8 to 6 neighbours (spreads 6/8 of the error, keeping flip
// density -- and thus refresh current -- down vs Floyd-Steinberg:
// a power requirement, not just quality); Floyd-Steinberg weights
// are the classic 7/16, 3/16, 5/16, 1/16 scaled by 0.80 damping
// (spreads 80% of the clamped error).
// --nearest (v0.6.3) skips diffusion entirely: each pixel maps to
// its nearest palette colour, so flat-colour artwork (the daily
// card, web-uploaded images) stays flat -- no halftone speckle in
// solid areas and typically fewer D3 packets -- at the cost of
// banding on photos.
const PALETTE_RGB: [[u8; 3]; 4] = [[0, 0, 0], [255, 255, 255], [245, 205, 0], [200, 0, 0]];
/// Palette relative saturation (code order B/W/Y/R).
const PALETTE_SAT: [f64; 4] = [0.0, 0.0, 255.0, 255.0];
/// Default saturation-penalty weights (B/W/Y/R) = Web 人像/自然.
const SAT_WEIGHT: [f64; 4] = [1.5, 1.5, 4.5, 3.0];

/// Preset-carried colour parameters. `skin_strength` is 0.0 off,
/// 0.5 light (风景/鲜艳), 1.0 full (人像/自然 default).
#[derive(Clone, Copy, PartialEq, Debug)]
struct AlgoParams {
    sat_w: [f64; 4],
    skin_strength: f32,
}

impl Default for AlgoParams {
    fn default() -> Self {
        AlgoParams { sat_w: SAT_WEIGHT, skin_strength: 1.0 }
    }
}

/// Warm low-saturation skin lift in f64: desaturate by
/// `0.45 * m * strength` toward luma, then lift by
/// `0.12 * m * strength` toward white. Same formula in web.html
/// skinProtect().
fn skin_protect_pixel(rgb: [f64; 3], strength: f64) -> [f64; 3] {
    if strength <= 0.0 {
        return rgb;
    }
    let c = rgb.map(|v| v.clamp(0.0, 255.0));
    let hi = c[0].max(c[1]).max(c[2]);
    let lo = c[0].min(c[1]).min(c[2]);
    let sat_px = (hi - lo) * 255.0 / hi.max(32.0);
    let y = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
    if !(c[0] > c[1] && c[1] > c[2] && sat_px > 25.0 && sat_px < 165.0 && y > 105.0 && y < 240.0) {
        return c;
    }
    let m = ((165.0 - sat_px) / 60.0).clamp(0.0, 1.0);
    let desat = 0.45 * m * strength;
    let lift = 0.12 * m * strength;
    let mut out = c;
    for v in out.iter_mut() {
        *v += (y - *v) * desat;
        *v += (255.0 - *v) * lift;
    }
    out
}

/// Redmean distance (squared): R/B weights depend on the mean red
/// level, G weight fixed at 4. Same formula in web.html nearest().
fn redmean_dist(rgb: [f64; 3], pal: [u8; 3]) -> f64 {
    let rm = (rgb[0] + pal[0] as f64) / 2.0;
    let dr = rgb[0] - pal[0] as f64;
    let dg = rgb[1] - pal[1] as f64;
    let db = rgb[2] - pal[2] as f64;
    (2.0 + rm / 256.0) * dr * dr + 4.0 * dg * dg + (2.0 + (255.0 - rm) / 256.0) * db * db
}

/// Nearest palette code with optional vertical hysteresis:
/// when `prev_above` is set, that colour's distance is scaled
/// by `hyst` (<1 favours continuing the colour above, used by
/// hdiff to keep vAdj low; real edges differ by far more than
/// the discount, so 1px detail survives).
fn nearest_code_hyst_w(rgb: [f32; 3], prev_above: Option<u8>, hyst: f64, sat_w: [f64; 4]) -> u8 {
    let rgb64 = rgb.map(|v| v as f64);
    let hi = rgb64[0].max(rgb64[1]).max(rgb64[2]);
    let lo = rgb64[0].min(rgb64[1]).min(rgb64[2]);
    let sat_px = (hi - lo) * 255.0 / hi.max(32.0);
    let mut best = 0u8;
    let mut best_d = f64::INFINITY;
    for (i, p) in PALETTE_RGB.iter().enumerate() {
        let ds = sat_px - PALETTE_SAT[i];
        let mut d = redmean_dist(rgb64, *p) + sat_w[i] * ds * ds;
        if prev_above == Some(i as u8) {
            d *= hyst;
        }
        if d < best_d {
            best_d = d;
            best = i as u8;
        }
    }
    best
}

fn nearest_code_hyst(rgb: [f32; 3], prev_above: Option<u8>, hyst: f64) -> u8 {
    nearest_code_hyst_w(rgb, prev_above, hyst, SAT_WEIGHT)
}

fn nearest_code(rgb: [f32; 3]) -> u8 {
    nearest_code_hyst(rgb, None, 1.0)
}

/// Brick (1x4) is default for non-`--nearest` conversion;
/// BrickLow (1x4 with +-8 perturbation) is the extreme-density
/// fallback; hdiff is an advanced drawer/CLI option.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum DitherMode {
    Atkinson,
    Floyd,
    Hdiff,
    Brick,
    BrickLow,
    Nearest,
}

impl DitherMode {
    fn label(self) -> &'static str {
        match self {
            DitherMode::Atkinson => "Atkinson",
            DitherMode::Floyd => "Floyd-Steinberg (damped 0.80)",
            DitherMode::Hdiff => "hdiff (advanced anisotropic diffusion)",
            DitherMode::Brick => "brick (1x4 vertical bricks, +-10)",
            DitherMode::BrickLow => "brick-low (1x4 vertical bricks, +-8)",
            DitherMode::Nearest => "nearest, no dither",
        }
    }
}

/// Serpentine error diffusion of an RGB buffer (row-major, values
/// 0..=255) to palette codes (row-major). Kernels (dx, dy, weight)
/// for a left-to-right row; right-to-left rows mirror dx:
/// Atkinson (weight 1/8 each):
///        X  1  2
///     -1 0  1        (row below)
///        0               (two rows below)
/// Floyd-Steinberg damped 0.80: (1,0)=7/16*0.8, (-1,1)=3/16*0.8,
/// (0,1)=5/16*0.8, (1,1)=1/16*0.8.
/// Error per channel is clamped to [-64, 64] and the blue error
/// halved before spreading (see the palette comment above).
fn dither_diffusion(pixels: &[[f32; 3]], w: usize, h: usize, mode: DitherMode) -> Vec<u8> {
    dither_diffusion_w(pixels, w, h, mode, SAT_WEIGHT)
}

fn dither_diffusion_w(pixels: &[[f32; 3]], w: usize, h: usize, mode: DitherMode, sat_w: [f64; 4]) -> Vec<u8> {
    assert_eq!(pixels.len(), w * h);
    assert!(
        !matches!(mode, DitherMode::Nearest | DitherMode::Hdiff | DitherMode::Brick | DitherMode::BrickLow),
        "nearest/hdiff/brick have their own paths"
    );
    const ATKINSON: [(isize, isize, f32); 6] = [
        (1, 0, 0.125),
        (2, 0, 0.125),
        (-1, 1, 0.125),
        (0, 1, 0.125),
        (1, 1, 0.125),
        (0, 2, 0.125),
    ];
    const FLOYD: [(isize, isize, f32); 4] = [
        (1, 0, 7.0 / 16.0 * 0.80),
        (-1, 1, 3.0 / 16.0 * 0.80),
        (0, 1, 5.0 / 16.0 * 0.80),
        (1, 1, 1.0 / 16.0 * 0.80),
    ];
    let kernel: &[(isize, isize, f32)] = match mode {
        DitherMode::Atkinson => &ATKINSON,
        DitherMode::Floyd => &FLOYD,
        DitherMode::Nearest | DitherMode::Hdiff | DitherMode::Brick | DitherMode::BrickLow => unreachable!(),
    };
    let mut buf: Vec<[f32; 3]> = pixels.to_vec();
    let mut codes = vec![0u8; w * h];
    for y in 0..h {
        // Serpentine: odd rows scan right-to-left, kernel mirrored.
        let dir: isize = if y % 2 == 0 { 1 } else { -1 };
        for xi in 0..w {
            let x = if dir > 0 { xi } else { w - 1 - xi };
            let idx = y * w + x;
            let old = buf[idx].map(|c| c.clamp(0.0, 255.0));
            let code = nearest_code_hyst_w(old, None, 1.0, sat_w);
            codes[idx] = code;
            let pal = PALETTE_RGB[code as usize];
            let mut err = [
                (old[0] - pal[0] as f32).clamp(-64.0, 64.0),
                (old[1] - pal[1] as f32).clamp(-64.0, 64.0),
                (old[2] - pal[2] as f32).clamp(-64.0, 64.0),
            ];
            err[2] *= 0.5; // blue softening: palette has no blue
            for &(dx, dy, weight) in kernel {
                let (nx, ny) = (x as isize + dx * dir, y as isize + dy);
                if nx >= 0 && (nx as usize) < w && ny >= 0 && (ny as usize) < h {
                    let n = &mut buf[ny as usize * w + nx as usize];
                    for c in 0..3 {
                        n[c] += err[c] * weight;
                    }
                }
            }
        }
    }
    codes
}

fn dither_atkinson(pixels: &[[f32; 3]], w: usize, h: usize) -> Vec<u8> {
    dither_diffusion(pixels, w, h, DitherMode::Atkinson)
}

fn dither_floyd(pixels: &[[f32; 3]], w: usize, h: usize) -> Vec<u8> {
    dither_diffusion(pixels, w, h, DitherMode::Floyd)
}

/// Advanced anisotropic diffusion fallback (v0.6.19 retuned):
/// L->R every row, kernel (1,0)=0.48, (2,0)=0.22, (0,1)=0.05
/// (total 0.75), vertical hysteresis 0.76 only when source
/// edgeDiff < 80, error clamp [-64,64], blue error halved.
/// Same math in web.html ditherHdiff().
fn dither_hdiff(pixels: &[[f32; 3]], w: usize, h: usize) -> Vec<u8> {
    dither_hdiff_w(pixels, w, h, SAT_WEIGHT)
}

fn dither_hdiff_w(pixels: &[[f32; 3]], w: usize, h: usize, sat_w: [f64; 4]) -> Vec<u8> {
    assert_eq!(pixels.len(), w * h);
    const KERNEL: [(isize, isize, f64); 3] = [
        (1, 0, 0.48),
        (2, 0, 0.22),
        (0, 1, 0.05),
    ];
    let mut buf: Vec<[f32; 3]> = pixels.to_vec();
    let mut codes = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            let old = buf[idx].map(|c| c.clamp(0.0, 255.0));
            let old64 = old.map(|v| v as f64);
            let edge_diff = if y > 0 {
                (0..3)
                    .map(|c| (pixels[idx][c] as f64 - pixels[idx - w][c] as f64).abs())
                    .sum::<f64>()
            } else {
                0.0
            };
            let hyst = if y > 0 && edge_diff < 80.0 { 0.76 } else { 1.0 };
            let prev = if y > 0 { Some(codes[idx - w]) } else { None };
            let code = nearest_code_hyst_w(old, prev, hyst, sat_w);
            codes[idx] = code;
            let pal = PALETTE_RGB[code as usize];
            let err = [
                (old64[0] - pal[0] as f64).clamp(-64.0, 64.0),
                (old64[1] - pal[1] as f64).clamp(-64.0, 64.0),
                (old64[2] - pal[2] as f64).clamp(-64.0, 64.0) * 0.5,
            ];
            for &(dx, dy, weight) in &KERNEL {
                let (nx, ny) = (x as isize + dx, y as isize + dy);
                if nx >= 0 && nx < w as isize && ny < h as isize {
                    let n = &mut buf[ny as usize * w + nx as usize];
                    for c in 0..3 {
                        // JS Float32Array rounds after each neighbour update.
                        n[c] = (n[c] as f64 + err[c] * weight) as f32;
                    }
                }
            }
        }
    }
    codes
}

const BAYER8: [[f32; 8]; 8] = [
    [0.0, 32.0, 8.0, 40.0, 2.0, 34.0, 10.0, 42.0],
    [48.0, 16.0, 56.0, 24.0, 50.0, 18.0, 58.0, 26.0],
    [12.0, 44.0, 4.0, 36.0, 14.0, 46.0, 6.0, 38.0],
    [60.0, 28.0, 52.0, 20.0, 62.0, 30.0, 54.0, 22.0],
    [3.0, 35.0, 11.0, 43.0, 1.0, 33.0, 9.0, 41.0],
    [51.0, 19.0, 59.0, 27.0, 49.0, 17.0, 57.0, 25.0],
    [15.0, 47.0, 7.0, 39.0, 13.0, 45.0, 5.0, 37.0],
    [63.0, 31.0, 55.0, 23.0, 61.0, 29.0, 53.0, 21.0],
];

/// 1px wide x 4px tall vertical bricks sharing a Bayer8
/// threshold, +-10 perturbation (v0.6.20 default).
/// Same math in web.html ditherBrick().
fn dither_brick(pixels: &[[f32; 3]], w: usize, h: usize) -> Vec<u8> {
    dither_brick_amp_w(pixels, w, h, 10.0, SAT_WEIGHT)
}

fn dither_brick_amp_w(pixels: &[[f32; 3]], w: usize, h: usize, amp: f32, sat_w: [f64; 4]) -> Vec<u8> {
    assert_eq!(pixels.len(), w * h);
    pixels
        .iter()
        .enumerate()
        .map(|(i, px)| {
            let x = i % w;
            let y = i / w;
            // amp=10 (default) -> span 20 (+-10); amp=8 (brick-low) -> span 16 (+-8).
            let t = (BAYER8[(y >> 2) & 7][x & 7] / 64.0 - 0.5) * (2.0 * amp);
            let rgb = px.map(|v| (v + t).clamp(0.0, 255.0));
            nearest_code_hyst_w(rgb, None, 1.0, sat_w)
        })
        .collect()
}

/// No-dither mapping (--nearest): each pixel independently to its
/// nearest palette code. Solid areas stay a single code
/// (zero speckle); intermediate colours snap to the nearest of the
/// four, with no error carried to neighbours.
fn map_nearest(pixels: &[[f32; 3]], w: usize, h: usize) -> Vec<u8> {
    map_nearest_w(pixels, w, h, SAT_WEIGHT)
}

fn map_nearest_w(pixels: &[[f32; 3]], w: usize, h: usize, sat_w: [f64; 4]) -> Vec<u8> {
    assert_eq!(pixels.len(), w * h);
    pixels
        .iter()
        .map(|px| nearest_code_hyst_w(px.map(|c| c.clamp(0.0, 255.0)), None, 1.0, sat_w))
        .collect()
}

/// Pack row-major codes into the A1 frame: column scan (x forward,
/// then y; stream index = x*IMAGE_H + y — verified against
/// buzz_card.bin / buzz-card-v0.5.0.png and on hardware 2026-12-22),
/// 4 pixels per byte, first pixel in the high bits.
fn pack_codes(codes: &[u8]) -> Vec<u8> {
    assert_eq!(codes.len(), IMAGE_W * IMAGE_H);
    let mut raw = vec![0u8; IMAGE_W * IMAGE_H / 4];
    for x in 0..IMAGE_W {
        for y in 0..IMAGE_H {
            let stream = x * IMAGE_H + y;
            raw[stream / 4] |= (codes[y * IMAGE_W + x] & 3) << (6 - 2 * (stream % 4));
        }
    }
    raw
}

/// Inverse of pack_codes (preview of the built-in card, tests).
fn unpack_codes(raw: &[u8]) -> Vec<u8> {
    assert_eq!(raw.len(), IMAGE_W * IMAGE_H / 4);
    let mut codes = vec![0u8; IMAGE_W * IMAGE_H];
    for x in 0..IMAGE_W {
        for y in 0..IMAGE_H {
            let stream = x * IMAGE_H + y;
            codes[y * IMAGE_W + x] = (raw[stream / 4] >> (6 - 2 * (stream % 4))) & 3;
        }
    }
    codes
}

fn code_counts(codes: &[u8]) -> [usize; 4] {
    let mut counts = [0usize; 4];
    for &c in codes {
        counts[(c & 3) as usize] += 1;
    }
    counts
}

/// Center-crop rectangle (x, y, w, h) of a src_w x src_h image to the
/// panel aspect ratio.
fn crop_rect(src_w: u32, src_h: u32) -> (u32, u32, u32, u32) {
    let target = IMAGE_W as f64 / IMAGE_H as f64;
    let src = src_w as f64 / src_h as f64;
    if src > target {
        let w = ((src_h as f64 * target).round() as u32).clamp(1, src_w);
        ((src_w - w) / 2, 0, w, src_h)
    } else {
        let h = ((src_w as f64 / target).round() as u32).clamp(1, src_h);
        (0, (src_h - h) / 2, src_w, h)
    }
}

struct ConvertedImage {
    src_w: u32,
    src_h: u32,
    codes: Vec<u8>, // row-major palette codes, IMAGE_W x IMAGE_H
    packed: Vec<u8>,
}

/// Decode PNG/JPEG (EXIF orientation applied, alpha composited over
/// white), center-crop to panel aspect, resize to 552x768 (Lanczos3),
/// map to the four colours per `mode` (Atkinson default, damped
/// Floyd-Steinberg, or nearest with no diffusion), pack the frame.
fn convert_image_file(path: &str, mode: DitherMode) -> Result<ConvertedImage, String> {
    convert_image_file_algo(path, mode, AlgoParams::default())
}

fn convert_image_file_algo(path: &str, mode: DitherMode, algo: AlgoParams) -> Result<ConvertedImage, String> {
    use image::{DynamicImage, ImageDecoder, ImageReader};
    let reader = ImageReader::open(path)
        .map_err(|e| format!("cannot open --image {path}: {e}"))?
        .with_guessed_format()
        .map_err(|e| format!("cannot read --image {path}: {e}"))?;
    let mut decoder = reader
        .into_decoder()
        .map_err(|e| format!("cannot decode --image {path} (PNG/JPEG only): {e}"))?;
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decoder)
        .map_err(|e| format!("cannot decode --image {path} (PNG/JPEG only): {e}"))?;
    img.apply_orientation(orientation);
    let (src_w, src_h) = (img.width(), img.height());
    if src_w == 0 || src_h == 0 {
        return Err(format!("--image {path}: empty image"));
    }
    // Exact panel size: skip crop/resize entirely so a pre-rendered
    // 552x768 card (daily card) reaches the palette mapping pixel-
    // for-pixel instead of being Lanczos-resampled onto itself.
    let resized = if src_w == IMAGE_W as u32 && src_h == IMAGE_H as u32 {
        img
    } else {
        let (cx, cy, cw, ch) = crop_rect(src_w, src_h);
        img.crop_imm(cx, cy, cw, ch).resize_exact(
            IMAGE_W as u32,
            IMAGE_H as u32,
            image::imageops::FilterType::Lanczos3,
        )
    };
    let rgba = resized.to_rgba8();
    let mut pixels: Vec<[f32; 3]> = Vec::with_capacity(IMAGE_W * IMAGE_H);
    for px in rgba.pixels() {
        let a = px[3] as f32 / 255.0;
        pixels.push([
            px[0] as f32 * a + 255.0 * (1.0 - a),
            px[1] as f32 * a + 255.0 * (1.0 - a),
            px[2] as f32 * a + 255.0 * (1.0 - a),
        ]);
    }
    let pixels: Vec<[f32; 3]> = if algo.skin_strength > 0.0 {
        pixels
            .iter()
            .map(|px| {
                let s = skin_protect_pixel(px.map(|v| v as f64), algo.skin_strength as f64);
                s.map(|v| v as f32)
            })
            .collect()
    } else {
        pixels
    };
    let codes = match mode {
        DitherMode::Nearest => map_nearest_w(&pixels, IMAGE_W, IMAGE_H, algo.sat_w),
        DitherMode::Atkinson | DitherMode::Floyd => {
            dither_diffusion_w(&pixels, IMAGE_W, IMAGE_H, mode, algo.sat_w)
        }
        DitherMode::Hdiff => dither_hdiff_w(&pixels, IMAGE_W, IMAGE_H, algo.sat_w),
        DitherMode::Brick => dither_brick_amp_w(&pixels, IMAGE_W, IMAGE_H, 10.0, algo.sat_w),
        DitherMode::BrickLow => dither_brick_amp_w(&pixels, IMAGE_W, IMAGE_H, 8.0, algo.sat_w),
    };
    let packed = pack_codes(&codes);
    Ok(ConvertedImage { src_w, src_h, codes, packed })
}

/// Export converted codes as a PNG in palette colours (pre-write check).
fn write_preview_png(codes: &[u8], path: &str) -> Result<(), String> {
    assert_eq!(codes.len(), IMAGE_W * IMAGE_H);
    let mut img = image::RgbImage::new(IMAGE_W as u32, IMAGE_H as u32);
    for y in 0..IMAGE_H {
        for x in 0..IMAGE_W {
            img.put_pixel(
                x as u32,
                y as u32,
                image::Rgb(PALETTE_RGB[(codes[y * IMAGE_W + x] & 3) as usize]),
            );
        }
    }
    img.save_with_format(path, image::ImageFormat::Png)
        .map_err(|e| format!("cannot write --preview {path}: {e}"))
}

// ---------- main ----------
#[derive(Clone, Copy, PartialEq, Eq)]
enum HoldMode {
    Feed,
    Sleep,
    Sparse,
}

struct Args {
    spi: String,
    no_power: bool,
    log_path: Option<String>,
    write_test: bool,
    precharge_secs: u64,
    d4_byte: u8,
    hold: HoldMode,
    hold_secs: u64, // sleep hold duration, default 20 (compat)
    passes: u32,
    scan: bool,
    tx_driver: Option<u8>,
    image: Option<String>,
    preview: Option<String>,
    dither: DitherMode,
    algo: AlgoParams,
    events: bool,
    pre_flush: bool, // all-white D3+D4+hold before target (v0.6.9)
}

fn parse_args() -> Result<Args, i32> {
    parse_args_from(&std::env::args().collect::<Vec<_>>())
}

fn parse_args_from(argv: &[String]) -> Result<Args, i32> {
    let mut a = Args {
        spi: "/dev/spidev0.2".into(),
        no_power: false,
        log_path: None,
        write_test: false,
        // Settled recipe (hardware-verified 2026-12-22): precharge
        // 20-30 s, silent sleep hold, single pass. The old defaults
        // (feed hold, 5 s precharge) were the opposite and failed.
        precharge_secs: 30,
        d4_byte: 0x00,
        hold: HoldMode::Sleep,
        hold_secs: 20,
        passes: 1,
        scan: false,
        tx_driver: None,
        image: None,
        preview: None,
        dither: DitherMode::Brick,
        algo: AlgoParams::default(),
        events: false,
        pre_flush: false,
    };
    let mut i = 1;
    while i < argv.len() {
        match argv[i].as_str() {
            "--spi" => {
                i += 1;
                if let Some(v) = argv.get(i) {
                    a.spi = v.clone();
                }
            }
            "--no-power" => a.no_power = true,
            "--log" => {
                i += 1;
                a.log_path = argv.get(i).cloned();
            }
            "--write-test" => a.write_test = true,
            "--nearest" => a.dither = DitherMode::Nearest,
            "--dither" => {
                i += 1;
                match argv.get(i).map(|s| s.as_str()) {
                    Some("atkinson") => a.dither = DitherMode::Atkinson,
                    Some("floyd") => a.dither = DitherMode::Floyd,
                    Some("hdiff") => a.dither = DitherMode::Hdiff,
                    Some("brick") => a.dither = DitherMode::Brick,
                    Some("brick-low") => a.dither = DitherMode::BrickLow,
                    Some("nearest") => a.dither = DitherMode::Nearest,
                    other => {
                        eprintln!("bad --dither value: {other:?} (brick|brick-low|hdiff|atkinson|floyd|nearest)");
                        return Err(2);
                    }
                }
            }
            "--skin-protect" => a.algo.skin_strength = 1.0,
            "--no-skin-protect" => a.algo.skin_strength = 0.0,
            "--sat-w" => {
                i += 1;
                // Yellow,red saturation-penalty weights, e.g.
                // Optional preset override: yellow,red weights;
                // B/W weights stay at default 1.5.
                let parsed = argv.get(i).and_then(|v| {
                    let (y, r) = v.split_once(',')?;
                    let y: f64 = y.trim().parse().ok()?;
                    let r: f64 = r.trim().parse().ok()?;
                    (y.is_finite() && r.is_finite() && (0.0..=10.0).contains(&y)
                        && (0.0..=10.0).contains(&r))
                    .then_some((y, r))
                });
                match parsed {
                    Some((y, r)) => {
                        a.algo.sat_w[2] = y;
                        a.algo.sat_w[3] = r;
                    }
                    None => {
                        eprintln!("bad --sat-w value: {:?} (yellow,red in 0..=10, e.g. 4.5,3.0)", argv.get(i));
                        return Err(2);
                    }
                }
            }
            "--pre-flush" => a.pre_flush = true,
            "--events" => a.events = true,
            "--scan" => a.scan = true,
            "--image" => {
                i += 1;
                match argv.get(i) {
                    Some(v) => a.image = Some(v.clone()),
                    None => {
                        eprintln!("--image needs a path (PNG/JPEG)");
                        return Err(2);
                    }
                }
            }
            "--preview" => {
                i += 1;
                match argv.get(i) {
                    Some(v) => a.preview = Some(v.clone()),
                    None => {
                        eprintln!("--preview needs an output PNG path");
                        return Err(2);
                    }
                }
            }
            "--tx-driver" => {
                i += 1;
                if let Some(v) = argv.get(i) {
                    a.tx_driver =
                        u8::from_str_radix(v.trim_start_matches("0x"), 16).ok();
                    if a.tx_driver.is_none() {
                        eprintln!("bad --tx-driver value: {v} (hex byte, e.g. D0)");
                    }
                }
            }
            "--precharge-seconds" => {
                i += 1;
                if let Some(v) = argv.get(i) {
                    a.precharge_secs = v.parse().unwrap_or(30);
                }
            }
            "--d4-byte" => {
                i += 1;
                if let Some(v) = argv.get(i) {
                    a.d4_byte = u8::from_str_radix(v.trim_start_matches("0x"), 16).unwrap_or(0x00);
                }
            }
            "--hold" => {
                i += 1;
                match argv.get(i).map(|s| s.as_str()) {
                    Some("sleep") => a.hold = HoldMode::Sleep,
                    Some("feed") => a.hold = HoldMode::Feed,
                    Some("sparse") => a.hold = HoldMode::Sparse,
                    other => eprintln!("unknown --hold value: {other:?} (feed|sleep|sparse)"),
                }
            }
            "--hold-seconds" => {
                i += 1;
                match argv.get(i).and_then(|v| v.parse::<u64>().ok()) {
                    Some(v) if (10..=60).contains(&v) => a.hold_secs = v,
                    other => {
                        eprintln!("bad --hold-seconds value: {other:?} (integer 10-60, default 20)");
                        return Err(2);
                    }
                }
            }
            "--passes" => {
                i += 1;
                if let Some(v) = argv.get(i) {
                    a.passes = v.parse::<u32>().unwrap_or(1).clamp(1, 5);
                }
            }
            "--help" | "-h" => {
                println!(
                    "nova-write v{VERSION} — write an image to the Huawei Nova e-ink case via Cap ST25R3916\n\
                     usage: nova-write-v{VERSION} [--scan] [--write-test] [--image PATH] [--dither brick|brick-low|hdiff|atkinson|floyd|nearest] [--nearest] [--preview OUT.png]\n\
                     \x20      [--precharge-seconds 30] [--hold sleep|feed|sparse] [--hold-seconds 20] [--passes 1] [--pre-flush]\n\
                     \x20      [--d4-byte 00] [--tx-driver D0] [--spi /dev/spidev0.2] [--no-power] [--log PATH] [--events]\n\
                     \n\
                     settled recipe (hardware-verified 2026-12-22): best coupling spot (--scan score ~18/26),\n\
                     \x20 precharge 20-30 s, silent sleep hold, single pass:\n\
                     \x20   sudo ./nova-write-v{VERSION} --write-test --image photo.jpg\n\
                     \n\
                     --image PATH: PNG/JPEG, center-cropped to 552x768 aspect, dithered to\n\
                     \x20 black(0,0,0)/white(255,255,255)/yellow(245,205,0)/red(200,0,0).\n\
                     --dither brick (DEFAULT) | brick-low | hdiff | atkinson | floyd | nearest:\n\
                     \x20 brick: 1x4 vertical bricks sharing Bayer8 threshold (+-10 default).\n\
                     \x20 brick-low: 1x4 bricks at low +-8 perturbation for extreme density.\n\
                     \x20 hdiff: advanced anisotropic diffusion (hyst 0.76 at edgeDiff<80,\n\
                     \x20 kernel .48/.22/.05). atkinson/floyd: advanced error diffusion.\n\
                     \x20 --nearest is an alias for --dither nearest (used for Daily/web uploads).\n\
                     \x20 Default colour params match Web 人像/自然: SAT_W yellow/red 4.5/3.0\n\
                     \x20 (B/W 1.5), full skin protect 1.0. Overrides: --sat-w Y,R,\n\
                     \x20 --skin-protect (=1), --no-skin-protect (=0).\n\
                     \x20 Warnings use edge=vAdj+hAdj and vAdj (peakVAdj diagnostic only): OK\n\
                     \x20 edge<=16%, vAdj<=14%; HIGH edge>24% or vAdj>20%; non-white never warns.\n\
                     --preview OUT.png: export the converted result as PNG. Without --write-test/--scan\n\
                     \x20 this only converts and exits (no hardware touched) — check before writing.\n\
                     default mode is DRY-RUN (wake/D1/D8/PIN only, no image sent);\n\
                     --write-test sends the current image (--image if given, else built-in card) and refreshes.\n\
                     --hold sleep (DEFAULT): silent hold after D4, --hold-seconds N (10-60,
                     \x20 default 20) sets its length. Longer (35-40 s) helps when the picture
                     \x20 comes out faded / top-half ghosting (cold panel, weak refresh energy). feed (DE every 500 ms) and sparse\n\
                     \x20 (DE every 2 s) are PROVEN HARMFUL on hardware — DE during the refresh current\n\
                     \x20 peak (~8 s after D4) breaks the waveform (68CA, dark-grey reversal). Do not use.\n\
                     --passes N: repeat D4+hold N times without re-sending D3/PIN (default 1).\n\
                     --pre-flush: before the target image, send an all-white frame (D3+D4+hold)\n\
                     \x20 in the same session (PIN verified once) to clear ghosting / yellow\n\
                     \x20 stripes left by the previous picture. Adds one hold period.\n\
                     --scan: coupling scan (0x7A wake + RSSI meter, Ctrl-C to stop).\n\
                     --events: also emit structured @EVT progress lines on stdout (GUI use).\n\
                     --tx-driver writes TX_DRIVER reg 0x28 after init (default D0 = am_mod 13, d_res 0\n\
                     \x20 = minimum driver resistance = strongest carrier; experiment knob only)."
                );
                return Err(0);
            }
            other => eprintln!("unknown argument: {other} (try --help)"),
        }
        i += 1;
    }
    Ok(a)
}

// ---------- coupling scan (--scan) ----------
// RSSI display register: space A 0x2D, rssi_am in bits 7:4, rssi_pm in
// bits 3:0 (ST AN5768 Table 5 register map for ST25R3916; an earlier
// 0x4A recollection was wrong and would have been masked to 0x0A by
// the 6-bit SPI address). Each channel is a 4-bit peak-hold value,
// LSB 2.8 dB, max 13 (DS12484); the receiver auto-clears it when a
// new reception starts, and we also issue Clear RSSI (0xDA) per round
// so the meter follows position instead of latching the best spot.
// AGC gain-reduction state (0x2E) is shown raw alongside: RSSI alone
// is not comparable across gain steps. Not yet verified on hardware.
/// Set by SIGINT/SIGTERM. The handler only sets the flag (async-signal
/// safe); the main flow checks it at checkpoints (wake rounds, D3
/// packets, 1 s ticks during precharge/hold, scan rounds) and then
/// turns the RF field OFF and returns Err(130) from run(), so
/// Chip/Power Drop (RF off; rail left on) runs before main exits — an
/// aborted/failed write never leaves carrier or 5V rail on.
static ABORT: AtomicBool = AtomicBool::new(false);
extern "C" fn on_abort_signal(_sig: i32) {
    ABORT.store(true, Ordering::SeqCst);
}
fn install_abort_handlers() {
    unsafe {
        libc::signal(libc::SIGINT, on_abort_signal as usize);
        libc::signal(libc::SIGTERM, on_abort_signal as usize);
    }
}
fn abort_requested() -> bool {
    ABORT.load(Ordering::SeqCst)
}
/// Checkpoint: if abort was requested, field OFF + log, then return
/// Err(130). Never exits directly: returning lets Chip/Power Drop run
/// (field off + GPIO handle release; GPIO26/ext_5v_out left enabled) before main exits.
fn check_abort<B: chip::Bus>(chip: &mut Chip<B>, log: &mut Log, phase: &str) -> Result<(), i32> {
    if abort_requested() {
        log.event(&format!("phase=aborted at={phase}"));
        log.line(&format!(
            "RESULT: ABORTED during {phase} (SIGINT/SIGTERM) — turning RF field OFF"
        ));
        chip.field_off();
        log.line("field OFF, done.");
        return Err(130);
    }
    Ok(())
}
/// Abort-aware sleep in 200 ms steps (Sparse/Feed hold waits):
/// returns Err(130) via check_abort as soon as abort is requested
/// instead of sleeping through the whole interval.
fn sleep_abortable<B: chip::Bus>(
    chip: &mut Chip<B>,
    log: &mut Log,
    phase: &str,
    dur: Duration,
) -> Result<(), i32> {
    let start = Instant::now();
    loop {
        check_abort(chip, log, phase)?;
        let elapsed = start.elapsed();
        if elapsed >= dur {
            return Ok(());
        }
        sleep(Duration::from_millis(200).min(dur - elapsed));
    }
}
/// Sleep `secs` in 200 ms ticks, emitting progress events each second
/// and honouring abort checkpoints. Total duration unchanged.
fn sleep_with_progress<B: chip::Bus>(
    chip: &mut Chip<B>,
    log: &mut Log,
    phase: &str,
    secs: u64,
) -> Result<(), i32> {
    let start = Instant::now();
    let total = Duration::from_secs(secs);
    let mut last_emit = u64::MAX;
    loop {
        check_abort(chip, log, phase)?;
        let elapsed = start.elapsed();
        if elapsed >= total {
            break;
        }
        let cur = elapsed.as_secs();
        if cur != last_emit {
            last_emit = cur;
            log.event(&format!("phase={phase} cur={cur} tot={secs}"));
        }
        sleep(Duration::from_millis(200).min(total - elapsed));
    }
    log.event(&format!("phase={phase} cur={secs} tot={secs}"));
    Ok(())
}

/// am+pm combined score 0..=26 (each channel max 13).
fn rssi_score(rssi: u8) -> u8 {
    (rssi >> 4) + (rssi & 0x0F)
}

fn rssi_bar(score: u8) -> String {
    let filled = (score.min(26)) as usize;
    format!("[{}{}]", "#".repeat(filled), "-".repeat(26 - filled))
}

/// Log REG_REGULATOR_DISPLAY (space B 0x2C) raw value at `when`,
/// so init (uncoupled) vs wake (case coupled) readings can be
/// compared for a regulator step-down under load (v0.6.11).
fn log_regulator<B: chip::Bus>(chip: &mut Chip<B>, log: &mut Log, when: &str) {
    match chip.regulator_display() {
        Ok(v) => log.line(&format!(
            "regulator_display(spaceB 0x2C) {when}: 0x{v:02X}"
        )),
        Err(e) => log.line(&format!(
            "regulator_display(spaceB 0x2C) {when}: read failed ({e})"
        )),
    }
}

fn run_scan<B: chip::Bus>(chip: &mut Chip<B>, log: &mut Log) {
    install_abort_handlers();
    let aat1 = chip.read_register(regs::REG_ANTENNA_TUNING_CONTROL1).unwrap_or(0);
    let aat2 = chip.read_register(regs::REG_ANTENNA_TUNING_CONTROL2).unwrap_or(0);
    let txd = chip.read_register(regs::REG_TX_DRIVER).unwrap_or(0);
    log.line(&format!(
        "scan: 0x7A wake every ~200 ms; move the case slowly over the camera-frame coil, watch score/rate; Ctrl-C stops"
    ));
    log.line(&format!(
        "scan regs: tx_driver(0x28)=0x{txd:02X} aat1(0x26)=0x{aat1:02X} aat2(0x27)=0x{aat2:02X} rssi_reg=0x2D (am hi nibble, pm lo nibble)"
    ));
    log_regulator(chip, log, "after init (scan)");
    println!("  rate%  am pm score bar                            peak(score@round,rate%)  aux gain");
    let mut window: VecDeque<bool> = VecDeque::with_capacity(20);
    let mut round: u64 = 0;
    let mut answered_total: u64 = 0;
    // (score, rate_pct, round, elapsed_s)
    let mut peak: Option<(u8, u32, u64, f64)> = None;
    let mut regulator_adjusted = false;
    let start = Instant::now();
    while !abort_requested() {
        let t0 = Instant::now();
        round += 1;
        if round > 1 {
            chip.field_cycle(80); // reset board state between rounds
        }
        sleep(Duration::from_millis(40));
        let _ = chip.direct_command(regs::CMD_CLEAR_RSSI);
        let (_irq, atqa) = chip.short_frame(0x7A);
        let answered = atqa.is_some();
        if answered {
            answered_total += 1;
            if !regulator_adjusted {
                regulator_adjusted = true;
                println!();
                log_regulator(chip, log, "after first wake (scan, case coupled)");
                let _ = chip.adjust_regulators();
                sleep(Duration::from_millis(5));
                log.line("adjust_regulators re-run with case coupled (scan)");
                log_regulator(chip, log, "after adjust (scan)");
            }
        }
        window.push_back(answered);
        if window.len() > 20 {
            window.pop_front();
        }
        let rate = (window.iter().filter(|&&b| b).count() * 100 / window.len()) as u32;
        let elapsed = start.elapsed().as_secs_f64();
        let mut cur_score: i32 = -1;
        let mut cur_gain: u8 = 0; // AGC gain-reduction raw; 0 = no answer
        let line = if answered {
            let rssi = chip.read_register(regs::REG_RSSI_DISPLAY).unwrap_or(0);
            let gain = chip.read_register(regs::REG_GAIN_REDUCTION_STATE).unwrap_or(0);
            let aux = chip.read_register(regs::REG_AUXILIARY_DISPLAY).unwrap_or(0);
            let (am, pm) = (rssi >> 4, rssi & 0x0F);
            let score = rssi_score(rssi);
            cur_score = score as i32;
            cur_gain = gain;
            let better = match peak {
                None => true,
                Some((ps, pr, _, _)) => score > ps || (score == ps && rate > pr),
            };
            if better {
                peak = Some((score, rate, round, elapsed));
                log.file_line(&format!(
                    "scan new peak: score={score} am={am} pm={pm} rate={rate}% round={round} t={elapsed:.1}s rssi_raw=0x{rssi:02X} gain_raw=0x{gain:02X} aux=0x{aux:02X}"
                ));
            }
            let (ps, pr, pround, _) = peak.unwrap();
            format!(
                "\r  {rate:3}%  {am:2} {pm:2}  {score:2}/26 {}  peak {ps}@{pround} ({pr}%)  aux=0x{aux:02X} gain=0x{gain:02X}   ",
                rssi_bar(score)
            )
        } else {
            let peak_str = match peak {
                Some((ps, pr, pround, _)) => format!("peak {ps}@{pround} ({pr}%)"),
                None => "peak --".to_string(),
            };
            format!(
                "\r  {rate:3}%  ----  --/26 {}  {peak_str}  (no answer)   ",
                rssi_bar(0)
            )
        };
        print!("{line}");
        let _ = std::io::stdout().flush();
        if log.events {
            // machine-readable twin of the meter line for the GUI
            let pk = peak.map(|(ps, _, _, _)| ps).unwrap_or(0);
            log.event(&format!(
                "scan score={cur_score} rate={rate} peak={pk} round={round} gain={cur_gain}"
            ));
        }
        let spent = t0.elapsed();
        if spent < Duration::from_millis(200) {
            sleep(Duration::from_millis(200) - spent);
        }
    }
    println!();
    chip.field_off();
    match peak {
        Some((ps, pr, pround, pt)) => log.line(&format!(
            "RESULT: SCAN_DONE rounds={round} answered={answered_total} peak score={ps}/26 rate={pr}% at round {pround} (t={pt:.1}s) — that was the best coupling spot seen; mark it and use it for --write-test"
        )),
        None => log.line(&format!(
            "RESULT: SCAN_DONE rounds={round} answered=0 — never answered; check position/overlay/Cap power"
        )),
    }
    log.line("field OFF, done.");
}

// ---------- D3 send / D4 refresh / field hold (shared by the
// pre-flush white frame and the target image, v0.6.9) ----------
/// Send one image's D3 packets. `label_prefix` is "" for the target
/// or "pre-flush " for the white frame; `event_phase` is the @EVT
/// phase name ("send" / "flush"). Any failure stops the run (field
/// OFF, no retry); abort maps to exit 130.
fn send_d3<B: chip::Bus>(
    chip: &mut Chip<B>,
    iso: &mut IsoDep,
    log: &mut Log,
    packets: &[Vec<u8>],
    label_prefix: &str,
    event_phase: &str,
) -> Result<(), i32> {
    log.line(&format!(
        "phase {label_prefix}D3: sending {} packets",
        packets.len()
    ));
    log.event(&format!("phase={event_phase} cur=0 tot={}", packets.len()));
    let start = Instant::now();
    for (i, pkt) in packets.iter().enumerate() {
        check_abort(chip, log, event_phase)?;
        let label = format!("{label_prefix}D3[{}/{}]", i + 1, packets.len());
        let resp = match iso.apdu(chip, log, pkt, &label) {
            Ok(r) => r,
            Err(e) => {
                if e != ABORT_SENTINEL {
                    log.line(&format!("FATAL {label}: {e} — stopping, no retry"));
                    log.line(&format!("regs: {}", chip.reg_dump()));
                    chip.field_off();
                }
                return Err(if e == ABORT_SENTINEL { 130 } else { 10 });
            }
        };
        let sw = sw_of(&resp).unwrap_or(0);
        if sw != 0x9000 {
            log.line(&format!(
                "RESULT: {}D3_FAIL at packet {}/{} SW={sw:04X} — stopping, D4 not sent",
                label_prefix.to_uppercase().replace(' ', "_"),
                i + 1,
                packets.len()
            ));
            log.line(&format!("regs: {}", chip.reg_dump()));
            chip.field_off();
            return Err(10);
        }
        if (i + 1) % 20 == 0 || i + 1 == packets.len() {
            log.line(&format!(
                "  {label_prefix}D3 progress {}/{} ({:.1}s)",
                i + 1,
                packets.len(),
                start.elapsed().as_secs_f32()
            ));
            log.event(&format!(
                "phase={event_phase} cur={} tot={}",
                i + 1,
                packets.len()
            ));
        }
    }
    log.line(&format!(
        "RESULT: {}D3_OK ({} packets in {:.1}s)",
        label_prefix.to_uppercase().replace(' ', "_"),
        packets.len(),
        start.elapsed().as_secs_f32()
    ));
    Ok(())
}

/// Field hold during a refresh (sleep = settled silent recipe;
/// feed/sparse DE keep-alive proven harmful, explicit use only).
/// Events carry `event_phase` ("hold" for target passes, "flush"
/// while the pre-flush white frame refreshes).
fn field_hold<B: chip::Bus>(
    chip: &mut Chip<B>,
    iso: &mut IsoDep,
    log: &mut Log,
    args: &Args,
    event_phase: &str,
    hold_secs: u64,
) -> Result<(), i32> {
    match args.hold {
        HoldMode::Sleep => {
            log.line(&format!(
                "hold mode=sleep: silent {hold_secs} s, no DE (keep still)"
            ));
            sleep_with_progress(chip, log, event_phase, hold_secs)?;
            log.line("hold done (sleep)");
        }
        HoldMode::Sparse => {
            // One DE every 2 s for ~25 s. DISPROVED on hardware
            // 2026-12-22: DE at the refresh current peak (~8 s
            // after D4) turns 68CA and breaks the waveform.
            log.line("hold mode=sparse: DE every 2 s for 25 s — PROVEN HARMFUL on hardware, do not use (keep still)");
            let hold_start = Instant::now();
            let mut tick = 0u32;
            let mut answered = 0u32;
            while hold_start.elapsed() < Duration::from_secs(25) {
                check_abort(chip, log, event_phase)?;
                log.event(&format!(
                    "phase={event_phase} cur={} tot=25",
                    hold_start.elapsed().as_secs()
                ));
                sleep_abortable(chip, log, event_phase, Duration::from_secs(2))?;
                tick += 1;
                match iso.apdu(chip, log, &[0xF0, 0xDE, 0x00, 0x00, 0x01], "DE") {
                    Ok(resp) => {
                        answered += 1;
                        let meaning = if resp == [0x01, 0x90, 0x00] {
                            "busy"
                        } else if resp == [0x68, 0xCA] {
                            "68CA insufficient current"
                        } else {
                            "other"
                        };
                        log.line(&format!(
                            "  hold t={:.1}s DE#{tick}: {} ({meaning})",
                            hold_start.elapsed().as_secs_f32(),
                            hex(&resp)
                        ));
                    }
                    Err(e) if e == ABORT_SENTINEL => return Err(130),
                    Err(e) => {
                        log.line(&format!(
                            "  hold t={:.1}s DE#{tick}: no answer ({e})",
                            hold_start.elapsed().as_secs_f32()
                        ));
                    }
                }
            }
            log.line(&format!("hold done (sparse): DE answered {answered}/{tick}"));
        }
        HoldMode::Feed => {
            log.line("hold mode=feed: DE keep-alive every 500 ms for 25 s — PROVEN HARMFUL on hardware, do not use (keep still)");
            let hold_start = Instant::now();
            let mut tick = 0u32;
            let mut answered = 0u32;
            let mut consecutive_fail = 0u32;
            while hold_start.elapsed() < Duration::from_secs(25) {
                check_abort(chip, log, event_phase)?;
                log.event(&format!(
                    "phase={event_phase} cur={} tot=25",
                    hold_start.elapsed().as_secs().min(25)
                ));
                sleep_abortable(chip, log, event_phase, Duration::from_millis(500))?;
                tick += 1;
                match iso.apdu(chip, log, &[0xF0, 0xDE, 0x00, 0x00, 0x01], "DE") {
                    Ok(resp) => {
                        answered += 1;
                        consecutive_fail = 0;
                        if tick % 10 == 0 {
                            log.line(&format!(
                                "  hold t={:.1}s DE#{tick}: {} (answered {answered}/{tick})",
                                hold_start.elapsed().as_secs_f32(),
                                hex(&resp)
                            ));
                        }
                    }
                    Err(e) if e == ABORT_SENTINEL => return Err(130),
                    Err(e) => {
                        consecutive_fail += 1;
                        log.line(&format!(
                            "  hold t={:.1}s DE#{tick}: no answer ({e}), consecutive failures {consecutive_fail}",
                            hold_start.elapsed().as_secs_f32()
                        ));
                        if consecutive_fail >= 3 {
                            log.line("  3 consecutive DE failures: link likely lost; keeping field on for the remaining hold time anyway");
                        }
                    }
                }
            }
            log.line(&format!("hold done (feed): DE answered {answered}/{tick}"));
        }
    }
    Ok(())
}

/// How a D4 refresh ended. Ok = SW 9000. LowPower = explicit
/// SW 68CA, OtherSw = explicit other SW: the board answered, so
/// it has left the refresh-blocking flow (v0.6.16 Gemini review
/// inference -- a long hold after an explicit rejection buys
/// nothing). NoAnswer = comms timeout, waveform may still be
/// executing, keep the full hold. 68CA is never auto-retried
/// with byte4=0x80 (hardware: same image under 0x80 returns a
/// fake 9000 and still prints faded/striped).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum D4State {
    Ok,
    LowPower,
    OtherSw,
    NoAnswer,
}

/// Hold length after a D4, by byte4 and outcome.
fn d4_hold_secs(d4_byte: u8, state: D4State, full_hold_secs: u64) -> u64 {
    if d4_byte == 0x00 {
        match state {
            // Waveform already finished when 0x00 returns 9000.
            D4State::Ok => 5,
            // Board explicitly rejected: short discharge hold.
            D4State::LowPower | D4State::OtherSw => 3,
            D4State::NoAnswer => full_hold_secs,
        }
    } else {
        full_hold_secs
    }
}

/// One D4 refresh + field hold. `label` is "pre-flush" or
/// "pass N/M". Returns (note, ok): ok=false on non-9000 SW or
/// no-answer (D4 is never resent). Abort -> Err(130).
fn d4_and_hold<B: chip::Bus>(
    chip: &mut Chip<B>,
    iso: &mut IsoDep,
    log: &mut Log,
    args: &Args,
    label: &str,
    event_phase: &str,
) -> Result<(String, bool), i32> {
    check_abort(chip, log, event_phase)?;
    // Blocking power-check D4 (byte4=0x00) sits in S(WTX) ~17-30 s:
    // heartbeat @EVT so the GUI bar moves (target: phase=d4,
    // pre-flush: phase=flush-hold). 0x80 returns in ~2.2 s, no
    // heartbeat needed.
    iso.wtx_phase = if args.d4_byte == 0x00 {
        Some(if event_phase == "flush-hold" { "flush-hold" } else { "d4" })
    } else {
        None
    };
    iso.wtx_start = None;
    iso.wtx_last_emit = u64::MAX;
    let d4_apdu = [0xF0, 0xD4, 0x85, args.d4_byte, 0x00];
    log.line(&format!(
        "{label}: APDU D4 {} (byte4=0x{:02X}); keep the case perfectly still now",
        hex(&d4_apdu),
        args.d4_byte
    ));
    let (note, state) = match iso.apdu(chip, log, &d4_apdu, "D4") {
        Ok(resp) => {
            let sw = sw_of(&resp).unwrap_or(0);
            log.line(&format!("{label} D4 SW={sw:04X}"));
            let state = match sw {
                0x9000 => D4State::Ok,
                0x68CA => {
                    log.line("D4=68CA low voltage: board rejected the refresh (vAdj too high / weak coupling); NOT retrying with 0x80");
                    D4State::LowPower
                }
                _ => D4State::OtherSw,
            };
            (format!("{label} D4 SW={sw:04X}"), state)
        }
        Err(e) if e == ABORT_SENTINEL => return Err(130),
        Err(e) => {
            // D4 may already be executing; never resend.
            log.line(&format!("{label} D4 no answer ({e}); NOT resending, holding field anyway"));
            (format!("{label} D4 no answer"), D4State::NoAnswer)
        }
    };
    iso.wtx_phase = None;
    let hold_secs = d4_hold_secs(args.d4_byte, state, args.hold_secs);
    if args.d4_byte == 0x00 && hold_secs != args.hold_secs {
        log.line(&format!(
            "D4 byte4=0x00 state {state:?}: hold {hold_secs} s (full would be {} s)",
            args.hold_secs
        ));
    }
    let ok = state == D4State::Ok;
    field_hold(chip, iso, log, args, event_phase, hold_secs)?;
    Ok((note, ok))
}

fn main() {
    // run() owns Chip/Power; it returns only after their Drop has
    // run (field off, GPIO handle released, rail left enabled), so exiting
    // here can no longer leave the Cap 5V rail on.
    let code = match run() {
        Ok(()) => 0,
        Err(code) => code,
    };
    std::process::exit(code);
}

fn run() -> Result<(), i32> {
    install_abort_handlers();
    let args = parse_args()?;
    // --preview alone (no --write-test/--scan) is convert-only:
    // no log file, no hardware, so it works on any host pre-write.
    let preview_only = args.preview.is_some() && !args.write_test && !args.scan;
    let unix = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let log_path = args
        .log_path
        .clone()
        .unwrap_or_else(|| format!("nova-write-v{VERSION}-{unix}.log"));
    let file = if preview_only { None } else { File::create(&log_path).ok() };
    let mut log = Log { start: Instant::now(), file, events: args.events };
    log.line(&format!(
        "nova-write v{VERSION}, unix_time={unix}, mode={}",
        if preview_only {
            "PREVIEW-ONLY"
        } else if args.scan {
            "SCAN"
        } else if args.write_test {
            "WRITE-TEST"
        } else {
            "DRY-RUN"
        }
    ));
    log.line("whitelist APDU INS = {D1, D8, DE, D3, D4, 20 PIN}; DA/DB driver overwrite not implemented");
    if preview_only {
        log.line("preview only: converting image, hardware not touched");
    } else {
        log.line(&format!("log file: {log_path}"));
        log.line("position hint: case coil is in/around the camera frame; align the Cap antenna over that area, keep still for the whole run");
    }
    if args.hold != HoldMode::Sleep {
        log.line("WARNING: --hold feed/sparse is PROVEN HARMFUL on hardware (2026-12-22): DE during the refresh current peak (~8 s after D4) breaks the waveform (68CA, dark-grey reversal). Settled recipe is --hold sleep. Continuing only because you asked explicitly.");
    }

    // Image selection + conversion + compression plan (before hardware).
    assert_eq!(TEST_IMAGE.len(), IMAGE_W * IMAGE_H / 4);
    let (image_label, codes, packed): (String, Vec<u8>, Vec<u8>) = match &args.image {
        Some(path) => match convert_image_file_algo(path, args.dither, args.algo) {
            Ok(c) => {
                let label = format!(
                    "--image {path} ({}x{} -> center-crop/resize {IMAGE_W}x{IMAGE_H}, {})",
                    c.src_w,
                    c.src_h,
                    args.dither.label()
                );
                (label, c.codes, c.packed)
            }
            Err(e) => {
                log.line(&format!("FATAL {e}"));
                return Err(8);
            }
        },
        None => (
            "built-in Buzz card".to_string(),
            unpack_codes(TEST_IMAGE),
            TEST_IMAGE.to_vec(),
        ),
    };
    let ratio = nonwhite_ratio(&packed);
    let counts = code_counts(&codes);
    let (vadj, hadj) = adj_rates(&codes, IMAGE_W, IMAGE_H);
    let peak = peak_vadj(&codes, IMAGE_W, IMAGE_H);
    let (packets, compressed_total) = match build_d3_packets(&packed) {
        Ok(v) => v,
        Err(e) => {
            log.line(&format!("FATAL image plan: {e}"));
            return Err(8);
        }
    };
    log.line(&format!(
        "image: {image_label}; {IMAGE_W}x{IMAGE_H} A1 2bpp, raw {} bytes, non-white ratio {:.1}% (black {} / white {} / yellow {} / red {}), vadj={:.2}% hadj={:.2}% peak_vadj={:.2}%, LZO compressed {} bytes in {} D3 packets (all blocks round-trip verified)",
        packed.len(),
        ratio * 100.0,
        counts[0],
        counts[1],
        counts[2],
        counts[3],
        vadj * 100.0,
        hadj * 100.0,
        peak * 100.0,
        compressed_total,
        packets.len()
    ));
    log.event(&format!(
        "stats ratio={:.2} vadj={:.2} hadj={:.2} peak_vadj={:.2} packets={} black={} white={} yellow={} red={}",
        ratio * 100.0,
        vadj * 100.0,
        hadj * 100.0,
        peak * 100.0,
        packets.len(),
        counts[0],
        counts[1],
        counts[2],
        counts[3]
    ));
    if let Some(w) = ratio_warning(vadj, hadj, peak) {
        log.line(w);
    }
    // Pre-flush white frame plan (v0.6.9), built before hardware so
    // a compression failure cannot strand a half-written session.
    let flush_packets: Vec<Vec<u8>> = if args.pre_flush {
        match build_d3_packets(&white_frame_packed()) {
            Ok((p, total)) => {
                log.line(&format!(
                    "pre-flush: all-white frame, LZO compressed {total} bytes in {} D3 packets; sent + D4 + hold before the target image, same session (PIN verified once)",
                    p.len()
                ));
                p
            }
            Err(e) => {
                log.line(&format!("FATAL pre-flush plan: {e}"));
                return Err(8);
            }
        }
    } else {
        Vec::new()
    };
    if let Some(preview_path) = &args.preview {
        match write_preview_png(&codes, preview_path) {
            Ok(()) => log.line(&format!(
                "preview written: {preview_path} ({IMAGE_W}x{IMAGE_H} PNG, palette black{:?}/white{:?}/yellow{:?}/red{:?})",
                PALETTE_RGB[0], PALETTE_RGB[1], PALETTE_RGB[2], PALETTE_RGB[3]
            )),
            Err(e) => {
                log.line(&format!("FATAL {e}"));
                return Err(8);
            }
        }
        if preview_only {
            log.line("RESULT: PREVIEW_OK — check the PNG, then write with: --write-test (same --image, same --dither/--nearest if used) at the best coupling spot, defaults precharge 30 s / hold sleep / 1 pass");
            return Ok(());
        }
    }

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
                return Err(1);
            }
        }
    } else {
        match open_cap(&cfg) {
            Ok(c) => c,
            Err(e) => {
                log.line(&format!("FATAL open_cap: {} (kind={:?})", e.message, e.kind));
                log.line("hints: Cap installed with power OFF then booted? SPI overlay loaded (sudo dtoverlay spi0-spidev2-gpio22-overlay)? run with sudo?");
                return Err(1);
            }
        }
    };
    chip.set_abort_check(abort_requested);
    log.line(&format!(
        "ST25R3916 identity=0x{:02X} revision={}",
        chip.ic_identity(),
        chip.revision()
    ));
    if let Err(e) = chip.init_nfc_a() {
        log.line(&format!("FATAL init_nfc_a: {}", e.message));
        log.line(&format!("regs: {}", chip.reg_dump()));
        return Err(2);
    }
    log.line("NFC-A reader init done, field ON");
    log_regulator(&mut chip, &mut log, "after init");
    check_abort(&mut chip, &mut log, "init")?;
    // --tx-driver: write TX_DRIVER (0x28) after init. Layout (DS12484):
    // am_mod<7:4> = AM modulation index, d_res<3:0> = RFO driver
    // resistance. Init default 0xD0 = am_mod 13 (22%), d_res 0 =
    // MINIMUM resistance, i.e. already the strongest carrier this
    // register can give; D8 (d_res 8) weakens it, E0/F0 only deepen
    // modulation (26%/40%). Kept as an experiment knob, never default.
    if let Some(v) = args.tx_driver {
        let _ = chip.write_reg(regs::REG_TX_DRIVER, v, false);
        let back = chip.read_register(regs::REG_TX_DRIVER).unwrap_or(0);
        log.line(&format!(
            "tx-driver: wrote 0x{v:02X} to reg 0x28, read back 0x{back:02X} (am_mod={}, d_res={}; d_res 0 = min resistance/strongest)",
            back >> 4,
            back & 0x0F
        ));
    }
    if args.scan {
        run_scan(&mut chip, &mut log);
        return Ok(());
    }

    // --- phase 1: private wake scan, up to 90 s, 0x7A preferred ---
    log.event("phase=wake cur=0 tot=90");
    log.line("phase 1: private wake scan 0x7A/0x7D repeating up to 90s — position the case over the Cap antenna now");
    let mut chosen: Option<u8> = None;
    let scan_start = Instant::now();
    let mut round = 0u32;
    while chosen.is_none() && scan_start.elapsed() < Duration::from_secs(90) {
        check_abort(&mut chip, &mut log, "wake")?;
        round += 1;
        log.event(&format!(
            "phase=wake cur={} tot=90",
            scan_start.elapsed().as_secs()
        ));
        for cmd in [0x7A_u8, 0x7D] {
            if round > 1 || cmd == 0x7D {
                chip.field_cycle(150);
            }
            sleep(Duration::from_millis(50));
            let (irq, atqa) = chip.short_frame(cmd);
            if let Some(a) = atqa {
                log.line(&format!(
                    "  round {round} wake 0x{cmd:02X}: ATQA=0x{a:04X} (bytes {:02X} {:02X}) irq {}",
                    a & 0xFF,
                    a >> 8,
                    irq_str(irq)
                ));
                chosen = Some(cmd);
                break;
            }
        }
        if chosen.is_none() && round % 5 == 0 {
            log.line(&format!(
                "  ...no answer yet after {round} rounds ({:.0}s), keep moving slowly along the camera frame",
                scan_start.elapsed().as_secs_f32()
            ));
        }
    }
    let chosen = match chosen {
        Some(c) => c,
        None => {
            log.line("RESULT: WAKE_FAIL — nothing answered 0x7A/0x7D in 90s");
            log.line(&format!("regs: {}", chip.reg_dump()));
            chip.field_off();
            return Err(3);
        }
    };
    log.line(&format!("RESULT: WAKE_OK chosen=0x{chosen:02X} after {round} rounds"));
    log_regulator(&mut chip, &mut log, "after wake (case coupled)");
    let _ = chip.adjust_regulators();
    sleep(Duration::from_millis(5));
    log.line("adjust_regulators re-run with case coupled");
    log_regulator(&mut chip, &mut log, "after adjust");
    log.event("phase=auth cur=0 tot=0");

    // --- session: re-wake, select, RATS ---
    chip.field_cycle(150);
    sleep(Duration::from_millis(50));
    let (irq, atqa) = chip.short_frame(chosen);
    match atqa {
        Some(a) => log.line(&format!("session wake 0x{chosen:02X}: ATQA=0x{a:04X} irq {}", irq_str(irq))),
        None => {
            log.line(&format!("FATAL session wake 0x{chosen:02X} no answer, irq {}", irq_str(irq)));
            log.line(&format!("regs: {}", chip.reg_dump()));
            chip.field_off();
            return Err(4);
        }
    }
    let (uid, sak) = match chip.anticollision_select() {
        Ok(v) => v,
        Err(e) => {
            log.line(&format!("FATAL anticollision/select: {e}"));
            log.line(&format!("regs: {}", chip.reg_dump()));
            chip.field_off();
            return Err(5);
        }
    };
    log.line(&format!("selected: UID({})={} SAK=0x{sak:02X}", uid.len(), hex(&uid)));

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
            return Err(6);
        }
    };
    let parsed = parse_ats(&ats);
    let (fsc, fwt) = match &parsed {
        Some(p) => {
            log.line(&format!(
                "ATS parsed: FSC={} FWI={} (FWT={} ms) SFGI={} historical={}",
                p.fsc,
                p.fwi,
                fwt_ms(p.fwi),
                p.sfgi,
                hex(&p.historical)
            ));
            (p.fsc, fwt_ms(p.fwi))
        }
        None => {
            log.line("WARNING: ATS too short to parse, assuming FSC=256 FWT=100 ms");
            (256, 100)
        }
    };
    if let Some(p) = &parsed {
        if p.sfgi > 0 {
            let sfgt_ms = (0.3021 * (1u64 << p.sfgi.min(14)) as f64).ceil() as u64;
            sleep(Duration::from_millis(sfgt_ms));
        }
    }
    let mut iso = IsoDep {
        block_num: 0,
        fsc,
        fwt_ms: fwt,
        wtx_phase: None,
        wtx_start: None,
        wtx_last_emit: u64::MAX,
    };

    // Helper closures cannot borrow chip/log mutably twice; use a macro.
    macro_rules! apdu_or_stop {
        ($apdu:expr, $label:expr, $code:expr) => {
            match iso.apdu(&mut chip, &mut log, $apdu, $label) {
                Ok(resp) => resp,
                Err(e) => {
                    if e != ABORT_SENTINEL {
                        log.line(&format!("FATAL {}: {e} — stopping, no retry", $label));
                        log.line(&format!("regs: {}", chip.reg_dump()));
                        chip.field_off();
                    }
                    return Err(if e == ABORT_SENTINEL { 130 } else { $code });
                }
            }
        };
    }

    // --- D1 ---
    log.line("APDU D1 (read driver-board TLV): 00 D1 00 00 00");
    let resp = apdu_or_stop!(&[0x00, 0xD1, 0x00, 0x00, 0x00], "D1", 7);
    let sw = sw_of(&resp).unwrap_or(0);
    log.line(&format!("D1 response {} bytes, SW={sw:04X}", resp.len().saturating_sub(2)));
    hex_dump(&mut log, "D1", &resp);
    if sw != 0x9000 {
        log.line("RESULT: D1_FAIL — stopping before any write");
        chip.field_off();
        return Err(7);
    }
    parse_tlv(&mut log, &resp[..resp.len() - 2]);
    log.line("RESULT: D1_OK");

    // --- D8 / PIN (once) / D8 ---
    let d8_apdu = [0xF0, 0xD8, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x00, 0x0E];
    log.line("APDU D8 (permission check)");
    let resp = apdu_or_stop!(&d8_apdu, "D8", 9);
    let sw = sw_of(&resp).unwrap_or(0);
    log.line(&format!("D8 SW={sw:04X}"));
    if sw == 0x6985 {
        log.line("D8=6985: verifying known PIN once (no retry on failure)");
        let mut pin_apdu = vec![0x00, 0x20, 0x00, 0x01, 0x05];
        pin_apdu.extend_from_slice(&FACTORY_PIN);
        // apdu() redacts PIN frames from the log (INS 0x20).
        let resp = match iso.apdu(&mut chip, &mut log, &pin_apdu, "PIN") {
            Ok(r) => r,
            Err(e) => {
                if e == ABORT_SENTINEL {
                    return Err(130);
                }
                log.line(&format!("FATAL PIN: {e} — stopping, PIN not resent"));
                log.line(&format!("regs: {}", chip.reg_dump()));
                chip.field_off();
                return Err(9);
            }
        };
        let sw = sw_of(&resp).unwrap_or(0);
        log.line(&format!("PIN SW={sw:04X}"));
        if sw != 0x9000 {
            log.line("RESULT: PIN_FAIL — stopping, no retry");
            chip.field_off();
            return Err(9);
        }
        log.line("APDU D8 again after PIN");
        let resp = apdu_or_stop!(&d8_apdu, "D8-after-PIN", 9);
        let sw = sw_of(&resp).unwrap_or(0);
        log.line(&format!("D8-after-PIN SW={sw:04X}"));
        if sw != 0x9000 {
            log.line("RESULT: D8_FAIL after PIN — stopping before any write");
            chip.field_off();
            return Err(9);
        }
    } else if sw != 0x9000 {
        log.line("RESULT: D8_FAIL — stopping before any write");
        chip.field_off();
        return Err(9);
    }
    log.line("RESULT: AUTH_OK");
    check_abort(&mut chip, &mut log, "auth")?;

    if !args.write_test {
        log.line("RESULT: DRY_RUN_OK — wake/D1/D8/PIN all passed; no image sent (rerun with --write-test to write)");
        chip.field_off();
        log.line("field OFF, done. Please send back this whole log file.");
        return Ok(());
    }

    // --- precharge ---
    if args.precharge_secs > 0 {
        log.line(&format!(
            "precharge: holding field {} s before D3 (keep the case still)",
            args.precharge_secs
        ));
        sleep_with_progress(&mut chip, &mut log, "chg", args.precharge_secs)?;
    }

    // --- pre-flush: all-white frame first (v0.6.9) ---
    // Same session, PIN already verified once above; whitelist
    // unchanged (D3/D4 only). A non-9000 flush D4 is logged and the
    // target write still proceeds — the flush is best-effort
    // particle reset, and stopping would leave a blank/ghosted
    // case. D3 failure stops the run like any D3 failure.
    if args.pre_flush {
        log.line("pre-flush pass: clearing previous picture to white before target image");
        send_d3(&mut chip, &mut iso, &mut log, &flush_packets, "pre-flush ", "flush-send")?;
        log.event(&format!(
            "phase=flush-send cur={} tot={}",
            flush_packets.len(),
            flush_packets.len()
        ));
        let (note, ok) =
            d4_and_hold(&mut chip, &mut iso, &mut log, &args, "pre-flush", "flush-hold")?;
        log.line(&format!(
            "RESULT: PRE_FLUSH_DONE ({note}); {}",
            if ok {
                "particles reset to white, sending target image"
            } else {
                "flush refresh abnormal, continuing to target image anyway"
            }
        ));
    }

    // --- D3 target image upload ---
    send_d3(&mut chip, &mut iso, &mut log, &packets, "", "send")?;

    // --- D4 refresh passes (stored factory driver) ---
    // The image is already on the board after D3, so extra passes
    // only repeat D4 + field hold (no D3 re-send, no PIN re-verify).
    let mut d4_note = String::new();
    for pass in 1..=args.passes {
        log.event(&format!("phase=d4 cur={pass} tot={}", args.passes));
        let label = format!("refresh pass {pass}/{}", args.passes);
        let (note, ok) =
            d4_and_hold(&mut chip, &mut iso, &mut log, &args, &label, "hold")?;
        d4_note = note;
        if pass > 1 && !ok {
            log.line(&format!(
                "RESULT: PASS_FAIL at pass {pass}/{} ({d4_note}) — stopping, no further passes",
                args.passes
            ));
            break;
        }
    }

    chip.field_off();
    log.event("phase=done cur=1 tot=1");
    log.line(&format!(
        "RESULT: WRITE_DONE ({d4_note}); success is judged by the picture on the case vs the preview/expected image"
    ));
    log.line("field OFF, done. Please send back this whole log file and a photo of the case screen.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ats_parse_stage0() {
        // Real ATS from 2026-12-22 stage-0 log, CRC stripped.
        let p = parse_ats(&[0x0B, 0x78, 0x33, 0xA0, 0x02, 0x90, 0x02, 0x7D, 0x51, 0x52, 0x03]).unwrap();
        assert_eq!(p.fsc, 256);
        assert_eq!(p.fwi, 10);
        assert_eq!(fwt_ms(p.fwi), 310);
    }

    #[test]
    fn no_answer_after_abort_is_sentinel_not_timeout() {
        use chip::mock::MockBus;
        let mut bus = MockBus::default();
        bus.regs[0x3F] = 0x2A; // REG_IC_IDENTITY type bits
        let mut chip = Chip::open(bus, None).unwrap();
        let mut log = Log { start: Instant::now(), file: None, events: false };
        ABORT.store(false, Ordering::SeqCst);
        let e = IsoDep::no_answer(&mut chip, &mut log, "D4", "", 0);
        assert!(e.contains("no answer"), "{e}");
        ABORT.store(true, Ordering::SeqCst);
        let e = IsoDep::no_answer(&mut chip, &mut log, "D4", " after WTX echo", 0);
        ABORT.store(false, Ordering::SeqCst);
        assert_eq!(e, ABORT_SENTINEL);
    }

    #[test]
    fn whitelist_blocks_driver_overwrite() {
        for ins in [0xDA, 0xDB, 0xD2] {
            assert!(!apdu_allowed(&[0xF0, ins, 0, 0]), "INS {ins:02X} must be refused");
        }
        for ins in [0xD1, 0xD8, 0xDE, 0xD3, 0xD4, 0x20] {
            assert!(apdu_allowed(&[0xF0, ins, 0, 0]));
        }
    }

    #[test]
    fn pre_flush_white_frame_and_arg() {
        let raw = white_frame_packed();
        assert_eq!(raw.len(), 105984);
        assert!(raw.iter().all(|&b| b == 0x55), "all white codes pack to 0x55");
        assert_eq!(nonwhite_ratio(&raw), 0.0);
        let (packets, compressed) = build_d3_packets(&raw).unwrap();
        // 105984 / 2000 = 53 blocks, each compresses under one
        // 250-byte subpacket, so exactly one D3 packet per block.
        assert_eq!(packets.len(), 53);
        assert!(compressed < raw.len() / 10, "white frame compresses tiny: {compressed}");
        for p in &packets {
            assert_eq!(&p[..2], &[0xF0, 0xD3]);
            assert!(apdu_allowed(p));
        }
        let argv = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(!parse_args_from(&argv(&["nova-write"])).unwrap().pre_flush);
        assert!(parse_args_from(&argv(&["nova-write", "--pre-flush"])).unwrap().pre_flush);
    }

    #[test]
    fn rssi_score_and_bar() {
        assert_eq!(rssi_score(0x00), 0);
        assert_eq!(rssi_score(0xDD), 26); // am=13 pm=13, datasheet max
        assert_eq!(rssi_score(0x53), 8);
        assert_eq!(rssi_bar(0), format!("[{}]", "-".repeat(26)));
        assert_eq!(rssi_bar(26), format!("[{}]", "#".repeat(26)));
        assert_eq!(rssi_bar(8).matches('#').count(), 8);
    }

    #[test]
    fn d3_packets_well_formed() {
        let (packets, compressed) = build_d3_packets(TEST_IMAGE).unwrap();
        assert!(compressed < TEST_IMAGE.len());
        for p in &packets {
            assert_eq!(&p[..2], &[0xF0, 0xD3]);
            assert_eq!(p[4] as usize, p.len() - 5);
            assert!(p.len() <= 257);
        }
        let ratio = nonwhite_ratio(TEST_IMAGE);
        assert!(ratio < 0.34, "non-white ratio {ratio}");
    }

    #[test]
    fn pack_codes_column_scan_msb_first() {
        let mut codes = vec![1u8; IMAGE_W * IMAGE_H]; // all white
        // First column, y=0..3 -> first byte, high bits first.
        codes[0] = 3;
        codes[IMAGE_W] = 2;
        codes[2 * IMAGE_W] = 1;
        codes[3 * IMAGE_W] = 0;
        // Second column starts at stream index IMAGE_H -> byte IMAGE_H/4.
        codes[1] = 0;
        let raw = pack_codes(&codes);
        assert_eq!(raw.len(), 105984);
        assert_eq!(raw[0], 0b11_10_01_00);
        assert_eq!(raw[IMAGE_H / 4], 0b00_01_01_01);
        assert_eq!(unpack_codes(&raw), codes);
        // Built-in real Buzz card asset (committed binary, not a geometric stub).
        assert_eq!(TEST_IMAGE.len(), IMAGE_W * IMAGE_H / 4);
        assert_eq!(pack_codes(&unpack_codes(TEST_IMAGE)), TEST_IMAGE);
        let c = code_counts(&unpack_codes(TEST_IMAGE));
        assert!(c[1] > IMAGE_W * IMAGE_H * 2 / 3 && c[1] < IMAGE_W * IMAGE_H, "Buzz card colour distribution {c:?}");
        assert!(c[0] > 1000 && c[2] > 500 && c[3] > 500, "Buzz card missing ink/accent colours {c:?}");
    }

    #[test]
    fn nearest_code_palette_exact() {
        for (i, rgb) in PALETTE_RGB.iter().enumerate() {
            assert_eq!(
                nearest_code([rgb[0] as f32, rgb[1] as f32, rgb[2] as f32]),
                i as u8
            );
        }
    }

    #[test]
    fn dither_solid_colours_and_grey() {
        let solid = |rgb: [f32; 3]| dither_atkinson(&vec![rgb; 64 * 64], 64, 64);
        assert!(solid([255.0, 255.0, 255.0]).iter().all(|&c| c == 1));
        assert!(solid([0.0, 0.0, 0.0]).iter().all(|&c| c == 0));
        assert!(solid([200.0, 0.0, 0.0]).iter().all(|&c| c == 3));
        assert!(solid([245.0, 205.0, 0.0]).iter().all(|&c| c == 2));
        // Mid grey halftones pure black/white: the saturation
        // penalty (v0.6.16; chroma penalty v0.6.15 before it) keeps neutral
        // greys out of yellow/red (redmean alone judged grey 128
        // nearer yellow).
        let grey = solid([128.0, 128.0, 128.0]);
        let counts = code_counts(&grey);
        assert_eq!(counts[2] + counts[3], 0, "grey colour speckle {counts:?}");
        let frac = counts[0] as f64 / grey.len() as f64;
        assert!((0.25..0.75).contains(&frac), "grey black fraction {frac}");
    }

    #[test]
    fn ratio_warning_dual_axis_thresholds() {
        // OK boundaries: edge=16%, vAdj=14%; peakVAdj alone never triggers.
        assert_eq!(risk_warning_level(0.10, 0.06, 0.14), 0);
        assert_eq!(risk_warning_level(0.10, 0.06, 0.52), 0); // p52 measured SW=9000
        assert_eq!(risk_warning_level(0.14, 0.02, 0.99), 0);
        // WARN boundaries (>16% edge or >14% vAdj), never HIGH until 24%/20%.
        assert_eq!(risk_warning_level(0.10, 0.0601, 0.14), 1);
        assert_eq!(risk_warning_level(0.1401, 0.01, 0.14), 1);
        // Real measured examples: amp12 edge16.64 WARN, amp14 17.70 WARN, brick16 18.77 WARN.
        assert_eq!(risk_warning_level(0.0592, 0.1073, 0.1042), 1);
        assert_eq!(risk_warning_level(0.0614, 0.1156, 0.1067), 1);
        assert_eq!(risk_warning_level(0.0637, 0.1240, 0.1097), 1);
        // yr-vadj16 measured edge 22.17%: WARN, NOT HIGH, even with peak 20.96%.
        assert_eq!(risk_warning_level(0.1599, 0.0618, 0.2096), 1);
        // Exact HIGH boundaries edge=24%, vAdj=20% stay WARN; strictly above -> HIGH.
        assert_eq!(risk_warning_level(0.14, 0.10, 0.99), 1); // edge exactly 24%
        assert_eq!(risk_warning_level(0.14, 0.1001, 0.01), 2);
        assert_eq!(risk_warning_level(0.20, 0.02, 0.52), 1); // vAdj exactly 20%
        assert_eq!(risk_warning_level(0.2001, 0.0, 0.01), 2);
        assert!(ratio_warning(0.06, 0.05, 0.99).is_none());
        assert!(ratio_warning(0.06, 0.12, 0.05).unwrap().starts_with("WARNING"));
        assert!(ratio_warning(0.10, 0.15, 0.05).unwrap().starts_with("STRONG WARNING"));
    }

    #[test]
    fn peak_vadj_64_row_window_localizes_dense_half() {
        let (w, h) = (100usize, 200usize);
        let mut codes = vec![1u8; w * h];
        for y in 101..200 {
            // Dense rows after a white buffer row: every non-zero
            // transition differs in exactly 30 columns (no boundary spike).
            for x in 0..w {
                codes[y * w + x] = if x < 30 || (x < 60 && (y - 101) % 2 == 1) { 0 } else { 1 };
            }
        }
        let (vadj, _) = adj_rates(&codes, w, h);
        assert!((vadj - 0.15).abs() < 0.001, "global vAdj {vadj}");
        let pk = peak_vadj(&codes, w, h);
        assert!((pk - 0.30).abs() < 1e-9, "peakVAdj {pk}");
        assert_eq!(risk_warning_level(vadj, 0.0, pk), 1, "global vAdj ~15% triggers WARN, peak alone does not trigger HIGH");
        assert_eq!(risk_warning_level(0.10, 0.035, pk), 0, "high 64-row peak alone must not trigger HIGH");
    }

    #[test]
    fn hdiff_edge_gate_keeps_thin_horizontal_lines() {
        let (w, h) = (48usize, 32usize);
        let mut px = vec![[255.0f32; 3]; w * h];
        for x in 0..w { px[8 * w + x] = [0.0; 3]; } // 1px line on white
        for x in 0..w { px[20 * w + x] = [0.0; 3]; px[21 * w + x] = [0.0; 3]; } // 2px line
        let codes = dither_hdiff(&px, w, h);
        for y in [8usize, 20, 21] {
            let black = (0..w).filter(|&x| codes[y * w + x] == 0).count();
            assert!(black >= w * 9 / 10, "line at y={y} only {black}/{w} black");
        }
        for y in [4usize, 12, 26] {
            let white = (0..w).filter(|&x| codes[y * w + x] == 1).count();
            assert!(white >= w * 9 / 10, "white row y={y} only {white}/{w} white");
        }
    }

    #[test]
    fn brick_forms_4px_vertical_bricks() {
        let (w, h) = (32usize, 40usize);
        let pixels = vec![[128.0; 3]; w * h];
        let codes = dither_brick(&pixels, w, h);
        assert_eq!(codes, dither_brick_amp_w(&pixels, w, h, 10.0, SAT_WEIGHT), "default brick must be +-10");
        assert_ne!(codes, dither_brick_amp_w(&pixels, w, h, 16.0, SAT_WEIGHT), "default must no longer be +-16");
        for y in 0..h {
            for x in 0..w {
                if y % 4 != 3 {
                    assert_eq!(codes[y * w + x], codes[(y + 1) * w + x], "brick split at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn adj_rates_known_patterns() {
        // Solid: no flips. Vertical stripes (colour varies by x):
        // vAdj 0, hAdj 1. Horizontal stripes: vAdj 1, hAdj 0.
        assert_eq!(adj_rates(&vec![1u8; 16], 4, 4), (0.0, 0.0));
        let vstripes: Vec<u8> = (0..16).map(|i| (i % 4 % 2) as u8).collect();
        assert_eq!(adj_rates(&vstripes, 4, 4), (0.0, 1.0));
        let hstripes: Vec<u8> = (0..16).map(|i| ((i / 4) % 2) as u8).collect();
        assert_eq!(adj_rates(&hstripes, 4, 4), (1.0, 0.0));
        // Checkerboard flips both ways.
        let chk: Vec<u8> = (0..16).map(|i| ((i % 4 + i / 4) % 2) as u8).collect();
        assert_eq!(adj_rates(&chk, 4, 4), (1.0, 1.0));
    }

    #[test]
    fn d4_hold_secs_by_state() {
        assert_eq!(d4_hold_secs(0x00, D4State::Ok, 35), 5);
        assert_eq!(d4_hold_secs(0x00, D4State::LowPower, 35), 3);
        assert_eq!(d4_hold_secs(0x00, D4State::OtherSw, 35), 3);
        assert_eq!(d4_hold_secs(0x00, D4State::NoAnswer, 35), 35);
        assert_eq!(d4_hold_secs(0x80, D4State::Ok, 35), 35);
        assert_eq!(d4_hold_secs(0x80, D4State::LowPower, 35), 35);
        assert_eq!(d4_hold_secs(0x80, D4State::NoAnswer, 35), 35);
        // CLI default is now the real power check.
        let argv = vec!["nova-write".to_string()];
        assert_eq!(parse_args_from(&argv).unwrap().d4_byte, 0x00);
    }

    #[test]
    fn crop_rect_center_aspect() {
        // Landscape 4000x3000 -> crop width to 3000*552/768=2156, centered.
        assert_eq!(crop_rect(4000, 3000), (922, 0, 2156, 3000));
        // Portrait taller than panel -> crop height.
        let (x, y, w, h) = crop_rect(1000, 2000);
        assert_eq!((x, w), (0, 1000));
        assert_eq!(h, 1391);
        assert_eq!(y, (2000 - 1391) / 2);
        // Exact aspect -> untouched.
        assert_eq!(crop_rect(552, 768), (0, 0, 552, 768));
    }

    #[test]
    fn convert_synthetic_png_and_preview() {
        // Left half white, right half palette red, 800x600 landscape.
        let dir = std::env::temp_dir().join(format!("nova-write-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("synthetic.png");
        let mut img = image::RgbImage::new(800, 600);
        for y in 0..600 {
            for x in 0..800 {
                img.put_pixel(x, y, if x < 400 { image::Rgb([255, 255, 255]) } else { image::Rgb(PALETTE_RGB[3]) });
            }
        }
        img.save_with_format(&src, image::ImageFormat::Png).unwrap();
        let c = convert_image_file(src.to_str().unwrap(), DitherMode::Atkinson).unwrap();
        assert_eq!((c.src_w, c.src_h), (800, 600));
        assert_eq!(c.codes.len(), IMAGE_W * IMAGE_H);
        assert_eq!(c.packed.len(), 105984);
        // Center crop of 800x600 keeps x in [184,616): white | red split
        // lands inside the frame, so both colours dominate. The resized
        // boundary blends to pink, which redmean may speckle yellow
        // (383 px at v0.6.8) — allow a thin boundary column's worth.
        let counts = code_counts(&c.codes);
        assert!(counts[1] > 100_000, "white count {}", counts[1]);
        assert!(counts[3] > 100_000, "red count {}", counts[3]);
        assert!(counts[0] + counts[2] < IMAGE_H, "boundary speckle {}", counts[0] + counts[2]);
        let ratio = nonwhite_ratio(&c.packed);
        assert!((0.3..0.7).contains(&ratio), "ratio {ratio}");
        // Packed frame decodes back to the same codes.
        assert_eq!(unpack_codes(&c.packed), c.codes);
        // Preview export reopens at panel size.
        let preview = dir.join("preview.png");
        write_preview_png(&c.codes, preview.to_str().unwrap()).unwrap();
        let reopened = image::ImageReader::open(&preview).unwrap().decode().unwrap();
        assert_eq!((reopened.width(), reopened.height()), (552, 768));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn convert_exact_panel_size_skips_resample() {
        // 552x768 with a single red pixel: nearest mapping must keep
        // exactly one red code (Lanczos resampling would spread it).
        let dir = std::env::temp_dir().join(format!("nova-write-exact-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("exact.png");
        let mut img = image::RgbImage::from_pixel(552, 768, image::Rgb(PALETTE_RGB[1]));
        img.put_pixel(100, 200, image::Rgb(PALETTE_RGB[3]));
        img.save_with_format(&src, image::ImageFormat::Png).unwrap();
        let c = convert_image_file(src.to_str().unwrap(), DitherMode::Nearest).unwrap();
        let counts = code_counts(&c.codes);
        assert_eq!(counts[3], 1, "red count {}", counts[3]);
        assert_eq!(c.codes[200 * IMAGE_W + 100], 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn nearest_solid_blocks_zero_speckle() {
        // Four solid palette blocks (incl. near-palette flats that
        // Atkinson would speckle): every pixel in a block must be
        // that block's single code — no halftone dots at all.
        let (w, h) = (64usize, 64usize);
        let blocks: [([f32; 3], u8); 4] = [
            ([250.0, 250.0, 248.0], 1), // near-white -> white
            ([12.0, 10.0, 10.0], 0),    // near-black -> black
            ([238.0, 188.0, 8.0], 2),   // near palette yellow
            ([198.0, 44.0, 38.0], 3),   // near palette red
        ];
        let mut pixels = vec![[0.0f32; 3]; w * h];
        for y in 0..h {
            for x in 0..w {
                let q = (y >= h / 2) as usize * 2 + (x >= w / 2) as usize;
                pixels[y * w + x] = blocks[q].0;
            }
        }
        let codes = map_nearest(&pixels, w, h);
        for y in 0..h {
            for x in 0..w {
                let q = (y >= h / 2) as usize * 2 + (x >= w / 2) as usize;
                assert_eq!(codes[y * w + x], blocks[q].1, "speckle at {x},{y}");
            }
        }
        assert_eq!(code_counts(&codes), [1024, 1024, 1024, 1024]);
        // A solid intermediate colour is one flat code too, where
        // Atkinson halftones it into a black/white mix.
        let grey = map_nearest(&vec![[128.0, 128.0, 128.0]; w * h], w, h);
        assert!(grey.iter().all(|&c| c == grey[0]), "nearest grey not flat");
        let dithered = dither_atkinson(&vec![[128.0, 128.0, 128.0]; w * h], w, h);
        assert!(dithered.iter().any(|&c| c != dithered[0]), "atkinson grey should mix");
    }

    #[test]
    fn nearest_intermediate_colour_mapping() {
        // Default = Web 人像/自然: PAL_SAT [0,0,255,255],
        // SAT_WEIGHT [1.5,1.5,4.5,3.0]. Preset pastel weights keep
        // pastel orange yellow while portrait weights resist face yellow.
        let one = |rgb: [f32; 3]| map_nearest(&[rgb], 1, 1)[0];
        assert_eq!(one([128.0, 128.0, 128.0]), 1);
        assert_eq!(one([140.0, 128.0, 112.0]), 0);
        assert_eq!(one([235.0, 185.0, 130.0]), 1); // typical warm face stays white statically
        assert_eq!(one([226.0, 183.0, 134.0]), 1);
        assert_eq!(one([245.0, 115.0, 15.0]), 2);
        assert_eq!(one([100.0, 100.0, 100.0]), 0);
        assert_eq!(one([250.0, 225.0, 90.0]), 2);
        assert_eq!(one([245.0, 185.0, 60.0]), 2);
        assert_eq!(one([162.0, 99.0, 86.0]), 3);
        assert_eq!(one([12.0, 8.0, 2.0]), 0);
        assert_eq!(one([300.0, 300.0, 300.0]), 1);
        assert_eq!(one([-5.0, -5.0, -5.0]), 0);
        let pastel = [1.5, 1.5, 2.3, 1.8];
        assert_eq!(nearest_code_hyst_w([204.0, 166.0, 106.0], None, 1.0, pastel), 2); // pastel orange
        assert_eq!(nearest_code_hyst_w([204.0, 166.0, 106.0], None, 1.0, SAT_WEIGHT), 1); // portrait protects skin/yellow flood
        assert_eq!(nearest_code_hyst_w([162.0, 99.0, 86.0], None, 1.0, pastel), 3); // scarf red stays red
    }

    #[test]
    fn wtx_timeout_applies_wtxm_once() {
        // Base FWT from the real ATS (FWI=10 -> 310 ms).
        assert_eq!(wtx_timeout_ms(310, 1), 410);
        assert_eq!(wtx_timeout_ms(310, 10), 3200);
        // Chained WTX recomputes from base FWT: the old
        // continue_chain multiplied the already-scaled 3200 by
        // WTXM again (32000); the helper must not.
        assert_eq!(wtx_timeout_ms(310, 10), 3200);
        // FWT floor 200 ms, WTXM floor 1.
        assert_eq!(wtx_timeout_ms(50, 3), 700);
        assert_eq!(wtx_timeout_ms(310, 0), 410);
    }

    #[test]
    fn dither_modes_grey_orange_and_arg() {
        // Both diffusion modes keep neutral/warm grey pure B/W and
        // saturated orange in yellow/red only.
        for mode in [DitherMode::Atkinson, DitherMode::Floyd] {
            let grey = dither_diffusion(&vec![[128.0, 128.0, 128.0]; 64 * 64], 64, 64, mode);
            let c = code_counts(&grey);
            assert_eq!(c[2] + c[3], 0, "{mode:?} grey colour speckle {c:?}");
            assert!(c[0] > 0 && c[1] > 0, "{mode:?} grey should halftone {c:?}");
            let warm = dither_diffusion(&vec![[135.0, 130.0, 120.0]; 64 * 64], 64, 64, mode);
            let c = code_counts(&warm);
            assert_eq!(c[2] + c[3], 0, "{mode:?} warm grey speckle {c:?}");
            let orange = dither_diffusion(&vec![[245.0, 115.0, 15.0]; 64 * 64], 64, 64, mode);
            let c = code_counts(&orange);
            assert_eq!(c[0] + c[1], 0, "{mode:?} orange B/W speckle {c:?}");
            assert!(c[2] > 0 && c[3] > 0, "{mode:?} orange should mix Y/R {c:?}");
            // Solid palette colours stay exact in both modes.
            assert!(dither_diffusion(&vec![[255.0, 255.0, 255.0]; 64], 8, 8, mode)
                .iter()
                .all(|&c| c == 1));
        }
        // Error clamp [-64,64]: (130,130,130)->white has raw error
        // -125/channel; clamped, the neighbour only drops by 8
        // (Atkinson 1/8) to 132 and stays white. Unclamped it
        // would drop ~15.6 to ~124 and flip black.
        assert_eq!(
            dither_atkinson(&[[130.0, 130.0, 130.0], [140.0, 140.0, 140.0]], 2, 1),
            vec![1, 1]
        );
        // Serpentine scan + clamp + blue halving + kernel weights
        // (vectors re-pinned v0.6.16 for the saturation penalty),
        // pinned exactly on an 8x4 gradient (odd rows right-to-left
        // with mirrored kernel; a plain left-to-right scan differs).
        let (w, h) = (8usize, 4usize);
        let mut pix = Vec::new();
        for y in 0..h {
            for x in 0..w {
                pix.push([
                    30.0 + 25.0 * x as f32,
                    200.0 - 30.0 * y as f32,
                    60.0 + 15.0 * x as f32,
                ]);
            }
        }
        assert_eq!(
            dither_atkinson(&pix, w, h),
            vec![2, 2, 2, 2, 1, 1, 1, 1, 2, 2, 2, 0, 1, 0, 1, 1, 0, 0, 0, 1, 1, 0, 1, 1, 0, 0, 0, 0,
                 0, 0, 1, 3]
        );
        assert_eq!(
            dither_floyd(&pix, w, h),
            vec![2, 2, 2, 2, 1, 1, 1, 1, 2, 2, 2, 1, 0, 1, 0, 1, 0, 0, 0, 0, 1, 0, 1, 1, 2, 0, 1,
                 0, 1, 0, 1, 3]
        );
        // CLI: default brick; brick-low/hdiff/atkinson/floyd/nearest selectable.
        let argv = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(parse_args_from(&argv(&["nova-write"])).unwrap().dither, DitherMode::Brick);
        assert_eq!(parse_args_from(&argv(&["nova-write", "--dither", "brick-low"])).unwrap().dither, DitherMode::BrickLow);
        assert_eq!(parse_args_from(&argv(&["nova-write", "--dither", "brick"])).unwrap().dither, DitherMode::Brick);
        assert_eq!(parse_args_from(&argv(&["nova-write", "--dither", "atkinson"])).unwrap().dither, DitherMode::Atkinson);
        assert_eq!(
            parse_args_from(&argv(&["nova-write", "--dither", "floyd"])).unwrap().dither,
            DitherMode::Floyd
        );
        assert_eq!(
            parse_args_from(&argv(&["nova-write", "--nearest"])).unwrap().dither,
            DitherMode::Nearest
        );
        assert!(parse_args_from(&argv(&["nova-write", "--dither", "bayer"])).is_err());
        assert_eq!(
            parse_args_from(&argv(&["nova-write", "--dither", "hdiff"])).unwrap().dither,
            DitherMode::Hdiff
        );
        // hdiff: grey stays B/W halftone with low vAdj (columns
        // locked), orange mixes Y/R only, solid white exact.
        let grey = dither_hdiff(&vec![[128.0, 128.0, 128.0]; 64 * 64], 64, 64);
        let c = code_counts(&grey);
        assert_eq!(c[2] + c[3], 0, "hdiff grey speckle {c:?}");
        assert!(c[0] > 0 && c[1] > 0, "hdiff grey should halftone {c:?}");
        let (gv, _) = adj_rates(&grey, 64, 64);
        assert!(gv < 0.08, "hdiff grey vAdj {gv}");
        let orange = dither_hdiff(&vec![[245.0, 115.0, 15.0]; 64 * 64], 64, 64);
        let c = code_counts(&orange);
        assert_eq!(c[0] + c[1], 0, "hdiff orange B/W speckle {c:?}");
        assert!(c[2] > 0 && c[3] > 0, "hdiff orange should mix Y/R {c:?}");
        assert!(dither_hdiff(&vec![[255.0, 255.0, 255.0]; 64], 8, 8)
            .iter()
            .all(|&c| c == 1));
    }

    #[test]
    fn algo_params_sat_w_skin_and_cli() {
        assert_eq!(AlgoParams::default().sat_w, [1.5, 1.5, 4.5, 3.0]);
        assert_eq!(AlgoParams::default().skin_strength, 1.0);
        assert_eq!(PALETTE_SAT, [0.0, 0.0, 255.0, 255.0]);
        // Skin strength scales both lift terms linearly.
        let full = skin_protect_pixel([235.0, 185.0, 130.0], 1.0);
        let half = skin_protect_pixel([235.0, 185.0, 130.0], 0.5);
        assert_eq!(skin_protect_pixel([235.0, 185.0, 130.0], 0.0), [235.0, 185.0, 130.0]);
        assert!(full[0] < half[0] && half[0] < 235.0, "skin strength scale: full {full:?} half {half:?}");
        assert!(full[2] > half[2] && half[2] > 130.0);
        let argv = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let def = parse_args_from(&argv(&["nova-write"])).unwrap();
        assert_eq!(def.dither, DitherMode::Brick);
        assert_eq!(def.algo, AlgoParams::default());
        let off = parse_args_from(&argv(&["nova-write", "--sat-w", "2.3,1.8", "--no-skin-protect"])).unwrap();
        assert_eq!(off.algo.sat_w, [1.5, 1.5, 2.3, 1.8]);
        assert_eq!(off.algo.skin_strength, 0.0);
        let on = parse_args_from(&argv(&["nova-write", "--no-skin-protect", "--skin-protect"])).unwrap();
        assert_eq!(on.algo.skin_strength, 1.0);
        assert!(parse_args_from(&argv(&["nova-write", "--sat-w", "4.5"])).is_err());
        assert!(parse_args_from(&argv(&["nova-write", "--sat-w"])).is_err());
    }

    fn node_dom_driver(js: &str, tail: &str) -> (std::path::PathBuf, String) {
        let path = std::env::temp_dir().join(format!("nova-web-js-{}-{}.js", std::process::id(), js.len() + tail.len()));
        std::fs::write(&path, js).unwrap();
        let driver = format!(r#"
const fs=require('fs'),vm=require('vm');
const js=fs.readFileSync(process.argv[1],'utf8');
const ctx2d={{fillRect(){{}},fillStyle:'',save(){{}},restore(){{}},translate(){{}},rotate(){{}},scale(){{}},drawImage(){{}},putImageData(){{}},getImageData(){{return {{data:new Uint8ClampedArray(552*768*4)}}}}}};
const els=new Map();
function el(id){{if(!els.has(id))els.set(id,{{id,value:'',textContent:'',style:{{}},files:[],classList:{{toggle(){{}}}},addEventListener(t,f){{(this.listeners||(this.listeners={{}}))[t]=f;}},getContext(){{return ctx2d;}},setPointerCapture(){{}},getBoundingClientRect(){{return {{width:360}}}}}});return els.get(id);}}
const sandbox={{console,Float64Array,Float32Array,Int32Array,Uint8Array,Uint8ClampedArray,ImageData:class{{constructor(w,h){{this.width=w;this.height=h;this.data=new Uint8ClampedArray(w*h*4)}}}},
 document:{{getElementById:el,createElement(){{return el('tmp-'+Math.random())}}}},
 sessionStorage:{{getItem(){{return null}},setItem(){{}}}},setTimeout,clearTimeout}};
vm.createContext(sandbox);
vm.runInContext(js+'\n;globalThis.__api={{nearest,skinProtect,applyPreset,PRESETS,boostLines,ditherHdiff,ditherBrick,preprocess,riskLevel,fireInput:(id,v)=>{{const e=document.getElementById(id);e.value=String(v);e.listeners.input({{target:e}});}},clickReset:()=>document.getElementById("reset").onclick(),setSatW:(w)=>{{satW=w;}},setStyle:(s)=>{{style=s;}},getState:()=>({{satW:[...satW],skinStrength,lineBoost,dmode,texGain,sat,whiteK}})}};',sandbox);
const api=sandbox.__api;
const input=fs.readFileSync(0,'utf8').trim();
{tail}
"#, tail=tail);
        (path, driver)
    }

    #[test]
    fn js_rust_nearest_and_skin_grid_zero_diff() {
        if std::process::Command::new("node").arg("--version").output().map(|o| !o.status.success()).unwrap_or(true) {
            eprintln!("node not installed; skipping JS/Rust grid cross-check");
            return;
        }
        let html = include_str!("web.html");
        let js = html.split_once("<script>\n").unwrap().1.split_once("</script>").unwrap().0;
        let mut pts: Vec<[f64; 3]> = Vec::new();
        for r in 0..18 { for g in 0..18 { for b in 0..18 {
            pts.push([r as f64 * 15.0, g as f64 * 15.0, b as f64 * 15.0]);
        } } }
        let mut seed = 0x1234_5678u32;
        for _ in 0..2000 {
            let mut next_byte = || { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (seed >> 24) as u8 };
            let (r, g, b) = (next_byte(), next_byte(), next_byte());
            pts.push([r as f64, g as f64, b as f64]);
        }
        use std::io::Write as _;
        let run_node = |tail: &str, input: &str| -> String {
            let (path, driver) = node_dom_driver(js, tail);
            let mut child = std::process::Command::new("node")
                .arg("-e").arg(driver).arg(&path)
                .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped())
                .spawn().unwrap();
            let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
            let out = child.wait_with_output().unwrap();
            let _ = std::fs::remove_file(&path);
            assert!(out.status.success(), "node failed: {}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8(out.stdout).unwrap()
        };
        // Two preset weight sets (portrait default and pastel override).
        for sat_w in [SAT_WEIGHT, [1.5, 1.5, 2.3, 1.8]] {
            let input = pts.iter().map(|p| format!("{},{},{}\n", p[0] as u32, p[1] as u32, p[2] as u32)).collect::<String>();
            let tail = format!("api.setStyle('tex');api.setSatW([{},{},{},{}]);const out=[];for(const l of input.split('\\n')){{const [r,g,b]=l.split(',').map(Number);out.push(api.nearest(r,g,b,-1,1));}}process.stdout.write(out.join(','));", sat_w[0], sat_w[1], sat_w[2], sat_w[3]);
            // B/W weights are 1.5 in both sets above.
            let out = run_node(&tail, &input);
            let js_codes: Vec<u8> = out.split(',').map(|s| s.parse().unwrap()).collect();
            assert_eq!(js_codes.len(), pts.len());
            for (i, (&p, &jc)) in pts.iter().zip(&js_codes).enumerate() {
                let pf = p.map(|v| v as f32);
                let rc = nearest_code_hyst_w(pf, None, 1.0, sat_w);
                assert_eq!(rc, jc, "JS/Rust nearest mismatch #{i} {p:?} weights {sat_w:?}");
            }
        }
        // Preset table linkage, manual slider retaining implicit params,
        // Reset restoring CURRENT preset defaults, and x+1 line widening.
        let preset_contract: String = run_node(
            r#"const eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
api.applyPreset('scenic');let s=api.getState();
const ok1=eq(s.satW,[1.5,1.5,3.4,2.4])&&s.skinStrength===0.5&&s.lineBoost===false&&s.dmode==='brick'&&Math.abs(s.texGain-1.25)<1e-9&&Math.abs(s.whiteK-6/60)<1e-9;
api.fireInput('sat',150);s=api.getState();
const ok2=Math.abs(s.sat-1.5)<1e-9&&s.skinStrength===0.5&&eq(s.satW,[1.5,1.5,3.4,2.4]);
api.applyPreset('pastel');api.fireInput('white',25);api.clickReset();s=api.getState();
const ok3=Math.abs(s.whiteK)<1e-12&&s.lineBoost===true&&s.skinStrength===0&&eq(s.satW,[1.5,1.5,2.3,1.8])&&s.dmode==='brick';
api.applyPreset('ink');s=api.getState();const ok4=s.lineBoost===true&&s.skinStrength===0&&Math.abs(s.sat)<1e-12;
const b=new Float32Array(552*768*3);for(let i=0;i<552*768;i++)b.set([180,180,180],i*3);const c=(100*552+100)*3;b[c]=b[c+1]=b[c+2]=120;const bo=api.boostLines(b);
const ok5=bo[c]===18&&Math.abs(bo[c+3]-117)<1e-6&&bo[((101*552+100)*3)]===180;
process.stdout.write(ok1&&ok2&&ok3&&ok4&&ok5?'OK':JSON.stringify({ok1,ok2,ok3,ok4,ok5,s}));"#,
            "x",
        );
        assert_eq!(preset_contract, "OK");

        let skin_input = pts.iter().map(|p| format!("{},{},{}\n", p[0], p[1], p[2])).collect::<String>();
        for strength in [1.0, 0.5] {
            let tail = format!(r#"const b=new Float64Array(552*768*3);const ls=input.split('\n').filter(Boolean);for(let i=0;i<ls.length;i++){{const [r,g,c]=ls[i].split(',').map(Number);b[i*3]=r;b[i*3+1]=g;b[i*3+2]=c;}}const o=api.skinProtect(b,{strength});const out=[];for(let i=0;i<ls.length;i++)for(let c=0;c<3;c++)out.push(String(o[i*3+c]));process.stdout.write(out.join(','));"#);
            let out = run_node(&tail, &skin_input);
            let vals: Vec<f64> = out.split(',').map(|s| s.parse().unwrap()).collect();
            for (i, p) in pts.iter().enumerate() {
                let rc = skin_protect_pixel(*p, strength);
                for c in 0..3 {
                    let d = (vals[i * 3 + c] - rc[c]).abs();
                    assert!(d < 1e-12, "skin strength {strength} mismatch at {i} ch {c}: js {} rust {}", vals[i * 3 + c], rc[c]);
                }
            }
        }
        // JS/Rust riskLevel parity on boundaries and measured frames.
        let cases = [(0.10, 0.06, 0.52), (0.10, 0.0601, 0.14), (0.14, 0.10, 0.99), (0.14, 0.1001, 0.01),
                     (0.1599, 0.0618, 0.2096), (0.20, 0.02, 0.52), (0.2001, 0.0, 0.01), (0.16, 0.168, 0.52)];
        let input = cases.iter().map(|(v, h, p)| format!("{v},{h},{p}\n")).collect::<String>();
        let tail = r#"const out=[];for(const l of input.split('\n')){const [v,h,p]=l.split(',').map(Number);out.push(api.riskLevel(v,h,p));}process.stdout.write(out.join(','));"#;
        let out = run_node(tail, &input);
        let js_levels: Vec<u8> = out.split(',').map(|s| s.parse().unwrap()).collect();
        for (i, (v, h, p)) in cases.iter().enumerate() {
            assert_eq!(js_levels[i], risk_warning_level(*v, *h, *p), "risk parity case {i}");
        }
    }

    #[test]
    fn js_rust_dither_engines_full_frame_parity() {
        if std::process::Command::new("node").arg("--version").output().map(|o| !o.status.success()).unwrap_or(true) {
            return;
        }
        let html = include_str!("web.html");
        let js = html.split_once("<script>\n").unwrap().1.split_once("</script>").unwrap().0;
        let path = std::env::temp_dir().join(format!("nova-web-dither-{}.js", std::process::id()));
        std::fs::write(&path, js).unwrap();
        let driver = r#"
const fs=require('fs'),vm=require('vm');const js=fs.readFileSync(process.argv[1],'utf8');
const ctx2d={fillRect(){},save(){},restore(){},translate(){},rotate(){},scale(){},drawImage(){},putImageData(){}};
const els=new Map();function el(id){if(!els.has(id))els.set(id,{value:'',textContent:'',style:{},classList:{toggle(){}},addEventListener(){},getContext(){return ctx2d},setPointerCapture(){}});return els.get(id);}
const sandbox={console,ImageData:class{constructor(w,h){this.data=new Uint8ClampedArray(w*h*4)}},document:{getElementById:el,createElement(){return el('c'+Math.random())}},sessionStorage:{getItem(){return null},setItem(){}},setTimeout,clearTimeout,Uint8ClampedArray};
vm.createContext(sandbox);vm.runInContext(js+`;globalThis.__hd=ditherHdiff;globalThis.__br=(s)=>ditherBrick(s,10);globalThis.__brl=(s)=>ditherBrick(s,8);`,sandbox);
const src=new Float32Array(552*768*3);
for(let i=0;i<552*768;i++){const x=i%552,y=(i/552)|0;
 src[i*3]=(x*3+y*5+((x>>4)*37))&255;src[i*3+1]=(x*7+y*2+((y>>3)*19))&255;src[i*3+2]=(x+y*11+((x>>5)*23))&255;}
for(const y of [100,101])for(let x=0;x<552;x++){const i=(y*552+x)*3;src[i]=src[i+1]=src[i+2]=0;}
for(let y=300;y<340;y++)for(let x=100;x<200;x++){const i=(y*552+x)*3;src[i]=204;src[i+1]=166;src[i+2]=106;}
const a=sandbox.__hd(src).codes,b=sandbox.__br(src).codes,c=sandbox.__brl(src).codes;
process.stdout.write(Array.from(a).join('')+'\n'+Array.from(b).join('')+'\n'+Array.from(c).join(''));
"#;
        let out = std::process::Command::new("node").arg("-e").arg(driver).arg(&path).output().unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(out.status.success(), "node failed: {}", String::from_utf8_lossy(&out.stderr));
        let text = String::from_utf8(out.stdout).unwrap();
        let (hd_s, rest) = text.split_once('\n').unwrap(); let (br_s, brl_s) = rest.split_once('\n').unwrap();
        let mut px = Vec::with_capacity(IMAGE_W * IMAGE_H);
        for i in 0..IMAGE_W * IMAGE_H {
            let (x, y) = (i % IMAGE_W, i / IMAGE_W);
            px.push([((x * 3 + y * 5 + (x >> 4) * 37) & 255) as f32,
                     ((x * 7 + y * 2 + (y >> 3) * 19) & 255) as f32,
                     ((x + y * 11 + (x >> 5) * 23) & 255) as f32]);
        }
        for y in [100usize, 101] { for x in 0..IMAGE_W { px[y * IMAGE_W + x] = [0.0; 3]; } }
        for y in 300..340 { for x in 100..200 { px[y * IMAGE_W + x] = [204.0, 166.0, 106.0]; } }
        let hd = dither_hdiff(&px, IMAGE_W, IMAGE_H);
        let br = dither_brick_amp_w(&px, IMAGE_W, IMAGE_H, 10.0, SAT_WEIGHT);
        let brl = dither_brick_amp_w(&px, IMAGE_W, IMAGE_H, 8.0, SAT_WEIGHT);
        for (name, rust, js) in [("hdiff", &hd, hd_s), ("brick10", &br, br_s), ("brick-low8", &brl, brl_s)] {
            let mismatches = rust.iter().zip(js.bytes()).filter(|(a, b)| **a != b - b'0').count();
            assert_eq!(mismatches, 0, "{name} JS/Rust full-frame mismatches={mismatches}");
        }
    }
}
