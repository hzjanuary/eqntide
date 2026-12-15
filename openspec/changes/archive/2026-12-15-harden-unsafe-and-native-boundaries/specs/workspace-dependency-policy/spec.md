# Spec Delta

## ADDED Requirements

### Requirement: Workspace lints forbid unsafe code across all workspace targets
The root `Cargo.toml` SHALL declare `[workspace.lints.rust]` with `unsafe_code = "forbid"`, and all five workspace members (`eqntide`, `eqntide-editor`, `eqntide-bridge`, `eqntide-cli`, `eqntide-desktop`) SHALL inherit `[lints] workspace = true` alongside `#![forbid(unsafe_code)]` at each crate root so libraries, binaries, `build.rs` scripts, and integration tests all reject `unsafe` code at compile time.

#### Scenario: Workspace compilation enforces unsafe_code forbid beyond crate roots
- **WHEN** the workspace manifests are checked or compiled across libraries, binaries, build scripts, and integration tests
- **THEN** root `Cargo.toml` defines `[workspace.lints.rust]` with `unsafe_code = "forbid"` and every workspace member inherits `[lints] workspace = true`

### Requirement: Vendored Wayland clipboard patch avoids unnecessary unsafe blocks and tolerates lock poisoning
The vendored `vendor/smithay-clipboard` crate SHALL read and write `calloop` pipe sources via safe `&**file` borrows rather than `unsafe { file.get_mut() }`, and SHALL recover from poisoned `file_drag` handler locks instead of panicking inside the clipboard worker thread.

#### Scenario: Calloop clipboard pipe handlers use safe borrows without get_mut
- **WHEN** `vendor/smithay-clipboard/src/state.rs` handles `load_selection` and `send_request` pipe callbacks
- **THEN** both callbacks borrow the underlying `File` safely without calling `unsafe { file.get_mut() }`

#### Scenario: Poisoned file_drag handler lock does not panic the clipboard worker
- **WHEN** `vendor/smithay-clipboard/src/file_drag.rs` registers or emits a drag event after a prior handler panic poisoned the mutex
- **THEN** the lock recovers the inner state instead of panicking and terminating the Wayland clipboard thread
