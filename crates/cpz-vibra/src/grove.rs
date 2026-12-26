//! The Grove port or the top header as a motor drive: G14 TXD, 115200 baud.
//!
//! Each UART frame is ten bits: start low, eight data bits and stop high.
//! So a byte with n ones gives n + 1 high bits in ten, 10 to 90 percent
//! duty. Error diffusion between frames yields any average duty in that
//! range at 11.52 kHz, while the kernel UART keeps the timing exact. A
//! motor driver connected to the yellow Grove pin or top pin 12 gets that
//! PWM.

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const CHUNK_MS: u64 = 25;
pub const BAUD: u32 = 115_200;
/// 115200 baud, ten bits a frame, 25 ms a chunk.
pub const CHUNK_BYTES: usize = 288;
const GROVE_5V: &str = "grove_5v_out";
const EXT_5V: &str = "ext_5v_out";
const GROVE_FUN: &str = "grove_fun";
const TXD_PIN: &str = "14";
const TXD_ALT: &str = "a5";
const TXD_RESTORE: &[&str] = &[TXD_PIN, "ip", "pd"];

/// Which connector's 5 V rail feeds the motor. The signal on G14 TXD
/// reaches both the Grove yellow pin and top pin 12.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Port {
    #[default]
    Grove,
    Top,
}

impl Port {
    pub const ALL: [Port; 2] = [Port::Grove, Port::Top];

    pub fn name(self) -> &'static str {
        match self {
            Port::Grove => "Grove",
            Port::Top => "Top",
        }
    }

    pub fn from_name(name: &str) -> Option<Port> {
        Port::ALL.into_iter().find(|p| p.name() == name)
    }

    fn led(self) -> &'static str {
        match self {
            Port::Grove => GROVE_5V,
            Port::Top => EXT_5V,
        }
    }
}

pub struct Grove {
    real: bool,
    leds: PathBuf,
    tty: PathBuf,
    pinctrl: PathBuf,
    file: Option<std::fs::File>,
    acc: f32,
    port: Port,
}

impl Default for Grove {
    fn default() -> Self {
        Grove::new()
    }
}

impl Grove {
    pub fn new() -> Grove {
        Grove {
            real: true,
            leds: PathBuf::from("/sys/class/leds"),
            tty: PathBuf::from("/dev/ttyS0"),
            pinctrl: PathBuf::from("/usr/bin/pinctrl"),
            file: None,
            acc: 0.0,
            port: Port::Grove,
        }
    }

    /// No hardware: keeps the same state for tests and mockups.
    pub fn mock() -> Grove {
        Grove {
            real: false,
            ..Grove::new()
        }
    }

    /// UART mode, the TX pin on its UART function, and the port open.
    pub fn start(&mut self) -> io::Result<()> {
        if !self.real {
            self.acc = 0.0;
            return Ok(());
        }
        set_led(&self.leds, GROVE_FUN, false)?;
        self.pinctrl(&[TXD_PIN, TXD_ALT])?;
        let opened = open_tty(&self.tty).inspect(|f| {
            let _ = unsafe { libc::tcflush(f.as_raw_fd(), libc::TCOFLUSH) };
        });
        match opened {
            Ok(f) => {
                self.file = Some(f);
                self.acc = 0.0;
                Ok(())
            }
            Err(e) => {
                let _ = self.pinctrl(TXD_RESTORE);
                Err(e)
            }
        }
    }

    pub fn set_port(&mut self, port: Port) {
        self.port = port;
    }

    pub fn port(&self) -> Port {
        self.port
    }

    /// Turns the selected connector's 5 V rail on or off.
    pub fn power(&mut self, on: bool) -> io::Result<()> {
        if self.real {
            set_led(&self.leds, self.port.led(), on)?;
        }
        Ok(())
    }

    /// Starts the PWM stream with a first chunk, then switches the 5 V on.
    pub fn begin(&mut self, level: u8, amp: f32) -> io::Result<()> {
        self.start()?;
        let out = self
            .write(level, amp, CHUNK_BYTES)
            .and_then(|_| self.power(true));
        if out.is_err() {
            self.stop();
        }
        out
    }

    /// Stops the stream, takes the 5 V off, and gives the pin back.
    pub fn stop(&mut self) {
        if self.real {
            let _ = set_led(&self.leds, self.port.led(), false);
            if let Some(f) = self.file.take() {
                let _ = unsafe { libc::tcflush(f.as_raw_fd(), libc::TCOFLUSH) };
                drop(f);
            }
            let _ = self.pinctrl(TXD_RESTORE);
        }
        self.file = None;
        self.acc = 0.0;
    }

    pub fn reset_dither(&mut self) {
        self.acc = 0.0;
    }

    /// Writes `frames` UART bytes for intensity 1 to 10 and envelope
    /// amplitude 0 to 1. The 10 percent start-bit floor stays under the
    /// signal; 5 V at 60 percent is the most level 10 asks for.
    pub fn write(&mut self, level: u8, amp: f32, frames: usize) -> io::Result<()> {
        let mut buf = [0u8; CHUNK_BYTES];
        let n = frames.min(CHUNK_BYTES);
        encode(level, amp, &mut self.acc, &mut buf[..n]);
        if self.real
            && let Some(f) = &mut self.file
        {
            match f.write(&buf[..n]) {
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    fn pinctrl(&self, args: &[&str]) -> io::Result<()> {
        let status = Command::new(&self.pinctrl)
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(io::Error::other("pinctrl failed"))
        }
    }
}

/// UART frames for one chunk. `acc` carries the rounding between frames and
/// calls, so the average duty lands where the level and envelope ask.
fn encode(level: u8, amp: f32, acc: &mut f32, out: &mut [u8]) {
    let level = level.clamp(1, 10) as f32;
    let amp = amp.clamp(0.0, 1.0);
    let target = 1.0 + amp * (level * 0.5);
    for b in out {
        *acc += target;
        let high = acc.floor().clamp(1.0, 9.0) as u32;
        *acc -= high as f32;
        let ones = high.saturating_sub(1).min(8);
        *b = ((1u16 << ones) - 1) as u8;
    }
}

fn set_led(leds: &Path, led: &str, on: bool) -> io::Result<()> {
    OpenOptions::new()
        .write(true)
        .open(leds.join(led).join("brightness"))?
        .write_all(if on { b"1" } else { b"0" })
}

#[cfg(target_os = "linux")]
fn open_tty(path: &Path) -> io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOCTTY | libc::O_NONBLOCK)
        .open(path)?;
    let fd = file.as_raw_fd();
    // SAFETY: termios is plain data, filled by tcgetattr before use.
    let mut tio: libc::termios = unsafe { std::mem::zeroed() };
    if unsafe { libc::tcgetattr(fd, &mut tio) } != 0 {
        return Err(io::Error::last_os_error());
    }
    tio.c_iflag = 0;
    tio.c_oflag = 0;
    tio.c_lflag = 0;
    tio.c_cflag &= !(libc::CSIZE | libc::PARENB | libc::CSTOPB | libc::CRTSCTS);
    tio.c_cflag |= libc::CS8 | libc::CREAD | libc::CLOCAL;
    tio.c_cc[libc::VMIN] = 0;
    tio.c_cc[libc::VTIME] = 0;
    // SAFETY: tio is a valid termios for this descriptor.
    unsafe {
        libc::cfsetispeed(&mut tio, libc::B115200);
        libc::cfsetospeed(&mut tio, libc::B115200);
    }
    // SAFETY: tio is initialised and the fd is open.
    if unsafe { libc::tcsetattr(fd, libc::TCSANOW, &tio) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(file)
}

#[cfg(not(target_os = "linux"))]
fn open_tty(_: &Path) -> io::Result<std::fs::File> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "Grove port is Linux only",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn duty(bytes: &[u8]) -> f32 {
        let high: u32 = bytes.iter().map(|b| 1 + b.count_ones()).sum();
        high as f32 / (bytes.len() as f32 * 10.0)
    }

    #[test]
    fn a_chunk_gives_the_wanted_duty() {
        let mut g = Grove::mock();
        let mut bytes = [0u8; CHUNK_BYTES];
        for level in [1u8, 5, 10] {
            for amp in [0.0f32, 0.5, 1.0] {
                g.reset_dither();
                encode(level, amp, &mut g.acc, &mut bytes);
                let target = 1.0 + amp * (level as f32 * 0.5);
                let got = duty(&bytes);
                assert!(
                    (got - target / 10.0).abs() < 0.005,
                    "level {level} amp {amp}: {got} vs {}",
                    target / 10.0
                );
            }
        }
    }

    #[test]
    fn the_range_stays_inside_the_uart_limits() {
        let mut acc = 0.0;
        let mut bytes = [0u8; CHUNK_BYTES];
        encode(1, 0.0, &mut acc, &mut bytes);
        assert!(bytes.iter().all(|&b| b == 0), "floor is 10 percent");
        encode(10, 1.0, &mut acc, &mut bytes);
        let average = duty(&bytes);
        assert!((average - 0.6).abs() < 0.01, "{average}");
    }

    #[test]
    fn start_and_stop_work_on_the_mock() {
        let mut g = Grove::mock();
        g.begin(5, 1.0).unwrap();
        g.write(5, 0.5, CHUNK_BYTES).unwrap();
        g.stop();
        g.stop();
    }

    #[test]
    fn ports_pick_their_5v_rail() {
        assert_eq!(Port::Grove.led(), GROVE_5V);
        assert_eq!(Port::Top.led(), EXT_5V);
        assert_eq!(Port::from_name("Top"), Some(Port::Top));
        assert_eq!(Port::from_name("Grove"), Some(Port::Grove));
        assert_eq!(Port::from_name("nope"), None);
        let mut g = Grove::mock();
        g.set_port(Port::Top);
        assert_eq!(g.port(), Port::Top);
    }

    #[test]
    fn led_switch_writes_one_or_zero() {
        let root = std::env::temp_dir().join(format!("cpz-vibra-leds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(GROVE_5V)).unwrap();
        std::fs::write(root.join(GROVE_5V).join("brightness"), "0").unwrap();
        set_led(&root, GROVE_5V, true).unwrap();
        assert_eq!(
            std::fs::read_to_string(root.join(GROVE_5V).join("brightness")).unwrap(),
            "1"
        );
        set_led(&root, GROVE_5V, false).unwrap();
        assert_eq!(
            std::fs::read_to_string(root.join(GROVE_5V).join("brightness")).unwrap(),
            "0"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
