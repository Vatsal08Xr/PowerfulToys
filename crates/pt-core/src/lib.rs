//! # PowerfulToys core
//!
//! Platform-neutral shared logic for PowerfulToys: error types, logging,
//! settings, IPC message contracts, and platform-trait seams.
//!
//! Windows-only capabilities live behind the traits in [`platform`] and are
//! implemented by the `win32` adapter crate. Nothing in this crate links to
//! Windows APIs, so it compiles and its pure logic is tested on macOS and
//! Linux as well as Windows.

pub mod error;
pub mod ipc;
pub mod log;
pub mod platform;
pub mod settings;

pub use error::{PowerfulToysError, PowerfulToysResult};
pub use log::{current_logger_level, emit, set_logger, Level, Log, StdoutLog};

// Macros exported with #[macro_export] are available at the crate root.
pub use settings::{JsonFileSettings, MemorySettings, Settings, SettingsStore};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_smoke() {
        // The crate compiles and basic types exist.
        let _settings = MemorySettings::new();
    }
}
