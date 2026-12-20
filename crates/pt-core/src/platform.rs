//! Platform abstraction seams.
//!
//! Windows-only capabilities are declared here as traits with `#[cfg(windows)]`
//! implementations in the `win32` crate. Non-Windows hosts (and unit tests on
//! macOS/Linux) use the stub implementations below, so the shared core and the
//! utility crates compile and their pure logic is testable everywhere.
//!
//! Utilities depend on these traits, never on raw Win32 calls.

use crate::error::PowerfulToysResult;

/// Capability to show a window "always on top" (topmost Z-order).
pub trait AlwaysOnTop: Send + Sync {
    fn set_topmost(&self, window_id: u64, topmost: bool) -> PowerfulToysResult<()>;
    fn is_topmost(&self, window_id: u64) -> PowerfulToysResult<bool>;
}

/// Capability to enumerate and manage zones for window snapping.
pub trait Zones: Send + Sync {
    fn add_zone(&mut self, name: String, rect: [i32; 4]) -> PowerfulToysResult<()>;
    fn zone_count(&self) -> usize;
}

/// Stub implementations compile on every host. Utilities built against these
/// get "not supported" at runtime on non-Windows hosts instead of silent
/// failures or missing symbols.

impl AlwaysOnTop for () {
    fn set_topmost(&self, _window_id: u64, _topmost: bool) -> PowerfulToysResult<()> {
        Err(crate::error::PowerfulToysError::NotSupported(
            "always-on-top is Windows-only".into(),
        ))
    }
    fn is_topmost(&self, _window_id: u64) -> PowerfulToysResult<bool> {
        Err(crate::error::PowerfulToysError::NotSupported(
            "always-on-top is Windows-only".into(),
        ))
    }
}

impl Zones for () {
    fn add_zone(&mut self, _name: String, _rect: [i32; 4]) -> PowerfulToysResult<()> {
        Err(crate::error::PowerfulToysError::NotSupported(
            "zones are Windows-only".into(),
        ))
    }
    fn zone_count(&self) -> usize {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_always_on_top_reports_not_supported() {
        let err = ().set_topmost(1, true).unwrap_err();
        assert!(
            matches!(err, crate::error::PowerfulToysError::NotSupported(_)),
            "expected NotSupported, got {err:?}"
        );
    }

    #[test]
    fn stub_zones_has_zero_count() {
        assert_eq!(().zone_count(), 0);
    }
}
