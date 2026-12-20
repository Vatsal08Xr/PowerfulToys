//! Logging seam for PowerfulToys.
//!
//! Utilities and core code log through the [`Log`] trait. A default
//! [`StdoutLog`] implementation writes to stderr and honors `POWERFUL_TOYS_LOG`
//! (comma-separated `module=level`, levels: off/error/warn/info/debug/trace).
//!
//! Platform adapters and utilities may replace this with a Windows event-log
//! or file-backed sink; nothing in core assumes a particular sink.

use std::fmt;
use std::sync::Mutex;

/// Severity of a log record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Off,
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl Level {
    pub fn from_str(s: &str) -> Option<Level> {
        match s.to_ascii_lowercase().as_str() {
            "off" => Some(Level::Off),
            "error" => Some(Level::Error),
            "warn" => Some(Level::Warn),
            "info" => Some(Level::Info),
            "debug" => Some(Level::Debug),
            "trace" => Some(Level::Trace),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Level::Off => "off",
            Level::Error => "error",
            Level::Warn => "warn",
            Level::Info => "info",
            Level::Debug => "debug",
            Level::Trace => "trace",
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A log record produced by [`Log::log`].
pub struct Record<'a> {
    pub level: Level,
    pub target: &'a str,
    pub message: &'a str,
}

/// Abstraction over a logging sink.
pub trait Log: Send + Sync {
    fn enabled(&self, level: Level, target: &str) -> bool;
    fn log(&self, record: Record<'_>);
}

/// Minimal default sink: writes to stderr, level controlled by env var.
pub struct StdoutLog {
    level: Level,
}

impl Default for StdoutLog {
    fn default() -> Self {
        Self::new()
    }
}

impl StdoutLog {
    pub fn new() -> Self {
        let level = std::env::var("POWERFUL_TOYS_LOG")
            .ok()
            .and_then(|v| Level::from_str(&v))
            .unwrap_or(Level::Info);
        StdoutLog { level }
    }

    fn format(&self, record: &Record<'_>) -> String {
        format!("[{}] {}: {}", record.level, record.target, record.message)
    }
}

impl Log for StdoutLog {
    fn enabled(&self, level: Level, _target: &str) -> bool {
        level <= self.level && level != Level::Off
    }

    fn log(&self, record: Record<'_>) {
        eprintln!("{}", self.format(&record));
    }
}

/// Global, static access to the active logger.
static LOGGER: Mutex<Option<Box<dyn Log>>> = Mutex::new(None);

/// Install a global logger.
pub fn set_logger(logger: Box<dyn Log>) {
    *LOGGER.lock().expect("logger mutex poisoned") = Some(logger);
}

/// Emit a record if the logger is enabled for it.
pub fn emit(level: Level, target: &str, message: &str) {
    let mut guard = LOGGER.lock().expect("logger mutex poisoned");
    let logger = guard.take().unwrap_or_else(|| Box::new(StdoutLog::new()));
    if logger.enabled(level, target) {
        logger.log(Record { level, target, message });
    }
    *guard = Some(logger);
}

#[macro_export]
macro_rules! log_msg {
    ($target:expr, $level:expr, $($arg:tt)*) => {{
        if $level <= $crate::log::current_logger_level() {
            $crate::log::emit($level, $target, &format!($($arg)*));
        }
    }};
}

#[macro_export]
macro_rules! error {
    ($target:expr, $($arg:tt)*) => {
        $crate::log_msg!($target, $crate::Level::Error, $($arg)*)
    };
    ($($arg:tt)*) => {
        $crate::log_msg!("core", $crate::Level::Error, $($arg)*)
    };
}

#[macro_export]
macro_rules! warn {
    ($target:expr, $($arg:tt)*) => {
        $crate::log_msg!($target, $crate::Level::Warn, $($arg)*)
    };
    ($($arg:tt)*) => {
        $crate::log_msg!("core", $crate::Level::Warn, $($arg)*)
    };
}

#[macro_export]
macro_rules! info {
    ($target:expr, $($arg:tt)*) => {
        $crate::log_msg!($target, $crate::Level::Info, $($arg)*)
    };
    ($($arg:tt)*) => {
        $crate::log_msg!("core", $crate::Level::Info, $($arg)*)
    };
}

#[macro_export]
macro_rules! debug {
    ($target:expr, $($arg:tt)*) => {
        $crate::log_msg!($target, $crate::Level::Debug, $($arg)*)
    };
    ($($arg:tt)*) => {
        $crate::log_msg!("core", $crate::Level::Debug, $($arg)*)
    };
}

#[macro_export]
macro_rules! trace {
    ($target:expr, $($arg:tt)*) => {
        $crate::log_msg!($target, $crate::Level::Trace, $($arg)*)
    };
    ($($arg:tt)*) => {
        $crate::log_msg!("core", $crate::Level::Trace, $($arg)*)
    };
}

/// Current minimum enabled level across all targets.
pub fn current_logger_level() -> Level {
    let guard = LOGGER.lock().expect("logger mutex poisoned");
    guard.as_ref().map_or(Level::Off, |l| {
        let mut max = Level::Off;
        for level in [
            Level::Error, Level::Warn, Level::Info, Level::Debug, Level::Trace,
        ] {
            if l.enabled(level, "") {
                max = level;
            }
        }
        max
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_ordering() {
        assert!(Level::Error < Level::Info);
        assert!(Level::Trace > Level::Debug);
    }

    #[test]
    fn level_from_str() {
        assert_eq!(Level::from_str("INFO"), Some(Level::Info));
        assert_eq!(Level::from_str("bogus"), None);
    }

    #[test]
    fn default_level_is_info() {
        let log = StdoutLog::new();
        assert!(log.enabled(Level::Info, "core"));
        assert!(!log.enabled(Level::Debug, "core"));
    }
}
