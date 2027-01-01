//! Everything that talks to the system. Each system has its own file with the same functions in it.
use std::path::PathBuf;

/// What is where on this computer.
pub struct Layout {
    pub home: PathBuf,
    /// Standard folders for the left column, with the English name the page translates.
    pub places: Vec<(&'static str, PathBuf)>,
    /// Never opened, and nothing inside them either.
    pub protected: Vec<PathBuf>,
    /// App data. Opens after a warning.
    pub careful: Vec<PathBuf>,
}

#[cfg(windows)]
mod win;
#[cfg(windows)]
mod win_net;
#[cfg(windows)]
pub use {win::*, win_net::*};

#[cfg(unix)]
mod unix;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "linux")]
pub use {linux::*, unix::*};
#[cfg(target_os = "macos")]
pub use {mac::*, unix::*};
