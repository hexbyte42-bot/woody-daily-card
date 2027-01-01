# nova-case-app + nova-write

CardputerZero app that writes images to a Huawei nova e-ink phone case
(552×768, black/white/yellow/red) through the Cap CC1101 board's
ST25R3916 NFC frontend. The GUI (`nova-case-app`) draws `/dev/fb0`
and reads the physical keyboard; all NFC work runs in the bundled
`nova-write` subprocess so GUI bugs cannot pollute the write chain.

Current versions: nova-case-app **v0.14.10**, nova-write **v0.6.18**.
Detailed per-version notes: see `README-app.md`.

## Finalized colour, dither and power-risk spec — v0.14.10 / nova-write v0.6.18

v0.14.10 / nova-write v0.6.18 (2027-01-01) supersedes the v0.14.9
scene-preset and vAdj-only defaults while keeping every safety and
hardware fix (APDU whitelist `{D1,D8,DE,D3,D4,20 PIN}`, never DA/DB;
PIN once and never auto-retry PIN/D3/D4; never power Cap off — RF off
and release GPIO handles only, keeping GPIO26/ext_5v_out enabled for
shared SPI0 ST7789 INVON; `SUP_3V=0`, no AAT sequence, unprivileged
`pi` + udev/tmpfiles/systemd oneshot; `D4 byte4=0x00` default, no
automatic retry with `0x80`):

- **Relative-saturation palette distance** (JS + Rust identical):
  `PAL_SAT=[0,0,230,220]`, `SAT_W=[1.2,1.2,2.3,1.8]`, dark floor 32.
  Pure grey -> white, `(140,128,112)` -> black, `(226,183,134)` ->
  white, `(204,166,106)` -> yellow, `(162,99,86)` -> red. Verified by
  a 7832-point JS/Rust nearest grid (0 mismatches) plus full-frame
  hdiff/brick parity tests.
- **Preprocess**: LOMO contrast pivot 132 (`bias=-132*(texGain-1)`);
  optional neutral dark-line `boostLines` (local 8-neighbour drop > 8,
  low saturation <55, Y<220; max scale reduction 0.85) reinforces
  1px hand-drawn contours without touching flat fills or raising vAdj.
- **Dither**: default is edge-gated `hdiff` (`--dither hdiff`, L->R
  every row, kernel `0.44/0.16/0.10/0.05`, hyst `0.86` only when source
  vertical `edgeDiff<60`, clamp ±64 and blue error ×0.5). Low-vAdj
  fallback is `--dither brick` (`1px` wide × `4px` tall bricks sharing
  Bayer8, ±16 threshold), replacing 2×2 cluster. `--dither atkinson`
  remains an advanced CLI option; `--nearest` unchanged.
- **Power risk metric**: `peakVAdj` = max mean of per-row vertical
  flip ratio over any 64-row window. `edge=vAdj+hAdj`:
  - OK: `peakVAdj<=20% && edge<=24% && vAdj<=16%`;
  - WARN (hint only): any of `peakVAdj>20%`, `edge>24%`, `vAdj>16%`;
  - HIGH (device confirm): any of `peakVAdj>26%`, `edge>30%`, `vAdj>20%`.
  Non-white ratio never warns. `image:` and `@EVT stats` emit `vadj=`,
  `hadj=`, `peak_vadj=`; Preview main line is `vAdj X.X% (pk Y.Y%)`.
- **D4/UI**: `wtx_heartbeat()` sends `tot=0`; D4 progress shows
  `REFRESH Ns` with bar capped at a 30s full scale. Hold after D4
  `0x00`: 5s on SW=9000, 3s discharge on 68CA/other SW, full hold on
  no-answer; `0x80` always full hold. Low-power terminal hint:
  `Low power: try Brick / re-align`. ETA for `0x00` = `22+5s`.
- **Web page**: only 2 main control rows + status + collapsed
  「精细微调」 drawer. Presets: **自然** (default: tex 1.20, sat 95%,
  white 0, lineBoost off, hdiff), **动漫** (1.35/120%/white 0/off/hdiff),
  **淡彩** (1.15/145%/white 0/lineBoost on/hdiff), **水墨** (ink,
  1.20/0%/white 0/lineBoost on/hdiff). WARN/HIGH status offers inline
  `[切竖砖稳刷]` switching to `brick`.
- **Web server**: RAII `ConnGuard` releases slots on panic, 30s total
  request deadline, dirty-tuple `(code,status,clock)` framebuffer flush.

**Real-device acceptance (hardware required):**
1. Web **淡彩** preset on the 2027 hand-drawn card: lamb/person outlines
   intact, orange/scarf/flame colours solid, `D4 0x00` -> `SW=9000`.
2. Web **自然** or **动漫** on the sunset photo: upper-left face stays
   translucent white (not yellow), no vertical streaks, `SW=9000`.
3. Optional precharge test: `--precharge-seconds 15` on
   `web-bench-yr-vadj16.png`; if `SW=9000` and solid, a later minor
   release can lower default precharge from 30s toward 20s.

## Historical: Balanced preset — v0.14.9 / nova-write v0.6.17

v0.14.9 (2027-01-01) photo-colour tuning after the v0.14.8
hardware session (hdiff sunset solid, vAdj 7.8%, SW=9000, but
lit face solid yellow; offline 12-variant comparison):

- **New web preset 均衡柔和 (balanced, combo-A)**: texGain
  1.15 / saturation 80% / white-field 10 + skin protection
  (warm low-saturation bright pixels desaturated 45% to luma
  + lifted 12% to white, soft mask) + saturation-penalty
  weights yellow 4.5 / red 3.0. Offline sunset crop (hdiff):
  yellow 31.6%->17.3%, red 20.6%->10.9%, non-white 54.5%,
  vAdj 5.5%; lit face back to white, sunset orange kept.
- **Preset-carried algorithm params**: satW/skinProtect are
  set by the preset, not sliders. Every other preset and
  Reset restore defaults (satW [2.0,2.0,3.6,2.2], skin off);
  manual slider tweaks keep the current algorithm params
  (preset = starting point, sliders fine-tune on top).
  Scene presets now also set white-field explicitly
  (balanced/anime 10, portrait 0).
- **动漫鲜艳 downgraded**: texGain 1.45->1.30, saturation
  115%->100%, white 10. Offline: yellow 31.6%->28.9%, red
  20.6%->18.3%, vAdj 6.4% -- still vivid, less flood.
- **人像柔和 kept**: same texGain 1.15 but saturation 95%,
  white 0, no skin/satW override (offline yellow 30.4%) --
  brighter/no-lift alternative; balanced is the
  face-rescue tier, portrait the plain soft tier.
- nova-write mirrors the formula: `--sat-w 4.5,3.0
  --skin-protect` (JS/Rust nearest grid 5832 pts, 0
  mismatches at both weight sets). Defaults unchanged.
- Unchanged: D4 default 0x00, clustered web default, Daily
  recipe, APDU whitelist/PIN-once/no DA/DB, Cap never
  powered off.

**Real-device test:** sunset image web 均衡柔和 + 细腻稳刷
(hdiff), write default D4 0x00: face white-based? clothes
not solid yellow? SW=9000? Then 动漫鲜艳 new tier same
image for comparison.

## Gemini review — v0.14.8 / nova-write v0.6.16

v0.14.8 (2027-01-01) lands the Gemini review of v0.14.7 after
the 5V full-drive hardware session: daily card D4 byte4=0x00
SW=9000 (29.7 s cold), clustered sunset photo non-white
69.6%/vAdj 6.9% SW=9000 and solid (but skin/clothes flooded
yellow), Atkinson 71.4%/vAdj 19% and 58.5%/25% 68CA, 40.2%/16%
faded+striped under 0x80. Conclusion: vAdj is the refresh
power bottleneck, not non-white coverage.

- **D4 default 0x00** (real power check) in nova-write and
  Params; 0x80 stays in Advanced as "no-check". 68CA is never
  auto-retried with 0x80. Hold after 0x00: SW=9000 -> 5 s,
  explicit SW rejection (68CA/other) -> 3 s discharge,
  no-answer -> full hold. `d4_byte` is session-only and was
  never persisted to config.toml, so no migration: the new
  default applies on the next app start after upgrade, no
  manual toggle needed (hold_seconds/pre_flush config values
  still win as before).
- **Warning criterion = vAdj** everywhere: >8% warn, >12%
  strong (confirm gate), non-white only notes >85%, hAdj
  display-only. nova-write logs vAdj/hAdj in the image line
  and `@EVT stats`; Preview headline is `vAdj X.X%` (small
  `nw XX%`); web stat line uses the same criterion, with a one-tap
  "switch to clustered steady" button when vAdj>12% outside
  a steady tier (never switches silently).
- **Relative-saturation penalty** replaces absolute chroma
  (JS+Rust, 5832-point grid 0 mismatches): sat=(hi-lo)*255/
  max(hi,32), PAL_SAT=[0,0,255,255], SAT_W=[2.0,2.0,3.6,2.2].
  Warm skin/clothes no longer flood yellow; warm grey-brown
  (140,128,112) black not red; vivid yellow/gold stay yellow.
- **New web tier 细腻稳刷 (hdiff)**: anisotropic diffusion,
  same-direction scan, horizontal kernel 0.50/0.20 + 0.05
  down, vertical hysteresis 0.72 (0.82 measured vAdj 8.3-9.6% offline, above the 8% budget; review fallback 0.72 measured 5.2-6.4%); nova-write `--dither hdiff`.
  Optional tier for now; clustered stays the web default
  until hardware A/B.
- GUI/web fixes: REFRESH Ns elapsed only (WTX heartbeat
  tot=30 full-scale; no more 29/18s), LOW POWER summary hint
  "lower vAdj / re-align", ETA 0x00 = 22+5 s, web conn RAII
  guard, 30 s total read deadline, run_web_ui dirty-flag
  flush, Bayer-amplitude row greyed outside Bayer tier
  (incl. initial state).

**Real-device test order:** (1) sunset image in web 细腻稳刷
(hdiff) tier, write with new default D4 0x00: SW=9000? hair/
orange vs clustered, skin yellow gone? (2) vAdj calibration:
write the four synthetic `web-diag-vadj-{08,10,12,14}.png`
(50% non-white, exact vAdj) with D4 0x00 to pin the 5V
threshold; (3) daily card write (default 0x00 now) + check
REFRESH seconds display; (4) clustered sunset again for the
yellow-flood fix A/B.

## Gemini review — v0.14.7 / nova-write v0.6.15

v0.14.7 (2027-01-01) lands the Gemini review of v0.14.6:
continuous-chroma-penalty redmean (1.3*(s_px-s_pal)^2) replaces
the hard max-min<28 low-saturation lock in JS+Rust; serpentine
Atkinson with per-channel error clamp +-64 and blue-error
halving; new web dither tier "原厂细腻" (damped Floyd-Steinberg
0.80) for A/B; texGain default 1.70->1.30 + scene presets
(人像柔和/动漫鲜艳/水墨风); dirty-flag framebuffer flush in
write/scan UI and tiered sleep in wait_interrupt (SPI0 is shared
with the LCD); Params expanded 9-row overflow fixed, ParamRow
enum; TX driver options now d_res steps D0/D1/D2/D4 (0xE0 am_mod
does nothing for NFC-A); scan hint 16+/26 with gain/AGC display;
web server hardening (8-conn cap, wrong-code 500ms delay + code
rotation after 5 misses, PNG IHDR 552x768 validation, atomic
save, lan_ip getifaddrs fallback); WTX timeout no longer applies
wtxm twice. DEBIAN/control resynced (was stuck at withdrawn
0.14.5 — do not install v0.14.5; v0.14.6 never powers off the
Cap on exit because it shares SPI/power with the LCD).

Defaults deliberately unchanged until real-device tests:
Daily recipe (precharge 30 s, hold 35 s, passes 1, pre-flush
OFF, D4 byte4 0x80), clustered web dither default, vAdj 8%
warning. **Real-device test order:** (1) D4 byte4=0x00 at 5V
full drive — daily card first, then the previously striped
sunset Atkinson image (does 68CA become SW=9000? stripes gone?);
(2) Cap temperature + battery-only vs USB-C, note
regulator_display/gain; (3) algorithm A/B on one face+hair+
orange photo: clustered vs serpentine Atkinson vs damped Floyd
(skin, hair, orange, stripes — watch Floyd skin red speckle);
(4) three consecutive writes, LCD must not invert/flicker.
Only then reconsider Atkinson-as-default, D4 0x00-as-default,
and the vAdj threshold.

## AAT cleanup — v0.14.4 / nova-write v0.6.12

v0.14.4 / nova-write v0.6.12 (2026-12-29): removed the AAT
init sequence from `init_nfc_a` — AAT_A/AAT_B are NC on the Cap
schematic (no varactors), so the AAT_EN set, the RESISTIVE_AM
0x80/0x00 wrap that only bracketed it, and the 0x26/0x27
antenna-tuning writes (0x82) were redundant. No behaviour
change expected; APDU whitelist / PIN path unchanged.

### First 5V full-drive test — precautions (v0.14.3+)

5V mode + TX_DRIVER 0xD0 (d_res=0) draws noticeably more 5V
current than the old 3.3V-mode running (official figure ~96 mA
was measured in 3.3V mode; full drive may pull 150-250 mA), and
init relaxes the chip's internal overheat protection
(test-access FCh/04h/10h, inherited from M5Unit-NFC). For the
first test after v0.14.3:

1. **Power the CardputerZero from wired USB-C** (power bank or
   USB supply) so the 5V_OUT boost is not riding on the internal
   battery alone; confirm it holds before trying battery-only.
2. **Feel the Cap's temperature** after a write (field on
   continuously for 1-2 min). If it is clearly hot but the
   picture now writes solid, back off: precharge 15-20 s,
   pre-flush off, or `--tx-driver D1` / `D2` (slightly higher
   d_res) to trade a little field strength for heat.
3. **Scan first**: with the field roughly doubled the old sweet
   spot may read much stronger (even full scale / AGC gain
   stepping in); watch the new score and gain_raw, and whether
   over-coupling slightly detunes the sweet spot.
4. Then verify with the previously striped sunset Atkinson
   image, ideally also once with D4 byte4=0x00: if 5V mode
   unclamps the regulators, stripes should largely vanish and
   0x00 may stop reporting 68CA.

## SUP_3V fix — v0.14.3 / nova-write v0.6.11

v0.14.3 / nova-write v0.6.11 (2026-12-29): **SUP_3V cleared.**
Cap CC1101 schematic (M5Stack SCH V0.3) ties ST25R3916
VDD/VDD_TX/VDD_RF/VDD_AM to +5V, VDD_IO to 3V3, AAT_A/AAT_B
unconnected (no varactors). Datasheet: sup3V=1 only for VDD
2.4-3.6V, must be 0 above 3.6V — init had SUP_3V set, so the
5V supply ran in 3.3V mode and the internal regulators were
likely clamped a step down. Now cleared (5V mode). Scan/write
logs print regulator_display (space B 0x2C) after init, after
wake (case coupled) and after re-running CMD_ADJUST_REGULATORS
with the case coupled, to compare regulator step-down under
load. APDU whitelist / PIN path unchanged.
**Awaiting real-device verification:** scan score (was ~18/26),
whether D4 byte4=0x00 still reports 68CA (daily card too),
and whether photo yellow stripes improve.

## Default (Daily) configuration — v0.14.2

New-install defaults are pinned to the Daily-card recipe:
**precharge 30 s, hold 35 s, passes 1, pre-flush OFF
(v0.14.2; Daily does not need it — Params can turn it on),
D4 byte4 0x80**. Existing `~/.config/nova-case/config.toml`
values (`hold_seconds`, `pre_flush`) are **not** overwritten —
they still win over these defaults.

D4 byte4 `0x00` (Params > Advanced) is diagnostic only: it is
the board's real power-check mode, and on the Cap's small
antenna it **always reports 68CA** — verified 2026-12-28 even
for the daily card itself (7.2% non-white, score 18/26). It
proves power headroom is tight but cannot judge a write;
everyday writes use `0x80`.

Photo conclusion (2026-12-28): Cap power cannot fully refresh
photo-grade images — yellow vertical stripes / fading persist
even at clustered-dither vAdj 7.2% + 40.6% non-white with
perfect protocol. Clustered steady dither with **vAdj<8% and
non-white<45%** is the best-effort ceiling for photos;
line-art / daily cards write solid. Photo-grade results need
a bigger-antenna writer (dock) or a teardown direct-drive.

## Layout

- `src/bin/nova-case-app.rs` — GUI: Write/Scan modes, image select +
  four-colour preview/zoom, Daily card fetch (raw.githubusercontent
  primary, github.io mirror fallback; daily cards are written with
  `--nearest`, no dithering), on-screen log.
- `src/bin/nova-write.rs` — NFC writer: private wake, D1/D8/DE/D3/D4
  APDUs (whitelist; never DA/DB — the case's factory driver is kept),
  LZO1X image transfer, silent-sleep field hold during refresh.
  `--image` converts PNG/JPEG (`hdiff` dither by default,
  `--dither brick`, or `--nearest` for hard palette mapping), `--scan` coupling meter,
  `--preview` exports the exact frame that would be written.
- `src/main.rs` — stage-0 read-only probe (nova-probe).
- `src/{chip,regs,hw,ext,lzo,font}.rs` — ST25R3916 driver, Cap power/
  overlay init, LZO1X encoder, system-font rendering (DejaVu +
  Noto Sans CJK via dlopen libfreetype, ab_glyph fallback).
- `packaging/` — deb staging template (DEBIAN control/postinst/prerm,
  systemd overlay oneshot, udev rules, tmpfiles, APPLaunch desktop).
  Binaries are not committed; they go to `usr/bin/` at packaging time.

## Build (aarch64 cross)

```sh
export PATH="$HOME/toolchains/wrap:$HOME/toolchains/shim:$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
cargo build --release --target aarch64-unknown-linux-gnu
cargo test   # host tests
```

## Package (.deb)

Copy `packaging/` to a staging dir in `~/workspace` (not /tmp), put
the two release binaries in `usr/bin/`, the version README in
`usr/share/doc/nova-case/`, then fix permissions before building —
workspace files default to 660 and would ship unreadable:

```sh
find staging -type d -exec chmod 755 {} +
find staging -type f -exec chmod 644 {} +
chmod 755 staging/usr/bin/* staging/DEBIAN/postinst staging/DEBIAN/prerm
chmod -R g-s staging
dpkg-deb --build staging nova-case-app-v<ver>_arm64.deb
dpkg-deb -c nova-case-app-v<ver>_arm64.deb   # spot-check modes
```

Verify the packaged binaries' sha256 match the build outputs before
delivering. Install on device: `sudo dpkg -i nova-case-app-v<ver>_arm64.deb`,
then re-login once so pi picks up the spi/gpio/video groups.
