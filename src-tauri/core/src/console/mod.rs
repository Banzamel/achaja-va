//! The hidden Claude Code console: key presses, screen reading and visibility (the Windows
//! console, a pseudo-terminal on macOS), and the pure reading of what the screen shows.

pub mod keys;
#[cfg(unix)]
mod pty;
pub mod screen;
#[cfg(windows)]
mod win;

#[cfg(unix)]
pub use pty::{ending, is_visible, reachable, read_screen, set_visible, spawn, write_keys};
#[cfg(windows)]
pub use win::{is_visible, read_screen, set_visible, write_keys};

/// A Windows console outlives the window that started it, so a new window can take it over.
#[cfg(windows)]
pub fn reachable(_pid: u32) -> bool {
    true
}

/// A Windows console closes with its window; there is nothing left to tell.
#[cfg(windows)]
pub fn ending(_pid: u32) -> Option<String> {
    None
}
