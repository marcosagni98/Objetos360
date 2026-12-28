use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};

/// Global execution flag toggled to false by terminal interrupt signals (Ctrl+C / SIGTERM).
pub static RUNNING: AtomicBool = AtomicBool::new(true);

#[cfg(windows)]
mod imp {
    use super::{Ordering, RUNNING};

    type Handle = isize;
    const STD_OUTPUT_HANDLE: u32 = (-11i32) as u32;
    const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;

    #[repr(C)]
    #[derive(Default)]
    struct Coord {
        x: i16,
        y: i16,
    }

    #[repr(C)]
    #[derive(Default)]
    struct SmallRect {
        left: i16,
        top: i16,
        right: i16,
        bottom: i16,
    }

    #[repr(C)]
    #[derive(Default)]
    struct ConsoleScreenBufferInfo {
        size: Coord,
        cursor_pos: Coord,
        attributes: u16,
        window: SmallRect,
        max_window_size: Coord,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(n_std_handle: u32) -> Handle;
        fn GetConsoleMode(h_console_handle: Handle, lp_mode: *mut u32) -> i32;
        fn SetConsoleMode(h_console_handle: Handle, dw_mode: u32) -> i32;
        fn GetConsoleScreenBufferInfo(
            h_console_output: Handle,
            lp_info: *mut ConsoleScreenBufferInfo,
        ) -> i32;
        fn SetConsoleCtrlHandler(handler_routine: extern "system" fn(u32) -> i32, add: i32) -> i32;
    }

    /// Handles Windows console control signals by requesting graceful loop termination.
    extern "system" fn ctrl_handler(_ctrl_type: u32) -> i32 {
        RUNNING.store(false, Ordering::SeqCst);
        1
    }

    /// Enables ANSI escape sequence processing and installs the Ctrl+C handler on Windows.
    pub fn init_terminal() {
        // SAFETY: Standard Win32 console FFI calls using valid output handle, stack-local `mode`,
        // and a static `extern "system"` callback that only writes to an `AtomicBool`.
        unsafe {
            let handle = GetStdHandle(STD_OUTPUT_HANDLE);
            let mut mode: u32 = 0;
            if GetConsoleMode(handle, &raw mut mode) != 0 {
                let _ = SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
            }
            let _ = SetConsoleCtrlHandler(ctrl_handler, 1);
        }
    }

    /// Queries the current visible Windows console dimensions as `(columns, rows)`.
    pub fn terminal_size() -> Option<(usize, usize)> {
        // SAFETY: `info` is a valid, stack-allocated `#[repr(C)]` struct passed to `GetConsoleScreenBufferInfo`.
        unsafe {
            let handle = GetStdHandle(STD_OUTPUT_HANDLE);
            let mut info = ConsoleScreenBufferInfo::default();
            if GetConsoleScreenBufferInfo(handle, &raw mut info) != 0 {
                let cols = (info.window.right - info.window.left + 1).max(1) as usize;
                let rows = (info.window.bottom - info.window.top + 1).max(1) as usize;
                return Some((cols, rows));
            }
        }
        None
    }
}

#[cfg(unix)]
mod imp {
    use super::{Ordering, RUNNING};

    const STDOUT_FILENO: i32 = 1;
    const SIGINT: i32 = 2;
    const SIGTERM: i32 = 15;

    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd"
    ))]
    const TIOCGWINSZ: usize = 0x4008_7468;
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd"
    )))]
    const TIOCGWINSZ: usize = 0x5413;

    #[repr(C)]
    #[derive(Default)]
    struct WinSize {
        ws_row: u16,
        ws_col: u16,
        ws_xpixel: u16,
        ws_ypixel: u16,
    }

    unsafe extern "C" {
        fn ioctl(fd: i32, request: usize, ...) -> i32;
        fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
    }

    /// Handles POSIX termination signals by requesting graceful loop termination.
    extern "C" fn signal_handler(_sig: i32) {
        RUNNING.store(false, Ordering::SeqCst);
    }

    /// Installs POSIX signal handlers for clean terminal restoration on exit.
    pub fn init_terminal() {
        // SAFETY: `signal_handler` is an async-signal-safe `extern "C"` function that only stores to an `AtomicBool`.
        unsafe {
            let _ = signal(SIGINT, signal_handler);
            let _ = signal(SIGTERM, signal_handler);
        }
    }

    /// Queries the current Unix terminal dimensions as `(columns, rows)`.
    pub fn terminal_size() -> Option<(usize, usize)> {
        let mut ws = WinSize::default();
        // SAFETY: `TIOCGWINSZ` writes into the valid `#[repr(C)]` `WinSize` pointer for stdout.
        let res = unsafe { ioctl(STDOUT_FILENO, TIOCGWINSZ, &raw mut ws) };
        if res == 0 && ws.ws_col > 0 && ws.ws_row > 0 {
            Some((ws.ws_col as usize, ws.ws_row as usize))
        } else {
            None
        }
    }
}

#[cfg(not(any(windows, unix)))]
mod imp {
    /// No-op terminal initialization for unsupported platforms.
    pub fn init_terminal() {}

    /// Fallback terminal size query returning None for unsupported platforms.
    pub fn terminal_size() -> Option<(usize, usize)> {
        None
    }
}

pub use imp::{init_terminal, terminal_size};

/// RAII guard that enters the alternate terminal screen and guarantees restoration on drop.
pub struct TerminalGuard;

impl TerminalGuard {
    /// Initializes platform hooks, enters alternate screen buffer, and hides the cursor.
    pub fn enter() -> io::Result<Self> {
        init_terminal();
        let mut stdout = io::stdout();
        stdout.write_all(b"\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H")?;
        stdout.flush()?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    /// Restores cursor visibility, resets ANSI styling, and leaves the alternate screen.
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        let _ = stdout.write_all(b"\x1b[0m\x1b[?25h\x1b[?1049l");
        let _ = stdout.flush();
    }
}
