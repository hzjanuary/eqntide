# Proposal

## Why

On GNOME Wayland (such as Ubuntu 26.04.1), Mutter does not support server-side window decorations (`xdg-decoration`), and `eqntide-desktop` disables `winit` default features (`default-features = false`), causing `winit` to render its bare `FallbackFrame`—a flat grey bar with no title text, no rounded corners or shadow, and crude square buttons. Enabling `winit`'s `wayland-csd-adwaita-crossfont` feature (which uses system Fontconfig/FreeType without pulling unmaintained `ab_glyph`/`ttf-parser`) and syncing the active Light/Dark theme to the native window frame gives GNOME Wayland users a proper Adwaita title bar while keeping KDE Plasma SSD and Windows DWM behavior intact.

## What Changes

- Enable `winit` feature `wayland-csd-adwaita-crossfont` on Linux targets in `apps/desktop/Cargo.toml` so Wayland compositors without server-side decorations (GNOME/Mutter) render full Adwaita client-side decorations with the `"EqnTide — Equation Editor"` title text, rounded corners, drop shadow, and Adwaita window controls without reintroducing unmaintained `ab_glyph` or `ttf-parser`.
- Add `libfontconfig1-dev` and `libfreetype-dev` to the Linux CI build dependencies in `.github/workflows/ci.yml` and `.github/workflows/build-native.yml`, and declare `libfontconfig1` and `libfreetype6` in `.deb` `Depends` in `scripts/packaging/package_native.py` (RPM auto-generates ELF SONAME requirements).
- Synchronize the user's selected `ThemeMode` (`System`, `Light`, `Dark`) from `Settings` to the native window theme (`winit::window::Window::set_theme` / `ViewportCommand::SetTheme`) on startup and whenever the user switches appearance in **Settings**, so GNOME Adwaita CSD and Windows title bars match the selected Light/Dark theme.
- Keep KDE Plasma (SSD Breeze) and Windows native decorations unchanged in decoration style, and verify `cargo-deny` dependency policy compliance across all targets.

## Capabilities

### New Capabilities

### Modified Capabilities

- `desktop-ui-theme`: Require Linux Wayland compositors without server-side decorations (such as GNOME/Mutter) to render titled Adwaita client-side decorations without unmaintained font crates, and require native window frame theme synchronization with the persisted Light/Dark/System appearance preference.

## Impact

- `apps/desktop/Cargo.toml` and `Cargo.lock`: Enable Linux-only `winit` feature `wayland-csd-adwaita-crossfont` (validated via `cargo deny`).
- `apps/desktop/src/app/settings_ui.rs`, `apps/desktop/src/wgpu_runner/`, and `apps/desktop/src/bootstrap.rs`: Propagate `ThemeMode` to the native window theme on startup and theme changes across both wgpu/winit and software/eframe runners.
- `.github/workflows/ci.yml`, `.github/workflows/build-native.yml`, and `scripts/packaging/package_native.py`: Declare Fontconfig/FreeType build and `.deb` runtime dependencies.
- `tests/python/test_native_integration.py` and `apps/desktop/src/` tests: Verify feature wiring, `.deb` dependency metadata, and window-theme synchronization.
