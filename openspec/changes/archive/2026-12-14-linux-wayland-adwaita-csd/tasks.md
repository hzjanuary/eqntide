# Tasks

## 1. Enable Linux Wayland Adwaita CSD (`crossfont`) and Dependency Alignment

- [x] 1.1 Add `winit = { version = "0.30", default-features = false, features = ["wayland-csd-adwaita-crossfont"] }` under `[target.'cfg(target_os = "linux")'.dependencies]` in `apps/desktop/Cargo.toml`, update `Cargo.lock`, and immediately verify `cargo deny --all-features --workspace --locked check advisories licenses bans sources`, `python3 scripts/checks/check_workspace.py`, and that `ab_glyph`/`ttf-parser` remain absent from `Cargo.lock`
- [x] 1.2 Add `libfontconfig1-dev` and `libfreetype-dev` to Linux `apt-get install` steps in `.github/workflows/ci.yml` and `.github/workflows/build-native.yml`, and add `libfontconfig1, libfreetype6` to `.deb` `Depends` in `scripts/packaging/package_native.py`; add/update packaging assertions in `tests/python/test_native_integration.py` and verify via `python3 -m unittest discover -s tests/python -p "test_*.py"`

## 2. Synchronize Native Window Frame Theme with `ThemeMode`

- [x] 2.1 Map `ThemeMode` (`System`, `Light`, `Dark`) to `egui::SystemTheme` / `Option<winit::window::Theme>` and emit `ViewportCommand::SetTheme` on startup `apply_settings` and on **Settings -> Appearance** changes in `apps/desktop/src/app/settings_ui.rs`, ensuring `apps/desktop/src/wgpu_runner/` dispatches `SetTheme` to `window.set_theme(...)` without redundant calls while idle; add unit tests verifying theme command emission and idle invariance via `cargo test -p eqntide-desktop`

## 3. Workspace Pre-Commit Verification

- [x] 3.1 Run full verification suite (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --all-targets --locked`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, `cargo deny --all-features --workspace --locked check advisories licenses bans sources`, `python3 scripts/checks/check_workspace.py`, and `python3 -m unittest discover -s tests/python -p "test_*.py"`) and confirm zero warnings or failures
