//! # PowerfulToys Windows adapter
//!
//! Windows-only implementations of the platform traits defined in `pt_core`.
//!
//! This crate is a workspace member on every host, but all Win32 FFI is behind
//! `#[cfg(windows)]`. On non-Windows hosts only the stub module compiles, so
//! `cargo build` / `cargo test` on macOS succeed without touching the Windows
//! SDK. On Windows this crate builds against raw Win32 FFI declarations, so no
//! Windows SDK dependency is required.
//!
//! Utilities depend on the traits in `pt_core::platform`, never on raw Win32
//! calls.

#![cfg_attr(not(windows), allow(dead_code))]

use pt_core::error::{PowerfulToysError, PowerfulToysResult};
use pt_core::platform::{AlwaysOnTop, Zones};

/// Stub implementation compiled on non-Windows hosts. Utilities built against
/// these traits get a clear `NotSupported` error instead of missing symbols.
#[cfg(not(windows))]
mod stub {
    use super::*;

    pub struct Adapter;

    impl Default for Adapter {
        fn default() -> Self {
            Adapter
        }
    }

    impl AlwaysOnTop for Adapter {
        fn set_topmost(&self, _window_id: u64, _topmost: bool) -> PowerfulToysResult<()> {
            Err(PowerfulToysError::NotSupported(
                "always-on-top requires Windows".into(),
            ))
        }
        fn is_topmost(&self, _window_id: u64) -> PowerfulToysResult<bool> {
            Err(PowerfulToysError::NotSupported(
                "always-on-top requires Windows".into(),
            ))
        }
    }

    impl Zones for Adapter {
        fn add_zone(&mut self, _name: String, _rect: [i32; 4]) -> PowerfulToysResult<()> {
            Err(PowerfulToysError::NotSupported("zones require Windows".into()))
        }
        fn zone_count(&self) -> usize {
            0
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn stub_reports_not_supported() {
            let err = Adapter::default().set_topmost(1, true).unwrap_err();
            assert!(matches!(err, PowerfulToysError::NotSupported(_)));
        }
        #[test]
        fn stub_zone_count_is_zero() {
            assert_eq!(Adapter::default().zone_count(), 0);
        }
    }
}

/// Windows implementation using raw Win32 FFI declarations.
#[cfg(windows)]
mod windows_impl {
    use std::os::raw::{c_int, c_long, c_void};

    use super::*;

    /// A window handle.
    type HWND = *mut c_void;

    /// GWL_EXSTYLE: index of the extended window style.
    const GWL_EXSTYLE: c_int = -20;

    /// WS_EX_TOPMOST: a window with this style is always on top.
    const WS_EX_TOPMOST: c_long = 0x0000_0008;

    /// Special window handle insert-after values for SetWindowPos.
    const HWND_TOPMOST: HWND = (-1isize) as usize as *mut c_void;
    const HWND_NOTOPMOST: HWND = (-2isize) as usize as *mut c_void;

    /// SetWindowPos flags.
    const SWP_NOMOVE: c_int = 0x0002;
    const SWP_NOSIZE: c_int = 0x0001;
    const SWP_NOACTIVATE: c_int = 0x0010;

    type BOOL = i32;

    unsafe extern "system" {
        fn SetWindowPos(
            hWnd: HWND,
            hWndInsertAfter: HWND,
            X: c_int,
            Y: c_int,
            cx: c_int,
            cy: c_int,
            uFlags: c_int,
        ) -> BOOL;
        fn GetWindowLongW(hWnd: HWND, nIndex: c_int) -> c_long;
    }

    pub struct Adapter;

    impl Default for Adapter {
        fn default() -> Self {
            Adapter
        }
    }

    impl AlwaysOnTop for Adapter {
        fn set_topmost(&self, window_id: u64, topmost: bool) -> PowerfulToysResult<()> {
            unsafe {
                let hwnd: HWND = window_id as *mut c_void;
                let insert_after = if topmost {
                    HWND_TOPMOST
                } else {
                    HWND_NOTOPMOST
                };
                if SetWindowPos(
                    hwnd,
                    insert_after,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                ) != 0
                {
                    Ok(())
                } else {
                    Err(PowerfulToysError::Platform(
                        "SetWindowPos failed".into(),
                    ))
                }
            }
        }

        fn is_topmost(&self, window_id: u64) -> PowerfulToysResult<bool> {
            unsafe {
                let hwnd: HWND = window_id as *mut c_void;
                let style = GetWindowLongW(hwnd, GWL_EXSTYLE);
                Ok((style & WS_EX_TOPMOST) != 0)
            }
        }
    }

    impl Zones for Adapter {
        fn add_zone(&mut self, _name: String, _rect: [i32; 4]) -> PowerfulToysResult<()> {
            Err(PowerfulToysError::NotSupported(
                "zone rectangles not yet implemented".into(),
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
        fn adapter_constructs() {
            let _ = Adapter::default();
        }
    }
}

#[cfg(not(windows))]
pub use stub::Adapter;

#[cfg(windows)]
pub use windows_impl::Adapter;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adapter_is_default_constructible() {
        let _adapter = Adapter::default();
    }
}
