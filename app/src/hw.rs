// SPDX-License-Identifier: MIT
//! Real hardware: spidev bus and the Cap power rail (GPIO26 + ext_5v_out LED).

use crate::chip::{Bus, Chip, Error, FailKind};
use gpiocdev::line::Value;
use gpiocdev::Request;
use spidev::{SpiModeFlags, Spidev, SpidevOptions, SpidevTransfer};
use std::io;
use std::thread::sleep;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct CapConfig {
    pub spi_device: String,
    pub gpio_chip: String,
    pub power_gpio: u32,
    pub power_led: String,
    pub spi_speed_hz: u32,
}

impl Default for CapConfig {
    fn default() -> Self {
        Self {
            spi_device: "/dev/spidev0.2".into(),
            gpio_chip: "/dev/gpiochip0".into(),
            power_gpio: 26,
            power_led: "/sys/class/leds/ext_5v_out/brightness".into(),
            spi_speed_hz: 1_000_000,
        }
    }
}

pub struct SpiBus {
    dev: Spidev,
    speed_hz: u32,
}

impl SpiBus {
    pub fn open(path: &str, speed_hz: u32) -> io::Result<Self> {
        let mut dev = Spidev::open(path)?;
        let opts = SpidevOptions::new().bits_per_word(8).max_speed_hz(speed_hz).mode(SpiModeFlags::SPI_MODE_1).build();
        dev.configure(&opts)?;
        Ok(Self { dev, speed_hz })
    }
}

impl Bus for SpiBus {
    fn transfer(&mut self, tx: &[u8], rx: &mut [u8]) -> io::Result<()> {
        let mut t = SpidevTransfer::read_write(tx, rx);
        t.speed_hz = self.speed_hz;
        t.bits_per_word = 8;
        self.dev.transfer(&mut t)
    }
}

fn perm_only(e: &io::Error) -> FailKind {
    if e.kind() == io::ErrorKind::PermissionDenied {
        FailKind::PermissionDenied
    } else {
        FailKind::Other
    }
}

fn kind_of(e: &io::Error) -> FailKind {
    match e.kind() {
        io::ErrorKind::NotFound => FailKind::OverlayMissing,
        io::ErrorKind::PermissionDenied => FailKind::PermissionDenied,
        _ => FailKind::Other,
    }
}

/// Powers the Cap. On drop the GPIO handle is released but GPIO26
/// POWER_EN and ext_5v_out are deliberately LEFT ENABLED (v0.6.14):
/// the Cap shares SPI0 (MOSI/SCLK) with the ST7789 LCD (CS0/DC25),
/// and cutting the Cap I/O supply can corrupt/freeze the LCD
/// (official CardputerZero Cap-CC1101-NFC/SubG-Chat apps keep both
/// enabled on exit for exactly this reason; 2026-12-29 symptom was
/// lost INVON colour inversion, reboot-only recovery). Rail
/// shutdown belongs to the system, not a Cap app.
struct Power {
    led: String,
    gpio: u32,
    line: Request,
}

impl Power {
    fn on(cfg: &CapConfig) -> Result<Self, Error> {
        std::fs::write(&cfg.power_led, "1")
            .map_err(|e| Error::with_kind(format!("cannot write {}: {e}", cfg.power_led), perm_only(&e)))?;
        let line = Request::builder()
            .on_chip(&cfg.gpio_chip)
            .with_consumer("zerotag")
            .with_line(cfg.power_gpio)
            .as_output(Value::Active)
            .request();
        let line = match line {
            Ok(l) => l,
            Err(e) => {
                // Leave ext_5v_out on (see Power doc): never cut it.
                // Opening the GPIO chip or requesting the line fails for lack of rights in practice.
                return Err(Error::with_kind(
                    format!("cannot request GPIO{}: {e}", cfg.power_gpio),
                    FailKind::PermissionDenied,
                ));
            }
        };
        // Give the Cap supply time to settle before the first SPI access.
        sleep(Duration::from_millis(300));
        Ok(Self { led: cfg.power_led.clone(), gpio: cfg.power_gpio, line })
    }
}

impl Drop for Power {
    fn drop(&mut self) {
        // v0.6.14: do NOT drive GPIO26 low, do NOT write
        // ext_5v_out=0. Releasing the handle only. (v0.6.13 did
        // the opposite on a wrong rail-loading theory.)
        let _ = (&self.led, self.gpio, &self.line);
    }
}

/// Loads the Cap SPI overlay if the spidev node is missing (lost at reboot).
/// Equivalent to: sudo dtoverlay spi0-spidev2-gpio22-overlay; ls -l /dev/spidev0.2
fn ensure_overlay(spi_device: &str) {
    if std::path::Path::new(spi_device).exists() {
        return;
    }
    eprintln!("[cap-init] {spi_device} missing, loading overlay: dtoverlay spi0-spidev2-gpio22-overlay");
    match std::process::Command::new("dtoverlay")
        .arg("spi0-spidev2-gpio22-overlay")
        .status()
    {
        Ok(s) => eprintln!("[cap-init] dtoverlay exited with {s}"),
        Err(e) => eprintln!("[cap-init] dtoverlay failed to run: {e} (need sudo?)"),
    }
    for _ in 0..30 {
        if std::path::Path::new(spi_device).exists() {
            eprintln!("[cap-init] {spi_device} is present now");
            return;
        }
        sleep(Duration::from_millis(100));
    }
    eprintln!("[cap-init] {spi_device} still missing after overlay load");
}

/// Powers the Cap, opens the SPI device and checks the IC identity register.
pub fn open_cap(cfg: &CapConfig) -> Result<Chip<SpiBus>, Error> {
    ensure_overlay(&cfg.spi_device);
    let power = Power::on(cfg)?;
    let bus = SpiBus::open(&cfg.spi_device, cfg.spi_speed_hz).map_err(|e| {
        Error::with_kind(
            format!("cannot open {}: {e} (is the spi0-spidev2-gpio22 overlay loaded?)", cfg.spi_device),
            kind_of(&e),
        )
    })?;
    Chip::open(bus, Some(Box::new(power)))
}
