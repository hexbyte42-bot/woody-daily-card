# nova-case-app + nova-write

CardputerZero app that writes images to a Huawei nova e-ink phone case
(552×768, black/white/yellow/red) through the Cap CC1101 board's
ST25R3916 NFC frontend. The GUI (`nova-case-app`) draws `/dev/fb0`
and reads the physical keyboard; all NFC work runs in the bundled
`nova-write` subprocess so GUI bugs cannot pollute the write chain.

Current versions: nova-case-app **v0.14.14**, nova-write **v0.6.21**.
Detailed per-version notes: see `README-app.md`.

> **真机实验结论（2027-01-01）**：LZO 哈希链+M2/M3 改进可省 22%–44% D3 包并省约 1.8s 传图，但同像素帧 A/B 证明它不改变 D4 查电通过率；`peakVAdj` 单独阈值存在假绿/假红，建议改为 `edge`/`vAdj` 主导。完整数据与方法见 [`docs/lzo-peakvadj-experiment-2027-01-01.md`](docs/lzo-peakvadj-experiment-2027-01-01.md)。

## Daily poster edition — v0.14.14 / nova-write v0.6.21

- **Daily edition chooser**: entering Daily (menu / `D` / `R`) first
  offers **Original card** (default) or **Poster edition** (F/X to
  move, Enter to open, Esc back). Poster pulls `poster.image` from
  `latest.json` (relative to the source, same primary/mirror
  fallback), caches as `~/nova-images/daily-YYYY-MM-DD-poster.png`
  and writes `--nearest` like the original card. `R` on a poster in
  Preview re-downloads the poster.
- Days whose `latest.json` has no `poster` (absent or `null`) show a
  **No poster today** notice and return to the chooser; the original
  card is unaffected. `nova-write` v0.6.21 is a version bump only.

## Web contain mode + optional ChromaMix — v0.14.13 / nova-write v0.6.20

- **Web `contain` framing**: new `铺满裁切 (cover)` / `整幅留白 (contain)`
  buttons next to zoom. `contain` uses `min(W/iw,H/ih)` base scale so at
  zoom 1.0 the full uncropped image sits centered on a white background
  (e.g. a 1:1 poster renders at 552×552 with 108px top/bottom margins,
  keeping full titles and side logos). Switching modes recenters and
  resets zoom; `重置` restores `cover`. Default stays `cover`.
- **Optional ChromaMix (`chromamix`)**: drawer-only `混彩备选 (4×1 多色感)`
  mode increases perceived orange/pink/olive richness without turning
  white backgrounds grey or dirtying skin, via discrete chromatic pairs
  (Y+R, R+W, Y+K at 25/50/75%), 4×1 horizontal brick threshold and
  neighbor hysteresis. Default `brick ±10` unchanged.
- Hardware check on IMG_0303 contain + ChromaMix: `vAdj 5.48% / hAdj
  4.10% / edge 9.58%`, 115 LZO D3 packets, `D4 byte4=0x00` -> `SW=9000`.
  Full `cargo test` and JS behavior test `tools/test_web_fit_modes.mjs`.

## Default brick ±10 + new LZO + edge-led warnings — v0.14.12 / nova-write v0.6.20

- **New LZO** (hash-chain M2/M3 + trailing literals, literal fallback,
  full pre-send round-trip check and panic-free truncation fuzz tests):
  22–44% fewer D3 packets and ~1.8s faster D3 transfer on real frames;
  pixel output unchanged. Same-frame old/new A/B proved D4 pass/fail
  and waveform/rejection timing are unchanged by compression.
- **Default `brick` amplitude reduced from ±16 to ±10** on Web and
  `nova-write`; `brick-low` stays at hardware-proven ±8. Sunset
  default `±10` (`vAdj 5.72%`, `edge 15.67%`) passed D4 0x00 `SW=9000`
  at full battery; former `brick ±16` (edge 18.77%) failed both
  compressors.
- **Risk rules** (JS/Rust/GUI same): OK `edge<=16% && vAdj<=14%`;
  WARN above (hint only; Web button `[切低扰动稳刷]` -> `brick-low`);
  HIGH `edge>24% || vAdj>20%` (confirm). `peakVAdj` never triggers a
  warning alone (52% peak / low-edge frames and `yr-vadj16` peak 20.96%
  passed on hardware). Preview main line is `edge X.X% (v Y.Y%)` and
  Home chip `eXX% Np TAG`.
- **Supplementary hardware experiments**: two-colour axis test
  (`vAdj 6.16% / hAdj 15.97%`) got `68CA` whereas `yr-vadj16`
  (`vAdj≈16 / hAdj≈6.2`) passed -> `hAdj` is the heavier axis. Four-
  colour uniform (`vAdj 5.98% / hAdj 11.98%`) also got `68CA` like
  photo `amp14` (`hAdj 11.56%`), so palette count itself is not the
  cause. Full data: [`docs/lzo-peakvadj-experiment-2027-01-01.md`](docs/lzo-peakvadj-experiment-2027-01-01.md).
- Formal `.deb` is built on-device with standard `dpkg-deb --build
  --root-owner-group` (normal file mtimes; do not use ad-hoc Python ar
  packers with epoch 0). Experimental binaries were cleaned up.

## Historical: Brick default + preset-scoped colour protection — v0.14.11 / nova-write v0.6.19

v0.14.11 / nova-write v0.6.19 (2027-01-01) fixes the v0.14.10
regression where global low yellow/red penalty (`2.3/1.8`) plus
`hdiff` caused warm faces to turn yellow and sky gradients to stripe.
All hardware/safety invariants remain unchanged: APDU whitelist
`{D1,D8,DE,D3,D4,20 PIN}` (never DA/DB), PIN once and never auto-retry
PIN/D3/D4, `D4 0x00` default never retried as `0x80`, never power Cap
off on exit/panic (keep GPIO26 and ext_5v_out enabled for shared SPI0
ST7789 INVON), `SUP_3V=0`, no AAT sequence, unprivileged `pi` with
declarative udev/tmpfiles + systemd oneshot. v0.14.5 stays withdrawn.

- **Default dither = `brick` (1×4 vertical bricks, ±16)** on Web and
  in `nova-write`. No flat-area mixed-mode switching. `brick-low`
  (`--dither brick-low`, ±8) is the extreme-density fallback; `hdiff`
  moves to the Web drawer/advanced CLI with retuned kernel
  `.48/.22/.05` and `hyst=0.76` at source `edgeDiff<80`.
- **Four topic presets**, all with preset-carried `satW` and
  `skinStrength` (manual sliders preserve implicit parameters;
  Reset restores the current preset's complete defaults):

  | Preset | Use | texGain / sat / white | skinStrength | lineBoost | satW (B/W,Y,R) |
  | --- | --- | --- | --- | --- | --- |
  | 人像/自然 (default) | portraits, anime people | 1.15 / 80% / 10 | 1.0 | off | 1.5,1.5,4.5,3.0 |
  | 风景/鲜艳 | scenery, vivid art | 1.25 / 100% / 6 | 0.5 | off | 1.5,1.5,3.4,2.4 |
  | 手绘/淡彩 | watercolour, pencil art | 1.15 / 145% / 0 | 0.0 | on + x+1 0.65× | 1.5,1.5,2.3,1.8 |
  | 水墨 | B/W line/text | 1.20 / 0% / 0 | 0.0 | on + x+1 0.65× | B/W only |

- **Palette/skin division**: `PALETTE_SAT=[0,0,255,255]`, B/W weight
  1.5; `AlgoParams::default()` = yellow/red `4.5,3.0`, `skin_strength=1.0`
  matching 人像/自然. CLI flags `--skin-protect` (1.0), `--no-skin-protect`
  (0.0), `--sat-w Y,R` remain explicit overrides.
- **Tighter risk tiers** (JS/Rust/GUI same; 64-row window, integer sums):
  OK `peak<=14%, edge<=22%, vAdj<=14%`; WARN above those (hint only);
  HIGH `peak>20%, edge>28%, vAdj>18%` (device confirm). Non-white
  still never warns. Web status offers `切竖砖稳刷` (from hdiff) or
  low-perturbation brick `±8` (from brick ±16) when over budget.
- **Fixes**: restored committed `app/src/buzz_card.bin` and
  `include_bytes!` (real Buzz card frame converted from tracked
  `cards/2026-12-23.png`; original v0.5.0 PNG/bin is absent from all
  git objects and device backups, so this is a genuine Buzz card but
  not byte-identical to the lost v0.5.0 asset; binary is now committed
  so clean checkouts never fall back to a placeholder); Home precheck chip compact
  `pk..% ..p TAG` + `fit_end(94)`; D4 progress gated by `tot==0` so
  pass events never flash `REFRESH 1s` or draw a full pass bar;
  Preview header `DITHERED`/`NEAREST` + status right-aligned at x=310;
  token-based `parse_stats` (`vadj=` cannot match `peak_vadj=`);
  integer `peak_vadj()` window sums; `boostLines` x+1 `0.65×` widening.
- **Offline tests** on `test-photos/` (actual `web.html` in Node with
  pre-cropped 552×768 raster): 晚霞 natural+brick `vAdj 6.37%`,
  `peak 10.97%`, OK (hdiff reference peaks `15.01%` and trips risk);
  绵羊 pastel+brick `vAdj 5.75%`, `peak 10.33%`, yellow `2.1%`, red
  `0.7%` (natural+brick yellow/red 0% as expected); 真人近景
  natural+brick yellow `0.0%` (no global yellow skin flood), all
  three presets/preview frames generated for device A/B.

**Real-device runs on pi@192.168.1.25 (2027-01-01, D4 byte4=0x00, precharge 30s, hold35; exact Web PNGs written with `--nearest`):**
- **晚霞 人像/自然 + brick (±16)**: `vAdj 6.37%`, `hAdj 12.40%`, `peak 10.97%`, `edge 18.77%`, 224 D3 pk -> **`D4 SW=68CA`** ~2.45s after first WTX; 3s discharge hold, no auto retry. This contradicts the proposed OK edge gate: the frame was green under `edge<=22%` yet failed power check, so status never offered `brick-low`.
- **晚霞 人像/自然 + manual `brick-low` (±8) A/B**: `vAdj 5.51%`, `hAdj 9.21%`, `peak 9.85%`, `edge 14.72%`, 215 pk -> **`D4 SW=9000`** (~17s refresh + 5s hold). User photo `PXL_20270101_110018508.jpg` shows white-based face, yellow-orange garment, dark hair and no vertical streaks. For this horizontal-transition-rich frame `brick-low` (edge 14.72% vs 18.77%) is what made it pass. Follow-up policy choice: either preset 人像/自然 defaults to `brick-low`, or tighten the OK edge gate below ~15% for brick ±16 so WARN surfaces the `±8` button. Requested 14/22/14 and 20/28/18 table thresholds were kept unmodified in code.
- **绵羊 手绘/淡彩 + brick (±16, lineBoost + x+1)**: `vAdj 5.75%`, `peak 10.33%`, yellow `2.1%` / red `0.7%` -> **`D4 SW=9000`** (D4 SW at 54.31s, +5s hold). User photo `PXL_20270101_105752252.MP.jpg` confirms `2027`, sheep and person outlines clear, fruit/flame accents present, scarf warm orange-red (red reads softer/oranger on panel).
- **真人近景 人像/自然 + brick (±16)**: `vAdj 2.42%`, `hAdj 3.96%`, `peak 7.23%`, non-white `75.8%` (black `74.1%`, yellow `0%`) -> **`D4 SW=9000`** (D4 SW at 51.71s, +5s hold). User photo `PXL_20270101_105844910.jpg` confirms clean skin/shirt white base and predominantly black dark regions. Non-white 75.8% passing again proves non-white alone is not the bottleneck.
- D4 event logs verified `cur=1 tot=1` (pass) then `cur=0 tot=0` (WTX seconds); v0.14.11 `tot==0` gate maps to `REFRESH D4` -> `REFRESH 0s` -> `REFRESH 1s` with no fake 1s flash. Installed device binaries match local cross-build SHA-256; GUI restarted cleanly on v0.14.11 and candidate frames are saved in `/home/pi/nova-images/`.
- Optional `--precharge-seconds 15` on `web-bench-yr-vadj16.png` was **not** run because a default-preset sunset frame had already failed once and this is a separate power-margin variable; default precharge stays 30s.

## Historical: Finalized colour, dither and power-risk spec — v0.14.10 / nova-write v0.6.18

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
  `--image` converts PNG/JPEG (`brick` dither by default,
  `--dither brick-low`/`hdiff`, or `--nearest` for hard palette mapping), `--scan` coupling meter,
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
