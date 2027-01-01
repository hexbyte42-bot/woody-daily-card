# NovaCase v0.14.14 — CardputerZero app for Huawei Nova e-ink case

Bundled writer: **nova-write v0.6.21** (version bump only, runtime
unchanged). v0.14.14 adds a Daily edition chooser: Original card
(default) or Poster edition (`latest.json` `poster.image`, cached as
`daily-YYYY-MM-DD-poster.png`, `--nearest` write like the card; `R`
on a poster re-downloads it). Poster-less days show "No poster
today" and return to the chooser.

Historical v0.14.13 notes: v0.14.13
adds a Web **cover / contain** composition toggle (`铺满裁切 (cover)`
default, `整幅留白 (contain)` fits the complete image with white
letterbox margins at zoom 1.0; mode switch recenters and resets zoom,
Reset restores cover) and an optional drawer **`chromamix` 4×1**
dither mode (`混彩备选 (4×1 多色感)`) for richer perceived hues using
discrete 25/50/75% Y+R, R+W and Y+K chromatic swatches with coherent
horizontal-brick patterns, region hysteresis and protected skin/white/
black areas. Default `natural` + `brick ±10`, cover and warning rules
are unchanged. IMG_0303 contain + ChromaMix on hardware (`vAdj 5.48% /
hAdj 4.10% / edge 9.58%`, 115 D3 LZO packets) returned `SW=9000`.
Behavioral JS tests: `node tools/test_web_fit_modes.mjs`.

Historical v0.14.12 notes below:

Bundled writer: **nova-write v0.6.20** (v0.14.12). v0.14.12 lands hash-chain M2/M3
LZO (22–44% fewer D3 packets, ~1.8s faster D3, full round-trip check
and hardened panic-free decoder), default 1×4 `brick` ±10 with
`brick-low` ±8, and `edge`/`vAdj`-led warnings (OK `edge<=16%` &
`vAdj<=14%`; HIGH `edge>24%` or `vAdj>20%`; `peakVAdj` display only).
Preview shows `edge X.X% (v Y.Y%)`, Home chip `eXX% Np TAG`. Sunset
default `brick ±10` verified SW=9000 on hardware; supplementary
axis/four-colour experiments show `hAdj` is the heavier refresh axis.
See `docs/lzo-peakvadj-experiment-2027-01-01.md` for full data.
Safety invariants unchanged (D4 0x00 default, no D4/D3 auto-retry, no
DA/DB, PIN once, silent hold, Cap 5V rail never off on exit, SUP_3V=0,
no AAT, unprivileged `pi`). **v0.14.5 remains withdrawn.**

Historical v0.14.11 notes below:

Bundled writer: **nova-write v0.6.19**. Default dither is `brick`
(1×4, ±16) with `brick-low` (±8) fallback and drawer-only retuned
`hdiff`. Four topic presets: 人像/自然 (default: 1.15/80%/white10,
skinStrength1.0, satW 4.5/3.0, brick), 风景/鲜艳 (1.25/100%/white6,
skinStrength0.5, satW 3.4/2.4), 手绘/淡彩 (1.15/145%/white0,
skinStrength0, lineBoost+x+1 0.65×, satW 2.3/1.8), 水墨 (B/W only).
Palette anchor `PAL_SAT=[0,0,255,255]`, B/W weight 1.5; implicit
`satW`/`skinStrength` survive manual slider changes and Reset.
`peakVAdj` tiers tightened to OK 14%/22%/14% and HIGH 20%/28%/18%
(edge/vAdj); non-white never warns. Restored committed real Buzz
card `app/src/buzz_card.bin` (converted from tracked Buzz card
`cards/2026-12-23.png`; original v0.5.0 PNG/bin is absent from all
commits and device backups, now binary committed), fixed Home chip width, D4 `tot==0`
progress gating, Preview header collision, token-safe `parse_stats`
and integer `peak_vadj` sums. Real-device D4 0x00 results: 绵羊 pastel+brick
SW=9000, 真人近景 natural+brick SW=9000, sunset natural+brick16 got
68CA (edge 18.77% was green under edge<=22%) while manual sunset
brick-low +-8 got SW=9000 (edge 14.72%) and clean physical-photo
face/hair; thresholds kept per requested table, policy follow-up
noted in README.md. **v0.14.5 remains withdrawn.**

v0.14.10 summary retained below for history:

Historical bundled writer (v0.14.10): **nova-write v0.6.18**. Current default web mode is
edge-gated `hdiff`, with 1×4 `brick` fallback and four presets
(自然/动漫/淡彩/水墨); palette penalty is PAL_SAT `[0,0,230,220]`,
SAT_W `[1.2,1.2,2.3,1.8]`. Power warnings use 64-row `peakVAdj` +
`vAdj`/`hAdj` thresholds (non-white never warns), `D4 byte4=0x00`
stays default with no automatic retry, and WTX heartbeats use `tot=0`
with a 30s-capped REFRESH bar. Safety invariants unchanged: APDU
whitelist/no DA/DB, PIN once, D3/D4 never auto-resent, Cap 5V rail
never powered off on exit, SUP_3V=0/no AAT, unprivileged `pi`.
**v0.14.5 remains withdrawn — do not install v0.14.5.**

Historical notes below (v0.14.9 and earlier) describe the defaults
at those releases; v0.14.10 supersedes v0.14.9 scene presets and
the 8%/12% vAdj warning tiers.

Write images to the Nova 15 Pro four-color e-ink case via Cap CC1101
(ST25R3916). GUI (`/usr/bin/nova-case-app`, unprivileged) draws to
/dev/fb0 (320x170), grabs the keyboard via evdev EVIOCGRAB, and runs
bundled `nova-write v0.6.20` as a subprocess with `--events`
structured progress — protocol core / APDU whitelist / PIN handling
isolated from GUI risk. (Earlier release history follows.)
v0.14.9 / nova-write v0.6.17
(2027-01-01): web 均衡柔和 balanced preset (texGain1.15/
sat80/white10 + skin protect + satW 4.5/3.0 preset-carried;
other presets/Reset restore default algorithm params,
manual sliders keep them), 动漫鲜艳 1.45/115 -> 1.30/100/
white10, 人像柔和 kept (sat95/white0/no override);
nova-write --sat-w/--skin-protect mirror. Test: sunset
均衡柔和+hdiff face, anime new tier. v0.14.8 / nova-write v0.6.16
(2027-01-01, Gemini review + hardware data): D4 byte4 default
0x00 real power check (0x80 no-check in Advanced, 68CA never
auto-retried, 3s hold after explicit SW rejection; d4_byte
session-only, no config migration); warning criterion vAdj
>8%/>12% not non-white; relative-saturation penalty (clustered
yellow flood fix, JS+Rust); web hdiff steady tier + one-tap
steady switch; REFRESH Ns, LOW POWER hint; web RAII conn
guard + 30s read deadline + dirty flush. Test: hdiff sunset
D4 0x00, web-diag-vadj-{08,10,12,14} calibration, daily card,
clustered yellow A/B. v0.14.7 / nova-write v0.6.15
(2027-01-01, Gemini review): continuous-chroma redmean replaces
hard low-saturation lock (JS+Rust), serpentine Atkinson +
error clamp + blue softening, damped Floyd 0.80 web tier,
texGain default 1.30 + scene presets, dirty-flag fb flush +
wait_interrupt sleep (SPI0 shared with LCD), Params overflow
fix + ParamRow enum, TX d_res steps D0/D1/D2/D4, scan 16+/26 +
gain/AGC, web hardening (conn cap, code delay/rotation, IHDR
check, atomic save, lan_ip fallback), WTX wtxm applied once.
Defaults unchanged pending device tests (Daily recipe, D4 0x80,
clustered default, vAdj 8%): test D4 0x00 daily+sunset, Cap
temp, algorithm A/B, triple-write LCD stability first.
v0.14.6: never power off Cap on exit (shared SPI/power, INVON);
v0.14.5 withdrawn — do not install. v0.14.4 / nova-write v0.6.12
(2026-12-29): AAT init sequence removed (AAT_A/AAT_B NC on Cap,
no varactors — AAT_EN, its RESISTIVE_AM 0x80/0x00 wrap and the
0x26/0x27 tuning writes were redundant; no behaviour change
expected). **First 5V full-drive test precautions:** power the
CardputerZero from wired USB-C first (5V full drive may pull
150-250 mA vs ~96 mA in old 3.3V mode; confirm 5V_OUT boost
holds before battery-only); feel the Cap temperature after a
write (init relaxes internal overheat protection) — if hot but
the picture writes solid, drop precharge to 15-20 s, pre-flush
off, or `--tx-driver D1`/`D2`; scan first and watch score/gain
at the old sweet spot (field roughly doubled, AGC may step
in); then retest the striped sunset image, ideally once with
D4 byte4=0x00. v0.14.3 / nova-write v0.6.11 (2026-12-29):
**SUP_3V cleared.**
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
v0.14.2: pre-flush default OFF
(Daily does not need it; Params can turn it on). v0.14.1:
defaults pinned to the Daily recipe (precharge 30 s, hold
35 s, passes 1, D4 byte4 0x80); existing config.toml hold_seconds /
pre_flush values are kept, not overwritten. D4 byte4 0x00 in
Advanced is labelled `diag:68CA` — diagnostic only, since on
the Cap antenna it always reports 68CA (verified 2026-12-28
even for the daily card at 7.2% non-white). Photo conclusion:
Cap power cannot fully refresh photo-grade images (stripes
persist at vAdj 7.2% + 40.6% non-white); clustered dither
vAdj<8% + non-white<45% is the best-effort ceiling, daily /
line-art cards write solid. v0.14.0 (Neno review): **low-saturation
lock** in colour matching (max-min<28 matches black/white only,
JS+Rust — neutral grey sat nearer yellow than B/W under redmean
and fed the yellow stripes); new default web dither **clustered
steady** (2x2 macro-blocks share one Bayer threshold, +-20
perturbation; Bayer/Atkinson retained); web stat line splits
**vAdj/hAdj** (vertical/horizontal adjacent-colour-change;
steady target vAdj<8%, >8% yellow stripe warning); web
preprocess merged into one Float32 loop with a single final
clamp (no triple Uint8Clamped truncation); nova-write v0.6.10:
blocking D4 byte4=0x00 emits 1/s WTX @EVT heartbeats
(phase=d4 cur=<s> tot=18) and hold shrinks to 5 s after success;
pre-flush events split flush-send (packets) / flush-hold
(seconds) with distinct write-screen labels; nova_write_bin
scans `nova-write-v*` siblings newest-first. Diagnostic test
images (552x768, in the deliverable algo-test/): horizontal 1px
stripes (vAdj=100%), vertical 1px stripes (vAdj=0), all-yellow,
all-red, all-black. To write them unmodified, copy to
`~/nova-images/` keeping the `web-` filename prefix
(`web-diag-*.png`) so the app uses `--nearest`, then pick from
the image list — ordinary names would go through device-side
Atkinson and change the pattern. CLI equivalent:
`nova-write --write-test --image web-diag-hstripes-1px.png --nearest`.
Suggested order: sunset Bayer/cluster image first, then the
striped Atkinson image with Params > Advanced > D4 byte4 =
0x00 (watch for 68CA), then h-stripes vs v-stripes.
v0.13.6: web Bayer perturbation
amplitude slider 0-32 (default 16; fixed +-32 left a portrait
at adjacent-colour-change 19.8% with checkerboard speckle on
2026-12-28; synthetic portrait test amp32 adj 4.6% -> amp16
2.7%, amp0 = plain quantize flat blocks). Adj>15% warning is
mode-aware: in Bayer it suggests lowering amplitude/saturation
or raising white-field, in Atkinson switching to Bayer.
Reset restores amplitude 16. v0.13.5: web crop page gains
dither-mode buttons — **Bayer steady** (default; 8x8 ordered,
+-32 threshold perturbation, redmean nearest) / Atkinson —
and the stat line shows adjacent-colour-change rate next to
non-white (>15% yellow stripe-risk warning). Offline
measurement 2026-12-28: daily card adj 1.68% writes solid,
photo Atkinson adj 23.8% stripes at scan score 18/26 with
perfect protocol, Bayer adj 7.12% at 36.1% non-white.
Device-side nova-write image path stays Atkinson (web output
is already dithered, written `--nearest`). v0.13.4: **Pre-flush** (Params, default
ON, persisted as `pre_flush` in config.toml): nova-write
`--pre-flush` sends an all-white frame (53 D3 packets + D4 +
hold) in the same session before the target image — PIN
verified once, APDU whitelist unchanged (D3/D4 only, no
DA/DB) — resetting particles to white so ghosting / yellow
stripes from the previous picture do not carry over (still
seen 2026-12-28 at scan score 18/26 with perfect protocol).
A non-9000 flush D4 is logged (`PRE_FLUSH_DONE`) and the
target write still proceeds. Write screen gains a FLUSH
phase pill (WAKE→CHG→FLUSH→SEND→D4→HOLD); preview ETA
includes the extra flush pass (~+39 s at hold 35). Turn it
off in Params for the old single-pass timing. v0.13.3: colour distance CIELAB ->
redmean weighted RGB in both JS and Rust (nova-write v0.6.8,
qpoll-lite conclusion): Lab judged light skin tones as red and
filled portraits with red speckle (42747 red px on 2026-12-28;
faded/striped at scan score 18/26 despite perfect protocol and
passes 2). Synthetic skin-block test (texture style): red
22109 -> 9425 px (-57%), yellow 60712 -> 75987, non-white
19.5% -> 20.1%. Gradient test moves the other way (red
50285 -> 91837, non-white 56.2% -> 64.4%), so saturated
non-portrait images may need the saturation/white sliders
more. Web saturation default 100% -> 85%. Web ink style now
restricts its palette to black/white (mid greys sit nearer
yellow/red than B/W under redmean and would speckle colour).
Palette unchanged. v0.13.2: web crop page adds saturation slider (0-150%, default
100 at the time, 85 since v0.13.3, BT.601 luma interpolation, applied before style) and
white-field slider (0-60, default 0, smoothstep(120,255,luma)
push-to-white after style); high-saturation photos can be
pulled under ~40% non-white (synthetic sunset test: texture
65.0% -> sat70+white30 39.2%). Reset restores both defaults.
v0.13.1: web crop page style presets
(original / texture / ink; texture = LOMO gain-bias 1.7x-73.1
with 0.1 cross-channel crosstalk, gain slider 1.0-1.7; ink =
BT.601 luma; parameters borrowed from qpoll-lite conclusions,
no code copied), stepwise-halving downscale approximating area
average, palette yellow(245,205,0)/red(200,0,0) synced JS+Rust,
non-white warning tiers relaxed (>41% yellow note, >70% red;
level-1 no longer gates write behind confirm). v0.13.0: **Web upload mode** (Home >
Web upload, or U) — embedded std-only HTTP server on LAN
port 8080 (falls back 8081-8084), screen shows IP:port + a
4-digit pairing code. Phone browser (same Wi-Fi) opens the
page, picks a photo, crops on canvas (drag pan, pinch/slider
zoom, 90-degree rotate, fixed 552:768 frame) with live
four-colour Atkinson dither preview (JS, same palette
math as nova-write (CIELAB then, redmean since v0.13.3); non-white ratio with relaxed warning tiers (>41% note, >70% strong)),
then submits the finished 552x768 PNG. Saved to
`~/nova-images/web-<unix>.png`, opened in Preview and written
with `--nearest` (already dithered — no second dither).
Uploads capped at 8 MB, PNG only, pairing code required;
the write itself still needs confirmation on the device.
Esc stops the server. Home menu drops the Save log row
(still in Params and on the L key) to make room.
v0.12.4 (faded-write fix): new **Hold
time** param (20/30/35/40/50 s, default 35, persisted as
`hold_seconds` in `~/.config/nova-case/config.toml`) passed to
nova-write `--hold-seconds`. On 2026-12-25/26 two writes with
perfect protocol logs (1-round wake, 101 D3 packets all 9000,
D4 SW=9000, scan 18/26 at 100%) still came out faded with a
ghosted top half — refresh energy / waveform time, not coupling
or data. The silent sleep hold therefore defaults to 35 s
instead of the old fixed 20 s. **If a write looks faded, first
try Hold time 35-40 s, then Passes 2.** v0.12.3 (review round-4 fixes): after
try_wait() reaps nova-write, its output pipe is drained with a
500 ms recv_timeout (reader threads EOF and drop tx, so this
normally returns in ~1 ms) so the final RESULT/@EVT lines cannot
be lost to a scheduling race and a successful write misjudged as
FAILED; the Stopping RF... title is keyed on the latched aborted
flag (no 1-frame flash back to HOLD STILL after SIGKILL).
v0.12.2 (review round-3 boundary fixes):
LOW POWER (68CA) / FAILED terminal screen marks the D4 phase pill
amber/red instead of all-mint; Stopping RF... no longer shows the
do-not-move hint; topbar NFC status short-circuits while RF is on
(no per-frame cap-node opens; 2 s cache otherwise); long-Esc abort
triggers only once (no duplicate SIGTERM after SIGKILL). Bundled
nova-write v0.6.5: a transceive cut short by an abort request
returns the abort sentinel (field off, exit 130) instead of a
misleading no-answer. v0.12.1 (Rust-review fixes): WRITE DONE is
green only when the WRITE_DONE line carries D4 SW=9000 — 68CA shows
amber LOW POWER (68CA), D4 no-answer/other SW red FAILED; abort
SIGKILL grace 700 ms -> 2.8 s with a Stopping RF... screen;
Preview Esc returns to its origin (Home/Images); holding Esc
>200 ms in the full log flips to the phase view (abort bar);
bold/regular text measurement split (D3 line spacing); cap
precheck + topbar (!CAP) cover /dev/spidev0.2, /dev/gpiochip0 and
ext_5v_out brightness, naming the missing node; preview/wget temp
files are PID-scoped and deleted; scan bottom bar labels warning
images Write (WARN). v0.12.0: daily card is written with
`nova-write --nearest` (nearest-colour, no dither — flat artwork
stays flat; Preview/zoom/stats use the same nearest conversion,
ordinary images keep Atkinson) and Daily fetch falls back to a
second source (github.io mirror) before showing any error.
v0.11.2: Daily force re-download (R on Home, or R in Preview of a daily image; old cache kept until new PNG lands). v0.11.0: Daily card + zoom viewer (Preview V: I/O zoom, R rotate 90deg, FXZC pan); Daily card entry (fetch Buzz daily
latest.json + PNG, cache, Preview). v0.9.1: FXZC diamond cluster = arrow keys (F up, X down, Z left,
C right) everywhere; v0.9.0 system font + true-aspect preview. Text is rendered with
the system DejaVu Sans / DejaVu Sans Bold + Noto Sans CJK fallback
(same engine as zerocell: runtime-loaded libfreetype anti-aliased
hinting, ab_glyph+mmap fallback; no embedded font — paths under
/usr/share/fonts/{truetype/dejavu,opentype/noto}). Body 12px, big
write/scan numerals 22/34px. Chinese filenames render directly
when a CJK face exists ([UTF#] labels only as fallback). Preview
is letterboxed at the true 552:768 aspect, never stretched.

## Install

```sh
sudo dpkg -i nova-case-app-v0.14.12_arm64.deb
sudo systemctl restart APPLaunch.service   # if icon does not appear
# log out/in once so pi picks up spi/gpio/video/input groups
```

Permission model follows zero-cellular (not sudo): UI + nova-write
run as `pi`, never root; declarative udev rules
(`/usr/lib/udev/rules.d/99-nova-case.rules`, no RUN) give
spidev0.2→spi, gpiochip0→gpio, fb0→video, input→input (0660);
`nova-case-overlay.service` (systemd oneshot, the only root piece)
loads `spi0-spidev2-gpio22-overlay` at boot; tmpfiles makes the
ext_5v_out LED brightness gpio-writable. No sudo wrapper, no
setuid, no sudoers. If /dev/spidev0.2 is missing at launch the app
shows a CAP NOT READY screen instead of failing silently.

Put photos in `~/nova-images` or `~/Pictures` (PNG/JPEG), or set
`image_dirs = ["~/nova-images", "/media"]` in
`~/.config/nova-case/config.toml`. Scan runs in a background thread.

## Zoom viewer (v0.11.0)

From Preview press V: fullscreen dithered four-color image (what
will be written). I/O (or +/-) zoom fit..8x fit in 7 steps anchored
at viewport center, R rotates 90deg clockwise (0/90/180/270), FXZC
pans (boundary-clamped), Esc/V returns to Preview. Zoom % and
angle shown top-right.

## Daily card (v0.10.0)

Home menu **Daily card** (or key **D**) fetches Buzz's daily card:
`latest.json` from, by default, two sources tried in order —
1. `https://raw.githubusercontent.com/hexbyte42-bot/woody-daily-card/main/latest.json`
2. `https://hexbyte42-bot.github.io/woody-daily-card/latest.json` (mirror)

If the first source fails for any reason (network, HTTP error, bad
data, PNG download failure), the mirror is tried automatically;
the error screen only shows when **both** sources fail, and lists
each source's error (`BOTH SOURCES FAILED / 1: NO NETWORK /
2: HTTP 404`). Esc-cancel stops immediately without trying the
mirror. Then the PNG named by `image` is fetched relative to
whichever source's latest.json answered. The PNG is saved to
`~/nova-images/daily-YYYY-MM-DD.png` (directory created if needed),
becomes the current image, and opens the normal Preview. Press **R** on Home (or in Preview of a daily image) to force re-download past the cache — e.g. after the card was regenerated same-day; the old cache is only replaced once the new PNG downloads successfully, so a failed refresh keeps the cached card — warnings,
confirm and write flow unchanged. Fetching runs via `curl`
(`wget` fallback) with `--max-time 15` per request; Esc cancels.
Failures show a classified English error screen (NO NETWORK /
HTTP 404 / TIMED OUT / BAD DAILY DATA) with Enter=Retry, Esc=Back.

- If that date's PNG is already cached, the download is skipped
  (latest.json is still fetched to confirm the date).
- Offline / timed out with **today's** cache present: the cached
  card is used directly, labelled `daily-YYYY-MM-DD.png (cached)`
  in Preview.
- Override either source in `~/.config/nova-case/config.toml`:
  `daily_url = "https://example.com/latest.json"` (primary) and/or
  `daily_mirror = "https://mirror.example/latest.json"` (fallback);
  image paths resolve relative to the answering source.
  `daily_mirror = ""` disables the fallback (single source).
  Requires Wi-Fi on the device; no new package dependencies
  (curl/wget are system tools).
- Daily cards are flat-colour artwork, so Preview and Write use
  `--nearest` (no dither): the Preview title reads
  `NEAREST PREVIEW`, and its image/D3 stats are the exact frame
  written. Ordinary images keep Atkinson (`DITHERED PREVIEW`).
  On the 2026-12-24 card: Atkinson 90 D3 packets / 5.79% non-white
  vs nearest 88 packets / 5.82% (the card is already near-palette
  colours, so the saving is small; the win is zero speckle).

## Modes & keys

Arrows or FXZC diamond (F=up, X=down, Z=left, C=right) move/select
in every screen (menu, image list, params select+change, log
scroll); J/K and H/L still work too. Home: F/X + Enter, or
W=write, S=scan, D=daily, I=image, P=params,
L=toggle save-log, Q=quit. Top bar is a breadcrumb
(HOME / IMAGE > PREVIEW / SCAN / WRITE / PARAMS) with a red `!LAB`
badge when expert params deviate from the settled recipe.

- **Scan**: live coupling meter (score/26, answer rate, peak).
  At a good spot (score>=16, rate>=80%) bottom bar shows
  **Enter Write Now** — writes in place without losing position.
- **Preview**: real conversion (Atkinson; nearest for daily) +
  four-color proportion bar and
  percentages, D3 packet grade + ETA. Dual warnings: non-white
  >34% orange / >41% red, packets >220 orange / >300 red;
  low ratio + many packets = "High noise / gray bg". Writing with
  any warning needs a second Y. S jumps to Scan.
- **Write**: 6-phase bar WAKE→CHG→FLUSH→SEND→D4→HOLD + big countdown
  (e.g. HOLD STILL 14/20s) + last 3 log lines. **Hold Esc 1.5 s to
  abort** (red fill bar; D4/HOLD warns "Aborting leaves ghosting"):
  SIGTERM lets nova-write turn the RF field OFF, then SIGKILL after
  2.8 s if needed. L toggles full log; result banner at the end.
- **Params**: regular = Precharge (15–60 s, default 30), Passes
  (1–5), Hold time (20/30/35/40/50 s, default 35; persisted in
  config.toml — faded picture: try 35-40 s, then Passes 2),
  Pre-flush (ON default, persisted `pre_flush`; white frame
  first, see v0.13.4 above), Save log. Hold mode / D4 byte4 / TX driver live under
  **Advanced [Locked]** (Enter twice to unlock; feed/sparse marked
  !HARMFUL). Expert values are session-only — restart restores the
  settled recipe. Selected value shows `< >`, non-defaults amber.
- **Log**: on screen by default; save-log ON also writes
  `~/nova-case-logs/nova-case-{write,scan}-<unix>.log` (pi-owned).
- Image list: 2px scrollbar, source tag, middle-truncated names
  (version/extension preserved), non-ASCII names shown as
  `[UTF#xxxx]`, detail line with size/date.

## nova-write v0.6.10 changes

Low-saturation lock in `nearest_code` (max-min<28 -> B/W only;
mid grey 128 now maps white, was yellow). Blocking D4
(byte4=0x00, real power check ~18 s): S(WTX) heartbeats
`@EVT phase=d4 cur=<elapsed> tot=18` once per second
(pre-flush: phase=flush-hold); after a successful 0x00 D4 the
silent hold shrinks to 5 s (waveform already finished; 68CA /
no-answer keep the full hold). Pre-flush @EVT phases split into
flush-send / flush-hold. APDU whitelist / PIN unchanged.

## nova-write v0.6.9 changes

New `--pre-flush`: after precharge, send the all-white frame
(packed 0x55, 53 D3 packets) + D4 + hold, then the target
image, all in one session (PIN verified once, never resent;
whitelist {D1,D8,DE,D3,D4,20} unchanged, no DA/DB). Log
marks `pre-flush pass`, `PRE-FLUSH_D3_OK`, `PRE_FLUSH_DONE`;
@EVT phase=flush drives the GUI FLUSH pill. D3/D4/hold code
shared between flush and target passes. Default off on the
CLI; the app passes it unless Pre-flush is OFF in Params.

## nova-write v0.6.6 changes (only these)

New `--hold-seconds N` (integer 10-60, default 20 for CLI
compatibility; invalid values exit 2): length of the silent
sleep field hold after D4. The app passes its Hold time param
(default 35). Feed/sparse holds are unchanged (still proven
harmful). Version bumped 0.6.5 -> 0.6.6; the app looks for
`nova-write-v0.6.6` after plain `nova-write`. Protocol core /
APDU whitelist / PIN unchanged.

## nova-write v0.6.5 changes

`IsoDep::apdu` / `continue_chain`: when a transceive returns no
data because the interrupt wait was cut short by an abort request,
return the abort sentinel (field OFF, exit 130) instead of a plain
no-answer error — aborting during D1/D8/D3 no longer reports FATAL
no-answer, and aborting during D4 no longer logs a misleading
"pass 1 D4 no answer; holding field anyway". Version bumped
0.6.4 -> 0.6.5; the app looks for `nova-write-v0.6.5` after plain
`nova-write`. Protocol core / APDU whitelist / PIN unchanged.

## nova-write v0.6.4 changes

`main` split into `run() -> Result<(), i32>`: every error/abort
branch returns a code instead of `process::exit`, so Chip/Power
Drop (RF field off, ext_5v_out 5V off, GPIO release) always runs
before exit. Abort checks inside the ISO-DEP WTX chain (plus a
chip-level abort hook cutting long interrupt waits) and 200 ms
stepped Sparse/Feed hold sleeps. Exact 552x768 `--image` skips
crop/resize (pixel-for-pixel palette mapping). Version bumped
0.6.3 -> 0.6.4; the app looks for `nova-write-v0.6.4` after plain
`nova-write`. Protocol core / APDU whitelist / PIN unchanged.

## nova-write v0.6.3 changes

New `--nearest` flag: no-dither nearest-colour mapping for
`--image` (applies to `--preview` too, so preview = written frame;
help updated; solid-block/intermediate-colour unit tests). Version
bumped 0.6.2 -> 0.6.3 for this; the app looks for
`nova-write-v0.6.3` after plain `nova-write`. Everything else is
v0.6.2: per-line stdout flush, `--events` `@EVT` progress lines,
SIGINT/SIGTERM checkpoints that turn the RF field OFF before
exiting 130. Protocol core / APDU whitelist / PIN handling
unchanged.

## Not yet verified on device

Daily fetch over the device's real Wi-Fi (both sources'
reachability / DNS / TLS via system curl; mirror fallback on
device), nearest-mode write on the real case, plus earlier items:
APPLaunch fb0/evdev grab behaviour, udev group access + overlay
oneshot + tmpfiles LED permission on real hardware, SIGTERM
field-off timing mid-write, scan Write-Now handoff, GUI end-to-end
write. Host-verified: unit tests — app 43 (incl. late-final-line pipe drain + backstop
timeout, terminal D4 phase-pill colour, WRITE_DONE outcome, preview-origin, text-weight, cap-node and temp-path cases; plus latest.json parse,
image URL join, daily_url/daily_mirror config, mirror fallback
order/cancel/both-fail, daily nearest write+preview args, cache
filename, curl error classes), nova-write 20 (incl. abort-vs-no-answer sentinel, exact-size no-resample, nearest
solid-block zero-speckle + intermediate-colour mapping), probe 7;
both default daily sources answered HTTP 200 from the host
(latest.json + mirror PNG, same 48,786-byte card); demo renders of
the v0.12.4 screens (screens-v0.12.4.png: WRITE DONE green /
LOW POWER (68CA) amber with amber D4 pill / FAILED red /
Stopping RF without do-not-move / scan Write (WARN) / Preview
D3 line);
D3 comparison on cards/2026-12-24.png via `nova-write --preview`
stats (Atkinson 90 packets vs nearest 88); aarch64 build,
deb contents/hash.

## v0.8.1 packaging hardening

- Overlay oneshot is idempotent (`ConditionPathExists=!/dev/spidev0.2`,
  `RemainAfterExit=yes`); upgrade re-running postinst will not call
  dtoverlay twice. ExecStart uses `/usr/bin/dtoverlay` (Pi OS path;
  verify on device with `command -v dtoverlay`).
- postinst order: reload udev rules -> daemon-reload ->
  `enable --now` overlay -> udevadm trigger, so install works
  without reboot. All steps fault-tolerant. prerm disables the
  service only on remove.
- GUI prechecks /dev/spidev0.2 before Scan/Write: ENOENT points at
  nova-case-overlay.service / reboot; EACCES points at spi group +
  udev, noting APPLaunch must restart to pick up new GIDs.
- udev rules narrowed to exact nodes (spidev0.2/spi, gpiochip0/gpio,
  fb0/video); input event* wildcard dropped (base image already
  grants group input; avoids clobbering uaccess).
- Desktop Exec=/usr/bin/nova-case-app; nova-write located via
  current_exe() sibling directory. No sudo wrapper anywhere.

## v0.8.2 UI polish (Gemini review round 2)
- Mini log: no wrap, compact [30s] timestamps, 3 logical lines; full log scrolls.
- Ellipsis truncation, short source tags ([nova-img]/[Pictures]/[USB]).
- Write-done "Safe to remove case" summary; stage capsules 3-state.
- Preview color swatch outlines; D3 time + total estimate.
- Params footer follows Advanced selection; amber !LAB when expert values differ.
- Top bar live status: !SPI / NFC / RF ON; S Save log after the fact.
- Scan below good-spot shows dimmed "Enter Write anyway".

## v0.8.3 changes (Gemini round-3 finish polish)

- Preview D3 line always shows its grade, packet count colored by
  grade: `D3 360p (~11s) · ~63s HIGH` (>220 WARN amber, >300 HIGH red).
- Confirm banner severity: WARN / grey-noise amber with dark text,
  STRONG red; 1px dark separator above the banner.
- Done summary elapsed uses nova-write's log clock (last `[NNs]`
  timestamp) and freezes at completion, matching the final log line.
- Image detail line shows the real directory (`~/nova-images`)
  instead of repeating the row's short source tag.
- WRITE > LOG `S` save gives a `Saved OK` receipt (once only);
  with Save log ON it shows `In file` (already on disk).
- Abort progress slot has a 1px dark-red border visible from 0%;
  CHG/SEND long-press says plain `Hold Esc to abort...`, only
  D4/HOLD warns `Aborting leaves ghosting...`.

## v0.9.1 changes

- `log saved:` display line folds `/home/<user>` to `~` and
  middle-truncates to fit the 48-char log width on one line
  (actual file path unchanged).
- `S` post-hoc save is idempotent: after `Saved OK`, or when
  Save log was ON from the start (`In file`), further `S`
  presses never write another copy.
- Preview-grey banner confirmed by design: 360p `HIGH` stays red
  on the D3 line, confirm banner stays amber — amber marks
  grey-noise (low ratio, packet blow-up), red banner is reserved
  for strong ratio overload. No code change.
