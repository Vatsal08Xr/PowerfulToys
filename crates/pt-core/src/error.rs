//! Error handling for PowerfulToys.
//!
//! A single error enum is used across the shared core and every utility crate
//! so callers can match on the failure category instead of parsing strings.
//! Platform adapters map OS errors into [`PowerfulToysError::Platform`] or
//! [`PowerfulToysError::Io`] rather than leaking raw OS error types.

use std::fmt;

/// The error type for PowerfulToys core and utilities.
#[derive(Debug)]
pub enum PowerfulToysError {
    /// An underlying I/O operation failed (file, socket, pipe, …).
    Io(std::io::Error),
    /// Parsing or serialization failed for the given reason.
    Parse(String),
    /// A platform-specific call failed (Win32 API, COM, registry, …).
    Platform(String),
    /// The requested feature is not supported on the current platform/build.
    NotSupported(String),
    /// Configuration was missing, malformed, or out of range.
    Config(String),
    /// A requested resource (window, hotkey, setting key, …) was not found.
    NotFound(String),
    /// The object is not in the required state for the operation.
    InvalidState(String),
    /// The operation was canceled by the user or system.
    Canceled,
}

impl fmt::Display for PowerfulToysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PowerfulToysError::Io(err) => write!(f, "I/O error: {err}"),
            PowerfulToysError::Parse(msg) => write!(f, "parse error: {msg}"),
            PowerfulToysError::Platform(msg) => write!(f, "platform error: {msg}"),
            PowerfulToysError::NotSupported(msg) => write!(f, "not supported: {msg}"),
            PowerfulToysError::Config(msg) => write!(f, "configuration error: {msg}"),
            PowerfulToysError::NotFound(msg) => write!(f, "not found: {msg}"),
            PowerfulToysError::InvalidState(msg) => write!(f, "invalid state: {msg}"),
            PowerfulToysError::Canceled => write!(f, "operation canceled"),
        }
    }
}

impl std::error::Error for PowerfulToysError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            PowerfulToysError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for PowerfulToysError {
    fn from(err: std::io::Error) -> Self {
        PowerfulToysError::Io(err)
    }
}

/// Convenience result alias used throughout the codebase.
pub type PowerfulToysResult<T> = Result<T, PowerfulToysError>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn io_error_wraps_source() {
        let err = std::io::Error::new(std::io::ErrorKind::NotFound, "missing");
        let e = PowerfulToysError::from(err);
        assert!(e.source().is_some());
    }

    #[test]
    fn display_messages() {
        assert_eq!(
            PowerfulToysError::NotFound("window".into()).to_string(),
            "not found: window"
        );
        assert_eq!(
            PowerfulToysError::Canceled.to_string(),
            "operation canceled"
        );
    }

    #[test]
    fn not_supported_is_distinct_from_platform() {
        let a = PowerfulToysError::NotSupported("tray".into());
        let b = PowerfulToysError::Platform("tray".into());
        // They are different variants; match on the category, not the message.
        assert!(!matches!(a, PowerfulToysError::Platform(_)));
        assert!(matches!(b, PowerfulToysError::Platform(_)));
    }
}
