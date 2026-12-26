//! The `deltachat-rpc-server` child: JSON Lines in and out. The server can
//! run several requests at once, so `get_next_event` waits while the rest
//! still answer.

use gh0st_app::prelude::{Cx, Watch};
use gh0st_core::json::{self, Value};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
#[cfg(target_os = "linux")]
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{ChildStdin, ChildStdout, Command, Stdio};

/// The request id held for the long-poll `get_next_event`.
const EVENT_ID: u64 = 1;
const MAX_LINE: usize = 8 << 20;

/// Where the app finds the helper. A packaged build puts it in
/// `/usr/lib/cpz-delta-chat`; tests and host runs name it in the env.
pub fn server_path() -> PathBuf {
    if let Some(p) = std::env::var_os("CPZ_DELTA_CHAT_SERVER") {
        return PathBuf::from(p);
    }
    for p in [
        "/usr/lib/cpz-delta-chat/deltachat-rpc-server",
        "/usr/local/lib/cpz-delta-chat/deltachat-rpc-server",
    ] {
        if Path::new(p).is_file() {
            return PathBuf::from(p);
        }
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let near = dir.join("deltachat-rpc-server");
        if near.is_file() {
            return near;
        }
    }
    PathBuf::from("deltachat-rpc-server")
}

pub enum Reply {
    Response {
        id: u64,
        result: Result<Value, String>,
    },
    Event(Value),
    EventError(String),
    Closed,
}

pub struct Core {
    pid: i32,
    stdin: Option<ChildStdin>,
    stdout: Option<ChildStdout>,
    read_watch: Watch,
    write_watch: Watch,
    buf: Vec<u8>,
    next_id: u64,
    pub event_in_flight: bool,
    pub closed: bool,
}

impl Core {
    pub fn spawn(cx: &mut Cx, server: &Path, accounts: &Path) -> io::Result<Core> {
        std::fs::create_dir_all(accounts)?;
        let _ = std::fs::set_permissions(accounts, std::fs::Permissions::from_mode(0o700));
        let mut cmd = Command::new(server);
        cmd.env("DC_ACCOUNTS_PATH", accounts)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        // SAFETY: pre_exec runs only async-signal-safe calls between fork
        // and exec.
        #[cfg(target_os = "linux")]
        unsafe {
            cmd.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM, 0, 0, 0);
                Ok(())
            });
        }
        let mut child = cmd.spawn()?;
        let pid = child.id() as i32;
        let Some(stdin) = child.stdin.take() else {
            let _ = child.kill();
            return Err(io::Error::other("no stdin"));
        };
        let Some(stdout) = child.stdout.take() else {
            let _ = child.kill();
            return Err(io::Error::other("no stdout"));
        };
        let in_fd = stdin.as_raw_fd();
        let out_fd = stdout.as_raw_fd();
        gh0st_core::rt::set_nonblock_cloexec(in_fd)?;
        gh0st_core::rt::set_nonblock_cloexec(out_fd)?;
        let read_watch = cx.watch(out_fd);
        let write_watch = cx.watch(in_fd);
        // The write end never wakes the page as readable: only room to
        // write matters, and the runtime drains queued bytes on POLLOUT.
        cx.hold_reads(write_watch, true);
        cx.adopt(pid);
        Ok(Core {
            pid,
            stdin: Some(stdin),
            stdout: Some(stdout),
            read_watch,
            write_watch,
            buf: Vec::new(),
            next_id: 2,
            event_in_flight: false,
            closed: false,
        })
    }

    pub fn pid(&self) -> i32 {
        self.pid
    }

    pub fn request(&mut self, cx: &mut Cx, method: &str, params: &str) -> Option<u64> {
        if self.closed {
            return None;
        }
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(2);
        let line = format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"{method}\",\"params\":[{}]}}\n",
            params
        );
        cx.write(self.write_watch, line.as_bytes());
        Some(id)
    }

    pub fn request_event(&mut self, cx: &mut Cx) {
        if self.closed || self.event_in_flight {
            return;
        }
        self.event_in_flight = true;
        let line = format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{EVENT_ID},\"method\":\"get_next_event\",\"params\":[]}}\n"
        );
        cx.write(self.write_watch, line.as_bytes());
    }

    /// Drains the server's stdout. Only its read watch reaches this.
    pub fn ready(&mut self, watch: Watch) -> Vec<Reply> {
        if watch != self.read_watch || self.closed {
            return Vec::new();
        }
        let Some(stdout) = self.stdout.as_ref() else {
            return Vec::new();
        };
        let fd = stdout.as_raw_fd();
        let mut buf = [0u8; 8192];
        let mut out = Vec::new();
        loop {
            // SAFETY: reads into a stack buffer of its own length.
            let n = unsafe { libc::read(fd, buf.as_mut_ptr().cast(), buf.len()) };
            if n > 0 {
                self.buf.extend_from_slice(&buf[..n as usize]);
                continue;
            }
            if n == 0 {
                self.closed = true;
                out.push(Reply::Closed);
                break;
            }
            let e = io::Error::last_os_error();
            if e.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            if e.kind() == io::ErrorKind::WouldBlock {
                break;
            }
            self.closed = true;
            out.push(Reply::Closed);
            break;
        }
        self.take_lines(&mut out);
        if self.buf.len() > MAX_LINE {
            self.buf.clear();
        }
        out
    }

    fn take_lines(&mut self, out: &mut Vec<Reply>) {
        while let Some(pos) = self.buf.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = self.buf.drain(..=pos).collect();
            let text = line.get(..pos).unwrap_or(&line);
            let Some(value) = json::parse(text) else {
                continue;
            };
            if let Some(r) = self.decode(&value) {
                out.push(r);
            }
        }
    }

    fn decode(&mut self, value: &Value) -> Option<Reply> {
        let id = value.get("id")?.as_int()? as u64;
        if value.get("result").is_some() {
            let result = value.get("result")?.clone();
            if id == EVENT_ID {
                self.event_in_flight = false;
                Some(Reply::Event(result))
            } else {
                Some(Reply::Response {
                    id,
                    result: Ok(result),
                })
            }
        } else if let Some(err) = value.get("error") {
            let msg = err.str("message").unwrap_or("request failed").to_string();
            if id == EVENT_ID {
                self.event_in_flight = false;
                Some(Reply::EventError(msg))
            } else {
                Some(Reply::Response {
                    id,
                    result: Err(msg),
                })
            }
        } else {
            None
        }
    }

    pub fn stop(&mut self, cx: &mut Cx) {
        if self.closed {
            return;
        }
        self.closed = true;
        cx.unwatch(self.read_watch);
        cx.unwatch(self.write_watch);
        self.stdin.take();
        self.stdout.take();
        // SAFETY: kill(2) on the child we started.
        unsafe {
            libc::kill(self.pid, libc::SIGTERM);
        }
    }
}

impl Drop for Core {
    fn drop(&mut self) {
        if !self.closed {
            // SAFETY: kill(2) on the child we started.
            unsafe {
                libc::kill(self.pid, libc::SIGTERM);
            }
        }
    }
}
