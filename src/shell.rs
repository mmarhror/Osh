use std::io::{self, Stdout, Write};
use std::sync::atomic::{AtomicBool, Ordering};

const CLEAR_ALL: &str = "\x1b[2J\x1b[3J\x1b[H";

pub const BOLD: &str = "\x1b[1m";
pub const RESET: &str = "\x1b[0m";

/// Global flag set by the SIGINT handler.
static SIGINT_RECEIVED: AtomicBool = AtomicBool::new(false);

/// Install a SIGINT (Ctrl+C) handler that sets a flag instead of killing
/// the shell.  Uses only `libc` + atomics — no external crates.
pub fn install_signal_handler() {
    unsafe {
        libc::signal(
            libc::SIGINT,
            sigint_handler as *const () as libc::sighandler_t,
        );
    }
}

extern "C" fn sigint_handler(_sig: libc::c_int) {
    SIGINT_RECEIVED.store(true, Ordering::SeqCst);
}

/// Atomically read and clear the SIGINT flag.
/// Returns `true` if a SIGINT was received since the last call.
pub fn take_sigint() -> bool {
    SIGINT_RECEIVED.swap(false, Ordering::SeqCst)
}

/// Clear the terminal.
pub fn reset(out: &mut Stdout) -> Result<(), io::Error> {
    print!("{CLEAR_ALL}");
    out.flush()
}
