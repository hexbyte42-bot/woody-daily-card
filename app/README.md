# nova-case-app + nova-write

CardputerZero app that writes images to a Huawei nova e-ink phone case
(552×768, black/white/yellow/red) through the Cap CC1101 board's
ST25R3916 NFC frontend. The GUI (`nova-case-app`) draws `/dev/fb0`
and reads the physical keyboard; all NFC work runs in the bundled
`nova-write` subprocess so GUI bugs cannot pollute the write chain.

Current versions: nova-case-app **v0.12.3**, nova-write **v0.6.5**.
Detailed per-version notes: see `README-app.md` (v0.12.3).

## Layout

- `src/bin/nova-case-app.rs` — GUI: Write/Scan modes, image select +
  four-colour preview/zoom, Daily card fetch (raw.githubusercontent
  primary, github.io mirror fallback; daily cards are written with
  `--nearest`, no dithering), on-screen log.
- `src/bin/nova-write.rs` — NFC writer: private wake, D1/D8/DE/D3/D4
  APDUs (whitelist; never DA/DB — the case's factory driver is kept),
  LZO1X image transfer, silent-sleep field hold during refresh.
  `--image` converts PNG/JPEG (Atkinson dither by default,
  `--nearest` for hard palette mapping), `--scan` coupling meter,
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
