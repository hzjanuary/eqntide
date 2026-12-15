# Tasks

## 1. Workspace-Wide `unsafe_code = "forbid"`

- [x] 1.1 Add `[workspace.lints.rust] unsafe_code = "forbid"` to root `Cargo.toml` and `[lints] workspace = true` to `crates/eqntide/Cargo.toml`, `crates/eqntide-editor/Cargo.toml`, `crates/eqntide-bridge/Cargo.toml`, `apps/cli/Cargo.toml`, and `apps/desktop/Cargo.toml`, keeping `#![forbid(unsafe_code)]` at crate roots; verify with `cargo clippy --workspace --all-targets --locked -- -D warnings` and `python3 scripts/packaging/check_release.py`

## 2. Vendored `smithay-clipboard` Cleanup

- [x] 2.1 Replace `unsafe { file.get_mut() }` with `let mut file = &**file;` in `vendor/smithay-clipboard/src/state.rs` (`load_selection` and `send_request`) and recover from poisoned locks in `vendor/smithay-clipboard/src/file_drag.rs`; verify `cargo check --workspace --all-targets --locked` compiles cleanly and `git grep -n "unsafe" -- vendor/smithay-clipboard/src/` shows only the three remaining `Backend::from_foreign_display` / `libc::fcntl` lines
- [x] 2.2 Update `vendor/smithay-clipboard/EQNTIDE-PATCH.md` to note the removed `calloop` `get_mut()` `unsafe` calls and mutex poison recovery, and verify `cargo test -p eqntide-desktop --locked file_drop` passes

## 3. PowerPoint Win32 Timer Safety

- [x] 3.1 Add `Public Sub Auto_Close()` to cancel any non-zero `m_DeferredEditTimerId` via `KillWinTimer` and clear `m_AppEvents`, and guard the entire `DeferredDoubleClickEditTimer` `TIMERPROC` body with `On Error GoTo Cleanup` (without `On Error GoTo 0`) in `addins/powerpoint/EqnTide.bas`; rebuild `addins/powerpoint/EqnTide.ppam` via `python3 addins/powerpoint/build_ppam.py`
- [x] 3.2 Add structural regression tests in `tests/python/test_powerpoint_ribbon.py` verifying `Auto_Close` cancels `m_DeferredEditTimerId` and `DeferredDoubleClickEditTimer` never executes `On Error GoTo 0` inside the Win32 timer callback; verify with `python3 -m unittest tests/python/test_powerpoint_ribbon.py`

## 4. Verified Absolute PowerShell Path for Windows Self-Update

- [x] 4.1 Implement `resolve_verified_powershell_exe(system_root: Option<&OsStr>) -> Option<PathBuf>` in `apps/desktop/src/update/install.rs` and use it in `run_windows_nsis_install` instead of bare `Command::new("powershell.exe")`, adding unit tests for valid, missing, and relative `SystemRoot` inputs; verify with `cargo test -p eqntide-desktop --locked update::install` and `cargo xwin clippy --workspace --all-targets --locked --target x86_64-pc-windows-msvc -- -D warnings` (when `cargo-xwin` is available)

## 5. Full Pre-Commit Verification

- [x] 5.1 Run full workspace verification (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --all-targets --locked`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, `python3 -m unittest discover -s tests/python -p "test_*.py"`) and confirm zero warnings or failures
