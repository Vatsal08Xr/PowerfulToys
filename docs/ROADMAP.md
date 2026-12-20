# PowerfulToys — Roadmap

An open-source Rust rewrite of essential Microsoft PowerToys utilities for Windows 10/11 x64.

**Repository:** https://github.com/Vatsal08Xr/PowerfulToys

---

## Objective

Build reliable, lightweight Windows 10/11 x64 utilities using Rust. Functionality and stability take priority over minimizing file size.

The project aims to be:

- **Independent** — each utility ships, upgrades, and can fail on its own without dragging down the others.
- **Shared core** — common plumbing (settings, logging, IPC, UI shell, tray) lives in one place so it is not re-implemented eight times.
- **Testable** — all logic that does not require the Windows desktop is unit-tested on any platform, including macOS development machines.
- **Honest about platform boundaries** — Windows-only code is isolated and never silently faked on other platforms.

---

## Initial utilities

These are the target features. Priority order reflects the first milestone through later milestones.

| # | Utility | Purpose | Planned milestone |
|---|---------|---------|-------------------|
| 1 | **Powerful Run** | Application launcher and search (fast launch, fuzzy search, recently used, plugins) | Milestone 3 |
| 2 | **FancyZones** | Custom window layouts and window snapping | Milestone 5 |
| 3 | **Color Picker** | Screen color sampling and HEX/RGB output | Milestone 2 |
| 4 | **Always On Top** | Pin windows above others | Milestone 4 |
| 5 | **Text Extractor** | OCR-based screen text extraction | Milestone 7 |
| 6 | **Keyboard Manager** | Key remapping and shortcuts | Milestone 6 |
| 7 | **Image Resizer** | Batch image resizing from File Explorer | Milestone 8 |
| 8 | **PowerRename** | Advanced batch file renaming | Milestone 9 |

> Utilities are not developed simultaneously. Each has its own milestone and its own definition of done (see below).

---

## Architecture

- **Rust Cargo workspace** — one workspace root, independent crates that can be built and tested separately.
- **Shared core library** (`crates/core`) — platform-neutral logic: settings, logging, error types, IPC/message contracts, and pure helper functions. This crate must compile on macOS and Linux and must not link to Windows APIs.
- **Independent utility modules** (`crates/<utility>`, and/or `apps/<utility>`) — each utility is a separate crate with its own dependency set and CI-relevant boundaries. Utilities depend on `core`, not the reverse.
- **Windows-specific functionality isolated behind platform abstractions** — thin adapters (e.g. a `win32` crate or feature-gated modules) implement traits defined in `core`. The abstract traits are unit-testable with mock implementations; the Windows implementations are only compiled/tested on Windows.
- **Modular, maintainable architecture** — clear crate boundaries, no utility reaching into another utility's internals.
- **Avoid unnecessary dependencies** — prefer the standard library and small, well-maintained crates. Dependencies are justified per milestone and recorded in `docs/ARCHITECTURE.md`.

### Proposed crate layout

```
PowerfulToys/
├── Cargo.toml              # workspace
├── crates/
│   ├── core/               # platform-neutral shared logic (settings, logging, IPC, traits)
│   ├── win32/              # Windows-only FFI/adapters behind core traits
│   ├── app/                # shared UI/tray/process plumbing (later milestones)
│   ├── power-run/          # utility 1
│   ├── fancy-zones/        # utility 2
│   ├── color-picker/       # utility 3
│   ├── always-on-top/      # utility 4
│   ├── text-extractor/     # utility 5
│   ├── keyboard-manager/   # utility 6
│   ├── image-resizer/      # utility 7
│   └── power-rename/       # utility 8
├── apps/                   # thin executables/launchers, if a utility needs one
└── docs/                   # ROADMAP.md, ARCHITECTURE.md, adr/ ...
```

Naming note: a Cargo package may be named `core` even though the standard library has a `core` module; `extern crate core` in a member refers to the sysroot crate, so public API should avoid re-exporting it ambiguously. This was verified experimentally before committing to the layout.

---

## Development environment

- **Development machine:** macOS (Apple Silicon here).
- **Target platform:** Windows 10/11 x64.
- **Windows builds and tests must run through GitHub Actions using Windows runners.** CI is the source of truth for Windows behavior, not local macOS builds.
- **Never treat a successful macOS build as proof of Windows functionality.** A macOS build proves the platform-neutral core compiles; it says nothing about Win32 calls, window management, tray behavior, or DPI handling.

Notes:

- macOS and Linux cannot run Windows GUI code. Windows-only crates are feature-gated so the shared core still builds on macOS.
- `x86_64-pc-windows-gnu` can be installed on macOS to cross-compile and catch link/compile errors early, but a successful cross-compile is **not** proof of runtime functionality. Full verification happens on `windows-latest` runners.
- If a Windows-only dependency is introduced, identify it early and confirm it has a Windows CI target before building on top of it.

---

## Development rules

1. Work incrementally.
2. Build and test one utility at a time.
3. Do not implement all utilities simultaneously.
4. Keep the roadmap updated.
5. Commit completed milestones.
6. Never silently remove working functionality.
7. Document architectural decisions.
8. Prioritize functional implementations over mockups.
9. Identify Windows-only dependencies early.
10. Report blockers honestly.

Additional engineering standards:

- No utility is considered done until it builds, its unit tests pass, and its Windows behavior is verified on a Windows runner (or a documented blocker is recorded).
- Changes to `core` must keep it compilable on non-Windows hosts.
- Any platform-specific code lives behind `cfg(windows)` or the `win32` adapter crate, never scattered throughout utilities.

---

## Milestones

### Milestone 0 — Repository inspection and architecture proposal (current)

- Inspect the existing repository and understand its structure.
- Propose the architecture and crate layout.
- Implement the initial shared core foundation.
- Do **not** begin implementing all eight utilities.

**Definition of done:**

- [x] Repository inspected (existing files, toolchain, git state, dependency feasibility).
- [x] `docs/ROADMAP.md` created with goals, utilities, architecture, environment, rules, and milestones.
- [x] `crates/pt-core` contains real, tested shared functionality (settings/log/error/IPC seams).
- [x] Workspace builds and tests pass on macOS; `x86_64-pc-windows-gnu` cross-compiles cleanly.
- [x] GitHub Actions workflow (`windows-latest` + `macos-latest`) is in place.
- [x] Architecture decisions recorded in `docs/ARCHITECTURE.md`.

### Milestone 1 — Shared core foundation (next)

- Finalize `core` API: error type, logging, settings store seam, IPC/message types, platform traits.
- Add the Windows adapter crate skeleton with `#[cfg(windows)]` boundaries and a non-Windows stub used for compilation checks.
- Add CI: macOS build/test + Windows build/test (windows-latest, x64).
- Add cross-compile check on macOS where practical.
- Definition of done: `cargo test --workspace` green on macOS and Windows; Windows-only code compiles on Windows; docs updated.

### Milestone 2 — Color Picker

- Screen sampling, color format conversion (HEX/RGB), global hotkey, tray integration.
- Windows implementation via the platform abstraction; unit tests for color math on all platforms.

### Milestone 3 — Powerful Run

- Launcher window, search/filter, app enumeration, recent/frequency ranking, plugin seam.

### Milestone 4 — Always On Top

- Window pinning/unpinning, per-window state persistence, hotkey handling.

### Milestone 5 — FancyZones

- Zone layouts editor, window snapping/dragging integration, zone persistence.

### Milestone 6 — Keyboard Manager

- Key remap table, shortcut handling, conflict detection, persistence.

### Milestone 7 — Text Extractor

- Screen capture region, OCR integration, text output/clipboard.

### Milestone 8 — Image Resizer

- File Explorer integration, batch resize presets/custom dimensions, output handling.

### Milestone 9 — PowerRename

- Rename preview/diff, regex and wildcard rules, undo, Explorer integration.

---

## Definition of done (per utility)

1. Functional implementation (not a mockup) for the stated scope.
2. Unit tests for pure logic; Windows integration verified on a Windows runner or a documented blocker.
3. Settings/persistence behavior defined and implemented.
4. Builds in release profile for x64 Windows.
5. Roadmap milestone checkboxes updated; commit made.

---

## Blockers and risks

- **Windows-only APIs** (Win32 window management, screen capture, OCR, Explorer integration) cannot be compiled/run on macOS. Mitigation: isolate behind `win32`, use CI Windows runners for every milestone, cross-compile early for compile errors only.
- **Cross-compilation** with `x86_64-pc-windows-gnu` is possible on macOS but is not a substitute for Windows runtime testing. Linking/CRT differences vs. MSVC must be noted; CI uses MSVC/standard Windows toolchain.
- **OCR dependency** for Text Extractor: licensing/size tradeoffs to be evaluated when Milestone 7 starts; not needed for the foundation.
- **Dependency pinning** for reproducible Windows builds; keep `Cargo.lock` committed.

---

## Next recommended milestone

Milestone 1 — Shared core foundation: finalize the `core` API, add the Windows adapter skeleton, and wire GitHub Actions with a Windows runner so every subsequent milestone is verified on the real target platform.