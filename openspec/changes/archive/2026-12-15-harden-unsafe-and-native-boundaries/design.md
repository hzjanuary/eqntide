# Design

## Context

See `proposal.md` (Why) for the audit motivation. Currently:

- All five Rust workspace crates declare `#![forbid(unsafe_code)]` in `src/lib.rs` or `src/main.rs`, but root `Cargo.toml` has no `[workspace.lints.rust]` table, so `build.rs` scripts and integration tests (`*/tests/*.rs`) are not covered.
- `vendor/smithay-clipboard` (excluded from the workspace, patched via `[patch.crates-io]`) holds the only five Rust `unsafe` sites in the repository. Two of them (`src/state.rs:210, 273`) call `unsafe { file.get_mut() }` on `calloop::generic::NoIoDrop<fs::File>`, even though `&fs::File` implements both `std::io::Read` and `std::io::Write` safely (as already used in EqnTide's `drop_performed` handler at `src/state.rs:497`). Meanwhile `src/file_drag.rs` calls `.unwrap()` on `HANDLER.lock()`.
- `addins/powerpoint/EqnTide.bas` uses Win32 `SetTimer` / `KillTimer` with `AddressOf DeferredDoubleClickEditTimer` because PowerPoint lacks Word's `Application.OnTime`. `DeferredDoubleClickEditTimer` currently resets `On Error GoTo 0` before calling `EditEquationMacro`, and there is no `Auto_Close` hook to cancel `m_DeferredEditTimerId`.
- `apps/desktop/src/update/install.rs` spawns bare `Command::new("powershell.exe")` for `-Verb RunAs` NSIS elevation rather than resolving an absolute system binary from `SystemRoot`.

## Goals / Non-Goals

**Goals:**
- Prevent PowerPoint process crashes from dangling Win32 timers or unhandled VBA errors crossing the `TIMERPROC` boundary.
- Enforce `unsafe_code = "forbid"` across every Rust compilation unit in the five-crate workspace (including `build.rs` and integration tests).
- Remove unnecessary `unsafe` blocks and mutex-poison panics in `vendor/smithay-clipboard` without adding dependencies or breaking upstream compatibility.
- Eliminate `PATH`/CWD binary hijacking risk when launching Windows PowerShell for elevated NSIS self-updates.

**Non-Goals:**
- Replacing Win32 `SetTimer` in PowerPoint VBA (PowerPoint has no built-in VBA async timer API equivalent to Word's `Application.OnTime`).
- Removing the remaining three unavoidable `unsafe` sites in `vendor/smithay-clipboard` (`Backend::from_foreign_display` required by `egui-winit`, and `libc::fcntl` where replacing `libc` with `rustix` would add a dependency and diverge further from upstream `smithay-clipboard 0.7.3`).
- Modifying Linux `pkexec` or `bash` invocation behavior beyond existing update specs.

## Decisions

### 1. PowerPoint Win32 Timer Lifecycle & Error Containment
- **Decision:** Add `Public Sub Auto_Close()` in `addins/powerpoint/EqnTide.bas` that kills any non-zero `m_DeferredEditTimerId` via `KillWinTimer 0, m_DeferredEditTimerId`, resets it to `0`, and clears `m_AppEvents`. Inside `DeferredDoubleClickEditTimer`, keep `On Error Resume Next` around `KillWinTimer`, then switch directly to `On Error GoTo Cleanup` (never `On Error GoTo 0`) before calling `EditEquationMacro`.
- **Rationale:** Any unhandled VBA error unwinding into `user32.dll` terminates PowerPoint immediately, and an uncancelled timer firing after add-in unload jumps to a freed VBA thunk. Never restoring `On Error GoTo 0` inside the `TIMERPROC` guarantees errors cannot escape to native code.
- **Alternative considered:** Relying solely on `EditInNativeDesktop`'s internal error handler. Rejected because an error in `EditEquationMacro`, module initialization, or before `EditInNativeDesktop` sets its handler would still crash PowerPoint.

### 2. Workspace-Wide `unsafe_code = "forbid"`
- **Decision:** Declare `[workspace.lints.rust] unsafe_code = "forbid"` in root `Cargo.toml` and add `[lints] workspace = true` in all five workspace member `Cargo.toml` manifests while keeping `#![forbid(unsafe_code)]` at the five crate roots.
- **Rationale:** Workspace lints apply automatically to `lib`, `bin`, `build.rs`, `tests/*.rs`, `examples`, and `benches` in every member crate without duplicating attributes across every test file. Keeping `#![forbid(unsafe_code)]` at crate roots preserves existing repository conventions and explicit self-documentation.
- **Alternative considered:** Manually adding `#![forbid(unsafe_code)]` to each `build.rs` and `tests/*.rs`. Rejected because new integration test files could easily omit it.

### 3. Minimal Safe Cleanup in `vendor/smithay-clipboard`
- **Decision:** Replace `let file = unsafe { file.get_mut() };` at `src/state.rs:210` and `src/state.rs:273` with `let mut file = &**file;`, and replace `HANDLER.lock().unwrap()` in `src/file_drag.rs` with `HANDLER.lock().unwrap_or_else(|poisoned| poisoned.into_inner())`. Document both in `EQNTIDE-PATCH.md`.
- **Rationale:** `ReadPipe` and `WritePipe` both yield `&mut calloop::generic::NoIoDrop<fs::File>`, which derefs to `&fs::File` implementing both `io::Read` and `io::Write`. The change is 2 lines, adds zero dependencies, and removes 40% of in-repo `unsafe` blocks. Poison recovery prevents a panicking UI handler from permanently terminating the Wayland clipboard thread.
- **Alternative considered:** Replacing `libc::fcntl` with `rustix::fs::fcntl_getfl`/`fcntl_setfl`. Rejected because it introduces a new dependency into the vendored crate's `Cargo.toml`/`Cargo.lock` while only shifting the same syscall `unsafe` into `rustix`.

### 4. Verified Absolute PowerShell Path for Windows Self-Update
- **Decision:** Add a platform-independent helper `resolve_verified_powershell_exe(system_root: Option<&OsStr>) -> Option<PathBuf>` in `apps/desktop/src/update/install.rs` (matching `resolve_verified_reg_exe` in `crates/eqntide-bridge/src/server/capabilities.rs`) that checks `system_root` is absolute and `<system_root>\System32\WindowsPowerShell\v1.0\powershell.exe` is an existing file. Use it in `run_windows_nsis_install` with `std::env::var_os("SystemRoot").or_else(|| std::env::var_os("SYSTEMROOT"))`, returning a descriptive error instead of falling back to bare `"powershell.exe"`.
- **Rationale:** `run_windows_nsis_install` launches an elevated UAC (`-Verb RunAs`) installer; searching `PATH` or the current working directory risks binary planting. Making the helper OS-agnostic allows deterministic unit testing on both Linux and Windows with `tempfile::tempdir()`.
- **Alternative considered:** Falling back to `Command::new("powershell.exe")` when `SystemRoot` is unset. Rejected because fallback defeats the `PATH`/CWD hijacking guarantee and Windows always sets `SystemRoot` in normal desktop sessions.

## Risks / Trade-offs

- [PowerPoint `Auto_Close` may not fire on abnormal termination] -> Acceptable because abnormal process termination already destroys all process timers in `user32`; `Auto_Close` specifically protects normal add-in unload / disable / clean close windows.
- [Rebuilt `addins/powerpoint/EqnTide.ppam` binary diff] -> Mitigated by running `python3 addins/powerpoint/build_ppam.py` and verifying with `tests/python/test_powerpoint_ribbon.py`.
- [Windows machines with non-standard PowerShell installation lacking Windows PowerShell 5.1] -> Windows 10/11 ship `WindowsPowerShell\v1.0\powershell.exe` as a core OS component; if absent, `Update & Restart` fails cleanly inline and preserves the browser **Open release** fallback.
- [Extra two-line diff against upstream `smithay-clipboard 0.7.3`] -> Minimal, isolated in `state.rs` and `file_drag.rs`, and documented in `EQNTIDE-PATCH.md` so the patch can still be dropped cleanly once upstream windowing supports Wayland file drops with pointer coordinates.
