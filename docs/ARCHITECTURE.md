# PowerfulToys — Architecture & Design Decisions

This document records architectural decisions for PowerfulToys. It is updated as new crates, dependencies, and platform boundaries are introduced.

---

## Workspace Structure

The project is structured as a **Cargo workspace**:

```
PowerfulToys/
├── Cargo.toml               # Workspace root (defines members, release profile: LTO, opt-level=2)
├── crates/
│   ├── pt-core/             # Shared, platform-neutral logic (settings, logging, IPC contracts, platform traits)
│   └── win32/               # Windows-only FFI implementations behind pt_core traits
├── docs/
│   ├── ROADMAP.md           # Project goals, utility inventory, definitions of done, milestones
│   └── ARCHITECTURE.md      # This document
└── .github/workflows/       # CI workflows (Windows + macOS verification)
```

### Crate Naming Strategy

- `pt-core` (package name `pt_core`): Named `pt-core` instead of `core` because Rust standard library's `core` module can collide with `use core::...` imports in dependent crates. `pt-core` cleanly isolates shared types.
- `win32`: Thin adapter layer that maps Win32 API calls into `pt_core::platform` trait implementations.

---

## Core Abstractions (`crates/pt-core`)

The shared core crate contains **only platform-neutral logic**. It must compile and pass tests on any host platform (macOS, Linux, Windows).

### 1. Error Handling (`pt_core::error`)

- Centralized `PowerfulToysError` enum covering failure categories:
  - `Io(std::io::Error)` — filesystem and IPC I/O.
  - `Parse(String)` — JSON / configuration parsing errors.
  - `Platform(String)` — Win32 OS errors.
  - `NotSupported(String)` — features unavailable on the host OS / build.
  - `Config(String)` — malformed settings.
  - `NotFound(String)` — missing handles, keys, or targets.
  - `InvalidState(String)` — lifecycle/precondition violations.
  - `Canceled` — user- or system-initiated cancellation.
- `PowerfulToysResult<T>` alias used across all crates.
- Platform code converts raw OS errors into `PowerfulToysError::Platform` or `PowerfulToysError::Io` rather than leaking Win32 error types.

### 2. Logging Seam (`pt_core::log`)

- Trait-based `Log` interface for sink abstraction (`StdoutLog` default, file/event-log ready).
- Standard level hierarchy (`Off`, `Error`, `Warn`, `Info`, `Debug`, `Trace`).
- `LOGGER` static with thread-safe `Mutex` storage. Log dispatch releases the lock before invoking the sink so custom loggers cannot cause deadlocks.
- Macros: `error!`, `warn!`, `info!`, `debug!`, `trace!`.
- Controlled via `POWERFUL_TOYS_LOG` environment variable at runtime.

### 3. Settings Storage (`pt_core::settings`)

- Keyed JSON blob store (`SettingsStore`).
- `Settings` trait abstracts persistence:
  - `MemorySettings` — in-memory store for unit tests and non-Windows runs.
  - `JsonFileSettings` — pretty-printed JSON file storage with atomic directory creation and dirty-flag flushing on drop.
- Utilities never touch the filesystem directly for configuration; they rely on `Settings`.

### 4. Component IPC Contracts (`pt_core::ipc`)

- Strongly-typed `Message` and `Reply` enums serialized via `serde_json`.
- `MessageBus` trait defines send/receive interface for inter-process communication between utilities and a host shell.

### 5. Platform Trait Seams (`pt_core::platform`)

- Platform capabilities declared as Rust traits:
  - `AlwaysOnTop` — topmost window management.
  - `Zones` — window snapping zone grids.
- Built-in stub implementations `impl Trait for ()` return `PowerfulToysError::NotSupported` on non-Windows platforms.

---

## Windows Isolation Strategy (`crates/win32`)

- Win32 calls are isolated inside `crates/win32`.
- On non-Windows platforms (`cfg(not(windows))`), `win32` compiles a non-functional `stub::Adapter` that implements `pt_core::platform` traits and returns `NotSupported`.
- On Windows (`cfg(windows)`), `win32` implements traits using direct raw Win32 FFI declarations (`unsafe extern "system"`).
- **No external Windows SDK crate dependency** is required for core Win32 functions, minimizing build size and avoiding SDK version mismatches across Rust toolchains.

---

## Multi-Platform & CI Verification

1. **Development Environment:** Primary development occurs on macOS.
2. **Cross-Compilation:** The `x86_64-pc-windows-gnu` target is used locally on macOS to verify that Windows-specific code (`cfg(windows)`) compiles cleanly.
3. **Target Truth:** Full runtime correctness and UI/Win32 behavior are verified exclusively on Windows runners via GitHub Actions (`windows-latest`). Successful macOS builds are never treated as proof of Windows functionality.

---

## Dependency Rationale

| Dependency | Purpose | Justification |
|------------|---------|---------------|
| `serde` (1.0) | Serialization framework | Industry standard, zero allocation overhead for static contracts |
| `serde_json` (1.0) | Settings & IPC payload encoding | Human-readable, stable, works everywhere |

*No GUI frameworks, OS SDK wrappers, or large third-party crates have been added in Milestone 0.*
