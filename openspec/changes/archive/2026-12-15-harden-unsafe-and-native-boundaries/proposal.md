# Proposal

## Why

An audit of `unsafe` Rust code and native OS/FFI boundaries across EqnTide confirmed that all five workspace crates contain zero `unsafe` blocks in `src/`, but surfaced four concrete hardening gaps:
1. PowerPoint's Win32 `SetTimer`/`AddressOf` callback (`DeferredDoubleClickEditTimer`) lacks `Auto_Close` timer cleanup and re-enables unhandled error propagation (`On Error GoTo 0`) inside a Win32 `TIMERPROC`, risking an unrecoverable host crash if PowerPoint unloads or an error escapes the callback.
2. `#![forbid(unsafe_code)]` is only declared in each crate's `src/lib.rs` or `src/main.rs`, leaving `build.rs` and integration test targets outside compiler enforcement.
3. The vendored `vendor/smithay-clipboard` patch still retains two unnecessary upstream `unsafe { file.get_mut() }` blocks on `calloop` pipes and calls `.unwrap()` on the global `file_drag` handler mutex.
4. Windows in-app update elevation spawns bare `"powershell.exe"` via `PATH` lookup instead of resolving the verified absolute `%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe` binary.

Addressing these together closes the remaining FFI/process crash and enforcement gaps with minimal, low-risk diffs.

## What Changes

- **PowerPoint Win32 timer callback hardening (`addins/powerpoint/EqnTide.bas`, `EqnTide.ppam`):**
  - Add `Auto_Close` cleanup to cancel any pending `m_DeferredEditTimerId` via `KillWinTimer` and release the application event sink before add-in unload.
  - Wrap the entire `DeferredDoubleClickEditTimer` Win32 `TIMERPROC` body in an `On Error GoTo` guard so no VBA runtime error can unwind across `user32`.
  - Rebuild `addins/powerpoint/EqnTide.ppam` and add structural Python regression tests verifying the lifecycle and error-guard invariants.
- **Workspace-wide `unsafe_code = "forbid"` (`Cargo.toml`, member `Cargo.toml` files):**
  - Add `[workspace.lints.rust]` with `unsafe_code = "forbid"` in root `Cargo.toml` and `[lints] workspace = true` in all five workspace members while preserving `#![forbid(unsafe_code)]` at crate roots.
- **Vendored `vendor/smithay-clipboard` safety cleanup:**
  - Replace the two unnecessary `unsafe { file.get_mut() }` blocks in `vendor/smithay-clipboard/src/state.rs` with safe `&**file` borrows (matching EqnTide's existing `drop_performed` handler), leaving only the three unavoidable upstream `unsafe` sites (`Backend::from_foreign_display` and `libc::fcntl`).
  - Replace `HANDLER.lock().unwrap()` in `vendor/smithay-clipboard/src/file_drag.rs` with poison-recovering locks (`unwrap_or_else(|poisoned| poisoned.into_inner())`) so a panicked callback cannot kill the Wayland clipboard thread.
  - Update `vendor/smithay-clipboard/EQNTIDE-PATCH.md` to document the removed `unsafe` blocks and poison recovery.
- **Verified absolute PowerShell path for Windows self-update (`apps/desktop/src/update/install.rs`):**
  - Resolve `%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe` (requiring an absolute existing file) before invoking elevated `-Verb RunAs` NSIS installation, refusing bare `PATH` / CWD lookups, with unit tests covering missing/relative/valid `SystemRoot` inputs.

## Capabilities

### New Capabilities

_(None — all requirements refine existing capabilities.)_

### Modified Capabilities

- `powerpoint-macro-addin`: Require PowerPoint's deferred double-click Win32 timer to be cancelled on add-in unload (`Auto_Close`) and require the `DeferredDoubleClickEditTimer` `TIMERPROC` callback to trap all VBA runtime errors before returning to `user32`.
- `workspace-dependency-policy`: Require workspace-level `unsafe_code = "forbid"` lint inheritance across all five workspace crates (covering `build.rs` and integration tests in addition to crate roots) and require vendored `smithay-clipboard` to avoid unnecessary `calloop` `unsafe` blocks and recover from poisoned `file_drag` handler locks.
- `desktop-update-check`: Require Windows elevated NSIS self-update launch to resolve PowerShell from the verified absolute `%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe` path rather than bare `PATH` lookup.

## Impact

- **PowerPoint add-in:** `addins/powerpoint/EqnTide.bas`, rebuilt `addins/powerpoint/EqnTide.ppam`, and `tests/python/test_powerpoint_ribbon.py`.
- **Rust workspace manifests:** Root `Cargo.toml` and the five member manifests (`crates/eqntide/Cargo.toml`, `crates/eqntide-editor/Cargo.toml`, `crates/eqntide-bridge/Cargo.toml`, `apps/cli/Cargo.toml`, `apps/desktop/Cargo.toml`).
- **Vendored Wayland clipboard crate:** `vendor/smithay-clipboard/src/state.rs`, `vendor/smithay-clipboard/src/file_drag.rs`, `vendor/smithay-clipboard/EQNTIDE-PATCH.md`.
- **Desktop updater:** `apps/desktop/src/update/install.rs` and its unit tests.
- **Public APIs / Wire protocols / Dependencies:** No breaking changes; no new third-party dependencies added.
