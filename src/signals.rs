//! INT, TERM and HUP end a process without running `Drop`, so a `kill`, a
//! closed tab or Ctrl-C while printing would leave the terminal raw, on the
//! pager's alternate screen, with the kitty keyboard protocol on and the
//! activity indicator spinning. The handler (`term::catch_exit_signals`) only
//! passes the signal on; a thread here undoes what martty has set up, as
//! recorded below, and exits with 128 + the signal number, as shells report.
//!
//! The pager reads Ctrl-C as a key (no `ISIG`), so it gets here only from
//! `kill`. While an editor runs (`v`), Ctrl-C is the editor's, and INT is
//! ignored, as git does.

use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::os::fd::RawFd;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;

use crate::term;
use crate::terminal::{self, Status};

/// Ends whatever sequence another thread was cut off in (ST), a frame
/// left in synchronized output (DEC 2026) and the text style (SGR 0).
const RESET: &str = "\x1b\\\x1b[?2026l\x1b[0m";

struct State {
    /// The terminal's own mode, while martty keeps it raw.
    termios: Option<(RawFd, libc::termios)>,
    /// What takes the pager's screen down, while it is up.
    leave: Option<&'static str>,
    /// A program martty waits for has the terminal.
    child_running: bool,
}

fn lock() -> MutexGuard<'static, State> {
    static STATE: Mutex<State> = Mutex::new(State {
        termios: None,
        leave: None,
        child_running: false,
    });
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Catches the signals; before any other thread starts, so all of them have
/// the handler. Without it, martty works as before.
pub fn install() {
    let Ok(mut caught) = term::catch_exit_signals(&[libc::SIGINT, libc::SIGTERM, libc::SIGHUP])
    else {
        return;
    };
    thread::spawn(move || {
        let mut sig = [0];
        while caught.read_exact(&mut sig).is_ok() {
            let sig = i32::from(sig[0]);
            let state = lock();
            if sig == libc::SIGINT && state.child_running {
                continue;
            }
            restore(&state);
            std::process::exit(128 + sig);
        }
    });
}

/// Writes straight to the tty, not through stdout, whose lock the thread
/// that was stopped may hold for a long while.
fn restore(state: &State) {
    let mut out = String::from(RESET);
    out.push_str(state.leave.unwrap_or_default());
    out.push_str(&terminal::current().status(Status::Idle));
    if let Ok(mut tty) = OpenOptions::new().write(true).open("/dev/tty") {
        let _ = tty.write_all(out.as_bytes());
    }
    if let Some((fd, saved)) = &state.termios {
        let _ = term::set_termios(*fd, saved);
    }
}

/// Records `saved` as the mode to restore unless an outer raw mode already
/// did; `true` when this one counts, to `release_termios` when it ends.
pub fn hold_termios(fd: RawFd, saved: libc::termios) -> bool {
    let mut state = lock();
    if state.termios.is_some() {
        return false;
    }
    state.termios = Some((fd, saved));
    true
}

pub fn release_termios() {
    lock().termios = None;
}

/// `leave` takes the pager's screen down; `None` once it is down.
pub fn set_screen(leave: Option<&'static str>) {
    lock().leave = leave;
}

pub fn set_child_running(running: bool) {
    lock().child_running = running;
}
