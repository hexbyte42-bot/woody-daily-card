// SPDX-License-Identifier: MIT
//! nova-case-app v0.14.14 — CardputerZero GUI for writing images to the
//! Huawei Nova e-ink case. Draws to /dev/fb0 (320x170 RGB565) via an
//! in-memory buffer flushed whole-frame, grabs the physical keyboard
//! via evdev EVIOCGRAB, and runs nova-write v0.6.21 as a subprocess
//! (--events structured progress) so the protocol core (APDU
//! whitelist, PIN handling) stays isolated from GUI risk.
//! v0.14.14: Daily edition chooser (Original card default / Poster
//! edition when latest.json carries poster.image; no poster ->
//! "No poster today" notice back to the chooser). Poster caches as
//! daily-YYYY-MM-DD-poster.png and writes --nearest like the card.
//! nova-write v0.6.21 is a version bump only (runtime unchanged).
//! v0.14.13: Web cover/contain fit mode toggle and optional drawer
//! ChromaMix (4x1 chromatic pair mixing) mode; default brick +-10,
//! cover and risk rules unchanged.
//! v0.14.12: brick default perturbation +-10 (brick-low +-8), new
//! LZO hash-chain compressor; risk tiers edge<=16% OK, HIGH
//! edge>24% or vAdj>20% (peakVAdj display-only); Preview/Home
//! primary metric switches to edge.
//! v0.14.11: Web default 1x4 brick with preset-scoped satW and
//! skinStrength (人像/自然 default, brick-low +-8 fallback, hdiff
//! drawer-only), tighter peakVAdj 14/20, edge 22/28, vAdj 14/18
//! tiers. Fixes Home precheck chip overflow, D4 pass/tot=0 label
//! jump, Preview header crowding and token-safe parse_stats.
//! v0.14.10: web simplified to Natural/Anime/Pastel/Ink presets,
//! hdiff default + 1x4 brick fallback, calibrated saturation
//! distance, lineBoost and pivot-132 contrast. Power-risk metric
//! adds 64-row peakVAdj with dual-axis OK/WARN/HIGH grading (non-
//! white never warns); D4 WTX heartbeat tot=0 + 30s capped bar.
//! v0.14.9: web scene presets -- new 均衡柔和 (balanced,
//! combo-A: texGain1.15/sat80/white10 + skin protect + satW
//! 4.5/3.0, preset-carried algorithm params; other presets
//! and Reset restore defaults, manual sliders keep them),
//! 动漫鲜艳 downgraded 1.45/115% -> 1.30/100%/white10
//! (hardware yellow flood 31.6%). nova-write --sat-w/--skin-
//! protect mirror the formula. No GUI/protocol change.
//! v0.14.8: Gemini review of v0.14.7 + 2027-01-01 hardware data
//! (5V full drive: daily card D4 0x00 SW=9000, clustered photo
//! non-white 69.6%/vAdj 6.9% passed 0x00, Atkinson 40.2%/vAdj
//! 16% faded+striped). D4 byte4 default 0x00 real power check
//! (0x80 = no-check fallback in Advanced; d4_byte is
//! session-only, never persisted, so no config migration --
//! upgrade takes effect on next app start), 68CA never
//! auto-retried, short 3 s hold after explicit SW rejection.
//! Warning criterion is vAdj (>8% warn, >12% strong), not
//! non-white. Web: relative-saturation penalty (clustered
//! yellow flood fix), new hdiff steady tier, one-tap steady
//! switch at vAdj>12%, vAdj warning text, bayer row initial
//! state. GUI: REFRESH Ns (no 29/18s overflow), LOW POWER
//! hint, web server RAII conn guard + 30 s read deadline +
//! dirty-flag flush. Daily recipe otherwise unchanged
//! (precharge30/hold35/passes1/pre-flush OFF, clustered web
//! default). APDU whitelist/PIN-once/no DA/DB/Cap power
//! unchanged.
//! v0.14.7: Gemini review round — Params 9-row layout fits the
//! card, scan/write flush only on visible change (SPI0 shared
//! with LCD), TX driver d_res steps D0/D1/D2/D4, scan gain/AGC
//! display, web upload hardening (conn cap, bad-code delay +
//! code rotation, 552x768 IHDR check, atomic no-clobber save,
//! getifaddrs LAN fallback). Daily recipe / D4 0x80 unchanged.
//! v0.14.6 / nova-write v0.6.14: REVERTS v0.14.5 power-off
//! hardening, which was backwards. Washed-out launcher after
//! repeated writes = ST7789 INVON (0x21) state lost (user
//! localisation 2026-12-29); panel init incl. INVON is sent
//! only at probe by panel-mipi-dbi-m. Official CardputerZero
//! Cap apps keep GPIO26 POWER_EN + EXT5V enabled on exit:
//! Cap shares SPI0 with LCD, cutting Cap I/O supply can
//! freeze/corrupt the LCD. So: never drive GPIO26 low, never
//! write ext_5v_out=0 (GUI exit/panic included); RF field
//! still off, handles released. Rail off = system job.
//! v0.14.4 / nova-write v0.6.12: AAT init sequence removed
//! (AAT pins NC, no varactors). v0.14.3 / v0.6.11: SUP_3V cleared. Cap CC1101
//! schematic (M5Stack SCH V0.3) feeds ST25R3916 VDD/VDD_TX/
//! VDD_RF/VDD_AM from +5V (VDD_IO 3V3, AAT unconnected), but
//! init set sup3V=1, which the datasheet allows only for VDD
//! 2.4-3.6V (must be 0 above 3.6V) — 5V supply was running in
//! 3.3V mode, likely clamping regulators. Also: regulator
//! display (space B 0x2C) logged after init and after wake,
//! and CMD_ADJUST_REGULATORS re-run once the case is coupled.
//! Awaiting real-device check: scan score, D4 0x00 68CA,
//! photo stripes. APDU whitelist / PIN path unchanged.
//! v0.14.2: pre-flush default OFF (user: Daily does not need
//! it, it was off before v0.13.4; still toggleable in Params).
//! v0.14.1: defaults pinned to the Daily-card recipe
//! (precharge 30 s, hold 35 s, passes 1, pre-flush ON then,
//! D4 byte4 0x80). Existing config.toml values
//! (hold_seconds / pre_flush) still win over the new-install
//! defaults. D4 byte4 0x00 stays in Advanced as a diagnostic
//! only: on the Cap's small antenna it always reports 68CA
//! (verified 2026-12-28 even for the daily card, 7.2%
//! non-white), so it proves tight power headroom but cannot
//! judge a write; daily writes use 0x80. Photo conclusion
//! 2026-12-28: Cap power cannot fully refresh photo-grade
//! images (yellow stripes/fading persist at vAdj 7.2% +
//! 40.6% non-white, score 18/26, perfect protocol);
//! clustered dither with vAdj<8% + non-white<45% is the
//! best-effort ceiling, line-art/daily cards write solid.
//! v0.14.0 (Neno review): web low-saturation lock (max-min<28
//! matches B/W only, JS+Rust; neutral grey was yellow under
//! redmean); new default clustered steady dither (2x2 macro
//! blocks share a Bayer threshold, +-20) ahead of Bayer/
//! Atkinson; stat line splits vAdj/hAdj with vAdj<8% steady
//! target; web preprocess merged into one Float32 loop with a
//! single final clamp; nova-write v0.6.10 WTX heartbeats +
//! 5 s hold after blocking D4 byte4=0x00 success; pre-flush
//! events split flush-send/flush-hold with distinct labels;
//! nova_write_bin scans nova-write-v* siblings (newest first).
//! v0.13.6: web Bayer perturbation amplitude slider 0-32
//! (default 16; fixed +-32 left portraits at adj 19.8% with
//! checkerboard speckle; synthetic portrait amp32 adj 4.6% ->
//! amp16 2.7%); adj>15% warning now mode-aware (in Bayer:
//! lower amplitude/saturation or raise white-field; Atkinson:
//! switch to Bayer).
//! v0.13.5: web crop page dither-mode buttons (Bayer steady
//! default / Atkinson) + adjacent-colour-change rate in the
//! stat line (>15% stripe-risk warning). Offline 2026-12-28:
//! daily card adj 1.68% writes solid, photo Atkinson 23.8%
//! stripes, Bayer 8x8 adj 7.12% at 36.1% non-white. Device-side
//! nova-write image path unchanged (Atkinson; web output is
//! already dithered and written nearest).
//! v0.13.4: Pre-flush param (default ON, persisted as
//! pre_flush in config.toml): nova-write --pre-flush sends an
//! all-white D3+D4+hold in the same session before the target
//! image, resetting particles so ghosting / yellow stripes from
//! the previous picture (still seen 2026-12-28 at score 18/26
//! with perfect protocol) do not carry over. Write screen gains
//! a FLUSH phase pill; ETA includes the extra flush pass.
//! v0.13.3: colour distance CIELAB -> redmean weighted RGB in
//! both JS and Rust (nova-write v0.6.8): Lab judged light skin
//! tones as red, portraits filled with red speckle (42747 red px
//! on 2026-12-28, faded/striped at score 18/26 despite perfect
//! protocol); web saturation default 100% -> 85%; web ink style
//! restricts palette to B/W (mid greys are nearer yellow/red
//! than B/W under redmean). Palette unchanged.
//! v0.13.2: web crop page saturation slider (0-150%, luma
//! interpolation, before style) + white-field slider (0-60,
//! smoothstep push-to-white after style) so high-saturation
//! photos can be pulled under ~40% non-white. v0.13.1: web style presets (orig/texture LOMO/ink BT.601) +
//! texture gain slider, stepwise-halving downscale, relaxed
//! non-white warning tiers (>41% note, >70% strong; level-1 no
//! longer needs write confirm), palette yellow(245,205,0)/
//! red(200,0,0) synced JS+Rust (nova-write v0.6.7).
//! v0.13.0: Web upload mode (Home item / U key) — embedded std-only
//! HTTP server on LAN :8080 with a 4-digit pairing code shown on
//! device; phone browser crops (pan/pinch/slider zoom/rotate,
//! fixed 552:768) and Atkinson-dithers in JS with the same redmean
//! palette math as nova-write, POSTs the 552x768 PNG back; saved as
//! ~/nova-images/web-<ts>.png and opened in Preview with --nearest
//! (already dithered, no second dither). Write still needs device
//! confirmation. Upload cap 8 MB, PNG only.
//! v0.12.4: Hold time param (20/30/35/40/50 s, default 35, persisted
//! as hold_seconds in config.toml) passed to nova-write
//! --hold-seconds; faded/top-ghost writes (2026-12-25/26, protocol
//! perfect, score 18/26) point at refresh energy/waveform time, so
//! the silent sleep hold defaults longer than the old fixed 20 s.
//! v0.12.3: review round-4 fixes — after try_wait() reaps
//! nova-write, drain its pipe with a 500 ms recv_timeout (reader
//! threads EOF + drop tx, so this normally returns in ~1 ms) so
//! the final RESULT/@EVT lines cannot be lost to a scheduling race
//! and misjudged as FAILED; Stopping RF title keyed on
//! aborted && !done (no 1-frame flash back after SIGKILL).
//! v0.12.2: review round-3 boundary fixes — LOW POWER/FAILED
//! terminal phase bar marks D4 amber/red (not all-green), Stopping
//! RF drops the do-not-move hint, nfc_status short-circuits while
//! RF is on (no per-frame node opens; 2 s cache otherwise), abort
//! triggers only once. Bundled nova-write v0.6.5: a transceive cut
//! short by abort returns the abort sentinel (exit 130), not a
//! misleading no-answer.
//! v0.12.1: Rust-review fixes — WRITE_DONE only green on D4 SW=9000
//! (68CA = amber LOW POWER, no-answer = red FAILED), abort grace
//! 2.8 s with Stopping RF screen, Preview Esc returns to its origin,
//! full-log long-Esc flips to phase view, bold/regular measure split,
//! cap precheck covers spidev+gpiochip0+ext_5v_out, temp-file cleanup,
//! scan Write (WARN) label. Bundled nova-write v0.6.4: run()->Result
//! so Chip/Power Drop always runs (5V off), abort checks in WTX and
//! Sparse/Feed waits, exact-size images skip crop/resize.
//! v0.12.0: daily card writes with nova-write --nearest (redmean
//! nearest, no dither — flat artwork stays flat, Preview/zoom show
//! the same nearest result; ordinary images keep Atkinson); Daily
//! fetch tries two sources (raw.githubusercontent.com, then the
//! github.io mirror; config daily_url/daily_mirror override) and
//! only errors when both fail. Bundled nova-write v0.6.3 adds
//! --nearest; protocol core/APDU/PIN unchanged.
//! v0.11.2: daily_url default -> woody-daily-card repo (renamed).
//! v0.11.1: Daily force re-download (R on Home / Preview of a
//! daily image) bypasses cache; old cache kept until new PNG lands.
//! v0.11.0: zoom viewer from Preview (V) — fullscreen dithered
//! four-color image, I/O zoom, R rotate 90deg steps, FXZC pan.
//! v0.10.0: Daily card — fetch Buzz daily latest.json + PNG over the
//! network (curl/wget subprocess, --max-time 15), cache under
//! ~/nova-images/daily-YYYY-MM-DD.png, then Preview/write as usual;
//! offline falls back to today's cache. v0.9.1: FXZC diamond cluster = arrow keys (F up, X down, Z left,
//! C right) in all non-input states. v0.9.0: system font (DejaVu Sans + Noto CJK fallback via
//! FreeType, ported from zerocell) replaces 6x12 dot matrix;
//! preview letterboxed at true 552:768 aspect. v0.8.4: log-saved path home-collapse, S-save idempotence
//! verified, preview-grey banner confirmed by design. v0.8.3 applies Gemini round-3 finish polish: D3 grade always
//! shown+colored, confirm banner severity colors, done elapsed
//! aligned to nova-write log clock, real dir in image detail,
//! S-save receipt, abort-slot border. v0.8.2: Gemini round-2: no-wrap mini log with
//! compact timestamps, ellipsis truncation, short source tags,
//! done-screen remove-case summary, three-state phase pills, swatch
//! outlines, D3+total ETA, dynamic params footer, live NFC badge,
//! post-hoc log save, scan Write-anyway. v0.8.1: Gemini review,
//! breadcrumb topbar + !LAB badge, expert-mode params, dual-dimension
//! preview warnings, phase write screen with long-Esc abort, scan
//! "Write Now", fb snapshot/restore, localtime clock, async image
//! scan with config file, middle-truncated filenames.
//! Demo/host mode: NOVA_FB=/tmp/fb.raw NOVA_KEYS=stdin ./nova-case-app

#[path = "../font.rs"]
mod font;

use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::io::AsRawFd;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const VERSION: &str = "0.14.14";
const W: usize = 320;
const H: usize = 170;

// Palette mirrors zerocell (zero-cellular ui.rs): midnight-teal + mint-cyan.
const BLACK: u16 = 0x0000;
const WHITE: u16 = 0xFFFF;
const BG: u16 = 0x0883;
const TOPBAR_BG: u16 = 0x08C4;
const CARD_BG: u16 = 0x1106;
const CARD_SEL: u16 = 0x1989;
const CARD_BORDER: u16 = 0x21CA;
const DIVIDER: u16 = 0x1988;
const BAR_BG: u16 = 0x08C4;
const ACCENT: u16 = 0x3F56;
const ACCENT_DARK: u16 = 0x08A3;
const GREEN: u16 = 0x2EAE;
const AMBER: u16 = 0xFD85;
const RED: u16 = 0xFAED;
const CYAN_SOFT: u16 = 0x76BF;
const TEXT_PRI: u16 = 0xFFFF;
const TEXT_SEC: u16 = 0xBE7C;
const TEXT_DIM: u16 = 0x84F7;
const YELLOW: u16 = 0xFE60;
const SWATCH_BORDER: u16 = 0x4ACD; // #4a5a6a
const PHASE_DONE_BG: u16 = 0x1208; // pale mint fill for done phases
const DARK_RED: u16 = 0x78A2; // abort slot border, visible at 0-20% fill

fn rgb565(r: u8, g: u8, b: u8) -> u16 {
    (((r as u16) >> 3) << 11) | (((g as u16) >> 2) << 5) | ((b as u16) >> 3)
}

// ---------- system font (zerocell engine: DejaVu + Noto CJK) ----------
const BODY_PX: u16 = 12;
static FONT: Mutex<Option<font::FontEngine>> = Mutex::new(None);
fn with_font<R>(f: impl FnOnce(&mut font::FontEngine) -> R) -> R {
    let mut g = FONT.lock().unwrap();
    f(g.get_or_insert_with(font::FontEngine::load))
}
fn draw_text(buf: &mut [u16], x: i32, y: i32, s: &str, size: u16, bold: bool, c: u16) {
    with_font(|e| {
        e.draw(buf, W, x, y, s, size, bold, c);
    });
}
fn measure(s: &str, bold: bool) -> i32 {
    with_font(|e| e.measure(s, BODY_PX, bold))
}
fn has_cjk() -> bool {
    with_font(|e| e.has_cjk())
}
/// Pixel-budget middle truncation (proportional font: char counts
/// no longer predict width).
fn fit_middle(s: &str, max_px: i32) -> String {
    if measure(s, true) <= max_px {
        return s.to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    let mut n = chars.len();
    while n > 8 {
        n -= 1;
        let t = middle_truncate(s, n);
        if measure(&t, true) <= max_px {
            return t;
        }
    }
    trunc_end(s, 8)
}
fn fit_end(s: &str, max_px: i32) -> String {
    if measure(s, false) <= max_px {
        return s.to_string();
    }
    let mut out = String::new();
    for ch in s.chars() {
        if measure(&format!("{out}{ch}\u{2026}"), false) > max_px {
            break;
        }
        out.push(ch);
    }
    format!("{out}\u{2026}")
}

// ---------- framebuffer (memory buffer, whole-frame flush) ----------
static FB_SNAPSHOT: Mutex<Option<(String, Vec<u8>)>> = Mutex::new(None);

fn restore_fb_snapshot() {
    if std::env::var_os("NOVA_FB_NO_RESTORE").is_some() {
        return;
    }
    if let Ok(guard) = FB_SNAPSHOT.lock() {
        if let Some((path, bytes)) = guard.as_ref() {
            if bytes.len() >= W * H * 2 {
                if let Ok(mut f) = std::fs::OpenOptions::new().write(true).open(path) {
                    let _ = f.seek(SeekFrom::Start(0));
                    let _ = f.write_all(&bytes[..W * H * 2]);
                    let _ = f.flush();
                }
            }
        }
    }
}

struct Fb {
    buf: Vec<u16>,
    file: std::fs::File,
}
impl Fb {
    fn open() -> std::io::Result<Fb> {
        let path = std::env::var("NOVA_FB").unwrap_or_else(|_| "/dev/fb0".into());
        // Snapshot the launcher's frame so exit/panic can restore it.
        if let Ok(mut f) = std::fs::File::open(&path) {
            let mut snap = vec![0u8; W * H * 2];
            if f.read_exact(&mut snap).is_ok() {
                if let Ok(mut g) = FB_SNAPSHOT.lock() {
                    *g = Some((path.clone(), snap));
                }
            }
        }
        let file = std::fs::OpenOptions::new().write(true).create(true).open(path)?;
        Ok(Fb { buf: vec![BLACK; W * H], file })
    }
    fn clear(&mut self, c: u16) {
        self.buf.iter_mut().for_each(|p| *p = c);
    }
    fn px(&mut self, x: i32, y: i32, c: u16) {
        if x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H {
            self.buf[y as usize * W + x as usize] = c;
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u16) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.px(xx, yy, c);
            }
        }
    }
    fn text(&mut self, x: i32, y: i32, s: &str, c: u16) {
        draw_text(&mut self.buf, x, y, s, BODY_PX, false, c);
    }
    fn text_scaled(&mut self, x: i32, y: i32, s: &str, c: u16, scale: i32) {
        let size = match scale { 1 => BODY_PX, 2 => 22, _ => 34 };
        draw_text(&mut self.buf, x, y, s, size, true, c);
    }
    fn round_rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u16) {
        for yy in y..y + h {
            for xx in x..x + w {
                let cx = if xx < x + r { x + r } else if xx >= x + w - r { x + w - r - 1 } else { xx };
                let cy = if yy < y + r { y + r } else if yy >= y + h - r { y + h - r - 1 } else { yy };
                if (xx - cx) * (xx - cx) + (yy - cy) * (yy - cy) <= r * r + r {
                    self.px(xx, yy, c);
                }
            }
        }
    }
    fn round_frame(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u16) {
        for yy in y..y + h {
            for xx in x..x + w {
                let inside = |xx: i32, yy: i32, x: i32, y: i32, w: i32, h: i32| {
                    if xx < x || yy < y || xx >= x + w || yy >= y + h {
                        return false;
                    }
                    let cx = if xx < x + r { x + r } else if xx >= x + w - r { x + w - r - 1 } else { xx };
                    let cy = if yy < y + r { y + r } else if yy >= y + h - r { y + h - r - 1 } else { yy };
                    (xx - cx) * (xx - cx) + (yy - cy) * (yy - cy) <= r * r + r
                };
                if inside(xx, yy, x, y, w, h) && !inside(xx, yy, x + 1, y + 1, w - 2, h - 2) {
                    self.px(xx, yy, c);
                }
            }
        }
    }
    fn text_bold(&mut self, x: i32, y: i32, s: &str, c: u16) {
        draw_text(&mut self.buf, x, y, s, BODY_PX, true, c);
    }
    /// Whole-frame atomic-ish flush of the composed memory buffer.
    fn flush(&mut self) {
        let mut bytes = Vec::with_capacity(W * H * 2);
        for p in &self.buf {
            bytes.extend_from_slice(&p.to_le_bytes());
        }
        let _ = self.file.seek(SeekFrom::Start(0));
        let _ = self.file.write_all(&bytes);
        let _ = self.file.flush();
    }
}
impl Drop for Fb {
    fn drop(&mut self) {
        restore_fb_snapshot();
    }
}

// ---------- keys (press + release, for long-press Esc) ----------
#[derive(Clone, Copy, PartialEq, Debug)]
enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Esc,
    Char(char),
    Other,
}
#[derive(Clone, Copy, PartialEq, Debug)]
struct KeyEvent {
    key: Key,
    pressed: bool,
    repeat: bool,
}
impl KeyEvent {
    fn press(key: Key) -> Self {
        KeyEvent { key, pressed: true, repeat: false }
    }
}

/// FXZC diamond cluster mirrors the arrow keys (F up, X down, Z left,
/// C right) — the app has no text-input state, and F/X/Z/C carried no
/// other binding (shortcuts are W/S/I/P/L/Q/R/Y/J/K/H), so mapping at
/// this layer makes every screen (menu, image list, params, log
/// scroll) inherit it, including write-time key locking: during a
/// write Up/Down only scroll the full log, Left/Right do nothing,
/// and long-press Esc abort is untouched.
fn evdev_key(code: u16) -> Key {
    match code {
        1 => Key::Esc,
        28 | 96 => Key::Enter,
        103 | 33 => Key::Up,    // Up / F
        108 | 45 => Key::Down,  // Down / X
        105 | 44 => Key::Left,  // Left / Z
        106 | 46 => Key::Right, // Right / C
        16 => Key::Char('q'),
        17 => Key::Char('w'),
        18 => Key::Char('e'),
        19 => Key::Char('r'),
        20 => Key::Char('t'),
        21 => Key::Char('y'),
        22 => Key::Char('u'),
        23 => Key::Char('i'),
        24 => Key::Char('o'),
        25 => Key::Char('p'),
        30 => Key::Char('a'),
        31 => Key::Char('s'),
        32 => Key::Char('d'),
        34 => Key::Char('g'),
        35 => Key::Char('h'),
        36 => Key::Char('j'),
        37 => Key::Char('k'),
        38 => Key::Char('l'),
        47 => Key::Char('v'),
        48 => Key::Char('b'),
        49 => Key::Char('n'),
        50 => Key::Char('m'),
        57 => Key::Char(' '),
        13 => Key::Char('+'), // =/+ key
        12 => Key::Char('-'),
        15 => Key::Down,
        _ => Key::Other,
    }
}

/// stdin fallback byte -> key, same FXZC = arrows mapping as evdev.
fn stdin_key(c: u8) -> Key {
    match c.to_ascii_lowercase() {
        b'\n' | b'\r' => Key::Enter,
        b'f' => Key::Up,
        b'x' => Key::Down,
        b'z' => Key::Left,
        b'c' => Key::Right,
        _ => Key::Char((c as char).to_ascii_lowercase()),
    }
}

const EVIOCGRAB: libc::c_ulong = 0x4004_4590; // _IOW('E', 0x90, int)

/// Spawn key reader thread: evdev by-path keyboard with EVIOCGRAB
/// (so keys don't leak through to APPLaunch), else stdin bytes.
/// The grab is released when the fd closes (thread end / process exit).
fn spawn_keys() -> Receiver<KeyEvent> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let stdin_mode = std::env::var("NOVA_KEYS").map(|v| v == "stdin").unwrap_or(false);
        let evdev = "/dev/input/by-path/platform-3f804000.i2c-event";
        if !stdin_mode {
            if let Ok(mut f) = std::fs::File::open(evdev) {
                unsafe {
                    libc::ioctl(f.as_raw_fd(), EVIOCGRAB, 1);
                }
                let mut buf = [0u8; 24];
                loop {
                    if f.read_exact(&mut buf).is_err() {
                        break;
                    }
                    let typ = u16::from_le_bytes([buf[16], buf[17]]);
                    let code = u16::from_le_bytes([buf[18], buf[19]]);
                    let value = i32::from_le_bytes([buf[20], buf[21], buf[22], buf[23]]);
                    if typ == 1 {
                        let ev = KeyEvent {
                            key: evdev_key(code),
                            pressed: value != 0,
                            repeat: value == 2,
                        };
                        if tx.send(ev).is_err() {
                            break;
                        }
                    }
                }
                unsafe {
                    libc::ioctl(f.as_raw_fd(), EVIOCGRAB, 0);
                }
                return;
            }
        }
        let mut stdin = std::io::stdin();
        let mut b = [0u8; 1];
        let mut esc_buf: Vec<u8> = Vec::new();
        loop {
            match stdin.read(&mut b) {
                Ok(0) | Err(_) => return,
                Ok(_) => {
                    let c = b[0];
                    if !esc_buf.is_empty() {
                        esc_buf.push(c);
                        if esc_buf.len() == 3 {
                            let k = match esc_buf[2] {
                                b'A' => Key::Up,
                                b'B' => Key::Down,
                                b'C' => Key::Right,
                                b'D' => Key::Left,
                                _ => Key::Other,
                            };
                            esc_buf.clear();
                            if tx.send(KeyEvent::press(k)).is_err() {
                                return;
                            }
                        }
                        continue;
                    }
                    if c == 0x1B {
                        esc_buf.push(c);
                        continue;
                    }
                    let k = stdin_key(c);
                    if tx.send(KeyEvent::press(k)).is_err() {
                        return;
                    }
                }
            }
        }
    });
    rx
}

// ---------- local time via libc (no hardcoded UTC+8) ----------
fn local_tm(secs: i64) -> libc::tm {
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        let t = secs as libc::time_t;
        libc::localtime_r(&t, &mut tm);
        tm
    }
}
fn clock_hhmm() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let tm = local_tm(secs);
    format!("{:02}:{:02}", tm.tm_hour, tm.tm_min)
}
fn date_ymd(secs: i64) -> String {
    let tm = local_tm(secs);
    format!("{:04}-{:02}-{:02}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday)
}

// ---------- config (~/.config/nova-case/config.toml) ----------
fn home_dir() -> String {
    std::env::var("HOME").unwrap_or_else(|_| "/home/pi".into())
}
fn expand_home(p: &str) -> String {
    if let Some(rest) = p.strip_prefix("~/") {
        format!("{}/{rest}", home_dir())
    } else if p == "~" {
        home_dir()
    } else {
        p.to_string()
    }
}
/// Minimal config parse: `image_dirs = ["~/nova-images", "/media"]`.
fn parse_config_dirs(text: &str) -> Option<Vec<String>> {
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("image_dirs") {
            let rest = rest.trim_start_matches([' ', '=']);
            let mut dirs = Vec::new();
            let mut cur = String::new();
            let mut in_str = false;
            for c in rest.chars() {
                match c {
                    '"' => {
                        if in_str {
                            dirs.push(expand_home(&cur));
                            cur.clear();
                        }
                        in_str = !in_str;
                    }
                    _ if in_str => cur.push(c),
                    ']' => break,
                    _ => {}
                }
            }
            if !dirs.is_empty() {
                return Some(dirs);
            }
        }
    }
    None
}
fn config_image_dirs() -> Vec<String> {
    let path = format!("{}/.config/nova-case/config.toml", home_dir());
    if let Ok(text) = std::fs::read_to_string(&path) {
        if let Some(dirs) = parse_config_dirs(&text) {
            return dirs;
        }
    }
    vec![
        expand_home("~/nova-images"),
        expand_home("~/Pictures"),
        "/media".into(),
    ]
}

// ---------- daily card (Buzz daily: latest.json + PNG over network) ----------
const DEFAULT_DAILY_URL: &str =
    "https://raw.githubusercontent.com/hexbyte42-bot/woody-daily-card/main/latest.json";
/// Mirror of the same repo on GitHub Pages (v0.12.0): tried
/// automatically when the primary source fails for any reason
/// other than user cancel; the error screen only shows when both
/// sources fail.
const DEFAULT_DAILY_MIRROR: &str =
    "https://hexbyte42-bot.github.io/woody-daily-card/latest.json";

/// Minimal config parse: `key = "https://..."` (same style as
/// image_dirs). Commented lines and lookalike keys (daily_url_x)
/// are ignored. Returns Some("") for an explicitly empty value so
/// callers can tell "unset" from "set to empty" (daily_mirror = ""
/// disables the mirror).
fn parse_config_string(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix(key) {
            if !rest.starts_with([' ', '\t', '=']) {
                continue;
            }
            let rest = rest.trim_start_matches([' ', '\t', '=']).trim();
            let mut chars = rest.chars();
            if chars.next() != Some('"') {
                continue;
            }
            let mut url = String::new();
            let mut esc = false;
            for c in chars {
                if esc {
                    url.push(c);
                    esc = false;
                } else if c == '\\' {
                    esc = true;
                } else if c == '"' {
                    break;
                } else {
                    url.push(c);
                }
            }
            return Some(url);
        }
    }
    None
}
fn parse_config_daily_url(text: &str) -> Option<String> {
    parse_config_string(text, "daily_url").filter(|u| !u.is_empty())
}

/// Daily sources in try-order from config text (pure, unit-tested):
/// primary = daily_url or the raw.githubusercontent.com default;
/// mirror = daily_mirror, the github.io default when unset, and
/// none when explicitly `daily_mirror = ""`. A mirror identical to
/// the primary is dropped (no pointless second attempt).
fn daily_sources_from_config(text: &str) -> Vec<String> {
    let primary = parse_config_daily_url(text)
        .unwrap_or_else(|| DEFAULT_DAILY_URL.to_string());
    let mirror = match parse_config_string(text, "daily_mirror") {
        Some(m) if m.is_empty() => None,
        Some(m) => Some(m),
        None => Some(DEFAULT_DAILY_MIRROR.to_string()),
    };
    let mut sources = vec![primary];
    if let Some(m) = mirror {
        if m != sources[0] {
            sources.push(m);
        }
    }
    sources
}
fn config_daily_sources() -> Vec<String> {
    let path = format!("{}/.config/nova-case/config.toml", home_dir());
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    daily_sources_from_config(&text)
}

/// Hold-time choices shown in Params (v0.12.4). 35 is the default:
/// the old fixed 20 s sleep hold left faded/top-ghost pictures on
/// 2026-12-25/26 despite perfect protocol logs.
const HOLD_TIME_OPTS: [u64; 5] = [20, 30, 35, 40, 50];
const DEFAULT_HOLD_SECS: u64 = 35;
/// Minimal config parse: `hold_seconds = 35` (10..=60 accepted,
/// snapped to the nearest offered choice on load).
fn parse_config_hold_seconds(text: &str) -> Option<u64> {
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("hold_seconds") {
            if !rest.starts_with([' ', '\t', '=']) {
                continue;
            }
            let v: u64 = rest
                .trim_start_matches([' ', '\t', '='])
                .trim()
                .trim_matches('"')
                .parse()
                .ok()?;
            if (10..=60).contains(&v) {
                return Some(
                    *HOLD_TIME_OPTS
                        .iter()
                        .min_by_key(|o| o.abs_diff(v))
                        .unwrap(),
                );
            }
            return None;
        }
    }
    None
}
fn config_hold_seconds() -> u64 {
    let path = format!("{}/.config/nova-case/config.toml", home_dir());
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    parse_config_hold_seconds(&text).unwrap_or(DEFAULT_HOLD_SECS)
}
/// Merge `hold_seconds = N` into existing config text, preserving
/// every other line (pure, unit-tested).
fn merge_config_hold_seconds(text: &str, secs: u64) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut done = false;
    for line in text.lines() {
        let t = line.trim();
        if !done
            && !t.starts_with('#')
            && t.strip_prefix("hold_seconds")
                .is_some_and(|r| r.starts_with([' ', '\t', '=']))
        {
            out.push(format!("hold_seconds = {secs}"));
            done = true;
        } else {
            out.push(line.to_string());
        }
    }
    if !done {
        out.push(format!("hold_seconds = {secs}"));
    }
    out.join("\n") + "\n"
}
fn save_hold_seconds(secs: u64) {
    let dir = format!("{}/.config/nova-case", home_dir());
    let path = format!("{dir}/config.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    if std::fs::create_dir_all(&dir).is_ok() {
        let _ = std::fs::write(&path, merge_config_hold_seconds(&text, secs));
    }
}
/// Pre-flush default OFF (v0.14.2): Daily line-art does not
/// need the all-white reset pass (it was off before v0.13.4
/// and Daily wrote solid); Params can still turn it on for
/// ghosting-prone images.
const DEFAULT_PRE_FLUSH: bool = false;
/// D3 packets in the all-white flush frame (53 blocks, one
/// packet each; nova-write v0.6.9 unit-tested), for ETA.
const PRE_FLUSH_PACKETS: usize = 53;
/// Minimal config parse: `pre_flush = true|false` (also
/// on/off/1/0 accepted).
fn parse_config_pre_flush(text: &str) -> Option<bool> {
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("pre_flush") {
            if !rest.starts_with([' ', '\t', '=']) {
                continue;
            }
            return match rest
                .trim_start_matches([' ', '\t', '='])
                .trim()
                .trim_matches('"')
                .to_ascii_lowercase()
                .as_str()
            {
                "true" | "on" | "1" => Some(true),
                "false" | "off" | "0" => Some(false),
                _ => None,
            };
        }
    }
    None
}
fn config_pre_flush() -> bool {
    let path = format!("{}/.config/nova-case/config.toml", home_dir());
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    parse_config_pre_flush(&text).unwrap_or(DEFAULT_PRE_FLUSH)
}
/// Merge `pre_flush = true|false` into existing config text,
/// preserving every other line (pure, unit-tested).
fn merge_config_pre_flush(text: &str, on: bool) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut done = false;
    for line in text.lines() {
        let t = line.trim();
        if !done
            && !t.starts_with('#')
            && t.strip_prefix("pre_flush")
                .is_some_and(|r| r.starts_with([' ', '\t', '=']))
        {
            out.push(format!("pre_flush = {on}"));
            done = true;
        } else {
            out.push(line.to_string());
        }
    }
    if !done {
        out.push(format!("pre_flush = {on}"));
    }
    out.join("\n") + "\n"
}
fn save_pre_flush(on: bool) {
    let dir = format!("{}/.config/nova-case", home_dir());
    let path = format!("{dir}/config.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    if std::fs::create_dir_all(&dir).is_ok() {
        let _ = std::fs::write(&path, merge_config_pre_flush(&text, on));
    }
}
/// Short label for the fetching screen: primary host (+mirror).
fn daily_sources_label(sources: &[String]) -> String {
    let first = sources.first().map(|s| s.as_str()).unwrap_or("");
    let host = first
        .split("://")
        .nth(1)
        .unwrap_or(first)
        .split('/')
        .next()
        .unwrap_or(first);
    if sources.len() > 1 {
        format!("{host} (+mirror)")
    } else {
        host.to_string()
    }
}

#[derive(Clone, PartialEq, Debug)]
struct DailyLatest {
    date: String,
    image: String,
    /// Poster edition image path (latest.json `poster.image`),
    /// None when the day has no poster (field absent or null).
    poster_image: Option<String>,
}

/// Which daily edition to fetch (v0.14.14). Original is the
/// default; Poster exists only on days latest.json carries a
/// `poster` object.
#[derive(Clone, Copy, PartialEq, Debug)]
enum DailyEdition {
    Original,
    Poster,
}
impl DailyEdition {
    fn label(&self) -> &'static str {
        match self {
            DailyEdition::Original => "Original card",
            DailyEdition::Poster => "Poster edition",
        }
    }
    /// Cache filename suffix: daily-<date>.png / -poster.png.
    /// Both keep the daily- prefix, so is_daily_path (and thus
    /// --nearest write/preview) covers the poster too.
    fn cache_suffix(&self) -> &'static str {
        match self {
            DailyEdition::Original => "",
            DailyEdition::Poster => "-poster",
        }
    }
}

/// Extract one `"key": "value"` string field (minimal JSON, basic
/// escapes). Returns None if absent or not a string.
fn json_string_field(text: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let mut search = text;
    loop {
        let i = search.find(&pat)?;
        let rest = search[i + pat.len()..].trim_start();
        if let Some(rest) = rest.strip_prefix(':') {
            let rest = rest.trim_start();
            if let Some(rest) = rest.strip_prefix('"') {
                let mut out = String::new();
                let mut chars = rest.chars();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => return Some(out),
                        '\\' => match chars.next()? {
                            '"' => out.push('"'),
                            '\\' => out.push('\\'),
                            '/' => out.push('/'),
                            'n' => out.push('\n'),
                            't' => out.push('\t'),
                            'r' => out.push('\r'),
                            'u' => {
                                let hex: String = chars.by_ref().take(4).collect();
                                let cp = u32::from_str_radix(&hex, 16).ok()?;
                                out.push(char::from_u32(cp)?);
                            }
                            _ => return None,
                        },
                        c => out.push(c),
                    }
                }
                return None; // unterminated string
            }
            return None; // key present but value is not a string
        }
        search = &search[i + pat.len()..];
    }
}

fn valid_ymd(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// Byte span of the `poster` object value in latest.json, if the
/// field is present and an object (`"poster": null` / absent ->
/// None). Brace matching is string-aware so braces inside poster
/// text/scene strings cannot end the object early.
fn poster_object_span(text: &str) -> Option<(usize, usize)> {
    let pat = "\"poster\"";
    let mut search = 0;
    loop {
        let i = search + text[search..].find(pat)?;
        let rest = text[i + pat.len()..].trim_start();
        if let Some(rest) = rest.strip_prefix(':') {
            let rest = rest.trim_start();
            if !rest.starts_with('{') {
                return None; // null or non-object: no poster
            }
            let start = text.len() - rest.len();
            let mut depth = 0i32;
            let mut in_str = false;
            let mut esc = false;
            for (off, c) in rest.char_indices() {
                if in_str {
                    if esc {
                        esc = false;
                    } else if c == '\\' {
                        esc = true;
                    } else if c == '"' {
                        in_str = false;
                    }
                    continue;
                }
                match c {
                    '"' => in_str = true,
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            return Some((start, start + off + 1));
                        }
                    }
                    _ => {}
                }
            }
            return None; // unterminated object
        }
        search = i + pat.len();
    }
}

/// Parse latest.json: {"date":"2026-12-24","text":[...],
/// "image":"cards/2026-12-24.png"[,"poster":{"image":
/// "cards/2026-12-24-poster.png",...}]}. date+image are required;
/// poster.image is optional (absent/null/malformed -> None, the
/// original card still downloads). The top-level image is searched
/// outside the poster object so field order cannot swap editions.
fn parse_latest_json(text: &str) -> Result<DailyLatest, String> {
    let date = json_string_field(text, "date")
        .ok_or_else(|| "missing \"date\" string".to_string())?;
    if !valid_ymd(&date) {
        return Err(format!("bad date \"{date}\" (want YYYY-MM-DD)"));
    }
    let span = poster_object_span(text);
    let top: String = match span {
        Some((a, b)) => format!("{}{}", &text[..a], &text[b..]),
        None => text.to_string(),
    };
    let image = json_string_field(&top, "image")
        .ok_or_else(|| "missing \"image\" string".to_string())?;
    if image.is_empty() || image.split('/').any(|p| p == "..") {
        return Err(format!("bad image path \"{image}\""));
    }
    let poster_image = span
        .and_then(|(a, b)| json_string_field(&text[a..b], "image"))
        .filter(|p| !p.is_empty() && !p.split('/').any(|x| x == ".."));
    Ok(DailyLatest { date, image, poster_image })
}

/// Image URL = latest.json's directory + relative image path
/// (absolute http(s) and root-relative image values pass through).
fn daily_image_url(latest_url: &str, image: &str) -> String {
    if image.starts_with("http://") || image.starts_with("https://") {
        return image.to_string();
    }
    let base = latest_url.split(['?', '#']).next().unwrap_or(latest_url);
    if let Some(rest) = image.strip_prefix("//") {
        let scheme = base.split("://").next().unwrap_or("https");
        return format!("{scheme}://{rest}");
    }
    if image.starts_with('/') {
        if let Some(i) = base.find("://") {
            let after = &base[i + 3..];
            let host = after.split('/').next().unwrap_or(after);
            return format!("{}://{}{}", &base[..i], host, image);
        }
        return image.to_string();
    }
    let rel = image.strip_prefix("./").unwrap_or(image);
    match base.rfind('/') {
        Some(i) => format!("{}/{}", &base[..i], rel),
        None => rel.to_string(),
    }
}

fn daily_cache_name(date: &str, edition: DailyEdition) -> String {
    format!("daily-{date}{}.png", edition.cache_suffix())
}
fn daily_cache_path(date: &str, edition: DailyEdition) -> String {
    format!("{}/nova-images/{}", home_dir(), daily_cache_name(date, edition))
}

#[derive(Clone, PartialEq, Debug)]
enum DailyError {
    Offline(String), // no network / DNS / connect failure
    Http(u16),       // server answered with an error status
    Timeout,         // --max-time 15 exceeded
    Parse(String),   // latest.json (or PNG) did not parse
    Io(String),      // local file / spawn trouble
    Cancelled,
    /// Poster edition requested but latest.json has no poster
    /// (v0.14.14). Not a source failure: the mirror is not tried
    /// and the UI returns to the edition chooser.
    NoPoster,
    /// Both configured sources failed (v0.12.0); only then does the
    /// error screen show. Carries each source's own error.
    AllSourcesFailed(Box<DailyError>, Box<DailyError>),
}
impl DailyError {
    /// (title, detail lines) for the error screen, plain English.
    fn lines(&self) -> (String, Vec<String>) {
        match self {
            DailyError::Offline(d) => (
                "NO NETWORK".into(),
                vec![
                    "Could not reach the daily server".into(),
                    "(DNS / connection failed).".into(),
                    "Check Wi-Fi, then retry.".into(),
                    d.clone(),
                ],
            ),
            DailyError::Http(code) => (
                format!("HTTP {code}"),
                vec![
                    if *code == 404 {
                        "Daily card not found on server.".into()
                    } else {
                        "Server returned an error.".into()
                    },
                    "Today's card may not be posted yet.".into(),
                ],
            ),
            DailyError::Timeout => (
                "TIMED OUT".into(),
                vec![
                    "No answer within 15 seconds.".into(),
                    "Check Wi-Fi signal, then retry.".into(),
                ],
            ),
            DailyError::Parse(d) => (
                "BAD DAILY DATA".into(),
                vec!["latest.json could not be parsed:".into(), d.clone()],
            ),
            DailyError::Io(d) => ("DAILY FAILED".into(), vec![d.clone()]),
            DailyError::Cancelled => ("CANCELLED".into(), vec![]),
            DailyError::NoPoster => (
                "NO POSTER TODAY".into(),
                vec![
                    "No poster edition for this date.".into(),
                    "The original card is still available.".into(),
                ],
            ),
            DailyError::AllSourcesFailed(first, second) => (
                "BOTH SOURCES FAILED".into(),
                vec![
                    "Primary and mirror both failed:".into(),
                    format!("1: {}", first.summary()),
                    format!("2: {}", second.summary()),
                    "Check Wi-Fi, then retry.".into(),
                ],
            ),
        }
    }
    /// One-line class name (for the both-sources error screen).
    fn summary(&self) -> String {
        match self {
            DailyError::Offline(_) => "NO NETWORK".into(),
            DailyError::Http(code) => format!("HTTP {code}"),
            DailyError::Timeout => "TIMED OUT".into(),
            DailyError::Parse(d) => format!("BAD DAILY DATA ({})", trunc_end(d, 32)),
            DailyError::Io(d) => trunc_end(d, 40),
            DailyError::Cancelled => "CANCELLED".into(),
            DailyError::NoPoster => "NO POSTER TODAY".into(),
            DailyError::AllSourcesFailed(..) => "BOTH SOURCES FAILED".into(),
        }
    }
}

/// curl exit-code / HTTP-status classification (pure, unit-tested).
/// curl: 6 DNS, 7 connect, 5 proxy resolve, 28 timeout, 47 redirect
/// loop; HTTP >= 400 wins whenever the server actually answered.
fn classify_curl(exit: Option<i32>, http: u16, stderr: &str) -> Option<DailyError> {
    if http >= 400 {
        return Some(DailyError::Http(http));
    }
    match exit {
        Some(0) => None,
        Some(28) => Some(DailyError::Timeout),
        Some(5) | Some(6) | Some(7) => {
            Some(DailyError::Offline(first_line(stderr)))
        }
        Some(code) => Some(DailyError::Io(format!(
            "curl exit {code}: {}",
            first_line(stderr)
        ))),
        None => Some(DailyError::Io("curl killed by signal".into())),
    }
}
fn first_line(s: &str) -> String {
    trunc_end(s.lines().next().unwrap_or("").trim(), 60)
}

/// Run a fetcher subprocess to completion, polling so Esc-cancel can
/// kill it. stdout/stderr go to temp files (no pipe deadlock).
fn run_fetcher(
    prog: &str,
    args: &[String],
    cancel: &std::sync::atomic::AtomicBool,
) -> std::io::Result<(Option<i32>, String, String)> {
    use std::sync::atomic::Ordering;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let out_path = std::env::temp_dir().join(format!("nova-daily-out-{}-{stamp}", std::process::id()));
    let err_path = std::env::temp_dir().join(format!("nova-daily-err-{}-{stamp}", std::process::id()));
    let out_f = std::fs::File::create(&out_path)?;
    let err_f = match std::fs::File::create(&err_path) {
        Ok(f) => f,
        Err(e) => {
            let _ = std::fs::remove_file(&out_path);
            return Err(e);
        }
    };
    let mut child = match Command::new(prog)
        .args(args)
        .stdout(Stdio::from(out_f))
        .stderr(Stdio::from(err_f))
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            let _ = std::fs::remove_file(&out_path);
            let _ = std::fs::remove_file(&err_path);
            return Err(e);
        }
    };
    let status = loop {
        match child.try_wait()? {
            Some(s) => break s,
            None => {
                if cancel.load(Ordering::Relaxed) {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = std::fs::remove_file(&out_path);
                    let _ = std::fs::remove_file(&err_path);
                    return Ok((None, String::new(), "cancelled".into()));
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    };
    let stdout = std::fs::read_to_string(&out_path).unwrap_or_default();
    let stderr = std::fs::read_to_string(&err_path).unwrap_or_default();
    let _ = std::fs::remove_file(&out_path);
    let _ = std::fs::remove_file(&err_path);
    Ok((status.code(), stdout, stderr))
}

/// GET url into `dest` file (or memory when dest is None) via curl,
/// falling back to wget when curl is not installed. --max-time 15.
fn http_get(
    url: &str,
    dest: Option<&str>,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<Vec<u8>, DailyError> {
    use std::sync::atomic::Ordering;
    // curl path
    let mut args: Vec<String> = vec![
        "-sS".into(),
        "-L".into(),
        "--max-time".into(),
        "15".into(),
        "-A".into(),
        format!("nova-case-app/{VERSION}"),
        "-w".into(),
        "\n__HTTP__%{http_code}".into(),
    ];
    if let Some(d) = dest {
        args.push("-o".into());
        args.push(d.into());
    }
    args.push(url.into());
    match run_fetcher("curl", &args, cancel) {
        Ok((exit, stdout, stderr)) => {
            if cancel.load(Ordering::Relaxed) {
                return Err(DailyError::Cancelled);
            }
            let (body, http) = match stdout.rsplit_once("\n__HTTP__") {
                Some((b, code)) => (b.to_string(), code.trim().parse::<u16>().unwrap_or(0)),
                None => (stdout, 0),
            };
            if let Some(e) = classify_curl(exit, http, &stderr) {
                return Err(e);
            }
            return Ok(body.into_bytes());
        }
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(DailyError::Io(format!("cannot run curl: {e}")));
        }
        Err(_) => {} // no curl: fall through to wget
    }
    // wget fallback (body always via file; stdout temp for memory)
    let tmp;
    let target: &str = match dest {
        Some(d) => d,
        None => {
            tmp = wget_temp_path();
            &tmp
        }
    };
    let args: Vec<String> = vec![
        "-q".into(),
        "--timeout=15".into(),
        "--tries=1".into(),
        "-O".into(),
        target.into(),
        url.into(),
    ];
    let result = match run_fetcher("wget", &args, cancel) {
        Ok((exit, _, stderr)) => {
            if cancel.load(Ordering::Relaxed) {
                Err(DailyError::Cancelled)
            } else {
            match exit {
                Some(0) => {
                    if dest.is_some() {
                        Ok(Vec::new())
                    } else {
                        std::fs::read(target)
                            .map_err(|e| DailyError::Io(format!("read download: {e}")))
                    }
                }
                // wget: 4 network failure, 8 server error response
                Some(4) => Err(if stderr.to_lowercase().contains("timed out") {
                    DailyError::Timeout
                } else {
                    DailyError::Offline(first_line(&stderr))
                }),
                Some(8) => Err(DailyError::Http(
                    stderr
                        .split_whitespace()
                        .find_map(|w| w.parse::<u16>().ok().filter(|c| *c >= 400))
                        .unwrap_or(0),
                )),
                Some(code) => Err(DailyError::Io(format!(
                    "wget exit {code}: {}",
                    first_line(&stderr)
                ))),
                None => Err(DailyError::Io("wget killed by signal".into())),
            }
            }
        }
        Err(e) => Err(DailyError::Io(format!("no curl/wget available: {e}"))),
    };
    if dest.is_none() {
        // Memory-mode wget body temp: delete on success and error.
        let _ = std::fs::remove_file(target);
    }
    result
}
fn wget_temp_path() -> String {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir()
        .join(format!("nova-daily-body-{}-{stamp}", std::process::id()))
        .to_string_lossy()
        .to_string()
}

struct DailyOutcome {
    path: String,
    label: String,
    date: String,
}

fn daily_outcome(path: String, date: &str, edition: DailyEdition, cached: bool) -> DailyOutcome {
    let name = daily_cache_name(date, edition);
    DailyOutcome {
        path,
        label: if cached { format!("{name} (cached)") } else { name },
        date: date.to_string(),
    }
}
/// True when a path is a daily-card cache file (daily-YYYY-MM-DD.png),
/// used to offer R = force re-download in Preview.
fn is_daily_path(path: Option<&str>) -> bool {
    path.map(|p| {
        p.rsplit('/').next().map(|n| n.starts_with("daily-") && n.ends_with(".png")).unwrap_or(false)
    })
    .unwrap_or(false)
}

/// Daily cards are flat-colour artwork: write (and preview) them
/// with nova-write --nearest (redmean nearest, no dither) so solid
/// areas stay solid. Ordinary images keep Atkinson dithering.
/// Preview and write share this decision, so what Preview/zoom
/// show is exactly what gets written (v0.12.0).
fn use_nearest(image: &ImageChoice) -> bool {
    is_daily_path(image.path.as_deref()) || is_web_path(image.path.as_deref())
}

/// True for web-upload files (web-<unix>.png): already Atkinson-
/// dithered to the four colours in the browser, so device-side
/// conversion must be --nearest or the dither would dither again.
fn is_web_path(path: Option<&str>) -> bool {
    path.map(|p| {
        p.rsplit('/').next().map(|n| n.starts_with("web-") && n.ends_with(".png")).unwrap_or(false)
    })
    .unwrap_or(false)
}

fn cache_usable(path: &str) -> bool {
    std::fs::metadata(path).map(|m| m.len() > 0).unwrap_or(false)
}

/// Fetch today's daily card from ONE source: latest.json -> cache
/// hit for that date, else download PNG to
/// ~/nova-images/daily-<date>.png. force=true (R key) skips the
/// cache shortcut and always re-downloads; the old cache file is
/// only replaced after the new PNG is fully downloaded and
/// validated (tmp + rename), so a failed refresh never loses the
/// cached card. The offline-cache fallback lives in the caller,
/// after every source has had its turn.
fn fetch_daily_from(
    url: &str,
    force: bool,
    edition: DailyEdition,
    cancel: &std::sync::atomic::AtomicBool,
    stage: &dyn Fn(&str),
) -> Result<DailyOutcome, DailyError> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(DailyError::Parse(format!(
            "daily source must start with http(s):// : {}",
            trunc_end(url, 40)
        )));
    }
    stage("Fetching latest.json");
    let body = http_get(url, None, cancel)?;
    let text = String::from_utf8_lossy(&body);
    let latest = parse_latest_json(&text).map_err(DailyError::Parse)?;
    let image = match edition {
        DailyEdition::Original => latest.image.clone(),
        DailyEdition::Poster => latest.poster_image.clone().ok_or(DailyError::NoPoster)?,
    };
    let cache = daily_cache_path(&latest.date, edition);
    if !force && cache_usable(&cache) {
        stage(&format!("{} {} already cached", edition.label(), latest.date));
        return Ok(daily_outcome(cache, &latest.date, edition, true));
    }
    let img_url = daily_image_url(url, &image);
    stage(&format!(
        "{} {} {}",
        if force { "Re-downloading" } else { "Downloading" },
        match edition {
            DailyEdition::Original => "daily",
            DailyEdition::Poster => "poster",
        },
        latest.date
    ));
    let dir = format!("{}/nova-images", home_dir());
    std::fs::create_dir_all(&dir)
        .map_err(|e| DailyError::Io(format!("cannot create ~/nova-images: {e}")))?;
    // hidden tmp name: image scan skips dotfiles if we die mid-way
    let tmp = format!(
        "{dir}/.daily-{}{}.tmp-{}",
        latest.date,
        edition.cache_suffix(),
        std::process::id()
    );
    let dl = http_get(&img_url, Some(&tmp), cancel);
    if let Err(e) = dl {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    let head = std::fs::read(&tmp).unwrap_or_default();
    if head.len() < 8 || head[..8] != [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A] {
        let _ = std::fs::remove_file(&tmp);
        return Err(DailyError::Parse("downloaded file is not a PNG".into()));
    }
    std::fs::rename(&tmp, &cache)
        .map_err(|e| {
            DailyError::Io(format!("cannot save {}: {e}", daily_cache_name(&latest.date, edition)))
        })?;
    Ok(daily_outcome(cache, &latest.date, edition, false))
}

/// Try each daily source in order (v0.12.0): the mirror is tried
/// whenever the primary fails — network, HTTP, bad data, even a
/// failed PNG download — except user cancel, which stops at once.
/// Only when every source failed is an error returned (both errors
/// carried for the error screen). Offline/timeout on ALL sources
/// with today's cache present (and not force) uses the cache, as
/// before. `fetch_one` is injected so the fallback order is
/// unit-testable without a network.
fn fetch_daily_sources_with<F>(
    sources: &[String],
    force: bool,
    edition: DailyEdition,
    stage: &dyn Fn(&str),
    mut fetch_one: F,
) -> Result<DailyOutcome, DailyError>
where
    F: FnMut(&str) -> Result<DailyOutcome, DailyError>,
{
    let mut errors: Vec<DailyError> = Vec::new();
    for (i, url) in sources.iter().enumerate() {
        if i > 0 {
            stage(&format!(
                "Source {} failed - trying mirror ({}/{})",
                i,
                i + 1,
                sources.len()
            ));
        }
        match fetch_one(url) {
            Ok(out) => return Ok(out),
            // Cancel and no-poster stop at once (see NoPoster doc).
            Err(e @ (DailyError::Cancelled | DailyError::NoPoster)) => return Err(e),
            Err(e) => errors.push(e),
        }
    }
    let all_unreachable = !errors.is_empty()
        && errors
            .iter()
            .all(|e| matches!(e, DailyError::Offline(_) | DailyError::Timeout));
    if all_unreachable && !force {
        let today = date_ymd(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0),
        );
        let cache = daily_cache_path(&today, edition);
        if cache_usable(&cache) {
            stage("Offline - using cached card");
            return Ok(daily_outcome(cache, &today, edition, true));
        }
    }
    match errors.len() {
        0 => Err(DailyError::Io("no daily source configured".into())),
        1 => Err(errors.into_iter().next().unwrap()),
        _ => {
            let mut it = errors.into_iter();
            let first = it.next().unwrap();
            let second = it.next().unwrap();
            Err(DailyError::AllSourcesFailed(
                Box::new(first),
                Box::new(second),
            ))
        }
    }
}

fn fetch_daily(
    sources: &[String],
    force: bool,
    edition: DailyEdition,
    cancel: &std::sync::atomic::AtomicBool,
    stage: &dyn Fn(&str),
) -> Result<DailyOutcome, DailyError> {
    fetch_daily_sources_with(sources, force, edition, stage, |url| {
        fetch_daily_from(url, force, edition, cancel, stage)
    })
}

// ---------- params (regular + locked expert layer) ----------
#[derive(Clone, Copy, PartialEq, Debug)]
enum Hold {
    Sleep,
    Feed,
    Sparse,
}
impl Hold {
    fn name(&self) -> &'static str {
        match self {
            Hold::Sleep => "sleep",
            Hold::Feed => "feed !HARMFUL",
            Hold::Sparse => "sparse !HARMFUL",
        }
    }
    fn arg(&self) -> &'static str {
        match self {
            Hold::Sleep => "sleep",
            Hold::Feed => "feed",
            Hold::Sparse => "sparse",
        }
    }
    fn cycle(&self, dir: i32) -> Hold {
        let all = [Hold::Sleep, Hold::Feed, Hold::Sparse];
        let i = all.iter().position(|h| h == self).unwrap() as i32;
        all[(i + dir).rem_euclid(3) as usize]
    }
}

#[derive(Clone)]
struct Params {
    precharge: u64, // 15..=60, default 30 (settled recipe)
    passes: u32,    // default 1
    hold_secs: u64, // HOLD_TIME_OPTS, default 35 (v0.12.4)
    pre_flush: bool, // default OFF (v0.14.2), persisted pre_flush
    save_log: bool, // default false: log on screen only
    // expert layer (session-only, reset on every app start):
    hold: Hold,
    d4_byte: u8,
    tx_driver: Option<u8>,
}
impl Default for Params {
    fn default() -> Self {
        Params {
            precharge: 30,
            passes: 1,
            hold_secs: DEFAULT_HOLD_SECS,
            pre_flush: DEFAULT_PRE_FLUSH,
            save_log: false,
            hold: Hold::Sleep,
            d4_byte: 0x00,
            tx_driver: None,
        }
    }
}
/// Params rows in display order. Replaces magic row indices:
/// the old test passed 5/6 meaning Advanced/hold-mode while
/// intending hold/d4, so d4 (row 7) was never exercised.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ParamRow {
    Precharge,
    Passes,
    HoldTime,
    PreFlush,
    SaveLog,
    Advanced,
    HoldMode,
    D4Byte,
    TxDriver,
}
impl ParamRow {
    const ALL: [ParamRow; 9] = [
        ParamRow::Precharge,
        ParamRow::Passes,
        ParamRow::HoldTime,
        ParamRow::PreFlush,
        ParamRow::SaveLog,
        ParamRow::Advanced,
        ParamRow::HoldMode,
        ParamRow::D4Byte,
        ParamRow::TxDriver,
    ];
    fn index(self) -> usize {
        Self::ALL.iter().position(|r| *r == self).unwrap()
    }
    fn from_index(idx: usize, unlocked: bool) -> Option<ParamRow> {
        Self::ALL.get(idx).copied().filter(|r| unlocked || !r.is_expert())
    }
    fn is_expert(self) -> bool {
        matches!(self, ParamRow::HoldMode | ParamRow::D4Byte | ParamRow::TxDriver)
    }
}

/// TX_DRIVER (0x28) choices: high nibble am_mod (0xD = 13) is
/// fixed; low nibble d_res sets driver resistance / field
/// strength (0 = strongest). The old D8/E0 options only changed
/// am_mod, which does not drive NFC-A field strength, so they
/// are replaced by d_res steps. Session-only expert value (not
/// persisted in config.toml); a legacy in-session D8/E0 snaps
/// back into the list instead of panicking in adjust().
const TX_DRIVER_OPTS: [Option<u8>; 5] =
    [None, Some(0xD0), Some(0xD1), Some(0xD2), Some(0xD4)];

impl Params {
    fn is_lab(&self) -> bool {
        self.hold != Hold::Sleep || self.d4_byte != 0x00 || self.tx_driver.is_some()
    }
    fn reset_expert(&mut self) {
        self.hold = Hold::Sleep;
        self.d4_byte = 0x00;
        self.tx_driver = None;
    }
    /// Visible param rows: 6 regular (incl. Advanced header),
    /// 9 with the expert layer unlocked.
    fn row_count(unlocked: bool) -> usize {
        if unlocked { 9 } else { 6 }
    }
    fn adjust(&mut self, row: ParamRow, dir: i32, unlocked: bool) {
        if row.is_expert() && !unlocked {
            return;
        }
        match row {
            ParamRow::Precharge => {
                self.precharge = (self.precharge as i32 + dir * 5).clamp(15, 60) as u64
            }
            ParamRow::Passes => self.passes = (self.passes as i32 + dir).clamp(1, 5) as u32,
            ParamRow::HoldTime => {
                let i = HOLD_TIME_OPTS
                    .iter()
                    .position(|o| *o == self.hold_secs)
                    .unwrap_or(2) as i32;
                let n = HOLD_TIME_OPTS.len() as i32;
                self.hold_secs = HOLD_TIME_OPTS[(i + dir).rem_euclid(n) as usize];
            }
            ParamRow::PreFlush => self.pre_flush = !self.pre_flush,
            ParamRow::SaveLog => self.save_log = !self.save_log,
            ParamRow::Advanced => {} // lock toggle lives in the key handler
            ParamRow::HoldMode => self.hold = self.hold.cycle(dir),
            ParamRow::D4Byte => self.d4_byte = if self.d4_byte == 0x80 { 0x00 } else { 0x80 },
            ParamRow::TxDriver => {
                // unwrap_or(0): legacy D8/E0 (not in the list)
                // cycles from None instead of panicking.
                let i = TX_DRIVER_OPTS
                    .iter()
                    .position(|o| *o == self.tx_driver)
                    .unwrap_or(0) as i32;
                let n = TX_DRIVER_OPTS.len() as i32;
                self.tx_driver = TX_DRIVER_OPTS[(i + dir).rem_euclid(n) as usize];
            }
        }
    }
}

// ---------- filename display helpers ----------
/// Compress non-ASCII runs to [UTF#xxxx] so Chinese filenames stay
/// distinguishable in the ASCII dot-matrix UI.
fn sanitize_name(s: &str) -> String {
    let mut out = String::new();
    let mut run: Vec<char> = Vec::new();
    let flush = |run: &mut Vec<char>, out: &mut String| {
        if !run.is_empty() {
            let mut h: u32 = 0x811c_9dc5;
            for c in run.iter() {
                h ^= *c as u32;
                h = h.wrapping_mul(0x0100_0193);
            }
            out.push_str(&format!("[UTF#{:04x}]", h & 0xFFFF));
            run.clear();
        }
    };
    for c in s.chars() {
        if (' '..='~').contains(&c) {
            flush(&mut run, &mut out);
            out.push(c);
        } else {
            run.push(c);
        }
    }
    flush(&mut run, &mut out);
    out
}

/// Middle truncation preserving head, version tail and extension:
/// "mla-yige-yanshen-v0.6.2.png" -> "mla-yige\u{2026}v0.6.2.png".
fn middle_truncate(s: &str, n: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= n {
        return s.to_string();
    }
    if n < 8 {
        return chars[..n].iter().collect();
    }
    let tail = (n / 2).max(4);
    let head = n - tail - 1;
    let h: String = chars[..head].iter().collect();
    let t: String = chars[chars.len() - tail..].iter().collect();
    format!("{h}\u{2026}{t}")
}

fn truncate(s: &str, n: usize) -> String {
    middle_truncate(s, n)
}
/// End truncation for log lines (keep timestamp + start readable).
fn trunc_end(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        format!("{}\u{2026}", s.chars().take(n - 1).collect::<String>())
    }
}

// ---------- images ----------
#[derive(Clone)]
struct ImageChoice {
    label: String, // sanitized display name
    path: Option<String>,
    source: String, // short origin tag, e.g. "~/Pictures" / "SD"
    size: u64,
    date: String,
}
impl ImageChoice {
    fn builtin() -> Self {
        ImageChoice {
            label: "[built-in] Buzz card".into(),
            path: None,
            source: "built-in".into(),
            size: 0,
            date: String::new(),
        }
    }
    fn key(&self) -> String {
        self.path.clone().unwrap_or_else(|| "builtin".into())
    }
}

/// Short origin tag for the image list: [nova-img] / [Pictures] /
/// [USB] — no '~' (reserved-looking, collided with truncation).
fn source_tag(dir: &std::path::Path) -> String {
    let s = dir.to_string_lossy();
    if s.starts_with("/media") || s.starts_with("/mnt") {
        return "USB".into();
    }
    let base = dir.file_name().and_then(|n| n.to_str()).unwrap_or("/");
    match base {
        "nova-images" => "nova-img".into(),
        other => other.to_string(),
    }
}

/// Real directory for the detail line (row already shows the short
/// source tag, so repeating it there wastes the line): parent dir
/// with /home/<user> collapsed to ~, e.g. "~/nova-images".
/// Collapse /home/<user> to ~ for display only (actual paths on
/// disk unchanged): saves 7 chars on the narrow log screen so
/// "log saved: ~/nova-case-logs/..." does not wrap mid-word.
fn collapse_home(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("/home/") {
        if let Some(i) = rest.find('/') {
            return format!("~/{}", &rest[i + 1..]);
        }
        return "~".to_string();
    }
    path.to_string()
}

/// "log saved: <path>" display line: home folded to ~ and middle-
/// truncated to fit the 48-char log wrap width without breaking
/// mid-word (real filename carries a 10-digit unix stamp).
fn log_saved_line(path: &str) -> String {
    format!("log saved: {}", middle_truncate(&collapse_home(path), 35))
}

fn display_dir(path: &str) -> String {
    let dir = match path.rfind('/') {
        Some(0) => "/".to_string(),
        Some(i) => path[..i].to_string(),
        None => ".".to_string(),
    };
    collapse_home(&dir)
}

/// Elapsed seconds on nova-write's own log clock: last "[NN.NNNs]"
/// timestamp in the lines. The done summary uses this (not the GUI
/// wall clock, which keeps counting while the done screen sits) so
/// summary and final log line always agree.
fn log_elapsed_secs(lines: &[String]) -> Option<u64> {
    lines.iter().rev().find_map(|l| {
        let rest = l.strip_prefix('[')?;
        let end = rest.find(']')?;
        rest[..end].trim().trim_end_matches('s').parse::<f64>().ok().map(|v| v as u64)
    })
}

fn scan_images() -> Vec<ImageChoice> {
    let mut out = vec![ImageChoice::builtin()];
    let mut seen = std::collections::HashSet::new();
    for dir in config_image_dirs() {
        collect_images(std::path::Path::new(&dir), 1, &mut out, &mut seen);
    }
    out
}

fn collect_images(
    dir: &std::path::Path,
    depth: u32,
    out: &mut Vec<ImageChoice>,
    seen: &mut std::collections::HashSet<String>,
) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.starts_with('.') {
            continue; // skip hidden files/dirs
        }
        if p.is_dir() {
            if depth > 0 {
                collect_images(&p, depth - 1, out, seen);
            }
            continue;
        }
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if !matches!(ext.as_str(), "png" | "jpg" | "jpeg") {
            continue;
        }
        let full = p.to_string_lossy().to_string();
        if !seen.insert(full.clone()) {
            continue;
        }
        let meta = std::fs::metadata(&p).ok();
        let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
        let date = meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| date_ymd(d.as_secs() as i64))
            .unwrap_or_default();
        out.push(ImageChoice {
            label: if has_cjk() { name.to_string() } else { sanitize_name(name) },
            path: Some(full),
            source: source_tag(dir),
            size,
            date,
        });
        if out.len() >= 200 {
            return;
        }
    }
}

#[derive(Clone, Default, PartialEq, Debug)]
struct ImageStats {
    ratio: f64,
    vadj: f64,
    hadj: f64,
    peak_vadj: f64, // max 64-row mean of per-row vertical flips
    counts: [usize; 4], // black, white, yellow, red
    packets: usize,
}

/// Parse both nova-write's human `image:` line and its
/// `@EVT stats ratio=... vadj=...` line (ratios are percent units).
fn kv_value<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    // Match whole whitespace-delimited tokens only: `vadj=` must
    // never match the suffix of `peak_vadj=` regardless of order.
    text.split_whitespace().find_map(|tok| tok.strip_prefix(prefix))
}

fn parse_stats(text: &str) -> Option<ImageStats> {
    let num_prefix = |s: &str| -> Option<f64> {
        s.trim_start()
            .split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .next()?
            .parse::<f64>()
            .ok()
    };
    let ratio = if let Some(rest) = text.split("non-white ratio ").nth(1) {
        rest.split('%').next()?.trim().parse::<f64>().ok()? / 100.0
    } else {
        num_prefix(kv_value(text, "ratio=")?)? / 100.0
    };
    let grab_human = |key: &str| -> f64 {
        text.split(key)
            .nth(1)
            .and_then(|s| num_prefix(s))
            .unwrap_or(0.0)
    };
    let grab_pct = |human: &str, kv: &str| -> f64 {
        let v = match kv_value(text, kv) {
            Some(v) => num_prefix(v).unwrap_or(0.0),
            None => grab_human(human),
        };
        v / 100.0
    };
    let grab_count = |human: &str, kv: &str| -> usize {
        match kv_value(text, kv) {
            Some(v) => num_prefix(v).unwrap_or(0.0) as usize,
            None => grab_human(human) as usize,
        }
    };
    let packets = if let Some(v) = kv_value(text, "packets=") {
        num_prefix(v).unwrap_or(0.0) as usize
    } else {
        text.split(" bytes in ").nth(1)
            .and_then(|s| s.split(' ').next()).and_then(|s| s.parse().ok()).unwrap_or(0)
    };
    Some(ImageStats {
        ratio,
        vadj: grab_pct("vAdj ", "vadj="),
        hadj: grab_pct("hAdj ", "hadj="),
        peak_vadj: grab_pct("peakVAdj ", "peak_vadj="),
        counts: [
            grab_count("black ", "black="),
            grab_count("/ white ", "white="),
            grab_count("/ yellow ", "yellow="),
            grab_count("/ red ", "red="),
        ],
        packets,
    })
}

/// Unified supply-risk grading (v0.14.11 tightened, same thresholds
/// in nova-write ratio_warning and web.html riskLevel): OK peak<=14,
/// edge<=22, vAdj<=14; HIGH peak>20, edge>28 or vAdj>18. Non-white
/// ratio never warns.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Warn {
    level: u8, // 0 OK, 1 WARN (hint only), 2 HIGH (confirm)
}
fn warning_level(vadj: f64, hadj: f64, _peak_vadj: f64) -> Warn {
    const EPS: f64 = 1e-12;
    let edge = vadj + hadj;
    let level = if edge > 0.24 + EPS || vadj > 0.20 + EPS {
        2
    } else if edge > 0.16 + EPS || vadj > 0.14 + EPS {
        1
    } else {
        0
    };
    Warn { level }
}
fn precheck_chip_label(stats: &ImageStats, tag: &str) -> String {
    format!("e{:.0}% {}p {}", (stats.vadj + stats.hadj) * 100.0, stats.packets, tag)
}

fn preview_primary_label(stats: &ImageStats) -> String {
    format!("edge {:.1}% (v {:.1}%)", (stats.vadj + stats.hadj) * 100.0, stats.vadj * 100.0)
}

fn packet_grade(packets: usize) -> (&'static str, u16) {
    if packets > 300 {
        ("HIGH", RED)
    } else if packets > 220 {
        ("WARN", AMBER)
    } else {
        ("OK", GREEN)
    }
}
/// Confirm-banner colors: HIGH is red; WARN never opens the
/// confirm banner (level 1 is hint-only).
fn banner_colors(warn: Warn) -> (u16, u16) {
    if warn.level >= 2 { (RED, WHITE) } else { (AMBER, BLACK) }
}
/// S post-hoc save is idempotent: once saved (or save-log was ON
/// from the start, so nova-write already wrote the file) further
/// S presses must not write another copy.
fn s_save_allowed(log_saved: bool) -> bool {
    !log_saved
}
/// D3 transfer estimate: ~28 ms/packet measured on hardware.
fn packet_eta_secs(packets: usize) -> u64 {
    ((packets as f64 * 0.028).ceil() as u64).max(1)
}
/// Whole-write estimate: precharge + D3 + per-pass D4+hold, plus
/// the pre-flush white pass when on. D4 byte4=0x80 returns in
/// ~2.2 s then holds hold_secs; byte4=0x00 (default since
/// v0.14.8) blocks in the real power check -- 17 s warm photo,
/// 29.7 s cold daily card on 2027-01-01, estimate 22 s -- and
/// nova-write then holds only 5 s.
fn total_eta_secs(params: &Params, packets: usize) -> u64 {
    let per_pass = if params.d4_byte == 0x00 {
        22.0 + 5.0
    } else {
        2.2 + params.hold_secs as f64
    };
    let mut t = params.precharge as f64
        + packet_eta_secs(packets) as f64
        + per_pass * params.passes as f64;
    if params.pre_flush {
        t += packet_eta_secs(PRE_FLUSH_PACKETS) as f64 + per_pass;
    }
    t.round() as u64
}
/// Mini-log line: compress "[ 30.726s] msg" to "[30s] msg" and
/// tail-truncate — never wrap, so 3 rows are always 3 whole events
/// (no orphan continuation words like a lone "D3").
fn compact_log_line(line: &str, width_px: i32) -> String {
    let mut s = line.to_string();
    if let Some(rest) = line.strip_prefix('[') {
        if let Some(end) = rest.find(']') {
            let inner = rest[..end].trim().trim_end_matches('s');
            if let Ok(secs) = inner.parse::<f64>() {
                s = format!("[{}s]{}", secs as u64, &rest[end + 1..]);
            }
        }
    }
    fit_end(&s, width_px)
}

fn wrap_line(s: &str, width: usize) -> Vec<String> {
    if s.len() <= width {
        return vec![s.to_string()];
    }
    let mut out = Vec::new();
    let mut rest = s;
    while rest.len() > width {
        let mut cut = width;
        while cut > 0 && !rest.is_char_boundary(cut) {
            cut -= 1;
        }
        // prefer breaking at the last space (no orphan fragments)
        if let Some(sp) = rest[..cut].rfind(' ') {
            if sp > width / 2 {
                cut = sp;
            }
        }
        out.push(rest[..cut].to_string());
        rest = rest[cut..].trim_start_matches(' ');
    }
    if !rest.is_empty() {
        out.push(rest.to_string());
    }
    out
}

// ---------- @EVT structured events from nova-write --events ----------
#[derive(Clone, PartialEq, Debug)]
enum Evt {
    Phase { phase: String, cur: u64, tot: u64 },
    Scan { score: i32, rate: u32, peak: u32, gain: u32 },
    Aborted { phase: String },
}
fn parse_event(line: &str) -> Option<Evt> {
    let rest = line.strip_prefix("@EVT ")?;
    let get = |key: &str| -> Option<&str> {
        rest.split_whitespace().find_map(|kv| kv.strip_prefix(key).and_then(|v| v.strip_prefix('=')))
    };
    if rest.starts_with("scan ") {
        return Some(Evt::Scan {
            score: get("score")?.parse().ok()?,
            rate: get("rate")?.parse().ok()?,
            peak: get("peak")?.parse().ok()?,
            // gain= (AGC gain-reduction state) added by newer
            // nova-write; absent in old format -> 0, never fatal.
            gain: get("gain").map(parse_gain_value).unwrap_or(0),
        });
    }
    let phase = get("phase")?.to_string();
    if phase == "aborted" {
        return Some(Evt::Aborted { phase: get("at").unwrap_or("").to_string() });
    }
    Some(Evt::Phase {
        phase,
        cur: get("cur").and_then(|v| v.parse().ok()).unwrap_or(0),
        tot: get("tot").and_then(|v| v.parse().ok()).unwrap_or(0),
    })
}

/// AGC gain value as emitted by nova-write: decimal in @EVT,
/// 0x-prefixed hex in the legacy status line. Garbage -> 0
/// (treated as "no AGC reduction reported").
fn parse_gain_value(v: &str) -> u32 {
    let v = v.trim();
    if let Some(hex) = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16).unwrap_or(0)
    } else {
        v.parse().unwrap_or(0)
    }
}
/// gain=0xNN field of a legacy scan status line (0 if absent).
fn parse_scan_gain(line: &str) -> u32 {
    line.split_whitespace()
        .find_map(|kv| kv.strip_prefix("gain="))
        .map(parse_gain_value)
        .unwrap_or(0)
}

/// Parse (rate%, score, peak-str) from a legacy scan status line
/// (fallback if the bundled nova-write predates --events).
fn parse_scan_line(line: &str) -> Option<(u32, Option<u8>, String)> {
    let t = line.trim();
    if !t.contains('%') || !t.contains("/26") {
        return None;
    }
    let rate: u32 = t.split('%').next()?.trim().parse().ok()?;
    let score = t
        .split("/26")
        .next()
        .and_then(|s| s.split_whitespace().last())
        .and_then(|s| s.parse::<u8>().ok());
    let peak = t
        .split("peak")
        .nth(1)
        .map(|s| format!("peak{}", s.split("aux=").next().unwrap_or(s).trim_end()))
        .unwrap_or_default();
    Some((rate, score, peak))
}

// ---------- nova-write subprocess ----------
fn nova_write_bin() -> String {
    if let Ok(p) = std::env::var("NOVA_WRITE_BIN") {
        return p;
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let plain = dir.join("nova-write");
            if plain.exists() {
                return plain.to_string_lossy().to_string();
            }
            // Versioned siblings nova-write-vX.Y.Z: pick the
            // highest version so new bundles need no code change
            // (the old hardcoded list missed v0.6.9, Neno review).
            let mut best: Option<(Vec<u64>, std::path::PathBuf)> = None;
            if let Ok(rd) = std::fs::read_dir(dir) {
                for e in rd.flatten() {
                    let name = e.file_name().to_string_lossy().to_string();
                    let Some(ver) = name.strip_prefix("nova-write-v") else { continue };
                    let parts: Option<Vec<u64>> =
                        ver.split('.').map(|x| x.parse().ok()).collect();
                    if let Some(parts) = parts {
                        if best.as_ref().map(|(b, _)| &parts > b).unwrap_or(true) {
                            best = Some((parts, e.path()));
                        }
                    }
                }
            }
            if let Some((_, path)) = best {
                return path.to_string_lossy().to_string();
            }
        }
    }
    "nova-write".into()
}

/// Log file path when save-log is on; the GUI chowns it back to the
/// home owner afterwards if it had to run as root (wrapper fallback).
fn make_log_path(params: &Params, tag: &str) -> Option<String> {
    if !params.save_log {
        return None;
    }
    let dir = format!("{}/nova-case-logs", home_dir());
    let _ = std::fs::create_dir_all(&dir);
    let unix = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    Some(format!("{dir}/nova-case-{tag}-{unix}.log"))
}
fn log_args(path: &Option<String>) -> Vec<String> {
    vec![
        "--log".into(),
        path.clone().unwrap_or_else(|| "/dev/null".into()),
    ]
}
fn chown_to_home_owner(path: &str) {
    unsafe {
        if libc::geteuid() != 0 {
            return;
        }
    }
    use std::os::unix::fs::MetadataExt;
    if let Ok(m) = std::fs::metadata(home_dir()) {
        if let Ok(c) = std::ffi::CString::new(path) {
            unsafe {
                libc::chown(c.as_ptr(), m.uid(), m.gid());
            }
        }
        let dir = format!("{}/nova-case-logs", home_dir());
        if let Ok(c) = std::ffi::CString::new(dir) {
            unsafe {
                libc::chown(c.as_ptr(), m.uid(), m.gid());
            }
        }
    }
}

/// Spawn nova-write, streaming output lines (split on \n and \r).
fn spawn_nova(args: &[String]) -> std::io::Result<(Child, Receiver<String>)> {
    let mut child = Command::new(nova_write_bin())
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let (tx, rx) = channel();
    if let Some(mut out) = child.stdout.take() {
        let tx2 = tx.clone();
        std::thread::spawn(move || {
            let mut buf = [0u8; 512];
            let mut cur: Vec<u8> = Vec::new();
            loop {
                match out.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        for &b in &buf[..n] {
                            if b == b'\n' || b == b'\r' {
                                if !cur.is_empty() {
                                    let _ = tx2.send(String::from_utf8_lossy(&cur).to_string());
                                    cur.clear();
                                }
                            } else {
                                cur.push(b);
                            }
                        }
                    }
                }
            }
            if !cur.is_empty() {
                let _ = tx2.send(String::from_utf8_lossy(&cur).to_string());
            }
        });
    }
    if let Some(mut err) = child.stderr.take() {
        std::thread::spawn(move || {
            let mut buf = [0u8; 512];
            let mut cur: Vec<u8> = Vec::new();
            loop {
                match err.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        for &b in &buf[..n] {
                            if b == b'\n' || b == b'\r' {
                                if !cur.is_empty() {
                                    let _ = tx.send(format!("[err] {}", String::from_utf8_lossy(&cur)));
                                    cur.clear();
                                }
                            } else {
                                cur.push(b);
                            }
                        }
                    }
                }
            }
        });
    }
    Ok((child, rx))
}

fn write_args(params: &Params, image: &ImageChoice, log_path: &Option<String>) -> Vec<String> {
    let mut a = vec![
        "--write-test".to_string(),
        "--events".into(),
        "--precharge-seconds".into(),
        params.precharge.to_string(),
        "--hold".into(),
        params.hold.arg().into(),
        "--hold-seconds".into(),
        params.hold_secs.to_string(),
        "--passes".into(),
        params.passes.to_string(),
        "--d4-byte".into(),
        format!("{:02X}", params.d4_byte),
    ];
    if params.pre_flush {
        a.push("--pre-flush".into());
    }
    if let Some(v) = params.tx_driver {
        a.push("--tx-driver".into());
        a.push(format!("{v:02X}"));
    }
    if let Some(p) = &image.path {
        a.push("--image".into());
        a.push(p.clone());
    }
    if use_nearest(image) {
        a.push("--nearest".into());
    }
    a.extend(log_args(log_path));
    a
}

/// Convert + preview via nova-write (no hardware), parse stats.
/// Largest (w,h) with src aspect fitting box — preview must never
/// stretch 552x768 (0.719) into a squarer rect.
fn letterbox_fit(sw: usize, sh: usize, bw: usize, bh: usize) -> (usize, usize) {
    let scale = (bw as f64 / sw as f64).min(bh as f64 / sh as f64);
    (
        ((sw as f64 * scale).round() as usize).clamp(1, bw),
        ((sh as f64 * scale).round() as usize).clamp(1, bh),
    )
}
const PREVIEW_BOX: (usize, usize) = (110, 106);
/// Full-res dithered pixels kept for the zoom viewer (552x768 u16,
/// ~0.85MB) so zooming shows exactly what will be written.
struct PreviewData {
    stats: ImageStats,
    thumb: Vec<u16>,
    full: Vec<u16>,
    fw: usize,
    fh: usize,
}
/// Preview conversion args: same --nearest decision as write_args,
/// so the preview PNG (and its D3 stats) is the exact frame that
/// will be written, not an Atkinson approximation of it.
fn preview_args(image: &ImageChoice, preview_path: &str) -> Vec<String> {
    let mut args: Vec<String> = vec![];
    if let Some(p) = &image.path {
        args.push("--image".into());
        args.push(p.clone());
    }
    if use_nearest(image) {
        args.push("--nearest".into());
    }
    args.push("--preview".into());
    args.push(preview_path.to_string());
    args.push("--log".into());
    args.push("/dev/null".into());
    args
}
fn preview_temp_path() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("nova-case-preview-{}.png", std::process::id()))
}
fn make_preview(image: &ImageChoice) -> Result<PreviewData, String> {
    let preview_path = preview_temp_path();
    let result = make_preview_inner(image, &preview_path);
    // PID-scoped temp PNG is read fully inside; never leave it behind.
    let _ = std::fs::remove_file(&preview_path);
    result
}
fn make_preview_inner(
    image: &ImageChoice,
    preview_path: &std::path::Path,
) -> Result<PreviewData, String> {
    let args = preview_args(image, &preview_path.to_string_lossy());
    let out = Command::new(nova_write_bin())
        .args(&args)
        .output()
        .map_err(|e| format!("cannot run nova-write: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let stats = parse_stats(&text)
        .ok_or_else(|| text.lines().last().unwrap_or("preview failed").to_string())?;
    let img = image::open(preview_path)
        .map_err(|e| format!("preview png: {e}"))?
        .to_rgb8();
    let (pw, ph) = letterbox_fit(
        img.width() as usize,
        img.height() as usize,
        PREVIEW_BOX.0,
        PREVIEW_BOX.1,
    );
    let (fw, fh) = (img.width() as usize, img.height() as usize);
    let mut full = vec![WHITE; fw * fh];
    for y in 0..fh {
        for x in 0..fw {
            let p = img.get_pixel(x as u32, y as u32);
            full[y * fw + x] = rgb565(p[0], p[1], p[2]);
        }
    }
    let mut pixels = vec![WHITE; pw * ph];
    for y in 0..ph {
        for x in 0..pw {
            pixels[y * pw + x] = full[(y * fh / ph) * fw + x * fw / pw];
        }
    }
    Ok(PreviewData { stats, thumb: pixels, full, fw, fh })
}


// ---------- zoom viewer (Preview > V) ----------
// Shows the converted four-color full-res image (Atkinson, or
// nearest for the daily card — what will actually be written),
// not the original photo. Viewport is the full
// 320x146 area above the bottom bar; rendering is nearest-neighbor
// sampling of the visible window only (~47k px), so panning stays
// fluid on the Pi Zero without pre-rendered scale pyramids.
const ZOOM_VIEW_H: i32 = BOT_Y; // image area height above bottom bar
const ZOOM_STEPS: [f64; 7] = [1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0]; // x fit

#[derive(Clone, Copy)]
struct ZoomView {
    rot: u8,       // 0..3, quarter turns clockwise
    step: usize,   // index into ZOOM_STEPS
    cx: f64,       // viewport center, rotated-image coords
    cy: f64,
}
impl ZoomView {
    fn new() -> Self {
        ZoomView { rot: 0, step: 0, cx: 0.0, cy: 0.0 }
    }
    fn reset(&mut self, fw: usize, fh: usize) {
        *self = ZoomView::new();
        let (rw, rh) = self.dims(fw, fh);
        self.cx = rw as f64 / 2.0;
        self.cy = rh as f64 / 2.0;
    }
    fn dims(&self, fw: usize, fh: usize) -> (usize, usize) {
        if self.rot % 2 == 1 { (fh, fw) } else { (fw, fh) }
    }
    fn fit_scale(&self, fw: usize, fh: usize) -> f64 {
        let (rw, rh) = self.dims(fw, fh);
        (W as f64 / rw as f64).min(ZOOM_VIEW_H as f64 / rh as f64)
    }
    fn scale(&self, fw: usize, fh: usize) -> f64 {
        self.fit_scale(fw, fh) * ZOOM_STEPS[self.step]
    }
    /// Clamp center so the viewport never shows past the image edge
    /// (when the image is smaller than the viewport on an axis, the
    /// center is pinned to the image center on that axis).
    fn clamp(&mut self, fw: usize, fh: usize) {
        let (rw, rh) = self.dims(fw, fh);
        let sc = self.scale(fw, fh);
        let hvx = W as f64 / 2.0 / sc;
        let hvy = ZOOM_VIEW_H as f64 / 2.0 / sc;
        self.cx = if hvx * 2.0 >= rw as f64 {
            rw as f64 / 2.0
        } else {
            self.cx.clamp(hvx, rw as f64 - hvx)
        };
        self.cy = if hvy * 2.0 >= rh as f64 {
            rh as f64 / 2.0
        } else {
            self.cy.clamp(hvy, rh as f64 - hvy)
        };
    }
    fn zoom_by(&mut self, d: i32, fw: usize, fh: usize) {
        // Anchor = current viewport center: cx/cy unchanged, only
        // the scale changes, then re-clamp.
        self.step = (self.step as i32 + d).clamp(0, ZOOM_STEPS.len() as i32 - 1) as usize;
        self.clamp(fw, fh);
    }
    fn rotate(&mut self, fw: usize, fh: usize) {
        // 90deg clockwise: center (cx,cy) in old rotated dims
        // (rw,rh) maps to (rh-cy, cx) in the new dims.
        let (_rw, rh) = self.dims(fw, fh);
        let (ncx, ncy) = (rh as f64 - self.cy, self.cx);
        self.rot = (self.rot + 1) % 4;
        self.cx = ncx;
        self.cy = ncy;
        self.clamp(fw, fh);
    }
    fn pan(&mut self, dx: i32, dy: i32, fw: usize, fh: usize) {
        // ~28 screen px per press at any zoom level.
        let step = 28.0 / self.scale(fw, fh);
        self.cx += dx as f64 * step;
        self.cy += dy as f64 * step;
        self.clamp(fw, fh);
    }
    /// Rotated-image coords -> source coords.
    fn unrotate(&self, rx: i32, ry: i32, fw: usize, fh: usize) -> (i32, i32) {
        match self.rot {
            0 => (rx, ry),
            1 => (ry, fh as i32 - 1 - rx),
            2 => (fw as i32 - 1 - rx, fh as i32 - 1 - ry),
            _ => (fw as i32 - 1 - ry, rx),
        }
    }
}

fn draw_zoom(fb: &mut Fb, app: &App) {
    fb.clear(BG);
    let Some(pd) = &app.preview else {
        fb.text(12, 50, "no preview", RED);
        bottombar(fb, &[("Esc", "Back")]);
        return;
    };
    let z = &app.zoom;
    let sc = z.scale(pd.fw, pd.fh);
    // Top-left of viewport in rotated-image coords.
    let x0 = z.cx - W as f64 / 2.0 / sc;
    let y0 = z.cy - ZOOM_VIEW_H as f64 / 2.0 / sc;
    for sy in 0..ZOOM_VIEW_H {
        let ry = (y0 + (sy as f64 + 0.5) / sc).floor() as i32;
        for sx in 0..W as i32 {
            let rx = (x0 + (sx as f64 + 0.5) / sc).floor() as i32;
            let (px, py) = z.unrotate(rx, ry, pd.fw, pd.fh);
            if px >= 0 && py >= 0 && (px as usize) < pd.fw && (py as usize) < pd.fh {
                fb.px(sx, sy, pd.full[py as usize * pd.fw + px as usize]);
            }
        }
    }
    // Status pill top-right: zoom % of source + rotation.
    let label = format!("{:.0}%  {}deg", sc * 100.0, z.rot as u32 * 90);
    let bw = text_w(&label, true) + 10;
    fb.round_rect(W as i32 - bw - 4, 4, bw, 15, 4, TOPBAR_BG);
    fb.round_frame(W as i32 - bw - 4, 4, bw, 15, 4, CARD_BORDER);
    fb.text_bold(W as i32 - bw + 1, 6, &label, ACCENT);
    bottombar(
        fb,
        &[("FXZC", "Pan"), ("I/O", "Zoom"), ("R", "Rotate"), ("Esc", "Back")],
    );
}

// ---------- screens (zerocell visual language) ----------
const TOP_H: i32 = 22;
const BOT_Y: i32 = 148;
const CARD_Y: i32 = 27;
const CARD_H: i32 = 116; // bottom = 143, >=5px content padding kept

/// Measure at body size in the weight actually drawn. (Was: always
/// bold, so regular-weight segments were over-measured and joined
/// lines drifted right / right-aligned text sat too far left.)
fn text_w(s: &str, bold: bool) -> i32 {
    measure(s, bold)
}
/// Cumulative x offsets for the Preview D3 line segments
/// ("D3 " regular, "103p" bold, tail regular, grade bold).
fn d3_line_offsets(head_w: i32, pkt_w: i32, tail_w: i32) -> (i32, i32, i32) {
    (head_w, head_w + pkt_w, head_w + pkt_w + tail_w)
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum NfcStatus {
    Ready,
    NoSpi,
    RfOn,
}
/// Live topbar status: any cap node missing/no-access -> !CAP, RF on
/// during scan/write -> RF ON, otherwise ready NFC. Demo override:
/// NOVA_SPI_STATE=missing|noaccess|ready.
fn nfc_status(rf_on: bool) -> NfcStatus {
    match std::env::var("NOVA_SPI_STATE").ok().as_deref() {
        Some("missing") | Some("noaccess") => return NfcStatus::NoSpi,
        Some("ready") => return if rf_on { NfcStatus::RfOn } else { NfcStatus::Ready },
        _ => {}
    }
    if std::env::var_os("NOVA_FB").is_some() {
        return if rf_on { NfcStatus::RfOn } else { NfcStatus::Ready };
    }
    // RF on means cap_gate already passed and nova-write is running:
    // short-circuit instead of open()ing the three cap nodes on
    // every redraw (~20/s during write/scan polling).
    if rf_on {
        return NfcStatus::RfOn;
    }
    // Non-RF: cache the precheck for 2 s (topbar redraws often).
    static CACHE: Mutex<Option<(Instant, NfcStatus)>> = Mutex::new(None);
    if let Ok(g) = CACHE.lock() {
        if let Some((t, s)) = *g {
            if t.elapsed() < Duration::from_secs(2) {
                return s;
            }
        }
    }
    // Same node list as cap_precheck: spidev + gpiochip0 + ext_5v_out.
    let s = match cap_precheck() {
        CapCheck::Ok => NfcStatus::Ready,
        _ => NfcStatus::NoSpi,
    };
    if let Ok(mut g) = CACHE.lock() {
        *g = Some((Instant::now(), s));
    }
    s
}

/// Breadcrumb topbar (not fake tabs): HOME / IMAGE > PREVIEW / ...
/// plus amber !LAB badge when expert params deviate, live NFC/RF/!SPI
/// badge and clock.
fn topbar(fb: &mut Fb, crumb: &str, lab: bool) {
    topbar_rf(fb, crumb, lab, false);
}
fn topbar_rf(fb: &mut Fb, crumb: &str, lab: bool, rf_on: bool) {
    fb.clear(BG);
    fb.rect(0, 0, W as i32, TOP_H, TOPBAR_BG);
    fb.rect(0, TOP_H, W as i32, 1, DIVIDER);
    fb.text_bold(6, 5, crumb, ACCENT);
    let clk = clock_hhmm();
    let clk_x = W as i32 - text_w(&clk, true) - 6;
    fb.text_bold(clk_x, 5, &clk, TEXT_PRI);
    let mut rx = clk_x - 8;
    match nfc_status(rf_on) {
        NfcStatus::Ready => {
            rx -= text_w("NFC", true);
            fb.text_bold(rx, 5, "NFC", ACCENT);
        }
        NfcStatus::RfOn => {
            let bw = text_w("RF ON", true) + 8;
            rx -= bw;
            fb.round_rect(rx, 3, bw, 16, 4, ACCENT);
            fb.text_bold(rx + 4, 5, "RF ON", ACCENT_DARK);
        }
        NfcStatus::NoSpi => {
            let bw = text_w("!CAP", true) + 8;
            rx -= bw;
            fb.round_rect(rx, 3, bw, 16, 4, RED);
            fb.text_bold(rx + 4, 5, "!CAP", WHITE);
        }
    }
    if lab {
        let label = "!LAB";
        let bw = text_w(label, true) + 8;
        rx -= bw + 6;
        fb.round_rect(rx, 3, bw, 16, 4, AMBER);
        fb.text_bold(rx + 4, 5, label, BLACK);
    }
}

fn bottombar(fb: &mut Fb, chips: &[(&str, &str)]) {
    bottombar_dim(fb, chips, false);
}
fn bottombar_dim(fb: &mut Fb, chips: &[(&str, &str)], dim_first: bool) {
    fb.rect(0, BOT_Y, W as i32, H as i32 - BOT_Y, BAR_BG);
    fb.rect(0, BOT_Y, W as i32, 1, DIVIDER);
    let mut x = 4;
    for (i, (key, label)) in chips.iter().enumerate() {
        let dim = dim_first && i == 0;
        let kw = text_w(key, true) + 8;
        if x + kw + 3 + text_w(label, false) > W as i32 - 2 {
            break;
        }
        fb.round_rect(x, BOT_Y + 4, kw, 14, 3, if dim { CARD_BG } else { CARD_SEL });
        if dim {
            fb.text(x + 4, BOT_Y + 5, key, TEXT_DIM);
        } else {
            fb.text_bold(x + 4, BOT_Y + 5, key, ACCENT);
        }
        x += kw + 3;
        fb.text(x, BOT_Y + 5, label, if dim { TEXT_DIM } else { TEXT_SEC });
        x += text_w(label, false) + 8;
    }
}

fn card(fb: &mut Fb, x: i32, y: i32, w: i32, h: i32, selected: bool) {
    fb.round_rect(x, y, w, h, 6, if selected { CARD_SEL } else { CARD_BG });
    fb.round_frame(x, y, w, h, 6, if selected { ACCENT } else { CARD_BORDER });
}
fn section(fb: &mut Fb, x: i32, y: i32, s: &str) {
    fb.text(x, y, s, TEXT_DIM);
}
fn chip(fb: &mut Fb, x: i32, y: i32, s: &str, col: u16) -> i32 {
    let w = text_w(s, false) + 10;
    fb.round_frame(x, y, w, 15, 4, col);
    fb.text(x + 5, y + 2, s, col);
    w
}

/// Params row pitch / first-row y. Unlocked 9 rows at pitch 12
/// from y0=31: last row y=127, selection rect 125..139, inside
/// the card (27..143) and clear of the bottom bar (148). The
/// old y0=40 put the 9th rect at 134..148, over the card edge.
/// Locked 6 rows keep the roomier pitch (no section header is
/// drawn when unlocked, so y0=31 does not collide).
fn params_layout(rows: usize) -> (i32, i32) {
    if rows > 6 { (12, 31) } else { (13, 46) }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Screen {
    Home,
    Images,
    Preview,
    Zoom,
    Params,
}

struct App {
    params: Params,
    images: Vec<ImageChoice>,
    img_sel: usize,
    menu_sel: usize,
    param_sel: usize,
    advanced_unlocked: bool,
    advanced_confirm: bool,
    preview: Option<PreviewData>,
    /// Screen Preview was entered from; Esc returns there.
    preview_from: Screen,
    zoom: ZoomView,
    preview_key: String,
    preview_err: Option<String>,
    confirm_stage: u8,
    scanning: bool,
    scan_rx: Option<Receiver<Vec<ImageChoice>>>,
}
impl App {
    fn cur_image(&self) -> &ImageChoice {
        &self.images[self.img_sel.min(self.images.len() - 1)]
    }
    fn start_image_scan(&mut self) {
        if self.scanning {
            return;
        }
        self.scanning = true;
        let (tx, rx) = channel();
        self.scan_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(scan_images());
        });
    }
    fn poll_image_scan(&mut self) -> bool {
        if let Some(rx) = &self.scan_rx {
            if let Ok(imgs) = rx.try_recv() {
                let cur_key = self.cur_image().key();
                self.images = imgs;
                self.img_sel = self
                    .images
                    .iter()
                    .position(|i| i.key() == cur_key)
                    .unwrap_or(0);
                self.scanning = false;
                self.scan_rx = None;
                return true;
            }
        }
        false
    }
    fn precheck_summary(&self) -> Option<String> {
        if self.preview_key == self.cur_image().key() {
            if let Some(pd) = &self.preview {
                let stats = &pd.stats;
                let w = warning_level(stats.vadj, stats.hadj, stats.peak_vadj);
                let tag = match w.level {
                    2 => "HIGH",
                    1 => "WARN",
                    _ => "OK",
                };
                return Some(precheck_chip_label(stats, tag));
            }
        }
        None
    }

    fn draw_home(&self, fb: &mut Fb) {
        topbar(fb, "HOME", self.params.is_lab());
        card(fb, 5, CARD_Y, 188, CARD_H, false);
        section(fb, 12, 32, "NOVA CASE");
        let items = [
            "Write image".to_string(),
            "Scan coupling".to_string(),
            "Daily card".to_string(),
            "Web upload".to_string(),
            format!("Image: {}", fit_middle(&self.cur_image().label, 142)),
            "Write params".to_string(),
            "Quit".to_string(),
        ];
        // 7 rows at 13px pitch (Save log lives in Params + L key):
        // last row y=124, selection rect ends 135, card bottom 143.
        for (i, it) in items.iter().enumerate() {
            let y = 46 + i as i32 * 13;
            if i == self.menu_sel {
                fb.round_rect(9, y - 2, 180, 13, 4, CARD_SEL);
                fb.round_frame(9, y - 2, 180, 13, 4, ACCENT);
                fb.text_bold(14, y, it, TEXT_PRI);
            } else {
                fb.text(14, y, it, TEXT_SEC);
            }
        }
        // right status card; last text row ends 131, card bottom 143
        card(fb, 198, CARD_Y, 117, CARD_H, false);
        section(fb, 205, 32, "RECIPE");
        let p = &self.params;
        fb.text(205, 47, &format!("pre {}s", p.precharge), TEXT_PRI);
        fb.text(205, 61, &format!("pass {} d4 {:02X}", p.passes, p.d4_byte), TEXT_PRI);
        let hold_col = if p.hold == Hold::Sleep { ACCENT } else { RED };
        chip(fb, 205, 76, &format!("hold {} {}s", p.hold.arg(), p.hold_secs), hold_col);
        match self.precheck_summary() {
            Some(s) => {
                let col = if s.contains("HIGH") {
                    RED
                } else if s.contains("WARN") {
                    AMBER
                } else {
                    GREEN
                };
                chip(fb, 205, 95, &fit_end(&s, 94), col);
            }
            None => {
                chip(fb, 205, 95, "precheck --", TEXT_DIM);
            }
        }
        fb.text(205, 119, &fit_end(&self.cur_image().label, 102), TEXT_DIM);
        bottombar(fb, &[("F/X", "Move"), ("Enter", "Open"), ("U", "Web"), ("D", "Daily")]);
    }

    fn draw_images(&self, fb: &mut Fb) {
        topbar(fb, "IMAGE", self.params.is_lab());
        card(fb, 5, CARD_Y, 310, CARD_H, false);
        section(
            fb,
            12,
            32,
            &format!(
                "SELECT IMAGE  {}/{}{}",
                self.img_sel + 1,
                self.images.len(),
                if self.scanning { "  Scanning..." } else { "" }
            ),
        );
        let page = 6usize;
        let start = (self.img_sel / page) * page;
        for (row, idx) in (start..(start + page).min(self.images.len())).enumerate() {
            let y = 46 + row as i32 * 13;
            let img = &self.images[idx];
            if idx == self.img_sel {
                fb.round_rect(9, y - 2, 296, 14, 4, CARD_SEL);
                fb.round_frame(9, y - 2, 296, 14, 4, ACCENT);
                fb.text_bold(14, y, &fit_middle(&img.label, 196), TEXT_PRI);
            } else {
                fb.text(14, y, &fit_middle(&img.label, 196), TEXT_SEC);
            }
            let tag = format!("[{}]", trunc_end(&img.source, 10));
            fb.text(302 - text_w(&tag, false), y, &tag, TEXT_DIM);
        }
        // 2px scrollbar
        let total = self.images.len().max(1);
        let track_y = 45;
        let track_h = 84;
        fb.rect(309, track_y, 2, track_h, DIVIDER);
        let thumb_h = (track_h * page as i32 / total as i32).clamp(8, track_h);
        let thumb_y = track_y + (track_h - thumb_h) * self.img_sel as i32 / total.max(1) as i32;
        fb.rect(309, thumb_y, 2, thumb_h, ACCENT);
        // detail line: size + date of selected
        let img = self.cur_image();
        let detail = if img.path.is_none() {
            "built-in card, settled recipe".to_string()
        } else {
            format!("{} KB  {}  {}", img.size / 1024, img.date, display_dir(img.path.as_deref().unwrap_or("")))
        };
        fb.text(12, 128, &fit_middle(&detail, 296), TEXT_DIM);
        bottombar(fb, &[("F/X", "Move"), ("Enter", "View"), ("R", "Scan"), ("Esc", "Back")]);
    }

    fn draw_preview(&self, fb: &mut Fb) {
        topbar(fb, "IMAGE > PREVIEW", self.params.is_lab());
        if let Some(e) = &self.preview_err {
            card(fb, 5, CARD_Y, 310, CARD_H, false);
            section(fb, 12, 32, "PREVIEW FAILED");
            for (i, l) in wrap_line(e, 48).iter().take(6).enumerate() {
                fb.text(12, 50 + i as i32 * 13, l, RED);
            }
            bottombar(fb, &[("Esc", "Back")]);
            return;
        }
        let Some(pd) = &self.preview else {
            card(fb, 5, CARD_Y, 310, CARD_H, false);
            fb.text(12, 50, "converting...", TEXT_PRI);
            bottombar(fb, &[("...", "Wait")]);
            return;
        };
        card(fb, 5, CARD_Y, 118, CARD_H, true);
        // Letterboxed 1:1 (pixels already fitted to PREVIEW_BOX at
        // true 552:768 aspect), centered in the card.
        let (pw, ph) = letterbox_fit(552, 768, PREVIEW_BOX.0, PREVIEW_BOX.1);
        let ox = 9 + (PREVIEW_BOX.0 - pw) as i32 / 2;
        let oy = 32 + (PREVIEW_BOX.1 - ph) as i32 / 2;
        for y in 0..ph {
            for x in 0..pw {
                if let Some(&c) = pd.thumb.get(y * pw + x) {
                    fb.px(ox + x as i32, oy + y as i32, c);
                }
            }
        }
        card(fb, 128, CARD_Y, 187, CARD_H, false);
        section(
            fb,
            135,
            32,
            if use_nearest(self.cur_image()) {
                "NEAREST"
            } else {
                "DITHERED"
            },
        );
        fb.text(135, 45, &fit_middle(&self.cur_image().label, 173), TEXT_PRI);
        let warn = warning_level(pd.stats.vadj, pd.stats.hadj, pd.stats.peak_vadj);
        let (msg, col) = match warn.level {
            2 => ("HIGH", RED),
            1 => ("WARN", AMBER),
            _ => ("OK", GREEN),
        };
        // Main line: vertical rate plus 64-row local peak. Status
        // sits in the header row so this line never collides with
        // a badge at 173 px card width.
        fb.text(310 - text_w(msg, false), 32, msg, col);
        let vadj_txt = preview_primary_label(&pd.stats);
        fb.text_bold(135, 59, &fit_middle(&vadj_txt, 173), col);
        // four-color proportion bar (4px) + percent with color dots
        let total: usize = pd.stats.counts.iter().sum::<usize>().max(1);
        let cols = [BLACK, WHITE, YELLOW, RED];
        let names = ["K", "W", "Y", "R"];
        let mut bx = 135;
        for (i, &c) in pd.stats.counts.iter().enumerate() {
            let bw = (173 * c / total) as i32;
            if bw > 0 {
                fb.rect(bx, 76, bw, 4, cols[i]);
                bx += bw;
            }
        }
        fb.round_frame(135, 76, 173, 4, 1, SWATCH_BORDER);
        for i in 0..4 {
            let x = 135 + (i % 2) as i32 * 88;
            let y = 85 + (i / 2) as i32 * 14;
            fb.rect(x, y + 2, 7, 7, cols[i]);
            fb.round_frame(x, y + 2, 7, 7, 1, SWATCH_BORDER);
            let pct = pd.stats.counts[i] as f64 * 100.0 / total as f64;
            fb.text(x + 11, y, &format!("{} {:.1}%", names[i], pct), TEXT_SEC);
        }
        let (grade, gcol) = packet_grade(pd.stats.packets);
        // D3 time alone misreads as whole-write time; show total too.
        // Grade always shown (red/grey states used to drop it for
        // width) and the packet count itself is colored by grade, so
        // a grey-bg blow-up reads as packet count, not coverage.
        let d3_tail = format!(
            " (~{}s) ~{}s ",
            packet_eta_secs(pd.stats.packets),
            total_eta_secs(&self.params, pd.stats.packets)
        );
        let pkt = format!("{}p", pd.stats.packets);
        let (o1, o2, o3) = d3_line_offsets(
            text_w("D3 ", false),
            text_w(&pkt, true),
            text_w(&d3_tail, false),
        );
        fb.text(135, 115, "D3 ", TEXT_SEC);
        fb.text_bold(135 + o1, 115, &pkt, gcol);
        fb.text(135 + o2, 115, &d3_tail, TEXT_SEC);
        fb.text_bold(135 + o3, 115, grade, gcol);
        if self.confirm_stage > 0 {
            // Severity: HIGH (level 2) red. 1px dark separator on
            // top so the banner does not sit on the card borders.
            let (bg, fg) = banner_colors(warn);
            fb.rect(5, 127, 310, 1, BG);
            fb.round_rect(5, 128, 310, 15, 4, bg);
            fb.text_bold(12, 130, "Press Y again to write anyway, Esc cancel", fg);
        }
        let is_daily = is_daily_path(self.cur_image().path.as_deref());
        // Daily adds an R Re-dl chip; shorten Write to "Y" there so
        // Esc Back still fits the 320px bottom bar (Enter also works).
        let mut chips: Vec<(&str, &str)> = vec![if warn.level >= 2 {
            ("Y", "Write(confirm)")
        } else if is_daily {
            ("Y", "Write")
        } else {
            ("Enter/Y", "Write")
        }];
        chips.push(("V", "Zoom"));
        if is_daily {
            chips.push(("R", "Re-dl"));
            // No Scan chip for daily: five chips overflow 320px and
            // Esc Back would be clipped (S still works, unlabelled).
        } else {
            chips.push(("S", "Scan"));
        }
        chips.push(("Esc", "Back"));
        bottombar(fb, &chips);
    }

    fn draw_params(&self, fb: &mut Fb) {
        topbar(fb, "PARAMS", self.params.is_lab());
        card(fb, 5, CARD_Y, 310, CARD_H, false);
        if !self.advanced_unlocked {
            section(fb, 12, 32, "WRITE PARAMS");
        }
        let p = &self.params;
        let d = Params::default();
        // (label, value, bad, non_default)
        let mut rows: Vec<(String, String, bool, bool)> = vec![
            ("Precharge".into(), format!("{} s", p.precharge), false, p.precharge != d.precharge),
            ("Passes".into(), format!("{}", p.passes), false, p.passes != d.passes),
            (
                "Hold time".into(),
                format!("{} s", p.hold_secs),
                false,
                p.hold_secs != d.hold_secs,
            ),
            (
                "Pre-flush".into(),
                if p.pre_flush { "ON (white first)".into() } else { "OFF".into() },
                false,
                p.pre_flush != d.pre_flush,
            ),
            (
                "Save log".into(),
                if p.save_log { "ON (file)".into() } else { "OFF (screen)".into() },
                false,
                p.save_log != d.save_log,
            ),
            (
                "Advanced".into(),
                if self.advanced_unlocked {
                    "[Unlocked]".into()
                } else if self.advanced_confirm {
                    "Enter again to unlock".into()
                } else {
                    "[Locked]".into()
                },
                false,
                p.is_lab(),
            ),
        ];
        if self.advanced_unlocked {
            rows.push(("Hold mode".into(), p.hold.name().into(), p.hold != Hold::Sleep, p.hold != d.hold));
            rows.push((
                "D4 byte4".into(),
                format!("0x{:02X}{}", p.d4_byte, if p.d4_byte == 0x80 { " no-check" } else { " pwr-check" }),
                false,
                p.d4_byte != d.d4_byte,
            ));
            rows.push((
                "TX driver".into(),
                p.tx_driver.map(|v| format!("0x{v:02X}")).unwrap_or_else(|| "default D0".into()),
                false,
                p.tx_driver != d.tx_driver,
            ));
        }
        let (pitch, y0) = params_layout(rows.len());
        for (i, (label, value, bad, non_default)) in rows.iter().enumerate() {
            let y = y0 + i as i32 * pitch;
            let selected = i == self.param_sel;
            if selected {
                fb.round_rect(9, y - 2, 302, pitch + 2, 4, CARD_SEL);
                fb.round_frame(9, y - 2, 302, pitch + 2, 4, ACCENT);
            }
            fb.text(14, y, label, if selected { TEXT_PRI } else { TEXT_SEC });
            let shown = if selected && i != ParamRow::Advanced.index() {
                format!("< {value} >")
            } else {
                value.clone()
            };
            let vc = if *bad {
                RED
            } else if *non_default {
                AMBER
            } else if selected {
                ACCENT
            } else {
                TEXT_SEC
            };
            fb.text(308 - text_w(&shown, false), y, &shown, vc);
        }
        if self.param_sel == ParamRow::Advanced.index() {
            let act = if self.advanced_unlocked {
                "Lock"
            } else if self.advanced_confirm {
                "Confirm"
            } else {
                "Unlock"
            };
            bottombar(fb, &[("F/X", "Select"), ("Enter", act), ("Esc", "Back")]);
        } else {
            bottombar(fb, &[("F/X", "Select"), ("Z/C", "Change"), ("Esc", "Back")]);
        }
    }
}

// ---------- daily card screens ----------
fn draw_daily_fetching(fb: &mut Fb, app: &App, stage: &str, elapsed: u64, url: &str) {
    topbar(fb, "DAILY", app.params.is_lab());
    card(fb, 5, CARD_Y, 310, CARD_H, false);
    section(fb, 12, 32, "DAILY CARD");
    let dots = ".".repeat((elapsed % 4) as usize);
    fb.text_scaled(12, 48, &format!("Fetching{dots}"), ACCENT, 2);
    fb.text(12, 82, &fit_end(stage, 296), TEXT_PRI);
    fb.text(12, 98, &fit_middle(url, 296), TEXT_DIM);
    fb.text(12, 118, &format!("{elapsed}s elapsed (15s timeout/request)"), TEXT_DIM);
    bottombar(fb, &[("Esc", "Cancel")]);
}

fn draw_daily_error(fb: &mut Fb, app: &App, err: &DailyError) {
    topbar(fb, "DAILY", app.params.is_lab());
    card(fb, 5, CARD_Y, 310, CARD_H, false);
    section(fb, 12, 32, "DAILY CARD FAILED");
    let (title, lines) = err.lines();
    fb.text_scaled(12, 46, &title, RED, 2);
    let mut y = 80;
    for l in lines.iter().filter(|l| !l.is_empty()) {
        for w in wrap_line(l, 48).iter().take(2) {
            if y > 128 {
                break;
            }
            fb.text(12, y, &fit_end(w, 296), TEXT_SEC);
            y += 13;
        }
    }
    bottombar(fb, &[("Enter/R", "Retry"), ("Esc", "Back (cache kept)")]);
}

/// Edition chooser (v0.14.14): Original card (default) or Poster
/// edition. Poster availability is only known after latest.json
/// arrives, so picking Poster on a poster-less day lands on the
/// "No poster today" notice and returns here.
fn draw_daily_choose(fb: &mut Fb, app: &App, sel: DailyEdition, force: bool) {
    topbar(fb, "DAILY", app.params.is_lab());
    card(fb, 5, CARD_Y, 310, CARD_H, false);
    section(
        fb,
        12,
        32,
        if force { "DAILY CARD - RE-DOWNLOAD" } else { "DAILY CARD" },
    );
    let rows = [
        (DailyEdition::Original, "line art card, nearest write"),
        (DailyEdition::Poster, "AI scene poster, if published today"),
    ];
    for (i, (ed, sub)) in rows.iter().enumerate() {
        let y = 52 + i as i32 * 34;
        if *ed == sel {
            fb.round_rect(9, y - 3, 296, 30, 4, CARD_SEL);
            fb.round_frame(9, y - 3, 296, 30, 4, ACCENT);
            fb.text_bold(14, y, ed.label(), TEXT_PRI);
        } else {
            fb.text(14, y, ed.label(), TEXT_SEC);
        }
        fb.text(14, y + 14, sub, TEXT_DIM);
    }
    bottombar(fb, &[("F/X", "Move"), ("Enter", "Open"), ("Esc", "Back")]);
}

fn draw_daily_no_poster(fb: &mut Fb, app: &App) {
    topbar(fb, "DAILY", app.params.is_lab());
    card(fb, 5, CARD_Y, 310, CARD_H, false);
    section(fb, 12, 32, "DAILY CARD");
    let (title, lines) = DailyError::NoPoster.lines();
    fb.text_scaled(12, 46, &title, AMBER, 2);
    let mut y = 80;
    for l in &lines {
        fb.text(12, y, &fit_end(l, 296), TEXT_SEC);
        y += 13;
    }
    bottombar(fb, &[("Enter", "Choose edition"), ("Esc", "Back")]);
}

/// Daily flow: edition chooser (Original default; Poster preselected
/// when re-downloading a poster from Preview), then fetching screen
/// while a worker thread pulls latest.json + PNG (Esc cancels,
/// killing curl); on success the card becomes the current image and
/// caller goes to Preview. Returns false on cancel / Esc.
fn run_daily_ui(fb: &mut Fb, keys: &Receiver<KeyEvent>, app: &mut App, force: bool) -> bool {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    let sources = config_daily_sources();
    let sources_label = daily_sources_label(&sources);
    // R on a poster in Preview re-downloads the poster; every other
    // entry defaults to the original card.
    let cur_is_poster = app
        .cur_image()
        .path
        .as_deref()
        .map(|p| p.rsplit('/').next().map(|n| n.ends_with("-poster.png")).unwrap_or(false))
        .unwrap_or(false);
    let mut edition = if force && cur_is_poster {
        DailyEdition::Poster
    } else {
        DailyEdition::Original
    };
    'choose: loop {
        // --- edition chooser ---
        loop {
            draw_daily_choose(fb, app, edition, force);
            fb.flush();
            match keys.recv() {
                Ok(ev) if ev.pressed => match ev.key {
                    Key::Up | Key::Char('k') | Key::Down | Key::Char('j') => {
                        edition = match edition {
                            DailyEdition::Original => DailyEdition::Poster,
                            DailyEdition::Poster => DailyEdition::Original,
                        };
                    }
                    Key::Enter => break,
                    Key::Esc | Key::Char('q') => return false,
                    _ => {}
                },
                Ok(_) => {}
                Err(_) => return false,
            }
        }
        // --- fetch (retry loop on error) ---
        loop {
            let cancel = Arc::new(AtomicBool::new(false));
            let (stage_tx, stage_rx) = channel::<String>();
            let (done_tx, done_rx) = channel::<Result<DailyOutcome, DailyError>>();
            {
                let cancel = cancel.clone();
                let sources = sources.clone();
                std::thread::spawn(move || {
                    let stage = |s: &str| {
                        let _ = stage_tx.send(s.to_string());
                    };
                    let _ = done_tx.send(fetch_daily(&sources, force, edition, &cancel, &stage));
                });
            }
            let start = Instant::now();
            let mut stage = "Fetching latest.json".to_string();
            let result = loop {
                while let Ok(s) = stage_rx.try_recv() {
                    stage = s;
                }
                draw_daily_fetching(fb, app, &stage, start.elapsed().as_secs(), &sources_label);
                fb.flush();
                if let Ok(r) = done_rx.try_recv() {
                    break Some(r);
                }
                match keys.recv_timeout(Duration::from_millis(200)) {
                    Ok(ev) if ev.pressed && matches!(ev.key, Key::Esc | Key::Char('q')) => {
                        cancel.store(true, Ordering::Relaxed);
                        break None;
                    }
                    Ok(_) => {}
                    Err(_) => {}
                }
                if let Ok(r) = done_rx.try_recv() {
                    break Some(r);
                }
            };
            match result {
                None => return false,
                Some(Ok(out)) => {
                    // Become the current image (replace same-path entry
                    // if the scan already found it), drop stale preview
                    // so Preview re-converts the fresh file (nearest).
                    let size = std::fs::metadata(&out.path).map(|m| m.len()).unwrap_or(0);
                    let choice = ImageChoice {
                        label: out.label.clone(),
                        path: Some(out.path.clone()),
                        source: "nova-img".into(),
                        size,
                        date: out.date.clone(),
                    };
                    match app.images.iter().position(|i| i.path.as_deref() == Some(out.path.as_str())) {
                        Some(pos) => {
                            app.images[pos] = choice;
                            app.img_sel = pos;
                        }
                        None => {
                            app.images.insert(1.min(app.images.len()), choice);
                            app.img_sel = 1.min(app.images.len() - 1);
                        }
                    }
                    app.preview = None;
                    app.preview_key = String::new();
                    app.preview_err = None;
                    app.confirm_stage = 0;
                    return true;
                }
                Some(Err(DailyError::Cancelled)) => return false,
                Some(Err(DailyError::NoPoster)) => {
                    draw_daily_no_poster(fb, app);
                    fb.flush();
                    loop {
                        match keys.recv() {
                            Ok(ev) if ev.pressed => match ev.key {
                                Key::Esc | Key::Char('q') => return false,
                                Key::Enter => {
                                    edition = DailyEdition::Original;
                                    continue 'choose;
                                }
                                _ => {}
                            },
                            Ok(_) => {}
                            Err(_) => return false,
                        }
                    }
                }
                Some(Err(e)) => {
                    draw_daily_error(fb, app, &e);
                    fb.flush();
                    loop {
                        match keys.recv() {
                            Ok(ev) if ev.pressed => match ev.key {
                                Key::Esc | Key::Char('q') => return false,
                                Key::Enter | Key::Char('r') => break, // retry
                                _ => {}
                            },
                            Ok(_) => {}
                            Err(_) => return false,
                        }
                    }
                }
            }
        }
    }
}

// ---------- scan / write screens ----------
/// Full log: logical lines wrapped for display, top edge snapped to a
/// logical-line start (never a half continuation row), 2px scrollbar
/// when it overflows. `scroll` = first logical line shown;
/// usize::MAX = follow tail. Returns the clamped scroll used.
fn draw_log_screen(
    fb: &mut Fb,
    crumb: &str,
    lab: bool,
    lines: &[String],
    foot: &[(&str, &str)],
    scroll: usize,
) -> usize {
    topbar(fb, crumb, lab);
    card(fb, 5, CARD_Y, 310, CARD_H, false);
    section(fb, 12, 32, "LOG");
    let max_rows = 7usize;
    // display rows: (text, logical index)
    let mut rows: Vec<(String, usize)> = Vec::new();
    for (li, l) in lines.iter().enumerate() {
        for (wi, w) in wrap_line(l, 48).into_iter().enumerate() {
            rows.push((if wi == 0 { w } else { format!("  {w}") }, li));
        }
    }
    let follow = scroll == usize::MAX;
    let scroll = scroll.min(lines.len().saturating_sub(1));
    let start_row = if follow || rows.len() <= max_rows {
        rows.len().saturating_sub(max_rows)
    } else {
        // first display row of logical line `scroll`, but not so far
        // that the tail leaves blank rows
        let want = rows.iter().position(|(_, li)| *li >= scroll).unwrap_or(0);
        want.min(rows.len().saturating_sub(max_rows))
    };
    // snap: if start_row is a continuation, advance to next logical
    let mut start_row = start_row;
    while start_row > 0
        && start_row < rows.len()
        && rows[start_row].1 == rows[start_row - 1].1
        && rows.len() - start_row > max_rows
    {
        start_row += 1;
    }
    for (i, (l, _)) in rows[start_row..].iter().take(max_rows).enumerate() {
        let col = if l.contains("RESULT") && !l.contains("FAIL") {
            GREEN
        } else if l.contains("FATAL") || l.contains("FAIL") || l.contains("WARNING") || l.contains("ABORTED") {
            RED
        } else {
            TEXT_SEC
        };
        fb.text(12, 47 + i as i32 * 12, &fit_end(l, 296), col);
    }
    if rows.len() > max_rows {
        let track_y = 45;
        let track_h = 84;
        fb.rect(309, track_y, 2, track_h, DIVIDER);
        let thumb_h = (track_h * max_rows as i32 / rows.len() as i32).clamp(8, track_h);
        let thumb_y = track_y
            + (track_h - thumb_h) * start_row as i32
                / rows.len().saturating_sub(max_rows).max(1) as i32;
        fb.rect(309, thumb_y, 2, thumb_h, ACCENT);
    }
    bottombar(fb, foot);
    rows.get(start_row).map(|(_, li)| *li).unwrap_or(0)
}

enum ScanOutcome {
    Back,
    WriteNow,
}

fn stop_child(child: &mut Child, sig: i32) {
    unsafe {
        libc::kill(child.id() as i32, sig);
    }
}

/// Scan mode: live coupling meter; at a good spot Enter writes in
/// place (scan child stopped first, releasing SPI/RF).
/// Pre-flight check of /dev/spidev0.2 before launching scan/write.
/// The GUI runs unprivileged, so nova-write's dtoverlay fallback cannot
/// work; surface the exact cause instead of a cryptic child failure.
#[derive(Debug, PartialEq)]
enum CapCheck { Ok, Missing(String), NoAccess(String), Other(String, String) }

/// Every node nova-write needs unprivileged: SPI bus, GPIO chip
/// (Cap power GPIO26) and the ext_5v_out LED brightness (5V rail).
const CAP_NODES: [&str; 3] = [
    "/dev/spidev0.2",
    "/dev/gpiochip0",
    "/sys/class/leds/ext_5v_out/brightness",
];

fn classify_cap_error(path: &str, kind: std::io::ErrorKind) -> CapCheck {
    use std::io::ErrorKind::*;
    match kind {
        NotFound => CapCheck::Missing(path.to_string()),
        PermissionDenied => CapCheck::NoAccess(path.to_string()),
        k => CapCheck::Other(path.to_string(), format!("{k:?}")),
    }
}

fn cap_precheck() -> CapCheck {
    if std::env::var_os("NOVA_FB").is_some() {
        return CapCheck::Ok; // demo/host rendering
    }
    for path in CAP_NODES {
        // LED brightness is write-only in practice; devices need rw.
        let mut opts = std::fs::OpenOptions::new();
        if path.contains("ext_5v_out") {
            opts.write(true);
        } else {
            opts.read(true).write(true);
        }
        if let Err(e) = opts.open(path) {
            return classify_cap_error(path, e.kind());
        }
    }
    CapCheck::Ok
}

fn cap_check_lines(check: &CapCheck) -> Vec<String> {
    match check {
        CapCheck::Ok => vec![],
        CapCheck::Missing(path) if path.contains("spidev") => vec![
            format!("{path} MISSING (ENOENT)"),
            "SPI overlay not loaded.".into(),
            "check: systemctl status".into(),
            "  nova-case-overlay.service".into(),
            "or reboot to apply.".into(),
        ],
        CapCheck::Missing(path) => vec![
            format!("{path} MISSING (ENOENT)"),
            "Cap power node not present.".into(),
            "check Cap is installed and".into(),
            "tmpfiles/udev rules applied,".into(),
            "or reboot to apply.".into(),
        ],
        CapCheck::NoAccess(path) => vec![
            format!("{path} NO ACCESS (EACCES)"),
            "pi must be in spi/gpio groups".into(),
            "and udev/tmpfiles rules applied.".into(),
            "After adding groups, restart the".into(),
            "APPLaunch session for new GIDs.".into(),
        ],
        CapCheck::Other(path, e) => vec![format!("{path} error: {e}")],
    }
}

/// Returns true if scan/write may proceed; otherwise shows the
/// precheck screen and waits for a key.
fn cap_gate(fb: &mut Fb, keys: &Receiver<KeyEvent>, app: &App, crumb: &str) -> bool {
    let check = cap_precheck();
    if check == CapCheck::Ok {
        return true;
    }
    draw_log_screen(fb, crumb, app.params.is_lab(), &cap_check_lines(&check), &[("Esc", "Back")], usize::MAX);
    fb.flush();
    wait_key(keys);
    false
}

/// Scan bottom-bar write label: warning images say so up front, so
/// Enter at a good coupling spot never surprises with a confirm
/// that breaks the pose (chosen over a pre-scan confirm).
fn scan_write_label(good: bool, warn: bool) -> &'static str {
    match (good, warn) {
        (true, true) => "Write (WARN)",
        (true, false) => "Write Now",
        (false, true) => "Write anyway (WARN)",
        (false, false) => "Write anyway",
    }
}
fn draw_scan_screen(
    fb: &mut Fb,
    app: &App,
    score: Option<i32>,
    rate: u32,
    peak: u32,
    gain: u32,
    last: &str,
    done: bool,
) {
    let good = matches!(score, Some(s) if s >= 16) && rate >= 80;
    let warn = app.preview_key == app.cur_image().key()
        && app
            .preview
            .as_ref()
            .map(|pd| warning_level(pd.stats.vadj, pd.stats.hadj, pd.stats.peak_vadj).level > 0)
            .unwrap_or(false);
    topbar_rf(fb, "SCAN", app.params.is_lab(), !done);
    card(fb, 5, CARD_Y, 310, CARD_H, false);
    section(fb, 12, 32, "SCAN COUPLING - COIL = CAMERA FRAME");
    match score {
        Some(sc) => {
            let col = if sc >= 16 { ACCENT } else if sc >= 10 { AMBER } else { RED };
            fb.text_scaled(12, 46, &format!("{sc}/26"), col, 3);
            fb.round_frame(12, 90, 296, 14, 5, CARD_BORDER);
            let filled = (sc * 292) / 26;
            if filled > 4 {
                fb.round_rect(14, 92, filled, 10, 4, col);
            }
            fb.text(150, 50, &format!("answer rate {rate}%"), TEXT_PRI);
            // Nonzero AGC gain-reduction = receiver backing off
            // under a strong field: score is not comparable
            // across gain steps, so flag it next to good spot.
            let spot = if good && gain != 0 {
                "good spot +AGC"
            } else if good {
                "good spot"
            } else {
                "keep moving"
            };
            chip(fb, 150, 64, spot, col);
        }
        None => {
            fb.text_scaled(12, 46, "--/26", TEXT_DIM, 3);
            fb.text(150, 54, "no answer", AMBER);
            fb.text(150, 68, "keep moving", TEXT_SEC);
            fb.text(150, 82, &format!("peak {peak}/26"), TEXT_DIM);
        }
    }
    fb.text(12, 112, "hold still at 16+/26 & 100%", CYAN_SOFT);
    fb.text(252, 112, &format!("peak {peak}"), TEXT_SEC);
    if warn && !done {
        fb.text_bold(12, 126, "! image WARN - check Preview", AMBER);
    } else if !last.is_empty() {
        fb.text(12, 126, &compact_log_line(last, 296), TEXT_DIM);
    }
    if done {
        bottombar(fb, &[("Esc", "Back")]);
    } else if good {
        bottombar(fb, &[("Enter", scan_write_label(true, warn)), ("Esc", "Stop")]);
    } else {
        // not at a good spot yet: dimmed Write-anyway, never misleading
        bottombar_dim(fb, &[("Enter", scan_write_label(false, warn)), ("Esc", "Stop")], true);
    }
}

fn run_scan_ui(fb: &mut Fb, keys: &Receiver<KeyEvent>, app: &App) -> ScanOutcome {
    if !cap_gate(fb, keys, app, "SCAN") {
        return ScanOutcome::Back;
    }
    let log_path = make_log_path(&app.params, "scan");
    let mut args = vec!["--scan".to_string(), "--events".into()];
    args.extend(log_args(&log_path));
    let (mut child, rx) = match spawn_nova(&args) {
        Ok(v) => v,
        Err(e) => {
            draw_log_screen(fb, "SCAN", app.params.is_lab(), &[format!("cannot start nova-write: {e}")], &[("Esc", "Back")], usize::MAX);
            fb.flush();
            wait_key(keys);
            return ScanOutcome::Back;
        }
    };
    let mut score: Option<i32> = None;
    let mut rate: u32 = 0;
    let mut peak: u32 = 0;
    let mut gain: u32 = 0;
    let mut last = String::new();
    let mut done = false;
    // Dirty-flush: fb0 shares SPI0 with the LCD/Cap, so only
    // flush when visible state changed (scan event, log line,
    // done, topbar clock). No per-frame animation here to freeze.
    let mut drawn: Option<(Option<i32>, u32, u32, u32, String, bool, String)> = None;
    loop {
        while let Ok(line) = rx.try_recv() {
            match parse_event(&line) {
                Some(Evt::Scan { score: s, rate: r, peak: p, gain: g }) => {
                    score = if s < 0 { None } else { Some(s) };
                    rate = r;
                    peak = p;
                    gain = g;
                }
                Some(_) => {}
                None => {
                    if !line.starts_with('@')
                        && !line.contains("move case over")
                        && !line.contains("scan:")
                    {
                        last = line.clone();
                    }
                    if let Some((r, s, _)) = parse_scan_line(&line) {
                        rate = r;
                        score = s.map(|v| v as i32);
                        gain = parse_scan_gain(&line);
                    }
                }
            }
        }
        if !done {
            if let Ok(Some(_)) = child.try_wait() {
                done = true;
                if let Some(p) = &log_path {
                    chown_to_home_owner(p);
                }
            }
        }
        let state = (score, rate, peak, gain, last.clone(), done, clock_hhmm());
        if drawn.as_ref() != Some(&state) {
            draw_scan_screen(fb, app, score, rate, peak, gain, &last, done);
            fb.flush();
            drawn = Some(state);
        }
        match keys.recv_timeout(Duration::from_millis(80)) {
            Ok(ev) if ev.pressed && !ev.repeat => match ev.key {
                Key::Enter if !done => {
                    stop_child(&mut child, libc::SIGINT);
                    let _ = child.wait();
                    if let Some(p) = &log_path {
                        chown_to_home_owner(p);
                    }
                    return ScanOutcome::WriteNow;
                }
                Key::Esc | Key::Char('q') => {
                    if !done {
                        stop_child(&mut child, libc::SIGINT);
                        let _ = child.wait();
                        if let Some(p) = &log_path {
                            chown_to_home_owner(p);
                        }
                    }
                    return ScanOutcome::Back;
                }
                Key::Enter if done => return ScanOutcome::Back,
                _ => {}
            },
            _ => {}
        }
    }
}

const PHASES: [&str; 6] = ["WAKE", "CHG", "FLUSH", "SEND", "D4", "HOLD"];
fn phase_index(phase: &str) -> usize {
    match phase {
        "wake" | "auth" => 0,
        "chg" => 1,
        "flush" | "flush-send" | "flush-hold" => 2,
        "send" => 3,
        "d4" => 4,
        "hold" => 5,
        "done" => 6,
        _ => 0,
    }
}


/// SIGTERM grace before SIGKILL: nova-write may be inside a WTX
/// wait / hold sleep; its abort checks now respond within ~200 ms,
/// but field-off + Power Drop still need slack. 700 ms was too tight
/// and risked SIGKILL leaving ext_5v_out on.
const ABORT_GRACE_MS: u64 = 2800;

#[derive(Clone, Copy, PartialEq, Debug)]
enum WriteOutcome {
    Done,
    LowPower,
    Failed,
    Aborted,
}
/// Green only when the WRITE_DONE line itself carries D4 SW=9000
/// (and exit was clean). 68CA = amber LOW POWER; D4 no-answer or
/// any other SW / missing WRITE_DONE = red FAILED. (Previously any
/// WRITE_DONE was green, so 68CA/no-answer misreported success.)
fn classify_write_outcome(lines: &[String], exit_ok: bool, aborted: bool) -> WriteOutcome {
    if aborted {
        return WriteOutcome::Aborted;
    }
    let Some(line) = lines.iter().rev().find(|l| l.contains("WRITE_DONE")) else {
        return WriteOutcome::Failed;
    };
    if line.contains("SW=9000") && exit_ok {
        WriteOutcome::Done
    } else if line.contains("68CA") {
        WriteOutcome::LowPower
    } else {
        WriteOutcome::Failed
    }
}

struct WriteView<'a> {
    phase: &'a str,
    cur: u64,
    tot: u64,
    done: bool,
    outcome: WriteOutcome,
    stopping: bool,
    lines: &'a [String],
    esc_frac: Option<f32>, // long-Esc abort fill 0..1
    packets: usize,
    elapsed_secs: u64,
}
/// Phase-pill colours (bg, fg, frame). Terminal LOW POWER/FAILED
/// arrives with phase=done (pi=6, nova-write still held the field),
/// which would light all six pills mint; mark the D4 pill (index
/// 4) amber/red instead so the bar agrees with the banner.
fn phase_cell(i: usize, pi: usize, done: bool, outcome: WriteOutcome) -> (u16, u16, Option<u16>) {
    if done && pi == 6 && outcome != WriteOutcome::Done && i == 4 {
        let c = if outcome == WriteOutcome::Failed { RED } else { AMBER };
        (CARD_BG, c, Some(c))
    } else if done && outcome == WriteOutcome::Done {
        (PHASE_DONE_BG, ACCENT, Some(ACCENT))
    } else if i < pi {
        (PHASE_DONE_BG, ACCENT, Some(ACCENT))
    } else if i == pi && !done {
        (ACCENT, ACCENT_DARK, Some(ACCENT))
    } else if i == pi && done {
        let c = if outcome == WriteOutcome::Failed { RED } else { AMBER };
        (CARD_BG, c, Some(c))
    } else {
        (CARD_BG, TEXT_DIM, None)
    }
}
/// Progress-bar value and full scale. D4 heartbeats carry tot=0
/// (waveform length is temperature dependent); use a 30 s display
/// full scale capped at full, never cur/tot from the pass number.
fn write_progress(v: &WriteView) -> Option<(u64, u64)> {
    if !v.done && v.phase == "d4" {
        // Only S(WTX) heartbeats (tot=0) are seconds; pass events
        // carry cur=pass, tot=passes and must not draw a pass bar.
        return (v.tot == 0).then_some((v.cur.min(30), 30));
    }
    if !v.done && v.phase == "flush-hold" && v.tot == 0 {
        Some((v.cur.min(30), 30))
    } else if !v.done && v.tot > 0 {
        Some((v.cur.min(v.tot), v.tot))
    } else {
        None
    }
}

fn write_phase_label(v: &WriteView) -> String {
    match v.phase {
        "chg" => format!("CHARGING {}s", v.tot.saturating_sub(v.cur)),
        "flush-send" => format!("FLUSH SEND {}/{}pk", v.cur, v.tot),
        "flush-hold" if v.tot == 0 => format!("FLUSH {}s", v.cur),
        "flush-hold" => format!("FLUSH HOLD {}/{}s", v.cur, v.tot),
        "flush" => format!("PRE-FLUSH {}/{}s", v.cur, v.tot),
        "send" => format!("SEND {}/{}pk", v.cur, v.tot),
        "d4" if v.tot == 0 => format!("REFRESH {}s", v.cur),
        "d4" => "REFRESH D4".to_string(),
        "hold" => format!("HOLD STILL {}/{}s", v.cur, v.tot),
        _ => format!("WAKE {}s", v.cur),
    }
}

fn draw_write_screen(fb: &mut Fb, app: &App, v: &WriteView) {
    topbar_rf(fb, "WRITE", app.params.is_lab(), !v.done);
    card(fb, 5, CARD_Y, 310, 72, false);
    // 6-segment phase bar, three states: done (pale mint + mint
    // outline), current (mint fill), upcoming (dim, no outline).
    let pi = phase_index(v.phase);
    for (i, name) in PHASES.iter().enumerate() {
        let x = 10 + i as i32 * 51;
        let (bg, fg, frame) = phase_cell(i, pi, v.done, v.outcome);
        fb.round_rect(x, 33, 47, 16, 4, bg);
        if let Some(fc) = frame {
            fb.round_frame(x, 33, 47, 16, 4, fc);
        }
        fb.text_bold(x + (47 - text_w(name, true)) / 2, 35, name, fg);
    }
    let big = if v.stopping && !v.done {
        "Stopping RF...".to_string()
    } else if v.done {
        match v.outcome {
            WriteOutcome::Aborted => "ABORTED".to_string(),
            WriteOutcome::Done => "WRITE DONE".to_string(),
            WriteOutcome::LowPower => "LOW POWER (68CA)".to_string(),
            WriteOutcome::Failed => "FAILED".to_string(),
        }
    } else {
        write_phase_label(v)
    };
    let big_col = if v.stopping && !v.done {
        AMBER
    } else if v.done {
        match v.outcome {
            WriteOutcome::Done => GREEN,
            WriteOutcome::Failed => RED,
            _ => AMBER,
        }
    } else {
        TEXT_PRI
    };
    fb.text_scaled(12, 54, &big, big_col, 2);
    if v.done {
        // explicit physical signal: hands can leave the case now
        let summary = if v.outcome == WriteOutcome::LowPower {
            "Low power: try Brick / re-align".to_string()
        } else if v.packets > 0 {
            format!("Safe to remove case | {} pkts | {}s", v.packets, v.elapsed_secs)
        } else {
            format!("Safe to remove case | {}s", v.elapsed_secs)
        };
        fb.text_bold(12, 84, &summary, match v.outcome {
            WriteOutcome::Done => GREEN,
            WriteOutcome::Failed => RED,
            _ => AMBER,
        });
    } else if let Some((pcur, ptot)) = write_progress(v) {
        fb.round_frame(12, 82, 296, 10, 4, CARD_BORDER);
        let filled = (296 * pcur.min(ptot) / ptot) as i32;
        if filled > 4 {
            fb.round_rect(14, 84, filled - 4, 6, 3, ACCENT);
        }
    }
    if !v.done && !v.stopping {
        fb.text(262, 58, "do not", AMBER);
        fb.text(262, 70, "move!", AMBER);
    }
    // lower: last 3 events, never wrapped (no orphan words)
    card(fb, 5, 103, 310, 40, false);
    let start = v.lines.len().saturating_sub(3);
    for (i, l) in v.lines[start..].iter().enumerate() {
        fb.text(12, 107 + i as i32 * 12, &compact_log_line(l, 296), TEXT_SEC);
    }
    if v.done {
        bottombar(fb, &[("L", "Full log"), ("Esc", "Back")]);
    } else if v.stopping {
        bottombar(fb, &[("...", "Waiting for field off")]);
    } else if let Some(frac) = v.esc_frac {
        fb.rect(0, BOT_Y, W as i32, H as i32 - BOT_Y, BAR_BG);
        fb.rect(0, BOT_Y, (W as f32 * frac.min(1.0)) as i32, H as i32 - BOT_Y, RED);
        // 1px dark-red slot border: at 0-20% fill the bar must still
        // read as a progress slot being held, not a stray smear.
        fb.rect(0, BOT_Y, W as i32, 1, DARK_RED);
        fb.rect(0, H as i32 - 1, W as i32, 1, DARK_RED);
        fb.rect(0, BOT_Y, 1, H as i32 - BOT_Y, DARK_RED);
        fb.rect(W as i32 - 1, BOT_Y, 1, H as i32 - BOT_Y, DARK_RED);
        let msg = if pi >= 4 {
            "Aborting leaves ghosting..."
        } else {
            "Hold Esc to abort..."
        };
        fb.text_bold(8, BOT_Y + 5, msg, WHITE);
    } else {
        bottombar(fb, &[("Hold Esc", "Abort"), ("L", "Log")]);
    }
}

/// Post-hoc save of the in-memory log (WRITE > LOG, S key): zero
/// files normally, evidence on failure.
fn save_memory_log(lines: &[String]) -> std::io::Result<String> {
    let dir = format!("{}/nova-case-logs", home_dir());
    std::fs::create_dir_all(&dir)?;
    let unix = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let path = format!("{dir}/nova-case-write-{unix}.log");
    std::fs::write(&path, lines.join("\n") + "\n")?;
    chown_to_home_owner(&path);
    Ok(path)
}

/// Blocking drain of nova-write's output channel after try_wait()
/// has reaped the child. spawn_nova keeps no tx copy, so once the
/// child exits and closes the pipe write ends, both reader threads
/// hit EOF and drop their tx, disconnecting rx. A non-blocking
/// try_recv() drain can race ahead of the reader threads on a
/// loaded/low-power board and lose the final RESULT/@EVT lines,
/// misjudging a successful write as FAILED; recv_timeout waits for
/// disconnect instead (normally ~1 ms), with `timeout` as a backstop
/// so a wedged reader can never hang the UI.
fn drain_child_output(
    rx: &Receiver<String>,
    lines: &mut Vec<String>,
    phase: &mut String,
    cur: &mut u64,
    tot: &mut u64,
    aborted: &mut bool,
    timeout: Duration,
) {
    let deadline = Instant::now() + timeout;
    loop {
        let rem = deadline.saturating_duration_since(Instant::now());
        if rem.is_zero() {
            break;
        }
        match rx.recv_timeout(rem) {
            Ok(line) => match parse_event(&line) {
                Some(Evt::Phase { phase: p, cur: c, tot: t }) => {
                    *phase = p;
                    *cur = c;
                    *tot = t;
                }
                Some(Evt::Aborted { .. }) => *aborted = true,
                Some(Evt::Scan { .. }) => {}
                None => lines.push(line),
            },
            // Reader threads all EOF (Disconnected), or backstop timeout.
            Err(_) => break,
        }
    }
}

/// Write mode: big phase/countdown on top, last log lines below,
/// long-press Esc (1.5 s) aborts via SIGTERM -> SIGKILL.
fn run_write_ui(fb: &mut Fb, keys: &Receiver<KeyEvent>, app: &App) {
    if !cap_gate(fb, keys, app, "WRITE") {
        return;
    }
    let image = app.cur_image().clone();
    let log_path = make_log_path(&app.params, "write");
    let args = write_args(&app.params, &image, &log_path);
    let mut lines: Vec<String> = vec![
        format!("writing: {}", image.label),
        format!(
            "pre {}s hold {} {}s pass {} flush {} d4 {:02X} log {}",
            app.params.precharge,
            app.params.hold.arg(),
            app.params.hold_secs,
            app.params.passes,
            if app.params.pre_flush { "on" } else { "off" },
            app.params.d4_byte,
            if app.params.save_log { "file" } else { "screen" }
        ),
    ];
    let (mut child, rx) = match spawn_nova(&args) {
        Ok(v) => v,
        Err(e) => {
            lines.push(format!("cannot start nova-write: {e}"));
            draw_log_screen(fb, "WRITE", app.params.is_lab(), &lines, &[("Esc", "Back")], usize::MAX);
            fb.flush();
            wait_key(keys);
            return;
        }
    };
    let mut phase = "wake".to_string();
    let (mut cur, mut tot) = (0u64, 0u64);
    let mut done = false;
    let mut outcome = WriteOutcome::Failed;
    let mut aborted = false;
    let mut aborting_since: Option<Instant> = None;
    let mut esc_since: Option<Instant> = None;
    let mut full_log = false;
    let mut log_scroll: usize = usize::MAX; // MAX = follow tail
    // Save-log ON: nova-write already writes the file, so S is a
    // no-op receipt, not a second copy.
    let mut log_saved = app.params.save_log;
    let mut done_elapsed: Option<u64> = None;
    let started = Instant::now();
    let packets = app.preview.as_ref().map(|pd| pd.stats.packets).unwrap_or(0);
    // Dirty-flush (SPI0 shared with LCD/Cap): flush only when
    // visible state changed — phase event, log append, done /
    // outcome, log view/scroll, topbar clock, or the long-Esc
    // abort fill (quantised to 1/60 steps so it still animates
    // at the 50 ms poll). Countdown/progress come from @EVT
    // cur/tot, so no free-running animation can freeze.
    #[derive(PartialEq)]
    struct DrawnKey {
        phase: String,
        cur: u64,
        tot: u64,
        done: bool,
        outcome: WriteOutcome,
        stopping: bool,
        lines_len: usize,
        full_log: bool,
        log_scroll: usize,
        log_saved: bool,
        esc_step: Option<i32>,
        elapsed_secs: u64,
        clock: String,
    }
    let mut drawn: Option<DrawnKey> = None;
    loop {
        while let Ok(line) = rx.try_recv() {
            match parse_event(&line) {
                Some(Evt::Phase { phase: p, cur: c, tot: t }) => {
                    phase = p;
                    cur = c;
                    tot = t;
                }
                Some(Evt::Aborted { .. }) => {
                    aborted = true;
                }
                Some(Evt::Scan { .. }) => {}
                None => lines.push(line),
            }
        }
        if !done {
            if let Ok(Some(status)) = child.try_wait() {
                // Blocking drain (see drain_child_output): the last
                // RESULT/@EVT lines must land before classifying.
                drain_child_output(
                    &rx,
                    &mut lines,
                    &mut phase,
                    &mut cur,
                    &mut tot,
                    &mut aborted,
                    Duration::from_millis(500),
                );
                if status.code() == Some(130) {
                    aborted = true;
                }
                outcome = classify_write_outcome(&lines, status.success(), aborted);
                lines.push(format!("nova-write exited: {status}"));
                done = true;
                // Freeze on nova-write's log clock so the summary
                // matches the final [NNs] log line and stops growing.
                done_elapsed = Some(log_elapsed_secs(&lines).unwrap_or_else(|| started.elapsed().as_secs()));
                if let Some(p) = &log_path {
                    chown_to_home_owner(p);
                }
            } else if let Some(t) = aborting_since {
                if t.elapsed() > Duration::from_millis(ABORT_GRACE_MS) {
                    stop_child(&mut child, libc::SIGKILL);
                    aborting_since = None;
                }
            }
        }
        // Full-log long-Esc: holding Esc >200 ms flips back to the
        // phase view, where the abort fill bar is visible while the
        // 1.5 s hold continues (chosen over drawing a bar on the log).
        if full_log && !done {
            if let Some(t) = esc_since {
                if t.elapsed() > Duration::from_millis(200) {
                    full_log = false;
                }
            }
        }
        // ---- draw (only when visible state changed) ----
        let esc_step = esc_since.map(|t| (t.elapsed().as_secs_f32() / 1.5 * 60.0) as i32);
        let mut key = DrawnKey {
            phase: phase.clone(),
            cur,
            tot,
            done,
            outcome,
            stopping: aborted && !done,
            lines_len: lines.len(),
            full_log,
            log_scroll,
            log_saved,
            esc_step,
            // Only displayed once done (frozen then); pinning it
            // to done_elapsed keeps it from dirtying every second
            // during the write itself.
            elapsed_secs: done_elapsed.unwrap_or(0),
            clock: clock_hhmm(),
        };
        if drawn.as_ref() == Some(&key) {
            // no visible change: skip draw + fb flush entirely
        } else if full_log {
            let foot: &[(&str, &str)] = if log_saved && app.params.save_log {
                &[("F/X", "Scroll"), ("S", "In file"), ("L/Esc", "Phase")]
            } else if log_saved {
                &[("F/X", "Scroll"), ("S", "Saved OK"), ("L/Esc", "Phase")]
            } else {
                &[("F/X", "Scroll"), ("S", "Save"), ("L/Esc", "Phase")]
            };
            log_scroll = draw_log_screen(
                fb,
                "WRITE > LOG",
                app.params.is_lab(),
                &lines,
                foot,
                log_scroll,
            );
            // draw returns snapped logical index; keep following if at tail
            if log_scroll + 7 >= lines.len() {
                log_scroll = usize::MAX;
            }
            // record post-snap scroll so it does not re-dirty
            key.log_scroll = log_scroll;
            fb.flush();
            drawn = Some(key);
        } else {
            draw_write_screen(
                fb,
                app,
                &WriteView {
                    phase: &phase,
                    cur,
                    tot,
                    done,
                    outcome,
                    // Keyed on aborted (latched), not aborting_since:
                    // that resets to None when SIGKILL is sent, which
                    // flashed the title back to HOLD STILL for a frame
                    // before try_wait() reaped the child.
                    stopping: aborted && !done,
                    lines: &lines,
                    esc_frac: esc_since.map(|t| t.elapsed().as_secs_f32() / 1.5),
                    packets,
                    elapsed_secs: done_elapsed.unwrap_or_else(|| started.elapsed().as_secs()),
                },
            );
            fb.flush();
            drawn = Some(key);
        }
        // ---- keys ----
        match keys.recv_timeout(Duration::from_millis(50)) {
            Ok(ev) => match ev.key {
                Key::Esc => {
                    if ev.pressed && !ev.repeat {
                        if esc_since.is_none() {
                            esc_since = Some(Instant::now());
                        }
                    } else if !ev.pressed {
                        let held = esc_since.map(|t| t.elapsed()).unwrap_or_default();
                        esc_since = None;
                        if done && held < Duration::from_millis(400) {
                            if full_log {
                                full_log = false;
                            } else {
                                return;
                            }
                        } else if full_log && held < Duration::from_millis(400) {
                            full_log = false;
                        }
                    }
                }
                Key::Char('l') if ev.pressed => {
                    full_log = !full_log;
                    if full_log {
                        log_scroll = usize::MAX;
                    }
                }
                Key::Up if ev.pressed && full_log => {
                    let cur_scroll = if log_scroll == usize::MAX {
                        lines.len().saturating_sub(7)
                    } else {
                        log_scroll
                    };
                    log_scroll = cur_scroll.saturating_sub(1);
                }
                Key::Down if ev.pressed && full_log => {
                    if log_scroll != usize::MAX {
                        log_scroll += 1;
                        if log_scroll + 7 >= lines.len() {
                            log_scroll = usize::MAX;
                        }
                    }
                }
                Key::Char('s') if ev.pressed && full_log && s_save_allowed(log_saved) => {
                    match save_memory_log(&lines) {
                        Ok(path) => {
                            lines.push(log_saved_line(&path));
                            log_saved = true;
                            log_scroll = usize::MAX;
                        }
                        Err(e) => lines.push(format!("log save failed: {e}")),
                    }
                }
                Key::Enter if ev.pressed && done && !full_log => return,
                Key::Char('q') if ev.pressed && done => return,
                _ => {}
            },
            Err(_) => {}
        }
        // Long-press abort trigger: fire once only. (After SIGKILL
        // aborting_since resets to None; gating on that alone would
        // re-send SIGTERM + duplicate the log line while Esc is
        // still held and the child not yet reaped.)
        if !done && !aborted {
            if let Some(t) = esc_since {
                if t.elapsed() >= Duration::from_millis(1500) {
                    aborted = true;
                    aborting_since = Some(Instant::now());
                    stop_child(&mut child, libc::SIGTERM);
                    lines.push("abort requested: SIGTERM (field off in nova-write)".into());
                }
            }
        }
    }
}

fn wait_key(keys: &Receiver<KeyEvent>) {
    loop {
        match keys.recv() {
            Ok(ev) if ev.pressed => match ev.key {
                Key::Esc | Key::Enter | Key::Char('q') => return,
                _ => {}
            },
            Ok(_) => {}
            Err(_) => return,
        }
    }
}


// ---------- web upload mode (v0.13.0) ----------
// Phone browser does crop + Atkinson dither (JS, same redmean math
// as nova-write); device only serves the page and receives the
// finished 552x768 PNG. std-only minimal HTTP, LAN only in
// practice (bind 0.0.0.0, pairing code gates the upload POST).
const WEB_PORTS: [u16; 5] = [8080, 8081, 8082, 8083, 8084];
const WEB_MAX_UPLOAD: usize = 8 * 1024 * 1024;
const WEB_HTML: &str = include_str!("web.html");

#[derive(Clone, PartialEq, Debug)]
enum WebEvent {
    Status(String),
    Received(String), // saved path
}

/// 4-digit pairing code from time+pid (not crypto; it only keeps
/// stray LAN devices from posting while the screen is open).
fn web_pair_code(seed: u64) -> String {
    let mut x = seed ^ 0x9E3779B97F4A7C15;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    format!("{:04}", x % 10000)
}

fn web_save_name(unix_secs: u64) -> String {
    format!("web-{unix_secs}.png")
}

fn is_png(bytes: &[u8]) -> bool {
    bytes.starts_with(b"\x89PNG\r\n\x1a\n")
}

/// PNG IHDR dimensions (first chunk must be a 13-byte IHDR).
/// Web uploads are pre-dithered 552x768 in the browser; anything
/// else would be re-scaled/re-dithered device-side and lose the
/// exact preview, so reject it at the door.
fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || !is_png(bytes) {
        return None;
    }
    if &bytes[12..16] != b"IHDR" || u32::from_be_bytes(bytes[8..12].try_into().ok()?) != 13 {
        return None;
    }
    Some((
        u32::from_be_bytes(bytes[16..20].try_into().ok()?),
        u32::from_be_bytes(bytes[20..24].try_into().ok()?),
    ))
}
fn is_web_upload_png(bytes: &[u8]) -> bool {
    png_dimensions(bytes) == Some((552, 768))
}

/// Save an upload atomically without clobbering a same-second
/// upload: write a unique hidden temp file in the target dir,
/// then hard-link it to the first free web-<secs>[-N].png name
/// (link fails with AlreadyExists instead of overwriting, so
/// concurrent same-second uploads both survive), then unlink
/// the temp. Returns the final path.
fn save_web_upload(dir: &str, secs: u64, body: &[u8]) -> std::io::Result<String> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static SEQ: AtomicUsize = AtomicUsize::new(0);
    std::fs::create_dir_all(dir)?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = format!(
        "{dir}/.web-upload-{}-{nanos}-{}.tmp",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    );
    let result = (|| {
        std::fs::write(&tmp, body)?;
        for n in 1..1000 {
            let name = if n == 1 {
                web_save_name(secs)
            } else {
                format!("web-{secs}-{n}.png")
            };
            let path = format!("{dir}/{name}");
            match std::fs::hard_link(&tmp, &path) {
                Ok(()) => return Ok(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "too many uploads in one second",
        ))
    })();
    let _ = std::fs::remove_file(&tmp);
    result
}

/// Parsed minimal HTTP request head.
#[derive(Debug, PartialEq)]
struct HttpHead {
    method: String,
    path: String,
    content_length: usize,
}

fn parse_http_head(head: &str) -> Option<HttpHead> {
    let mut lines = head.lines();
    let first = lines.next()?;
    let mut parts = first.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    if !path.starts_with('/') {
        return None;
    }
    let mut content_length = 0usize;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse().ok()?;
            }
        }
    }
    Some(HttpHead { method, path, content_length })
}

fn query_param<'a>(path: &'a str, key: &str) -> Option<&'a str> {
    let q = path.split_once('?')?.1;
    q.split('&').find_map(|kv| {
        let (k, v) = kv.split_once('=')?;
        (k == key).then_some(v)
    })
}

/// Best-effort LAN IPv4: UDP "connect" picks the outbound iface
/// without sending anything. With no default route (isolated
/// LAN / hotspot without internet) that fails even though the
/// phone could still reach us, so fall back to enumerating
/// interfaces. None only when no usable IPv4 exists at all.
fn lan_ip() -> Option<String> {
    if let Some(ip) = lan_ip_via_route() {
        return Some(ip);
    }
    pick_lan_ip(&lan_ip_candidates()).map(|ip| ip.to_string())
}
fn lan_ip_via_route() -> Option<String> {
    let sock = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("8.8.8.8:80").ok()?;
    let ip = sock.local_addr().ok()?.ip();
    if ip.is_unspecified() || ip.is_loopback() {
        None
    } else {
        Some(ip.to_string())
    }
}
/// (iface name, IPv4) for every up, non-loopback AF_INET iface,
/// via libc getifaddrs (libc is already a dependency).
fn lan_ip_candidates() -> Vec<(String, std::net::Ipv4Addr)> {
    let mut out = Vec::new();
    unsafe {
        let mut head: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&mut head) != 0 || head.is_null() {
            return out;
        }
        let mut cur = head;
        while !cur.is_null() {
            let ifa = &*cur;
            cur = ifa.ifa_next;
            if ifa.ifa_addr.is_null() || ifa.ifa_name.is_null() {
                continue;
            }
            let flags = ifa.ifa_flags as libc::c_int;
            if flags & libc::IFF_UP == 0 || flags & libc::IFF_LOOPBACK != 0 {
                continue;
            }
            if (*ifa.ifa_addr).sa_family as libc::c_int != libc::AF_INET {
                continue;
            }
            let sin = &*(ifa.ifa_addr as *const libc::sockaddr_in);
            let ip = std::net::Ipv4Addr::from(sin.sin_addr.s_addr.to_ne_bytes());
            let name = std::ffi::CStr::from_ptr(ifa.ifa_name)
                .to_string_lossy()
                .into_owned();
            out.push((name, ip));
        }
        libc::freeifaddrs(head);
    }
    out
}
/// Prefer wlan0, then other wlan*, then wired eth*/en*, then
/// anything else; link-local (169.254/16) only as a last resort.
fn pick_lan_ip(cands: &[(String, std::net::Ipv4Addr)]) -> Option<std::net::Ipv4Addr> {
    cands
        .iter()
        .filter(|(_, ip)| !ip.is_unspecified() && !ip.is_loopback())
        .min_by_key(|(name, ip)| {
            let rank = if name == "wlan0" {
                0
            } else if name.starts_with("wlan") {
                1
            } else if name.starts_with("eth") || name.starts_with("en") {
                2
            } else {
                3
            };
            (rank + if ip.is_link_local() { 10 } else { 0 }, name.clone())
        })
        .map(|(_, ip)| *ip)
}

fn http_respond(stream: &mut std::net::TcpStream, status: &str, ctype: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

/// Pairing-code state shared between the accept loop, the
/// per-connection handlers and the UI (which displays the
/// current code, so rotation must be visible there).
struct WebAuth {
    code: String,
    /// Consecutive bad-code attempts; reset on a correct code.
    bad: u32,
}
/// Bad codes in a row before the pairing code rotates.
const WEB_BAD_CODE_LIMIT: u32 = 5;
/// Concurrent connection cap (each handler thread can hold up
/// to WEB_MAX_UPLOAD in memory).
const WEB_MAX_CONNS: usize = 8;

impl WebAuth {
    /// Check a presented code. On the WEB_BAD_CODE_LIMIT-th
    /// consecutive failure the code rotates (returns true so
    /// the caller can tell the UI to show the new one).
    fn check(&mut self, presented: Option<&str>) -> (bool, bool) {
        if presented == Some(self.code.as_str()) {
            self.bad = 0;
            return (true, false);
        }
        self.bad += 1;
        if self.bad >= WEB_BAD_CODE_LIMIT {
            self.bad = 0;
            let seed = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0)
                ^ (std::process::id() as u64) << 32;
            let mut next = web_pair_code(seed);
            let mut bump = 1u64;
            while next == self.code {
                next = web_pair_code(seed.wrapping_add(bump));
                bump += 1;
            }
            self.code = next;
            return (false, true);
        }
        (false, false)
    }
}

/// RAII connection-slot guard: releases the active count on
/// drop, including handler-thread panic (the manual fetch_sub
/// after handle_web_conn leaked the slot on panic).
struct ConnGuard(std::sync::Arc<std::sync::atomic::AtomicUsize>);
impl Drop for ConnGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    }
}

fn handle_web_conn(
    mut stream: std::net::TcpStream,
    auth: &std::sync::Arc<Mutex<WebAuth>>,
    tx: &std::sync::mpsc::Sender<WebEvent>,
) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
    // Total read deadline: the 15 s timeout only bounds each
    // read() gap, so a slow-drip client could hold a conn slot
    // (and its upload buffer) forever.
    let deadline = Instant::now() + Duration::from_secs(30);
    // Read head (up to 16 KB) until CRLFCRLF, keep any body bytes
    // that arrived in the same segment.
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 4096];
    let head_end = loop {
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos + 4;
        }
        if buf.len() > 16384 {
            http_respond(&mut stream, "431 Request Header Fields Too Large", "text/plain", b"head too large");
            return;
        }
        let Some(rem) = deadline.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()) else {
            return;
        };
        let _ = stream.set_read_timeout(Some(rem.min(Duration::from_secs(15))));
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => return,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    };
    let head_text = String::from_utf8_lossy(&buf[..head_end]).into_owned();
    let Some(head) = parse_http_head(&head_text) else {
        http_respond(&mut stream, "400 Bad Request", "text/plain", b"bad request");
        return;
    };
    let route = head.path.split('?').next().unwrap_or("");
    match (head.method.as_str(), route) {
        ("GET", "/") | ("GET", "/index.html") => {
            let _ = tx.send(WebEvent::Status("phone connected".into()));
            http_respond(&mut stream, "200 OK", "text/html; charset=utf-8", WEB_HTML.as_bytes());
        }
        ("POST", "/upload") => {
            let (ok, rotated) = auth
                .lock()
                .map(|mut a| a.check(query_param(&head.path, "code")))
                .unwrap_or((false, false));
            if !ok {
                // Slow brute force down; the conn cap bounds how
                // many threads can be parked here at once.
                std::thread::sleep(Duration::from_millis(500));
                http_respond(&mut stream, "403 Forbidden", "text/plain", b"bad pairing code");
                let _ = tx.send(WebEvent::Status(
                    if rotated {
                        "bad codes: pairing code rotated".into()
                    } else {
                        "rejected: bad code".into()
                    },
                ));
                return;
            }
            if head.content_length == 0 || head.content_length > WEB_MAX_UPLOAD {
                http_respond(&mut stream, "413 Payload Too Large", "text/plain", b"size limit 8MB");
                return;
            }
            let mut body: Vec<u8> = buf[head_end..].to_vec();
            while body.len() < head.content_length {
                let Some(rem) = deadline.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()) else {
                    return;
                };
                let _ = stream.set_read_timeout(Some(rem.min(Duration::from_secs(15))));
                match stream.read(&mut chunk) {
                    Ok(0) | Err(_) => return,
                    Ok(n) => body.extend_from_slice(&chunk[..n]),
                }
            }
            body.truncate(head.content_length);
            if !is_web_upload_png(&body) {
                http_respond(
                    &mut stream,
                    "415 Unsupported Media Type",
                    "text/plain",
                    b"PNG 552x768 only",
                );
                let _ = tx.send(WebEvent::Status("rejected: PNG must be 552x768".into()));
                return;
            }
            let secs = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let dir = format!("{}/nova-images", home_dir());
            match save_web_upload(&dir, secs, &body) {
                Ok(path) => {
                    http_respond(&mut stream, "200 OK", "text/plain", b"ok");
                    let _ = tx.send(WebEvent::Received(path));
                }
                Err(e) => {
                    http_respond(&mut stream, "500 Internal Server Error", "text/plain", b"save failed");
                    let _ = tx.send(WebEvent::Status(format!("save failed: {e}")));
                }
            }
        }
        _ => http_respond(&mut stream, "404 Not Found", "text/plain", b"not found"),
    }
}

fn draw_web(fb: &mut Fb, app: &App, ip: Option<&str>, port: u16, code: &str, status: &str) {
    topbar(fb, "WEB UPLOAD", app.params.is_lab());
    card(fb, 5, CARD_Y, 310, CARD_H, false);
    section(fb, 12, 32, "PHONE BROWSER UPLOAD");
    match ip {
        Some(ip) => {
            fb.text(12, 48, "Open on phone (same Wi-Fi):", TEXT_SEC);
            fb.text_scaled(12, 64, &format!("{ip}:{port}"), ACCENT, 2);
        }
        None => {
            fb.text_scaled(12, 56, "NO NETWORK", RED, 2);
            fb.text(12, 84, "Connect Wi-Fi first, then reopen.", TEXT_SEC);
        }
    }
    fb.text(12, 104, "Pairing code:", TEXT_SEC);
    fb.text_scaled(118, 100, code, TEXT_PRI, 2);
    fb.text(12, 128, &fit_end(status, 296), TEXT_DIM);
    bottombar(fb, &[("Esc", "Stop server")]);
}

/// Web mode: serve until Esc (false) or an upload lands (true,
/// image becomes current and caller goes to Preview). The write
/// itself still needs the normal Preview confirmation on device.
fn run_web_ui(fb: &mut Fb, keys: &Receiver<KeyEvent>, app: &mut App) -> bool {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
        ^ (std::process::id() as u64) << 32;
    // NOVA_WEB_CODE overrides for host testing only.
    let code = std::env::var("NOVA_WEB_CODE")
        .ok()
        .filter(|c| c.len() == 4 && c.chars().all(|ch| ch.is_ascii_digit()))
        .unwrap_or_else(|| web_pair_code(seed));
    let listener = WEB_PORTS.iter().find_map(|&port| {
        std::net::TcpListener::bind(("0.0.0.0", port)).ok().map(|l| (l, port))
    });
    let Some((listener, port)) = listener else {
        draw_web(fb, app, None, 0, &code, "cannot bind port 8080-8084");
        fb.flush();
        wait_key(keys);
        return false;
    };
    let _ = listener.set_nonblocking(true);
    let stop = Arc::new(AtomicBool::new(false));
    let auth = Arc::new(Mutex::new(WebAuth { code, bad: 0 }));
    let active = Arc::new(AtomicUsize::new(0));
    let (tx, rx) = channel::<WebEvent>();
    {
        let stop = stop.clone();
        let auth = auth.clone();
        let active = active.clone();
        std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        // Cap concurrent handlers (memory + the
                        // bad-code sleep); excess gets a fast 503.
                        if active.fetch_add(1, Ordering::Relaxed) >= WEB_MAX_CONNS {
                            active.fetch_sub(1, Ordering::Relaxed);
                            http_respond(
                                &mut stream,
                                "503 Service Unavailable",
                                "text/plain",
                                b"busy",
                            );
                            continue;
                        }
                        let tx = tx.clone();
                        let auth = auth.clone();
                        let guard = ConnGuard(active.clone());
                        std::thread::spawn(move || {
                            let _guard = guard;
                            handle_web_conn(stream, &auth, &tx);
                        });
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(80));
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(200)),
                }
            }
        });
    }
    let ip = lan_ip();
    let mut status = "waiting for phone...".to_string();
    // Dirty-flag flush (SPI0 shared with LCD): redraw only when
    // the visible tuple (code, status, topbar clock) changes,
    // not every 150 ms poll.
    let mut drawn: Option<(String, String, String)> = None;
    let result = 'ui: loop {
        // Code may have rotated after repeated bad attempts.
        let code = auth
            .lock()
            .map(|a| a.code.clone())
            .unwrap_or_else(|_| "----".into());
        let key = (code.clone(), status.clone(), clock_hhmm());
        if drawn.as_ref() != Some(&key) {
            draw_web(fb, app, ip.as_deref(), port, &code, &status);
            fb.flush();
            drawn = Some(key);
        }
        match rx.recv_timeout(Duration::from_millis(150)) {
            Ok(WebEvent::Status(s)) => status = s,
            Ok(WebEvent::Received(path)) => break Some(path),
            Err(_) => {}
        }
        // Drain every queued key (press+release pairs, repeats)
        // so a stale Esc cannot sit behind other events and a
        // burst does not leak into the next screen.
        while let Ok(ev) = keys.try_recv() {
            if ev.pressed && matches!(ev.key, Key::Esc | Key::Char('q')) {
                break 'ui None;
            }
        }
    };
    stop.store(true, Ordering::Relaxed);
    let Some(path) = result else { return false };
    // Same become-current dance as Daily: replace same-path entry,
    // drop stale preview so Preview converts the fresh file.
    let label = path.rsplit('/').next().unwrap_or("web.png").to_string();
    let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    let choice = ImageChoice {
        label,
        path: Some(path.clone()),
        source: "web".into(),
        size,
        date: String::new(),
    };
    match app.images.iter().position(|i| i.path.as_deref() == Some(path.as_str())) {
        Some(pos) => {
            app.images[pos] = choice;
            app.img_sel = pos;
        }
        None => {
            app.images.insert(1.min(app.images.len()), choice);
            app.img_sel = 1.min(app.images.len() - 1);
        }
    }
    app.preview = None;
    app.preview_key = String::new();
    app.preview_err = None;
    app.confirm_stage = 0;
    true
}

// ---------- demo screens (host rendering, incl. boundary states) ----------
fn demo_app() -> App {
    App {
        params: Params::default(),
        images: vec![ImageChoice::builtin()],
        img_sel: 0,
        menu_sel: 0,
        param_sel: 0,
        advanced_unlocked: false,
        advanced_confirm: false,
        preview: None,
        preview_from: Screen::Home,
        preview_key: String::new(),
        preview_err: None,
        zoom: ZoomView::new(),
        confirm_stage: 0,
        scanning: false,
        scan_rx: None,
    }
}
fn demo_preview(ratio: f64, packets: usize) -> PreviewData {
    let (fw, fh) = (552usize, 768usize);
    let mut full = vec![WHITE; fw * fh];
    for y in 0..fh {
        for x in 0..fw {
            // border + cross + red band + yellow block: rotation and
            // pan direction are visible at a glance in demo shots.
            full[y * fw + x] = if x < 6 || y < 6 || x >= fw - 6 || y >= fh - 6 {
                BLACK
            } else if x == fw / 2 || y == fh / 3 {
                BLACK
            } else if (fh * 3 / 4..fh * 3 / 4 + 40).contains(&y) && (40..fw - 40).contains(&x) {
                RED
            } else if x < 120 && y < 120 {
                YELLOW
            } else {
                WHITE
            };
        }
    }
    PreviewData { stats: demo_stats(ratio, packets), thumb: demo_pixels(), full, fw, fh }
}
fn demo_pixels() -> Vec<u16> {
    let (pw, ph) = letterbox_fit(552, 768, PREVIEW_BOX.0, PREVIEW_BOX.1);
    let mut px = vec![WHITE; pw * ph];
    for y in 0..ph {
        for x in 0..pw {
            if x == 0 || y == 0 || x == pw - 1 || y == ph - 1 || x == pw / 2 || y == ph / 3 {
                px[y * pw + x] = BLACK;
            }
        }
    }
    for y in ph * 3 / 4..ph * 3 / 4 + 8 {
        for x in 8..pw - 8 {
            px[y * pw + x] = RED;
        }
    }
    px
}
fn demo_stats(ratio: f64, packets: usize) -> ImageStats {
    let total = 552 * 768usize;
    let nonwhite = (total as f64 * ratio) as usize;
    ImageStats {
        ratio,
        vadj: ratio * 0.15,
        hadj: ratio * 0.16,
        peak_vadj: ratio * 0.3,
        counts: [nonwhite * 3 / 4, total - nonwhite, nonwhite / 8, nonwhite / 8],
        packets,
    }
}
fn run_demo(fb: &mut Fb, keys: &Receiver<KeyEvent>, name: &str) {
    let mut app = demo_app();
    let write_lines: Vec<String> = vec![
        "writing: [built-in] Buzz card".into(),
        "pre 30s hold sleep 35s pass 1 d4 00 log screen".into(),
        "[  0.413s] RESULT: WAKE_OK chosen=0x7A after 1 rounds".into(),
        "[  0.725s] RESULT: AUTH_OK".into(),
        "[  0.726s] precharge: holding field 30 s before D3 (keep the case still)".into(),
        "[ 30.726s] phase D3: sending 103 packets".into(),
        "[ 33.744s] RESULT: D3_OK (103 packets in 3.0s)".into(),
        "[ 35.984s] hold mode=sleep: silent 35 s, no DE (keep still)".into(),
    ];
    match name {
        "font" => {
            topbar(fb, "FONT TEST", false);
            card(fb, 5, CARD_Y, 310, CARD_H, false);
            fb.text(12, 36, "gypqj Image coupling Buzz", TEXT_PRI);
            fb.text(12, 52, "png jpg gypsy query jumpy", TEXT_PRI);
            fb.text(12, 68, "trunc: mla-yige\u{2026}v0.6.2.png [nova-img]", TEXT_SEC);
            fb.text_scaled(12, 88, "gypz Buzz", ACCENT, 2);
            fb.text(12, 120, "abcdefghijklmnopqrstuvwxyz", TEXT_SEC);
            bottombar(fb, &[("Esc", "Exit")]);
        }
        "web" => {
            draw_web(fb, &app, Some("192.168.1.42"), 8080, "3721", "waiting for phone...");
        }
        "web-nonet" => {
            draw_web(fb, &app, None, 8080, "3721", "waiting for phone...");
        }
        "home" => {
            app.preview = Some(demo_preview(0.13, 103));
            app.preview_key = app.cur_image().key();
            app.draw_home(fb);
        }
        "home-lab" => {
            app.params.hold = Hold::Feed;
            app.preview = Some(demo_preview(0.13, 103));
            app.preview_key = app.cur_image().key();
            app.draw_home(fb);
        }
        "images" | "images-full" => {
            let names = [
                "mla-yige-yanshen-v0.6.2.png",
                "\u{7167}\u{7247}_\u{6d77}\u{8fb9}\u{65e5}\u{843d}_2026-12-22_final_v3.jpg",
                "IMG_20261222_154309_very_long_filename_here.jpg",
                "\u{4e2d}\u{6587}\u{6587}\u{4ef6}\u{540d}\u{6d4b}\u{8bd5}_v2.png",
                "cardputer-zero-on-desk-2026-12-20.jpg",
                "pebble-time-slidetag-album-cover-11.png",
                "\u{6b4c}\u{8bcd}\u{5361}\u{7247}_\u{5c11}\u{5e74}\u{7248}_v7.4.png",
                "holocubic-lyric-preview-frame-0042.png",
                "nova-case-first-write-success-photo.jpg",
                "garmin-265-apple-music-cover-test.png",
                "\u{9999}\u{6e2f}\u{884c}_\u{4e5d}\u{9f99}\u{57ce}\u{6cf0}\u{56fd}\u{83dc}.jpg",
                "zero-cellular-ui-reference-shot2.png",
                "buzz-message-card-bold-v0.5.0.png",
                "sg90-cc1101-chat-ack-test-result.jpg",
            ];
            let sources = ["nova-img", "Pictures", "USB", "nova-img"];
            app.images = names
                .iter()
                .enumerate()
                .map(|(i, n)| ImageChoice {
                    label: n.to_string(),
                    path: Some(format!(
                        "{}/{n}",
                        match sources[i % sources.len()] {
                            "Pictures" => "/home/pi/Pictures",
                            "USB" => "/media/usb0",
                            _ => "/home/pi/nova-images",
                        }
                    )),
                    source: sources[i % sources.len()].into(),
                    size: (120 + i * 37) as u64 * 1024,
                    date: "2026-12-22".into(),
                })
                .collect();
            app.images.insert(0, ImageChoice::builtin());
            app.img_sel = if name == "images-full" { 9 } else { 1 };
            app.draw_images(fb);
        }
        "preview" | "preview-orange" | "preview-red" | "preview-grey" => {
            let (ratio, packets) = match name {
                "preview-orange" => (0.55, 180), // v0.13.1 level-1 note
                "preview-red" => (0.75, 420), // v0.13.1 level-2 strong
                "preview-grey" => (0.17, 360),
                _ => (0.13, 103),
            };
            app.preview = Some(demo_preview(ratio, packets));
            app.preview_key = app.cur_image().key();
            // level-1 note (orange) has no confirm banner (v0.13.1)
            if name == "preview-red" || name == "preview-grey" {
                app.confirm_stage = 1;
            }
            app.draw_preview(fb);
        }
        "params" | "params-confirm" | "params-unlocked" => {
            if name == "params-confirm" {
                app.param_sel = ParamRow::Advanced.index();
                app.advanced_confirm = true;
            } else if name == "params-unlocked" {
                app.param_sel = ParamRow::HoldMode.index();
                app.advanced_unlocked = true;
                app.params.hold = Hold::Feed;
            }
            app.draw_params(fb);
        }
        "zoom-fit" | "zoom-in" | "zoom-rot90" | "zoom-pan" => {
            app.preview = Some(demo_preview(0.13, 103));
            app.preview_key = app.cur_image().key();
            app.zoom.reset(552, 768);
            match name {
                "zoom-in" => app.zoom.zoom_by(4, 552, 768),
                "zoom-rot90" => app.zoom.rotate(552, 768),
                "zoom-pan" => {
                    app.zoom.zoom_by(4, 552, 768);
                    app.zoom.pan(1, 1, 552, 768);
                    app.zoom.pan(1, 1, 552, 768);
                }
                _ => {}
            }
            draw_zoom(fb, &app);
        }
        "daily" => draw_daily_fetching(
            fb,
            &app,
            "Downloading daily 2026-12-24",
            3,
            &daily_sources_label(&daily_sources_from_config("")),
        ),
        "daily-mirror" => draw_daily_fetching(
            fb,
            &app,
            "Source 1 failed - trying mirror (2/2)",
            16,
            &daily_sources_label(&daily_sources_from_config("")),
        ),
        "preview-daily" => {
            app.images = vec![ImageChoice {
                label: "daily-2026-12-24.png".into(),
                path: Some("/home/pi/nova-images/daily-2026-12-24.png".into()),
                source: "nova-img".into(),
                size: 48 * 1024,
                date: "2026-12-24".into(),
            }];
            app.img_sel = 0;
            app.preview = Some(demo_preview(0.13, 103));
            app.preview_key = app.cur_image().key();
            app.draw_preview(fb);
        }
        "daily-error" => draw_daily_error(
            fb,
            &app,
            &DailyError::Offline("curl: (6) Could not resolve host".into()),
        ),
        "daily-error-404" => draw_daily_error(fb, &app, &DailyError::Http(404)),
        "daily-error-both" => draw_daily_error(
            fb,
            &app,
            &DailyError::AllSourcesFailed(
                Box::new(DailyError::Offline("curl: (6) Could not resolve host".into())),
                Box::new(DailyError::Http(404)),
            ),
        ),
        "scan" => draw_scan_screen(fb, &app, Some(18), 100, 18, 0, "", false),
        "scan-warn" => {
            app.preview = Some(demo_preview(0.38, 180));
            app.preview_key = app.cur_image().key();
            draw_scan_screen(fb, &app, Some(18), 100, 18, 0, "", false);
        }
        "scan-low" => draw_scan_screen(
            fb,
            &app,
            Some(7),
            45,
            12,
            0,
            "[  3.200s] coupling weak, move over camera frame",
            false,
        ),
        "write-send" => draw_write_screen(fb, &app, &WriteView {
            phase: "send", cur: 64, tot: 103, done: false, outcome: WriteOutcome::Failed, stopping: false, lines: &write_lines[..6], esc_frac: None,
            packets: 103, elapsed_secs: 32,
        }),
        "write-flush" => draw_write_screen(fb, &app, &WriteView {
            phase: "flush-hold", cur: 20, tot: 35, done: false, outcome: WriteOutcome::Failed, stopping: false, lines: &write_lines, esc_frac: None,
            packets: 103, elapsed_secs: 55,
        }),
        "write-hold" => draw_write_screen(fb, &app, &WriteView {
            phase: "hold", cur: 12, tot: 20, done: false, outcome: WriteOutcome::Failed, stopping: false, lines: &write_lines, esc_frac: None,
            packets: 103, elapsed_secs: 48,
        }),
        "write-done" => {
            let mut l = write_lines.clone();
            l.push("[ 63.716s] RESULT: WRITE_DONE (pass 1 D4 SW=9000)".into());
            draw_write_screen(fb, &app, &WriteView {
                phase: "done", cur: 20, tot: 20, done: true, outcome: WriteOutcome::Done, stopping: false, lines: &l, esc_frac: None,
                packets: 103, elapsed_secs: 63,
            });
        }
        "write-fail" => {
            let mut l = write_lines.clone();
            l.push("[ 41.479s] RESULT: WRITE_DONE (pass 1 D4 no answer)".into());
            l.push("nova-write exited: exit status: 1".into());
            draw_write_screen(fb, &app, &WriteView {
                phase: "d4", cur: 0, tot: 0, done: true, outcome: WriteOutcome::Failed, stopping: false, lines: &l, esc_frac: None,
                packets: 103, elapsed_secs: 41,
            });
        }
        "write-lowpower" => {
            let mut l = write_lines.clone();
            l.push("[ 63.716s] RESULT: WRITE_DONE (pass 1 D4 SW=68CA)".into());
            draw_write_screen(fb, &app, &WriteView {
                phase: "done", cur: 20, tot: 20, done: true,
                outcome: WriteOutcome::LowPower, stopping: false,
                lines: &l, esc_frac: None, packets: 103, elapsed_secs: 63,
            });
        }
        "write-stopping" => draw_write_screen(fb, &app, &WriteView {
            phase: "hold", cur: 8, tot: 20, done: false,
            outcome: WriteOutcome::Aborted, stopping: true,
            lines: &write_lines, esc_frac: None,
            packets: 103, elapsed_secs: 44,
        }),
        "write-abort" => draw_write_screen(fb, &app, &WriteView {
            phase: "hold", cur: 8, tot: 20, done: false, outcome: WriteOutcome::Failed, stopping: false, lines: &write_lines, esc_frac: Some(0.62),
            packets: 103, elapsed_secs: 44,
        }),
        "write-log" | "write-log-saved" => {
            let mut l = write_lines.clone();
            l.push("[ 63.716s] RESULT: WRITE_DONE (pass 1 D4 SW=9000); success is judged by the picture".into());
            l.push("nova-write exited: exit status: 0".into());
            let foot: &[(&str, &str)] = if name == "write-log-saved" {
                l.push(log_saved_line("/home/pi/nova-case-logs/nova-case-write-1797957767.log"));
                &[("F/X", "Scroll"), ("S", "Saved OK"), ("L/Esc", "Phase")]
            } else {
                &[("F/X", "Scroll"), ("S", "Save"), ("L/Esc", "Phase")]
            };
            draw_log_screen(fb, "WRITE > LOG", false, &l, foot, usize::MAX);
        }
        "write-abort-early" => draw_write_screen(fb, &app, &WriteView {
            phase: "send", cur: 20, tot: 103, done: false, outcome: WriteOutcome::Failed, stopping: false, lines: &write_lines[..6], esc_frac: Some(0.12),
            packets: 103, elapsed_secs: 33,
        }),
        _ => {
            topbar(fb, "DEMO ?", false);
            fb.text(12, 50, &format!("unknown demo: {name}"), RED);
            bottombar(fb, &[("Esc", "Exit")]);
        }
    }
    fb.flush();
    wait_key(keys);
}

// ---------- main ----------
/// Where Preview Esc goes: back to its origin screen (Home for
/// Daily/write entries, Images for the picker), never Preview itself.
fn preview_back_target(from: Screen) -> Screen {
    match from {
        Screen::Preview | Screen::Zoom => Screen::Images,
        other => other,
    }
}
fn goto_preview(app: &mut App, from: Screen) -> Screen {
    app.preview_from = from;
    app.confirm_stage = 0;
    if app.preview_key == app.cur_image().key() && app.preview.is_some() {
        app.preview_err = None;
        return Screen::Preview;
    }
    match make_preview(app.cur_image()) {
        Ok(p) => {
            app.preview = Some(p);
            app.preview_key = app.cur_image().key();
            app.preview_err = None;
        }
        Err(e) => {
            app.preview = None;
            app.preview_err = Some(e);
        }
    }
    Screen::Preview
}

/// Adjust the selected Params row, persisting hold time /
/// pre-flush (the only two config-backed params) on change.
fn adjust_param(app: &mut App, dir: i32) {
    let Some(row) = ParamRow::from_index(app.param_sel, app.advanced_unlocked) else {
        return;
    };
    app.params.adjust(row, dir, app.advanced_unlocked);
    match row {
        ParamRow::HoldTime => save_hold_seconds(app.params.hold_secs),
        ParamRow::PreFlush => save_pre_flush(app.params.pre_flush),
        _ => {}
    }
}

fn main() {
    if std::env::args().any(|a| a == "--version") {
        println!("nova-case-app v{VERSION}");
        return;
    }
    // Restore the launcher frame on panic too.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_fb_snapshot();
        default_hook(info);
    }));
    let mut fb = match Fb::open() {
        Ok(f) => f,
        Err(e) => {
            eprintln!("nova-case-app: cannot open framebuffer: {e}");
            std::process::exit(1);
        }
    };
    let keys = spawn_keys();
    // Wrapper reports sudo/permission failure on screen, never silent.
    if let Ok(msg) = std::env::var("NOVA_PERM_ERROR") {
        topbar(&mut fb, "PERMISSION ERROR", false);
        card(&mut fb, 5, CARD_Y, 310, CARD_H, false);
        section(&mut fb, 12, 32, "CANNOT ACCESS CAP / DISPLAY");
        for (i, l) in wrap_line(&msg, 48).iter().take(6).enumerate() {
            fb.text(12, 50 + i as i32 * 13, l, RED);
        }
        fb.text(12, 124, "check groups: spi gpio video input", TEXT_SEC);
        bottombar(&mut fb, &[("Esc", "Exit")]);
        fb.flush();
        wait_key(&keys);
        return;
    }
    if std::env::var_os("NOVA_FONT_TEST").is_some() {
        topbar(&mut fb, "FONT TEST", false);
        card(&mut fb, 5, CARD_Y, 310, CARD_H, false);
        fb.text(12, 36, "gypqj Image coupling Buzz", TEXT_PRI);
        fb.text(12, 52, "png jpg gypsy query jumpy", TEXT_PRI);
        fb.text_scaled(12, 72, "gypz Buzz", ACCENT, 2);
        fb.text(12, 104, "abcdefghijklmnopqrstuvwxyz", TEXT_SEC);
        fb.text(12, 120, "ABCDEFGHIJKLMNOPQRSTUVWXYZ", TEXT_SEC);
        bottombar(&mut fb, &[("Esc", "Exit")]);
        fb.flush();
        wait_key(&keys);
        return;
    }
    if let Ok(demo) = std::env::var("NOVA_DEMO") {
        run_demo(&mut fb, &keys, &demo);
        return;
    }
    let cap_check = cap_precheck();
    if std::env::var_os("NOVA_FB").is_none() && cap_check != CapCheck::Ok {
        topbar(&mut fb, "CAP NOT READY", false);
        card(&mut fb, 5, CARD_Y, 310, CARD_H, false);
        section(&mut fb, 12, 32, "CAP NODE CHECK FAILED");
        for (i, l) in cap_check_lines(&cap_check).iter().take(5).enumerate() {
            fb.text(12, 50 + i as i32 * 14, &fit_end(l, 296), if i == 0 { RED } else { TEXT_SEC });
        }
        fb.text(12, 126, "needs groups spi gpio video input", TEXT_SEC);
        bottombar(&mut fb, &[("Enter", "Continue anyway"), ("Esc", "Exit")]);
        fb.flush();
        loop {
            match keys.recv() {
                Ok(ev) if ev.pressed && ev.key == Key::Enter => break,
                Ok(ev) if ev.pressed && ev.key == Key::Esc => return,
                Ok(_) => {}
                Err(_) => return,
            }
        }
    }
    let mut app = App {
        params: Params {
            hold_secs: config_hold_seconds(),
            pre_flush: config_pre_flush(),
            ..Params::default()
        }, // expert layer always starts locked/default
        images: vec![ImageChoice::builtin()],
        img_sel: 0,
        menu_sel: 0,
        param_sel: 0,
        advanced_unlocked: false,
        advanced_confirm: false,
        preview: None,
        preview_from: Screen::Home,
        preview_key: String::new(),
        preview_err: None,
        zoom: ZoomView::new(),
        confirm_stage: 0,
        scanning: false,
        scan_rx: None,
    };
    // Precheck summary for the built-in card on Home (fast, no hardware).
    if let Ok(p) = make_preview(app.cur_image()) {
        app.preview = Some(p);
        app.preview_key = app.cur_image().key();
    }
    app.start_image_scan();
    let mut screen = Screen::Home;
    let mut last_clock = clock_hhmm();
    loop {
        match screen {
            Screen::Home => app.draw_home(&mut fb),
            Screen::Images => app.draw_images(&mut fb),
            Screen::Preview => app.draw_preview(&mut fb),
            Screen::Zoom => draw_zoom(&mut fb, &app),
            Screen::Params => app.draw_params(&mut fb),
        }
        fb.flush();
        // Event-driven: wake on key, image-scan completion, or clock tick.
        let ev = match keys.recv_timeout(Duration::from_millis(250)) {
            Ok(ev) => Some(ev),
            Err(_) => None,
        };
        let scan_done = app.poll_image_scan();
        let clk = clock_hhmm();
        if ev.is_none() && !scan_done && clk == last_clock && !app.scanning {
            continue;
        }
        last_clock = clk;
        let Some(ev) = ev else { continue };
        if !ev.pressed {
            continue;
        }
        let key = ev.key;
        match screen {
            Screen::Home => match key {
                Key::Up | Key::Char('k') => app.menu_sel = (app.menu_sel + 6) % 7,
                Key::Down | Key::Char('j') => app.menu_sel = (app.menu_sel + 1) % 7,
                Key::Char('q') => return,
                // 'd' was unbound everywhere (FXZC arrows, W/S/I/P/L/Q)
                Key::Char('d') => {
                    if run_daily_ui(&mut fb, &keys, &mut app, false) {
                        screen = goto_preview(&mut app, Screen::Home);
                    }
                }
                // 'r' unbound on Home (Images=rescan, Zoom=rotate):
                // force re-download today's daily card past the cache.
                Key::Char('r') => {
                    if run_daily_ui(&mut fb, &keys, &mut app, true) {
                        screen = goto_preview(&mut app, Screen::Home);
                    }
                }
                Key::Char('u') => {
                    if run_web_ui(&mut fb, &keys, &mut app) {
                        screen = goto_preview(&mut app, Screen::Home);
                    }
                }
                Key::Char('w') => screen = goto_preview(&mut app, Screen::Home),
                Key::Char('s') => {
                    if let ScanOutcome::WriteNow = run_scan_ui(&mut fb, &keys, &app) {
                        screen = goto_preview(&mut app, Screen::Home);
                        maybe_write(&mut fb, &keys, &mut app, &mut screen);
                    }
                }
                Key::Char('i') => {
                    app.start_image_scan();
                    screen = Screen::Images;
                }
                Key::Char('p') => screen = Screen::Params,
                Key::Char('l') => app.params.save_log = !app.params.save_log,
                Key::Enter => match app.menu_sel {
                    0 => screen = goto_preview(&mut app, Screen::Home),
                    1 => {
                        if let ScanOutcome::WriteNow = run_scan_ui(&mut fb, &keys, &app) {
                            screen = goto_preview(&mut app, Screen::Home);
                            maybe_write(&mut fb, &keys, &mut app, &mut screen);
                        }
                    }
                    2 => {
                        if run_daily_ui(&mut fb, &keys, &mut app, false) {
                            screen = goto_preview(&mut app, Screen::Home);
                        }
                    }
                    3 => {
                        if run_web_ui(&mut fb, &keys, &mut app) {
                            screen = goto_preview(&mut app, Screen::Home);
                        }
                    }
                    4 => {
                        app.start_image_scan();
                        screen = Screen::Images;
                    }
                    5 => screen = Screen::Params,
                    _ => return,
                },
                _ => {}
            },
            Screen::Images => match key {
                Key::Up | Key::Char('k') => {
                    app.img_sel = (app.img_sel + app.images.len() - 1) % app.images.len()
                }
                Key::Down | Key::Char('j') => app.img_sel = (app.img_sel + 1) % app.images.len(),
                Key::Char('r') => app.start_image_scan(),
                Key::Enter => screen = goto_preview(&mut app, Screen::Images),
                Key::Esc | Key::Char('q') => screen = Screen::Home,
                _ => {}
            },
            Screen::Preview => match key {
                Key::Esc | Key::Char('q') => {
                    app.confirm_stage = 0;
                    screen = preview_back_target(app.preview_from);
                }
                Key::Char('s') => {
                    if let ScanOutcome::WriteNow = run_scan_ui(&mut fb, &keys, &app) {
                        maybe_write(&mut fb, &keys, &mut app, &mut screen);
                    }
                }
                Key::Char('r') => {
                    // Re-fetch only makes sense for the daily card;
                    // other images ignore R here.
                    let is_daily = is_daily_path(app.cur_image().path.as_deref());
                    if is_daily && run_daily_ui(&mut fb, &keys, &mut app, true) {
                        let from = app.preview_from;
                        screen = goto_preview(&mut app, from);
                    }
                }
                Key::Char('v') => {
                    if let Some(pd) = &app.preview {
                        let (fw, fh) = (pd.fw, pd.fh);
                        app.zoom.reset(fw, fh);
                        screen = Screen::Zoom;
                    }
                }
                Key::Enter | Key::Char('y') => {
                    maybe_write(&mut fb, &keys, &mut app, &mut screen);
                }
                _ => {}
            },
            Screen::Zoom => {
                let dims = app.preview.as_ref().map(|pd| (pd.fw, pd.fh));
                match key {
                    Key::Esc | Key::Char('q') | Key::Char('v') => screen = Screen::Preview,
                    _ => {
                        if let Some((fw, fh)) = dims {
                            match key {
                                Key::Up | Key::Char('k') => app.zoom.pan(0, -1, fw, fh),
                                Key::Down | Key::Char('j') => app.zoom.pan(0, 1, fw, fh),
                                Key::Left | Key::Char('h') => app.zoom.pan(-1, 0, fw, fh),
                                Key::Right | Key::Char('l') => app.zoom.pan(1, 0, fw, fh),
                                Key::Char('i') | Key::Char('+') => app.zoom.zoom_by(1, fw, fh),
                                Key::Char('o') | Key::Char('-') => app.zoom.zoom_by(-1, fw, fh),
                                Key::Char('r') => app.zoom.rotate(fw, fh),
                                _ => {}
                            }
                        }
                    }
                }
            }
            Screen::Params => match key {
                Key::Up | Key::Char('k') => {
                    let n = Params::row_count(app.advanced_unlocked);
                    app.param_sel = (app.param_sel + n - 1) % n;
                    app.advanced_confirm = false;
                }
                Key::Down | Key::Char('j') => {
                    let n = Params::row_count(app.advanced_unlocked);
                    app.param_sel = (app.param_sel + 1) % n;
                    app.advanced_confirm = false;
                }
                Key::Left | Key::Char('h') => adjust_param(&mut app, -1),
                Key::Right | Key::Char('l') => adjust_param(&mut app, 1),
                Key::Enter => {
                    if app.param_sel == ParamRow::Advanced.index() {
                        if app.advanced_unlocked {
                            app.advanced_unlocked = false;
                            app.param_sel = ParamRow::Advanced.index();
                        } else if app.advanced_confirm {
                            app.advanced_unlocked = true;
                            app.advanced_confirm = false;
                        } else {
                            app.advanced_confirm = true;
                        }
                    } else {
                        adjust_param(&mut app, 1);
                    }
                }
                Key::Esc | Key::Char('q') => {
                    // Re-lock expert layer on exit (values stay for
                    // this run only; restart restores defaults).
                    app.advanced_unlocked = false;
                    app.advanced_confirm = false;
                    app.param_sel = app.param_sel.min(ParamRow::Advanced.index());
                    screen = Screen::Home;
                }
                _ => {}
            },
        }
    }
}

/// Write from Preview honouring the dual-dimension warning confirm.
fn maybe_write(fb: &mut Fb, keys: &Receiver<KeyEvent>, app: &mut App, screen: &mut Screen) {
    let lvl = app
        .preview
        .as_ref()
        .map(|pd| warning_level(pd.stats.vadj, pd.stats.hadj, pd.stats.peak_vadj).level)
        .unwrap_or(0);
    if app.preview.is_none() {
        return;
    }
    // Only strong warnings (level 2) gate behind a confirm press;
    // level-1 is a hint, never an intercept (v0.13.1).
    if lvl >= 2 && app.confirm_stage == 0 {
        app.confirm_stage = 1;
        *screen = Screen::Preview;
        return;
    }
    app.confirm_stage = 0;
    run_write_ui(fb, keys, app);
    *screen = Screen::Home;
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn web_http_parse_and_code() {
        let h = parse_http_head(
            "POST /upload?code=3721 HTTP/1.1\r\nHost: x\r\nContent-Length: 1234\r\n\r\n",
        )
        .unwrap();
        assert_eq!(h.method, "POST");
        assert_eq!(h.content_length, 1234);
        assert_eq!(query_param(&h.path, "code"), Some("3721"));
        assert_eq!(query_param(&h.path, "nope"), None);
        assert!(parse_http_head("garbage").is_none());
        assert!(parse_http_head("GET http://evil/ HTTP/1.1").is_none());
        // pairing code always 4 digits, seed-sensitive
        for seed in [0u64, 1, 42, u64::MAX] {
            let c = web_pair_code(seed);
            assert_eq!(c.len(), 4);
            assert!(c.chars().all(|ch| ch.is_ascii_digit()), "{c}");
        }
        assert_ne!(web_pair_code(1), web_pair_code(2));
    }

    #[test]
    fn web_upload_validation_and_nearest() {
        assert!(is_png(b"\x89PNG\r\n\x1a\nrest"));
        assert!(!is_png(b"\xff\xd8\xff jpeg"));
        assert!(!is_png(b""));
        assert_eq!(web_save_name(1798300000), "web-1798300000.png");
        assert!(is_web_path(Some("/home/pi/nova-images/web-1798300000.png")));
        assert!(!is_web_path(Some("/home/pi/nova-images/webcam.png")));
        assert!(!is_web_path(None));
        // web uploads are pre-dithered: nearest in write+preview
        let img = ImageChoice {
            label: "web-1798300000.png".into(),
            path: Some("/home/pi/nova-images/web-1798300000.png".into()),
            source: "web".into(),
            size: 1,
            date: String::new(),
        };
        assert!(use_nearest(&img));
        assert!(write_args(&Params::default(), &img, &None).iter().any(|s| s == "--nearest"));
        assert!(preview_args(&img, "/tmp/p.png").iter().any(|s| s == "--nearest"));
        // page carries the same palette as nova-write
        assert!(WEB_HTML.contains("[245,205,0]") && WEB_HTML.contains("[200,0,0]"));
        assert!(WEB_HTML.contains("552") && WEB_HTML.contains("/upload?code="));
        // Simplified 2 rows + status + collapsed details drawer.
        for id in ["dt-bayer", "bamp", "st-tex", "st-orig", "dt-atk", "dt-floyd", "dt-cluster"] {
            assert!(!WEB_HTML.contains(id), "stale control {id}");
        }
        for needle in ["人像/自然", "风景/鲜艳", "手绘/淡彩", "水墨", "精细微调", "切低扰动稳刷", "lineBoost", "peakVAdj", "brick-low", "skinStrength", "整幅留白 (contain)", "fit-contain", "Math.min(W/iw,H/ih)", "setFitMode", "dt-chromamix", "ditherChromaMix"] {
            assert!(WEB_HTML.contains(needle), "missing {needle}");
        }
        // IHDR size gate: only exactly 552x768 passes
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        png.extend_from_slice(&13u32.to_be_bytes());
        png.extend_from_slice(b"IHDR");
        png.extend_from_slice(&552u32.to_be_bytes());
        png.extend_from_slice(&768u32.to_be_bytes());
        assert_eq!(png_dimensions(&png), Some((552, 768)));
        assert!(is_web_upload_png(&png));
        let mut small = png.clone();
        small[18] = 0x01; // width 552 -> 296
        assert!(!is_web_upload_png(&small));
        assert!(!is_web_upload_png(b"\x89PNG\r\n\x1a\nrest"));
        assert_eq!(png_dimensions(b""), None);
    }

    #[test]
    fn web_auth_rotation_and_atomic_save() {
        let mut auth = WebAuth { code: "1234".into(), bad: 0 };
        // correct code resets the consecutive-failure count
        for _ in 0..4 {
            assert_eq!(auth.check(Some("9999")), (false, false));
        }
        assert_eq!(auth.check(Some("1234")), (true, false));
        assert_eq!(auth.bad, 0);
        // 5th consecutive bad code rotates to a different code
        let mut rotated = false;
        for _ in 0..WEB_BAD_CODE_LIMIT {
            rotated = auth.check(Some("9999")).1;
        }
        assert!(rotated);
        assert_ne!(auth.code, "1234");
        assert_eq!(auth.check(Some("1234")), (false, false));
        // same-second uploads do not clobber each other
        let dir = std::env::temp_dir().join(format!("nova-web-test-{}", std::process::id()));
        let d = dir.to_string_lossy().to_string();
        let a = save_web_upload(&d, 1798300000, b"first").unwrap();
        let b = save_web_upload(&d, 1798300000, b"second").unwrap();
        assert_ne!(a, b);
        assert!(a.ends_with("web-1798300000.png"), "{a}");
        assert!(b.ends_with("web-1798300000-2.png"), "{b}");
        assert_eq!(std::fs::read(&a).unwrap(), b"first");
        assert_eq!(std::fs::read(&b).unwrap(), b"second");
        // no temp files left behind
        assert!(std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .all(|e| !e.file_name().to_string_lossy().contains(".tmp")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn lan_ip_pick_prefers_wlan0() {
        use std::net::Ipv4Addr;
        let cands = vec![
            ("eth0".to_string(), Ipv4Addr::new(192, 168, 1, 10)),
            ("wlan0".to_string(), Ipv4Addr::new(192, 168, 1, 42)),
            ("lo".to_string(), Ipv4Addr::new(127, 0, 0, 1)),
        ];
        assert_eq!(pick_lan_ip(&cands), Some(Ipv4Addr::new(192, 168, 1, 42)));
        // link-local wlan0 loses to a routable wired address
        let cands = vec![
            ("wlan0".to_string(), Ipv4Addr::new(169, 254, 1, 2)),
            ("eth0".to_string(), Ipv4Addr::new(10, 0, 0, 5)),
        ];
        assert_eq!(pick_lan_ip(&cands), Some(Ipv4Addr::new(10, 0, 0, 5)));
        assert_eq!(pick_lan_ip(&[]), None);
        assert_eq!(
            pick_lan_ip(&[("lo".to_string(), Ipv4Addr::new(127, 0, 0, 1))]),
            None
        );
    }

    #[test]
    fn cap_precheck_classification() {
        use std::io::ErrorKind::*;
        assert_eq!(
            classify_cap_error("/dev/spidev0.2", NotFound),
            CapCheck::Missing("/dev/spidev0.2".into())
        );
        assert_eq!(
            classify_cap_error("/dev/gpiochip0", PermissionDenied),
            CapCheck::NoAccess("/dev/gpiochip0".into())
        );
        assert!(matches!(
            classify_cap_error("/dev/spidev0.2", Other),
            CapCheck::Other(_, _)
        ));
        assert!(cap_check_lines(&CapCheck::Missing("/dev/spidev0.2".into()))
            .iter()
            .any(|l| l.contains("nova-case-overlay.service")));
        assert!(cap_check_lines(&CapCheck::NoAccess("/dev/gpiochip0".into()))
            .iter()
            .any(|l| l.contains("gpiochip0")));
        // Node list covers SPI + GPIO + 5V rail.
        assert_eq!(CAP_NODES.len(), 3);
        assert!(CAP_NODES.contains(&"/dev/spidev0.2"));
        assert!(CAP_NODES.contains(&"/dev/gpiochip0"));
        assert!(CAP_NODES.iter().any(|p| p.contains("ext_5v_out")));
        assert!(cap_check_lines(&CapCheck::Missing(
            "/sys/class/leds/ext_5v_out/brightness".into()
        ))
        .iter()
        .any(|l| l.contains("ext_5v_out")));
        assert!(cap_check_lines(&CapCheck::Ok).is_empty());
    }

    #[test]
    fn terminal_phase_bar_marks_d4() {
        // LOW POWER/FAILED arrive phase=done (pi=6): D4 pill (index
        // 4) must be amber/red, not mint like the rest.
        assert_eq!(phase_cell(4, 6, true, WriteOutcome::LowPower).1, AMBER);
        assert_eq!(phase_cell(4, 6, true, WriteOutcome::Failed).1, RED);
        assert_eq!(phase_cell(5, 6, true, WriteOutcome::LowPower).1, ACCENT);
        assert_eq!(phase_cell(4, 6, true, WriteOutcome::Done).1, ACCENT);
        // In-progress D4 / FLUSH stay the current (mint fill) pill.
        assert_eq!(phase_cell(4, 4, false, WriteOutcome::Failed).0, ACCENT);
        assert_eq!(phase_cell(2, 2, false, WriteOutcome::Failed).0, ACCENT);
    }

    #[test]
    fn drain_waits_for_late_final_lines() {
        // Simulate the race: child already reaped, reader thread
        // delivers RESULT/@EVT a few ms later, then EOF (tx drop).
        let (tx, rx) = channel::<String>();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(30));
            let _ = tx.send("[63s] RESULT: WRITE_DONE (pass 1 D4 SW=9000)".into());
            let _ = tx.send("@EVT phase=done cur=20 tot=20".into());
        });
        let mut lines: Vec<String> = Vec::new();
        let (mut phase, mut cur, mut tot, mut aborted) =
            ("hold".to_string(), 0u64, 0u64, false);
        drain_child_output(
            &rx,
            &mut lines,
            &mut phase,
            &mut cur,
            &mut tot,
            &mut aborted,
            Duration::from_millis(500),
        );
        assert_eq!(phase, "done");
        assert_eq!((cur, tot), (20, 20));
        assert!(!aborted);
        assert_eq!(
            classify_write_outcome(&lines, true, aborted),
            WriteOutcome::Done
        );
    }

    #[test]
    fn drain_backstop_timeout_and_aborted_event() {
        // Aborted event is latched; a sender that never disconnects
        // is cut off by the backstop timeout instead of hanging.
        let (tx, rx) = channel::<String>();
        tx.send("@EVT phase=aborted at=d4".into()).unwrap();
        let mut lines: Vec<String> = Vec::new();
        let (mut phase, mut cur, mut tot, mut aborted) =
            ("d4".to_string(), 0u64, 0u64, false);
        let t0 = Instant::now();
        drain_child_output(
            &rx,
            &mut lines,
            &mut phase,
            &mut cur,
            &mut tot,
            &mut aborted,
            Duration::from_millis(60),
        );
        assert!(aborted);
        assert!(lines.is_empty());
        assert!(t0.elapsed() < Duration::from_millis(500));
        drop(tx);
    }

    #[test]
    fn write_done_outcome_classification() {
        let v = |l: &str| vec![l.to_string()];
        assert_eq!(
            classify_write_outcome(&v("[63s] RESULT: WRITE_DONE (pass 1 D4 SW=9000)"), true, false),
            WriteOutcome::Done
        );
        // 68CA / no-answer WRITE_DONE must not read as success.
        assert_eq!(
            classify_write_outcome(&v("RESULT: WRITE_DONE (pass 1 D4 SW=68CA)"), true, false),
            WriteOutcome::LowPower
        );
        assert_eq!(
            classify_write_outcome(&v("RESULT: WRITE_DONE (pass 1 D4 no answer)"), true, false),
            WriteOutcome::Failed
        );
        assert_eq!(
            classify_write_outcome(&v("RESULT: WRITE_DONE (pass 2 D4 SW=6F00)"), true, false),
            WriteOutcome::Failed
        );
        // SW=9000 but dirty exit, and missing WRITE_DONE: failed.
        assert_eq!(
            classify_write_outcome(&v("RESULT: WRITE_DONE (pass 1 D4 SW=9000)"), false, false),
            WriteOutcome::Failed
        );
        assert_eq!(
            classify_write_outcome(&v("RESULT: D3_FAIL"), true, false),
            WriteOutcome::Failed
        );
        assert_eq!(
            classify_write_outcome(&v("RESULT: ABORTED"), false, true),
            WriteOutcome::Aborted
        );
        // Last WRITE_DONE wins (multi-pass).
        let lines = vec![
            "RESULT: WRITE_DONE (pass 1 D4 SW=9000)".to_string(),
            "RESULT: WRITE_DONE (pass 2 D4 SW=68CA)".to_string(),
        ];
        assert_eq!(classify_write_outcome(&lines, true, false), WriteOutcome::LowPower);
        assert!((2500..=3000).contains(&ABORT_GRACE_MS));
    }

    #[test]
    fn preview_esc_returns_to_origin() {
        assert_eq!(preview_back_target(Screen::Home), Screen::Home);
        assert_eq!(preview_back_target(Screen::Images), Screen::Images);
        assert_eq!(preview_back_target(Screen::Params), Screen::Params);
        assert_eq!(preview_back_target(Screen::Preview), Screen::Images);
        assert_eq!(preview_back_target(Screen::Zoom), Screen::Images);
    }

    #[test]
    fn text_w_weight_and_d3_offsets() {
        assert_eq!(text_w("", false), 0);
        assert_eq!(text_w("", true), 0);
        // Regular never wider than bold for same string (host may
        // lack fonts, then both are 0 and this still holds).
        assert!(text_w("Write anyway (WARN)", false) <= text_w("Write anyway (WARN)", true));
        assert_eq!(d3_line_offsets(20, 30, 70), (20, 50, 120));
    }

    #[test]
    fn temp_paths_carry_pid_and_scan_warn_label() {
        let pid = std::process::id().to_string();
        assert!(preview_temp_path().to_string_lossy().contains(&pid));
        assert!(wget_temp_path().contains(&pid));
        assert_eq!(scan_write_label(true, false), "Write Now");
        assert_eq!(scan_write_label(true, true), "Write (WARN)");
        assert_eq!(scan_write_label(false, true), "Write anyway (WARN)");
        assert_eq!(scan_write_label(false, false), "Write anyway");
    }

    #[test]
    fn warning_edge_and_vadj_criterion() {
        // OK: edge<=16%, vAdj<=14%; peakVAdj alone NEVER warns (52% measured pass).
        assert_eq!(warning_level(0.10, 0.06, 0.52).level, 0);
        assert_eq!(warning_level(0.14, 0.02, 0.99).level, 0);
        // WARN above edge 16% or vAdj 14%, but below HIGH edge 24% / vAdj 20%.
        assert_eq!(warning_level(0.10, 0.0601, 0.14).level, 1);
        assert_eq!(warning_level(0.1401, 0.01, 0.14).level, 1);
        assert_eq!(warning_level(0.0592, 0.1073, 0.1042).level, 1); // amp12 edge 16.65% -> WARN
        assert_eq!(warning_level(0.0614, 0.1156, 0.1067).level, 1); // amp14 edge 17.70% -> WARN
        assert_eq!(warning_level(0.1599, 0.0618, 0.2096).level, 1); // yr-vadj16 edge 22.17% WARN not HIGH
        // Exact HIGH boundaries edge=24%, vAdj=20% are still WARN; strictly above -> HIGH.
        assert_eq!(warning_level(0.14, 0.10, 0.99).level, 1);
        assert_eq!(warning_level(0.14, 0.1001, 0.01).level, 2);
        assert_eq!(warning_level(0.20, 0.02, 0.52).level, 1);
        assert_eq!(warning_level(0.2001, 0.0, 0.01).level, 2);
        assert_eq!(warning_level(0.16, 0.168, 0.52).level, 2); // edge 32.8% HIGH
    }

    #[test]
    fn parse_stats_line() {
        let s = "image: x; non-white ratio 69.6% (black 104798 / white 129055 / yellow 145321 / red 44762), vadj=6.90% hadj=8.30% peak_vadj=14.25%, LZO compressed 43513 bytes in 204 D3 packets";
        let st = parse_stats(s).unwrap();
        assert!((st.ratio - 0.696).abs() < 1e-9);
        assert!((st.vadj - 0.069).abs() < 1e-9);
        assert!((st.hadj - 0.083).abs() < 1e-9);
        assert!((st.peak_vadj - 0.1425).abs() < 1e-9);
        let ev = parse_stats("@EVT stats ratio=69.60 vadj=6.90 hadj=8.30 peak_vadj=14.25 packets=204 black=104798 white=129055 yellow=145321 red=44762").unwrap();
        assert_eq!(ev, st);
        assert_eq!(st.counts, [104798, 129055, 145321, 44762]);
        assert_eq!(st.packets, 204);
        // old log lines without vAdj still parse (vadj 0)
        let old = "image: x; non-white ratio 17.0% (black 1 / white 2 / yellow 3 / red 4), LZO compressed 10 bytes in 5 D3 packets";
        assert_eq!(parse_stats(old).unwrap().vadj, 0.0);
        // Reordered key=value fields: vadj= must not match peak_vadj= suffix.
        let reordered = parse_stats("@EVT stats peak_vadj=19.50 vadj=7.25 ratio=40.00 hadj=5.00 packets=100").unwrap();
        assert!((reordered.vadj - 0.0725).abs() < 1e-12);
        assert!((reordered.peak_vadj - 0.195).abs() < 1e-12);
    }

    #[test]
    fn parse_scan_status() {
        let (rate, score, peak) =
            parse_scan_line("  100%   7 11  18/26 [##################--------]  peak 18@1335 (100%)  aux=0x00 gain=0x00")
                .unwrap();
        assert_eq!(rate, 100);
        assert_eq!(score, Some(18));
        assert!(peak.contains("18@1335"));
        let (_, score2, _) =
            parse_scan_line("    0%  ----  --/26 [--------------------------]  peak --  (no answer)").unwrap();
        assert_eq!(score2, None);
    }

    #[test]
    fn parse_events() {
        assert_eq!(
            parse_event("@EVT phase=hold cur=14 tot=20"),
            Some(Evt::Phase { phase: "hold".into(), cur: 14, tot: 20 })
        );
        // old format without gain= still parses (gain 0)
        assert_eq!(
            parse_event("@EVT scan score=18 rate=100 peak=18 round=42"),
            Some(Evt::Scan { score: 18, rate: 100, peak: 18, gain: 0 })
        );
        // new format: decimal and hex gain both accepted
        assert_eq!(
            parse_event("@EVT scan score=17 rate=100 peak=17 gain=3 round=42"),
            Some(Evt::Scan { score: 17, rate: 100, peak: 17, gain: 3 })
        );
        assert_eq!(
            parse_event("@EVT scan score=-1 rate=0 peak=17 gain=0x02"),
            Some(Evt::Scan { score: -1, rate: 0, peak: 17, gain: 2 })
        );
        assert_eq!(parse_scan_gain(" 100% 18/26 peak 18 aux=0x00 gain=0x03"), 3);
        assert_eq!(parse_scan_gain(" 100% 18/26 peak 18"), 0);
        assert_eq!(
            parse_event("@EVT phase=aborted at=hold"),
            Some(Evt::Aborted { phase: "hold".into() })
        );
        assert_eq!(parse_event("[  1.000s] normal log"), None);
        assert_eq!(parse_event("@EVT stats ratio=13.0 packets=103"), None);
    }

    #[test]
    fn params_defaults_expert_lock_and_reset() {
        let mut p = Params::default();
        assert_eq!(p.precharge, 30);
        assert_eq!(p.hold, Hold::Sleep);
        assert_eq!(p.passes, 1);
        assert_eq!(p.hold_secs, 35);
        // hold time cycles the offered choices
        p.adjust(ParamRow::HoldTime, 1, false);
        assert_eq!(p.hold_secs, 40);
        p.adjust(ParamRow::HoldTime, -1, false);
        p.adjust(ParamRow::HoldTime, -1, false);
        assert_eq!(p.hold_secs, 30);
        assert_eq!(p.d4_byte, 0x00); // pwr-check default v0.14.8
        assert!(!p.save_log);
        assert!(!p.is_lab());
        // precharge floor locked at 15 s
        for _ in 0..10 {
            p.adjust(ParamRow::Precharge, -1, false);
        }
        assert_eq!(p.precharge, 15);
        // Advanced header itself adjusts nothing; expert rows
        // (hold mode, d4, tx) are inert while locked. (The old
        // numeric test used rows 5/6 here and never touched d4.)
        p.adjust(ParamRow::Advanced, 1, false);
        p.adjust(ParamRow::HoldMode, 1, false);
        assert_eq!(p.hold, Hold::Sleep);
        p.adjust(ParamRow::D4Byte, 1, false);
        assert_eq!(p.d4_byte, 0x00);
        p.adjust(ParamRow::TxDriver, 1, false);
        assert_eq!(p.tx_driver, None);
        // unlocked expert changes + lab flag + reset
        p.adjust(ParamRow::HoldMode, 1, true);
        assert_eq!(p.hold, Hold::Feed);
        assert!(p.is_lab());
        p.adjust(ParamRow::D4Byte, 1, true);
        assert_eq!(p.d4_byte, 0x80); // no-check fallback = lab
        assert!(p.is_lab());
        p.adjust(ParamRow::D4Byte, 1, true);
        assert_eq!(p.d4_byte, 0x00);
        // TX driver cycles d_res steps D0/D1/D2/D4, never D8/E0
        let mut seen = Vec::new();
        for _ in 0..5 {
            p.adjust(ParamRow::TxDriver, 1, true);
            seen.push(p.tx_driver);
        }
        assert_eq!(
            seen,
            vec![Some(0xD0), Some(0xD1), Some(0xD2), Some(0xD4), None]
        );
        // legacy D8/E0 values snap back in instead of panicking
        p.tx_driver = Some(0xD8);
        p.adjust(ParamRow::TxDriver, 1, true);
        assert_eq!(p.tx_driver, Some(0xD0));
        p.tx_driver = Some(0xE0);
        p.adjust(ParamRow::TxDriver, -1, true);
        assert_eq!(p.tx_driver, Some(0xD4));
        p.reset_expert();
        assert_eq!(p.hold, Hold::Sleep);
        assert_eq!(p.d4_byte, 0x00);
        assert_eq!(p.tx_driver, None);
        assert!(!p.is_lab());
        assert_eq!(Params::row_count(false), 6);
        assert_eq!(Params::row_count(true), 9);
        // row index round-trip; expert rows hidden while locked
        for row in ParamRow::ALL {
            assert_eq!(ParamRow::from_index(row.index(), true), Some(row));
        }
        assert_eq!(ParamRow::from_index(ParamRow::D4Byte.index(), false), None);
        assert_eq!(
            ParamRow::from_index(ParamRow::Advanced.index(), false),
            Some(ParamRow::Advanced)
        );
    }

    #[test]
    fn params_layout_fits_card() {
        // 9 unlocked rows: selection rect of the last row must
        // stay inside the card and clear of the bottom bar.
        let (pitch, y0) = params_layout(9);
        let last_y = y0 + 8 * pitch;
        assert!(y0 - 2 >= CARD_Y, "first rect above card");
        assert!(last_y - 2 + pitch + 2 <= CARD_Y + CARD_H, "last rect {last_y}");
        assert!(last_y - 2 + pitch + 2 < BOT_Y);
        let (pitch, y0) = params_layout(6);
        assert!(y0 + 5 * pitch - 2 + pitch + 2 <= CARD_Y + CARD_H);
    }

    #[test]
    fn write_args_settled_recipe() {
        let p = Params::default();
        let img = ImageChoice {
            label: "x".into(),
            path: Some("/tmp/x.jpg".into()),
            source: "t".into(),
            size: 0,
            date: String::new(),
        };
        let a = write_args(&p, &img, &None);
        assert!(a.iter().any(|s| s == "--events"));
        assert!(a.windows(2).any(|w| w == ["--hold", "sleep"]));
        assert!(a.windows(2).any(|w| w == ["--precharge-seconds", "30"]));
        assert!(a.windows(2).any(|w| w == ["--passes", "1"]));
        assert!(a.windows(2).any(|w| w == ["--hold-seconds", "35"]));
        // pre-flush default OFF (v0.14.2); present only when on
        assert!(!a.iter().any(|s| s == "--pre-flush"));
        let p_on = Params { pre_flush: true, ..Params::default() };
        assert!(write_args(&p_on, &img, &None).iter().any(|s| s == "--pre-flush"));
        assert!(a.windows(2).any(|w| w == ["--log", "/dev/null"]));
        // ordinary image: Atkinson (no --nearest) in write+preview
        assert!(!a.iter().any(|s| s == "--nearest"));
        assert!(!preview_args(&img, "/tmp/p.png").iter().any(|s| s == "--nearest"));
        let p2 = Params { save_log: true, ..Params::default() };
        let lp = make_log_path(&p2, "write");
        assert!(lp.unwrap().contains("nova-case-write-"));
    }

    #[test]
    fn filename_middle_truncate_and_sanitize() {
        assert_eq!(middle_truncate("short.png", 20), "short.png");
        let t = middle_truncate("mla-yige-yanshen-v0.6.2.png", 20);
        assert_eq!(t.chars().count(), 20);
        assert!(t.ends_with("v0.6.2.png"), "{t}");
        assert!(t.starts_with("mla-"), "{t}");
        let a = sanitize_name("照片_v2.png");
        let b = sanitize_name("图片_v2.png");
        assert!(a.starts_with("[UTF#") && a.ends_with("]_v2.png"), "{a}");
        assert_ne!(a, b);
        assert_eq!(sanitize_name("plain.jpg"), "plain.jpg");
    }

    #[test]
    fn config_hold_seconds_parse_and_merge() {
        assert_eq!(parse_config_hold_seconds("hold_seconds = 40\n"), Some(40));
        assert_eq!(parse_config_hold_seconds("hold_seconds=20\n"), Some(20));
        // off-menu values snap to the nearest offered choice
        assert_eq!(parse_config_hold_seconds("hold_seconds = 33\n"), Some(35));
        assert_eq!(parse_config_hold_seconds("# hold_seconds = 40\n"), None);
        assert_eq!(parse_config_hold_seconds("hold_seconds_extra = 40\n"), None);
        assert_eq!(parse_config_hold_seconds("hold_seconds = 5\n"), None);
        assert_eq!(parse_config_hold_seconds("hold_seconds = 90\n"), None);
        let merged = merge_config_hold_seconds(
            "daily_url = \"https://x/l.json\"\nhold_seconds = 20\n",
            40,
        );
        assert!(merged.contains("daily_url"), "{merged}");
        assert!(merged.contains("hold_seconds = 40"), "{merged}");
        assert!(!merged.contains("hold_seconds = 20"), "{merged}");
        let added = merge_config_hold_seconds("", 35);
        assert_eq!(added, "hold_seconds = 35\n");
    }

    #[test]
    fn config_dirs_parse() {
        let dirs = parse_config_dirs("image_dirs = [\"~/nova-images\", \"/media\", \"~/Pictures\"]\n").unwrap();
        assert_eq!(dirs.len(), 3);
        assert!(dirs[0].ends_with("/nova-images"));
        assert_eq!(dirs[1], "/media");
        assert!(parse_config_dirs("# nothing\n").is_none());
    }

    #[test]
    fn compact_log_line_no_wrap_no_orphan() {
        let l = "[  0.726s] precharge: holding field 30 s before D3 (keep the case still)";
        let c = compact_log_line(l, 296);
        assert!(c.starts_with("[0s] precharge:"), "{c}");
        assert!(measure(&c, false) <= 296, "{c}");
        assert!(c.ends_with('\u{2026}'), "{c}");
        assert_eq!(
            compact_log_line("[ 30.726s] phase D3: sending 103 packets", 296),
            "[30s] phase D3: sending 103 packets"
        );
        assert_eq!(compact_log_line("plain line", 296), "plain line");
        // truncation marker is ellipsis, never '~' (home collision)
        assert!(!trunc_end("abcdefghijklmnopqrstuvwxyz", 10).contains('~'));
        assert!(trunc_end("abcdefghijklmnopqrstuvwxyz", 10).ends_with('\u{2026}'));
        let m = middle_truncate("mla-yige-yanshen-v0.6.2.png", 20);
        assert!(m.contains('\u{2026}') && !m.contains('~') && !m.contains(".."), "{m}");
        assert!(m.ends_with("v0.6.2.png"), "{m}");
    }

    #[test]
    fn preview_letterbox_keeps_aspect() {
        let (w, h) = letterbox_fit(552, 768, PREVIEW_BOX.0, PREVIEW_BOX.1);
        assert!(w <= PREVIEW_BOX.0 && h <= PREVIEW_BOX.1);
        let want = 552.0 / 768.0;
        assert!((w as f64 / h as f64 - want).abs() < 0.02, "{w}x{h}");
        assert_eq!(letterbox_fit(100, 100, 110, 106), (106, 106));
    }

    #[test]
    fn source_tags_short() {
        use std::path::Path;
        assert_eq!(source_tag(Path::new("/home/pi/nova-images")), "nova-img");
        assert_eq!(source_tag(Path::new("/home/pi/Pictures")), "Pictures");
        assert_eq!(source_tag(Path::new("/media/usb0")), "USB");
        assert_eq!(source_tag(Path::new("/mnt/card")), "USB");
    }

    #[test]
    fn total_eta_includes_precharge_and_hold() {
        // Default: pre-flush OFF, D4 0x00 pwr-check (v0.14.8):
        // 30 + 3 + 22 + 5 = 60.
        let p = Params::default();
        assert!(!p.pre_flush);
        assert_eq!(p.d4_byte, 0x00);
        assert_eq!(total_eta_secs(&p, 103), 60);
        let p2 = Params { passes: 2, ..Params::default() };
        // passes=2 counts D4+hold per pass: 30+3+2*27 = 87.
        assert_eq!(total_eta_secs(&p2, 103), 87);
        // Flush on adds 2 (53 pkts) + 22 + 5 hold = 89 total.
        let p3 = Params { pre_flush: true, ..Params::default() };
        assert_eq!(total_eta_secs(&p3, 103), 89);
        // D4 byte4=0x80 no-check: 2.2 s return + 35 s hold:
        // 30+3+37.2 = 70.
        let p4 = Params { d4_byte: 0x80, ..Params::default() };
        assert_eq!(total_eta_secs(&p4, 103), 70);
    }

    #[test]
    fn config_pre_flush_parse_and_merge() {
        assert_eq!(parse_config_pre_flush("pre_flush = false
"), Some(false));
        assert_eq!(parse_config_pre_flush("pre_flush=true
"), Some(true));
        assert_eq!(parse_config_pre_flush("pre_flush = off
"), Some(false));
        assert_eq!(parse_config_pre_flush("# pre_flush = false
"), None);
        assert_eq!(parse_config_pre_flush("pre_flush_extra = false
"), None);
        assert_eq!(parse_config_pre_flush("pre_flush = maybe
"), None);
        assert_eq!(parse_config_pre_flush(""), None); // caller defaults OFF
        let merged = merge_config_pre_flush(
            "hold_seconds = 40
pre_flush = true
",
            false,
        );
        assert!(merged.contains("hold_seconds = 40"), "{merged}");
        assert!(merged.contains("pre_flush = false"), "{merged}");
        assert_eq!(merge_config_pre_flush("", true), "pre_flush = true
");
        // Params toggle on the PreFlush row.
        let mut p = Params::default();
        p.adjust(ParamRow::PreFlush, 1, false);
        assert!(p.pre_flush);
        p.adjust(ParamRow::PreFlush, -1, false);
        assert!(!p.pre_flush);
    }

    #[test]
    fn save_memory_log_writes_file() {
        let dir = std::env::temp_dir().join("nova-case-test-home");
        std::env::set_var("HOME", &dir);
        let lines = vec!["line one".to_string(), "RESULT: WRITE_DONE".to_string()];
        let path = save_memory_log(&lines).unwrap();
        assert!(path.contains("nova-case-logs/nova-case-write-"), "{path}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "line one\nRESULT: WRITE_DONE\n");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn d3_grade_always_labeled() {
        assert_eq!(packet_grade(103), ("OK", GREEN));
        assert_eq!(packet_grade(220).0, "OK");
        assert_eq!(packet_grade(221), ("WARN", AMBER));
        assert_eq!(packet_grade(300).0, "WARN");
        assert_eq!(packet_grade(360), ("HIGH", RED));
        // compact line fits the 187px preview card (30 chars at 6px)
        let line = format!("D3 {}p (~{}s) \u{00b7} ~{}s {}", 360, packet_eta_secs(360), 63, packet_grade(360).0);
        assert!(line.chars().count() <= 30, "{line}");
    }

    #[test]
    fn done_elapsed_uses_log_clock() {
        let lines = vec![
            "writing: x".to_string(),
            "[ 30.726s] phase D3".to_string(),
            "[ 63.716s] RESULT: WRITE_DONE".to_string(),
            "nova-write exited: exit status: 0".to_string(),
        ];
        assert_eq!(log_elapsed_secs(&lines), Some(63));
        assert_eq!(log_elapsed_secs(&["no stamps".into()]), None);
    }

    #[test]
    fn collapse_home_for_log_display() {
        assert_eq!(
            collapse_home("/home/pi/nova-case-logs/nova-case-write-1.log"),
            "~/nova-case-logs/nova-case-write-1.log"
        );
        assert_eq!(collapse_home("/home/pi"), "~");
        assert_eq!(collapse_home("/media/usb0/x.log"), "/media/usb0/x.log");
        assert_eq!(collapse_home("/homebrew/x"), "/homebrew/x");
        let line = log_saved_line("/home/pi/nova-case-logs/nova-case-write-1797957767.log");
        assert!(line.len() <= 48, "{line}"); // wrap_line counts bytes, … is 3
        assert!(line.starts_with("log saved: ~/nova-case"), "{line}");
        assert!(line.ends_with(".log"), "{line}");
    }

    #[test]
    fn s_save_idempotent() {
        // not yet saved: S allowed once
        assert!(s_save_allowed(false));
        // after Saved OK, or save-log ON from start (log_saved
        // initialised true): further S presses are no-ops
        assert!(!s_save_allowed(true));
    }

    #[test]
    fn preview_banner_matches_high_warn_levels() {
        let warn = warning_level(0.15, 0.05, 0.16);
        assert_eq!(warn.level, 1);
        assert_eq!(banner_colors(warn), (AMBER, BLACK));
        let high = warning_level(0.10, 0.15, 0.05);
        assert_eq!(high.level, 2);
        assert_eq!(banner_colors(high), (RED, WHITE));
        assert_eq!(packet_grade(360), ("HIGH", RED));
    }

    #[test]
    fn conn_guard_releases_on_drop_and_panic() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Arc;
        let active = Arc::new(AtomicUsize::new(1));
        drop(ConnGuard(active.clone()));
        assert_eq!(active.load(Ordering::Relaxed), 0);
        active.store(1, Ordering::Relaxed); // simulated accepted connection slot
        let a2 = active.clone();
        let handle = std::thread::spawn(move || {
            let _guard = ConnGuard(a2);
            panic!("intentional handler panic");
        });
        assert!(handle.join().is_err());
        assert_eq!(active.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn d4_progress_tot0_uses_elapsed_and_30s_cap() {
        let lines = Vec::new();
        let mut v = WriteView {
            phase: "d4", cur: 29, tot: 0, done: false,
            outcome: WriteOutcome::Failed, stopping: false, lines: &lines,
            esc_frac: None, packets: 0, elapsed_secs: 0,
        };
        assert_eq!(write_phase_label(&v), "REFRESH 29s");
        assert_eq!(write_progress(&v), Some((29, 30)));
        v.cur = 35;
        assert_eq!(write_progress(&v), Some((30, 30)));
        // Initial pass event (cur=1, tot=1) is not a 1s refresh and draws no bar.
        v.cur = 1; v.tot = 1;
        assert_eq!(write_phase_label(&v), "REFRESH D4");
        assert_eq!(write_progress(&v), None);
        // First WTX heartbeat tot=0 starts cleanly at REFRESH 0s without jumping to 1s.
        v.tot = 0; v.cur = 0;
        assert_eq!(write_phase_label(&v), "REFRESH 0s");
        assert_eq!(write_progress(&v), Some((0, 30)));
        // Home precheck chip compact format + fit_end cap stays within 94 px.
        let tag = "HIGH";
        let st = ImageStats { ratio: 0.565, vadj: 0.0572, hadj: 0.0995, peak_vadj: 0.1016, counts: [0; 4], packets: 157 };
        assert_eq!(precheck_chip_label(&st, "OK"), "e16% 157p OK");
        assert_eq!(preview_primary_label(&st), "edge 15.7% (v 5.7%)");
        let s = precheck_chip_label(&st, tag);
        let shown = fit_end(&s, 94);
        assert!(text_w(&shown, false) <= 94, "chip overflow: {shown}");
    }

    #[test]
    fn display_dir_real_path() {
        assert_eq!(display_dir("/home/pi/nova-images/a.png"), "~/nova-images");
        assert_eq!(display_dir("/home/pi/Pictures/b.jpg"), "~/Pictures");
        assert_eq!(display_dir("/media/usb0/c.jpg"), "/media/usb0");
        assert_eq!(display_dir("/home/pi/d.png"), "~");
    }

    #[test]
    fn wrap_and_keys() {
        assert_eq!(wrap_line("abcdefghij", 4), vec!["abcd", "efgh", "ij"]);
        assert_eq!(evdev_key(1), Key::Esc);
        assert_eq!(evdev_key(28), Key::Enter);
        assert_eq!(evdev_key(103), Key::Up);
        assert_eq!(evdev_key(21), Key::Char('y'));
    }

    #[test]
    fn fxzc_diamond_is_arrows() {
        // evdev codes: F=33 up, X=45 down, Z=44 left, C=46 right,
        // identical to the physical arrow keys.
        assert_eq!(evdev_key(33), Key::Up);
        assert_eq!(evdev_key(45), Key::Down);
        assert_eq!(evdev_key(44), Key::Left);
        assert_eq!(evdev_key(46), Key::Right);
        assert_eq!(evdev_key(33), evdev_key(103));
        assert_eq!(evdev_key(45), evdev_key(108));
        assert_eq!(evdev_key(44), evdev_key(105));
        assert_eq!(evdev_key(46), evdev_key(106));
        // stdin fallback, case-insensitive.
        assert_eq!(stdin_key(b'f'), Key::Up);
        assert_eq!(stdin_key(b'X'), Key::Down);
        assert_eq!(stdin_key(b'z'), Key::Left);
        assert_eq!(stdin_key(b'C'), Key::Right);
        // Existing letter shortcuts untouched by the remap.
        for (code, ch) in [
            (16, 'q'), (17, 'w'), (19, 'r'), (21, 'y'), (23, 'i'),
            (25, 'p'), (31, 's'), (35, 'h'), (36, 'j'), (37, 'k'),
            (38, 'l'),
        ] {
            assert_eq!(evdev_key(code), Key::Char(ch));
            assert_eq!(stdin_key(ch as u8), Key::Char(ch));
        }
        assert_eq!(phase_index("flush"), 2);
        assert_eq!(phase_index("flush-send"), 2);
        assert_eq!(phase_index("flush-hold"), 2);
        assert_eq!(phase_index("hold"), 5);
        assert_eq!(packet_eta_secs(103), 3);
    }

    #[test]
    fn daily_latest_json_parse() {
        let j = "{\n  \"date\": \"2026-12-24\",\n  \"text\": [\"a\", \"b\"],\n  \"image\": \"cards/2026-12-24.png\"\n}";
        let l = parse_latest_json(j).unwrap();
        assert_eq!(l.date, "2026-12-24");
        assert_eq!(l.image, "cards/2026-12-24.png");
        // field order / spacing / escapes do not matter
        let l2 = parse_latest_json("{\"image\":\"cards\\/x.png\",\"date\":\"2027-01-01\"}").unwrap();
        assert_eq!(l2.image, "cards/x.png");
        assert_eq!(l2.date, "2027-01-01");
        // no poster field -> None (older latest.json)
        assert_eq!(l.poster_image, None);
        assert_eq!(l2.poster_image, None);
        // poster edition present: nested poster.image parsed,
        // top-level image untouched
        let lp = parse_latest_json(
            "{\"date\":\"2027-01-02\",\"image\":\"cards/2027-01-02.png\",\"poster\":{\"image\":\"cards/2027-01-02-poster.png\",\"text\":[\"a\"],\"scene\":\"s {x}\",\"seal\":{\"dx\":-1.8}}}",
        )
        .unwrap();
        assert_eq!(lp.image, "cards/2027-01-02.png");
        assert_eq!(lp.poster_image.as_deref(), Some("cards/2027-01-02-poster.png"));
        // poster before image in the file: editions must not swap
        let lp2 = parse_latest_json(
            "{\"poster\":{\"image\":\"cards/p-poster.png\"},\"date\":\"2027-01-02\",\"image\":\"cards/p.png\"}",
        )
        .unwrap();
        assert_eq!(lp2.image, "cards/p.png");
        assert_eq!(lp2.poster_image.as_deref(), Some("cards/p-poster.png"));
        // poster: null -> None, original still parses
        let ln = parse_latest_json(
            "{\"date\":\"2027-01-02\",\"image\":\"cards/p.png\",\"poster\":null}",
        )
        .unwrap();
        assert_eq!(ln.poster_image, None);
        // malformed poster (no image / traversal) -> None, not an error
        for bad in [
            "{\"date\":\"2027-01-02\",\"image\":\"cards/p.png\",\"poster\":{\"text\":[]}}",
            "{\"date\":\"2027-01-02\",\"image\":\"cards/p.png\",\"poster\":{\"image\":\"../secret.png\"}}",
            "{\"date\":\"2027-01-02\",\"image\":\"cards/p.png\",\"poster\":{\"image\":\"\"}}",
        ] {
            assert_eq!(parse_latest_json(bad).unwrap().poster_image, None, "{bad}");
        }
        // failures are Parse-class, never a panic or a bogus date
        assert!(parse_latest_json("{}").is_err());
        assert!(parse_latest_json("not json").is_err());
        assert!(parse_latest_json("{\"date\":\"2026/12/24\",\"image\":\"a.png\"}").is_err());
        assert!(parse_latest_json("{\"date\":\"../../etc\",\"image\":\"a.png\"}").is_err());
        assert!(parse_latest_json("{\"date\":\"2026-12-24\"}").is_err());
        assert!(parse_latest_json("{\"date\":\"2026-12-24\",\"image\":\"../secret.png\"}").is_err());
        assert!(parse_latest_json("{\"date\":20261224,\"image\":\"a.png\"}").is_err());
    }

    #[test]
    fn daily_image_url_join() {
        // default source: image is relative to latest.json's directory
        assert_eq!(
            daily_image_url(DEFAULT_DAILY_URL, "cards/2026-12-24.png"),
            "https://raw.githubusercontent.com/hexbyte42-bot/woody-daily-card/main/cards/2026-12-24.png"
        );
        assert_eq!(
            daily_image_url("https://example.com/a/latest.json?v=2", "./cards/x.png"),
            "https://example.com/a/cards/x.png"
        );
        assert_eq!(
            daily_image_url("https://example.com/a/latest.json", "/img/x.png"),
            "https://example.com/img/x.png"
        );
        assert_eq!(
            daily_image_url("https://example.com/a/latest.json", "https://cdn.example.com/x.png"),
            "https://cdn.example.com/x.png"
        );
        assert_eq!(
            daily_image_url("http://example.com/latest.json", "//cdn.example.com/x.png"),
            "http://cdn.example.com/x.png"
        );
    }

    #[test]
    fn daily_url_config_parse() {
        assert_eq!(
            parse_config_daily_url("daily_url = \"https://example.com/latest.json\"\n").as_deref(),
            Some("https://example.com/latest.json")
        );
        // coexists with image_dirs, either order
        let both = "image_dirs = [\"~/nova-images\"]\ndaily_url=\"http://192.168.1.2/latest.json\"\n";
        assert_eq!(
            parse_config_daily_url(both).as_deref(),
            Some("http://192.168.1.2/latest.json")
        );
        assert!(parse_config_dirs(both).is_some());
        // commented out / lookalike key / empty / missing -> default
        assert!(parse_config_daily_url("# daily_url = \"https://x/\"\n").is_none());
        assert!(parse_config_daily_url("daily_url_extra = \"https://x/\"\n").is_none());
        assert!(parse_config_daily_url("daily_url = \"\"\n").is_none());
        assert!(parse_config_daily_url("image_dirs = []\n").is_none());
    }

    #[test]
    fn daily_cache_filename() {
        assert_eq!(
            daily_cache_name("2026-12-24", DailyEdition::Original),
            "daily-2026-12-24.png"
        );
        assert_eq!(
            daily_cache_name("2026-12-24", DailyEdition::Poster),
            "daily-2026-12-24-poster.png"
        );
        let p = daily_cache_path("2026-12-24", DailyEdition::Original);
        assert!(p.ends_with("/nova-images/daily-2026-12-24.png"), "{p}");
        let pp = daily_cache_path("2026-12-24", DailyEdition::Poster);
        assert!(pp.ends_with("/nova-images/daily-2026-12-24-poster.png"), "{pp}");
        // cached outcome is labelled as such (offline提示)
        let c = daily_outcome(p.clone(), "2026-12-24", DailyEdition::Original, true);
        assert!(c.label.contains("(cached)"), "{}", c.label);
        let f = daily_outcome(p, "2026-12-24", DailyEdition::Original, false);
        assert_eq!(f.label, "daily-2026-12-24.png");
        let fp = daily_outcome(pp, "2026-12-24", DailyEdition::Poster, false);
        assert_eq!(fp.label, "daily-2026-12-24-poster.png");
    }

    #[test]
    fn daily_path_detection_for_refetch() {
        assert!(is_daily_path(Some("/home/pi/nova-images/daily-2026-12-24.png")));
        // poster cache keeps the daily- prefix: R re-fetch + nearest
        assert!(is_daily_path(Some("/home/pi/nova-images/daily-2026-12-24-poster.png")));
        assert!(!is_daily_path(Some("/home/pi/nova-images/photo.png")));
        assert!(!is_daily_path(Some("/home/pi/daily-notes.txt")));
        assert!(!is_daily_path(None));
    }

    #[test]
    fn daily_error_classification() {
        assert_eq!(classify_curl(Some(0), 200, ""), None);
        assert_eq!(classify_curl(Some(0), 404, ""), Some(DailyError::Http(404)));
        assert_eq!(classify_curl(Some(22), 404, ""), Some(DailyError::Http(404)));
        assert_eq!(classify_curl(Some(28), 0, ""), Some(DailyError::Timeout));
        assert!(matches!(
            classify_curl(Some(6), 0, "curl: (6) Could not resolve host"),
            Some(DailyError::Offline(_))
        ));
        assert!(matches!(classify_curl(Some(7), 0, ""), Some(DailyError::Offline(_))));
        assert!(matches!(classify_curl(Some(47), 0, ""), Some(DailyError::Io(_))));
        // every class renders an English title for the error screen
        for e in [
            DailyError::Offline("x".into()),
            DailyError::Http(404),
            DailyError::Timeout,
            DailyError::Parse("missing".into()),
        ] {
            assert!(!e.lines().0.is_empty() && !e.lines().1.is_empty());
        }
        // D shortcut: evdev 32, stdin 'd', no clash with FXZC/home keys
        assert_eq!(evdev_key(32), Key::Char('d'));
        assert_eq!(stdin_key(b'd'), Key::Char('d'));
        assert_eq!(stdin_key(b'D'), Key::Char('d'));
    }

    #[test]
    fn daily_nearest_write_and_preview_args() {
        // Daily card: --nearest in BOTH write and preview args, so
        // Preview/zoom/stats show the exact frame that is written.
        let daily = ImageChoice {
            label: "daily-2026-12-24.png".into(),
            path: Some("/home/pi/nova-images/daily-2026-12-24.png".into()),
            source: "nova-img".into(),
            size: 0,
            date: "2026-12-24".into(),
        };
        assert!(use_nearest(&daily));
        // Poster edition: same nearest path (pre-snapped palette).
        let poster = ImageChoice {
            label: "daily-2026-12-24-poster.png".into(),
            path: Some("/home/pi/nova-images/daily-2026-12-24-poster.png".into()),
            source: "nova-img".into(),
            size: 0,
            date: "2026-12-24".into(),
        };
        assert!(use_nearest(&poster));
        assert!(write_args(&Params::default(), &poster, &None).iter().any(|s| s == "--nearest"));
        assert!(preview_args(&poster, "/tmp/p.png").iter().any(|s| s == "--nearest"));
        let w = write_args(&Params::default(), &daily, &None);
        assert!(w.iter().any(|s| s == "--nearest"), "{w:?}");
        assert!(w.windows(2).any(|x| x == ["--image", "/home/pi/nova-images/daily-2026-12-24.png"]));
        let pv = preview_args(&daily, "/tmp/p.png");
        assert!(pv.iter().any(|s| s == "--nearest"), "{pv:?}");
        assert!(pv.windows(2).any(|x| x == ["--preview", "/tmp/p.png"]));
        // Built-in card and ordinary photos use nova-write default (hdiff).
        assert!(!use_nearest(&ImageChoice::builtin()));
        let photo = ImageChoice {
            label: "photo.jpg".into(),
            path: Some("/home/pi/Pictures/photo.jpg".into()),
            source: "Pictures".into(),
            size: 0,
            date: String::new(),
        };
        assert!(!use_nearest(&photo));
        assert!(!write_args(&Params::default(), &photo, &None)
            .iter()
            .any(|s| s == "--nearest"));
    }

    #[test]
    fn daily_sources_default_and_config_override() {
        // Defaults: raw.githubusercontent.com primary, github.io mirror.
        assert_eq!(
            daily_sources_from_config(""),
            vec![
                "https://raw.githubusercontent.com/hexbyte42-bot/woody-daily-card/main/latest.json"
                    .to_string(),
                "https://hexbyte42-bot.github.io/woody-daily-card/latest.json".to_string(),
            ]
        );
        // daily_url override keeps the default mirror.
        let s = daily_sources_from_config("daily_url = \"https://example.com/latest.json\"\n");
        assert_eq!(s[0], "https://example.com/latest.json");
        assert_eq!(s[1], DEFAULT_DAILY_MIRROR);
        // daily_mirror override keeps the default primary.
        let s = daily_sources_from_config("daily_mirror = \"https://mirror.example/latest.json\"\n");
        assert_eq!(s, vec![DEFAULT_DAILY_URL.to_string(), "https://mirror.example/latest.json".into()]);
        // Both overridden.
        let s = daily_sources_from_config(
            "daily_url=\"https://a.example/l.json\"\ndaily_mirror=\"https://b.example/l.json\"\n",
        );
        assert_eq!(s, vec!["https://a.example/l.json".to_string(), "https://b.example/l.json".into()]);
        // daily_mirror = "" disables the mirror; lookalike keys ignored.
        assert_eq!(
            daily_sources_from_config("daily_mirror = \"\"\n"),
            vec![DEFAULT_DAILY_URL.to_string()]
        );
        assert_eq!(daily_sources_from_config("daily_mirror_x = \"https://x/\"\n").len(), 2);
        assert_eq!(daily_sources_from_config("# daily_mirror = \"\"\n").len(), 2);
        // Mirror identical to primary is dropped.
        let s = daily_sources_from_config(&format!(
            "daily_url = \"{DEFAULT_DAILY_MIRROR}\"\n"
        ));
        assert_eq!(s, vec![DEFAULT_DAILY_MIRROR.to_string()]);
        // Fetching-screen label.
        assert_eq!(
            daily_sources_label(&daily_sources_from_config("")),
            "raw.githubusercontent.com (+mirror)"
        );
        assert_eq!(
            daily_sources_label(&daily_sources_from_config("daily_mirror = \"\"\n")),
            "raw.githubusercontent.com"
        );
    }

    #[test]
    fn daily_mirror_fallback_order() {
        let sources = vec!["https://primary/latest.json".to_string(), "https://mirror/latest.json".to_string()];
        let stage = |_: &str| {};
        let ok_out = || daily_outcome("/tmp/daily-2026-12-24.png".into(), "2026-12-24", DailyEdition::Original, false);
        // Primary OK: mirror never tried.
        let mut tried: Vec<String> = Vec::new();
        let r = fetch_daily_sources_with(&sources, false, DailyEdition::Original, &stage, |url| {
            tried.push(url.to_string());
            Ok(ok_out())
        });
        assert!(r.is_ok());
        assert_eq!(tried, vec![sources[0].clone()]);
        // Primary fails (any class): mirror tried, its success wins.
        for first_err in [
            DailyError::Offline("dns".into()),
            DailyError::Http(404),
            DailyError::Timeout,
            DailyError::Parse("bad json".into()),
        ] {
            let mut tried: Vec<String> = Vec::new();
            let r = fetch_daily_sources_with(&sources, false, DailyEdition::Original, &stage, |url| {
                tried.push(url.to_string());
                if url == sources[0] {
                    Err(first_err.clone())
                } else {
                    Ok(ok_out())
                }
            });
            assert!(r.is_ok(), "fallback after {first_err:?}");
            assert_eq!(tried, sources);
        }
        // Both fail: one combined error carrying both classes.
        let r = fetch_daily_sources_with(&sources, true, DailyEdition::Original, &stage, |url| {
            if url == sources[0] {
                Err(DailyError::Offline("dns".into()))
            } else {
                Err(DailyError::Http(404))
            }
        });
        match r {
            Err(DailyError::AllSourcesFailed(a, b)) => {
                assert!(matches!(*a, DailyError::Offline(_)));
                assert_eq!(*b, DailyError::Http(404));
                let (title, lines) = DailyError::AllSourcesFailed(a, b).lines();
                assert_eq!(title, "BOTH SOURCES FAILED");
                assert!(lines.iter().any(|l| l.contains("NO NETWORK")), "{lines:?}");
                assert!(lines.iter().any(|l| l.contains("HTTP 404")), "{lines:?}");
            }
            Err(e) => panic!("want AllSourcesFailed, got {e:?}"),
            Ok(_) => panic!("want error, got Ok"),
        }
        // Cancel stops at once: mirror is NOT tried.
        let mut tried = 0;
        let r = fetch_daily_sources_with(&sources, false, DailyEdition::Original, &stage, |_| {
            tried += 1;
            Err(DailyError::Cancelled)
        });
        assert_eq!(r.err(), Some(DailyError::Cancelled));
        assert_eq!(tried, 1);
        // No poster today: not a source failure, mirror not tried.
        let mut tried = 0;
        let r = fetch_daily_sources_with(&sources, false, DailyEdition::Poster, &stage, |_| {
            tried += 1;
            Err(DailyError::NoPoster)
        });
        assert_eq!(r.err(), Some(DailyError::NoPoster));
        assert_eq!(tried, 1);
        assert_eq!(DailyError::NoPoster.lines().0, "NO POSTER TODAY");
        // Single source (mirror disabled): its error passes through.
        let r = fetch_daily_sources_with(&sources[..1], true, DailyEdition::Original, &stage, |_| {
            Err(DailyError::Http(500))
        });
        assert_eq!(r.err(), Some(DailyError::Http(500)));
    }

    #[test]
    fn zoom_fit_and_steps() {
        let mut z = ZoomView::new();
        z.reset(552, 768);
        // fit: height-limited 146/768, whole image visible
        assert!((z.scale(552, 768) - 148.0 / 768.0).abs() < 1e-9);
        assert_eq!((z.cx, z.cy), (276.0, 384.0));
        z.zoom_by(99, 552, 768);
        assert_eq!(z.step, ZOOM_STEPS.len() - 1);
        z.zoom_by(-99, 552, 768);
        assert_eq!(z.step, 0);
        assert_eq!((z.cx, z.cy), (276.0, 384.0));
    }

    #[test]
    fn zoom_pan_clamps_to_edges() {
        let mut z = ZoomView::new();
        z.reset(552, 768);
        z.zoom_by(4, 552, 768); // 4x fit
        for _ in 0..50 {
            z.pan(1, 1, 552, 768);
        }
        let sc = z.scale(552, 768);
        assert!((z.cx - (552.0 - 160.0 / sc)).abs() < 1e-6);
        assert!((z.cy - (768.0 - 74.0 / sc)).abs() < 1e-6);
        for _ in 0..50 {
            z.pan(-1, -1, 552, 768);
        }
        assert!((z.cx - 160.0 / sc).abs() < 1e-6);
        assert!((z.cy - 74.0 / sc).abs() < 1e-6);
        // at fit, pan is pinned to center
        z.zoom_by(-99, 552, 768);
        z.pan(1, 1, 552, 768);
        assert_eq!((z.cx, z.cy), (276.0, 384.0));
    }

    #[test]
    fn zoom_rotate_cycle_and_center() {
        let mut z = ZoomView::new();
        z.reset(552, 768);
        z.zoom_by(4, 552, 768);
        z.pan(1, 0, 552, 768);
        let (cx0, cy0) = (z.cx, z.cy);
        z.rotate(552, 768);
        assert_eq!(z.rot, 1);
        assert_eq!(z.dims(552, 768), (768, 552));
        // center mapped (cx,cy)->(768-cy,cx), within new bounds
        assert!(z.cx >= 0.0 && z.cx <= 768.0 && z.cy >= 0.0 && z.cy <= 552.0);
        z.rotate(552, 768);
        z.rotate(552, 768);
        z.rotate(552, 768);
        assert_eq!(z.rot, 0);
        assert!((z.cx - cx0).abs() < 1e-6 && (z.cy - cy0).abs() < 1e-6);
    }

    #[test]
    fn daily_default_params() {
        // v0.14.2: Daily recipe, pre-flush OFF; existing
        // config.toml values are parsed over these, not replaced.
        let p = Params::default();
        assert_eq!(p.precharge, 30);
        assert_eq!(p.hold_secs, 35);
        assert_eq!(p.passes, 1);
        assert!(!p.pre_flush);
        assert_eq!(p.d4_byte, 0x00); // pwr-check default v0.14.8
        assert_eq!(parse_config_hold_seconds("hold_seconds = 20"), Some(20));
        assert_eq!(parse_config_pre_flush("pre_flush = false"), Some(false));
    }

    #[test]
    fn zoom_unrotate_corners() {
        let mut z = ZoomView::new();
        // rot1 (90 CW): rotated top-left = source bottom-left
        z.rot = 1;
        assert_eq!(z.unrotate(0, 0, 552, 768), (0, 767));
        assert_eq!(z.unrotate(767, 551, 552, 768), (551, 0));
        z.rot = 2;
        assert_eq!(z.unrotate(0, 0, 552, 768), (551, 767));
        z.rot = 3;
        assert_eq!(z.unrotate(0, 0, 552, 768), (551, 0));
        assert_eq!(z.unrotate(767, 551, 552, 768), (0, 767));
    }
}
