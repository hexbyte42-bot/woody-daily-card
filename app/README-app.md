# NovaCase v0.12.0 — CardputerZero app for Huawei Nova e-ink case

Write images to the Nova 15 Pro four-color e-ink case via Cap CC1101
(ST25R3916). GUI (`/usr/bin/nova-case-app`, unprivileged) draws to
/dev/fb0 (320x170), grabs the keyboard via evdev EVIOCGRAB, and runs
bundled `nova-write v0.6.3` as a subprocess with `--events`
structured progress — protocol core / APDU whitelist / PIN handling
isolated from GUI risk. v0.12.0: daily card is written with
`nova-write --nearest` (CIELAB nearest, no dither — flat artwork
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
sudo dpkg -i nova-case-app-v0.12.0_arm64.deb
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
- **Write**: 5-phase bar WAKE→CHG→SEND→D4→HOLD + big countdown
  (e.g. HOLD STILL 14/20s) + last 3 log lines. **Hold Esc 1.5 s to
  abort** (red fill bar; D4/HOLD warns "Aborting leaves ghosting"):
  SIGTERM lets nova-write turn the RF field OFF, then SIGKILL after
  700 ms if needed. L toggles full log; result banner at the end.
- **Params**: regular = Precharge (15–60 s, default 30), Passes
  (1–5), Save log. Hold mode / D4 byte4 / TX driver live under
  **Advanced [Locked]** (Enter twice to unlock; feed/sparse marked
  !HARMFUL). Expert values are session-only — restart restores the
  settled recipe. Selected value shows `< >`, non-defaults amber.
- **Log**: on screen by default; save-log ON also writes
  `~/nova-case-logs/nova-case-{write,scan}-<unix>.log` (pi-owned).
- Image list: 2px scrollbar, source tag, middle-truncated names
  (version/extension preserved), non-ASCII names shown as
  `[UTF#xxxx]`, detail line with size/date.

## nova-write v0.6.3 changes (only these)

New `--nearest` flag: no-dither CIELAB nearest-colour mapping for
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
write. Host-verified: unit tests — app 35 (incl. latest.json parse,
image URL join, daily_url/daily_mirror config, mirror fallback
order/cancel/both-fail, daily nearest write+preview args, cache
filename, curl error classes), nova-write 18 (incl. nearest
solid-block zero-speckle + intermediate-colour mapping), probe 7;
both default daily sources answered HTTP 200 from the host
(latest.json + mirror PNG, same 48,786-byte card); demo renders of
the v0.12.0 screens (screens-v0.12.0.png: dithered vs nearest
Preview, daily fetching / trying-mirror, both-sources-failed);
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
