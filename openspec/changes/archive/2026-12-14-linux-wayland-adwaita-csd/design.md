# Design

## Context

See `proposal.md` (Why) for motivation.

Currently:
- `apps/desktop/Cargo.toml` declares `winit = { version = "0.30", default-features = false }` alongside `eframe` and `egui-winit` with `default-features = false` and `"wayland"`, leaving `winit`'s `wayland-csd-adwaita*` features disabled.
- `winit 0.30.13` exposes three Adwaita CSD feature flags:
  - `wayland-csd-adwaita` -> `sctk-adwaita/ab_glyph` (pulls unmaintained `ab_glyph` + `ttf-parser`, forbidden by `workspace-dependency-policy` and `deny.toml`).
  - `wayland-csd-adwaita-crossfont` -> `sctk-adwaita/crossfont` (renders title text using system Fontconfig + FreeType; avoids `ab_glyph` and `ttf-parser`).
  - `wayland-csd-adwaita-notitle` -> `sctk-adwaita` without title text rendering.
- `apps/desktop/src/app/settings_ui.rs` calls `ctx.set_theme(self.persisted.theme.to_egui())` on startup and `ui.ctx().set_theme(choice)` on Settings clicks, while neither `apps/desktop/src/wgpu_runner/` nor `apps/desktop/src/bootstrap.rs` forwards the selected `ThemeMode` to `winit::window::Window::set_theme(...)` / `egui::ViewportCommand::SetTheme`.

## Goals / Non-Goals

**Goals:**
- Render full titled Adwaita client-side decorations on Wayland compositors without server-side decorations (GNOME/Mutter on Ubuntu, Fedora Workstation, etc.) without pulling `ab_glyph` or `ttf-parser`.
- Keep KDE Plasma (KWin SSD Breeze) and Windows native decorations unchanged.
- Synchronize the native window frame theme (`Light` / `Dark` / `System`) with the user's persisted `ThemeMode` on startup and whenever changed in **Settings**, across both the custom `wgpu_runner` loop and `eframe` fallback runner.
- Ensure CI workflows, `.deb`/`.rpm` packaging, `cargo-deny`, and `scripts/checks/check_workspace.py` all pass cleanly.

**Non-Goals:**
- Replacing native OS title bars with a custom egui-drawn title bar on KDE or Windows.
- Forcing `WINIT_UNIX_BACKEND=x11` (XWayland), which degrades fractional scaling and native Wayland IME.
- Introducing any unmaintained or non-permissive dependency (strictly validated by `cargo deny`).

## Decisions

### 1. Enable `winit`'s `wayland-csd-adwaita-crossfont` under Linux target dependencies
Under `[target.'cfg(target_os = "linux")'.dependencies]` in `apps/desktop/Cargo.toml`, add:
```toml
winit = { version = "0.30", default-features = false, features = ["wayland-csd-adwaita-crossfont"] }
```
- **Why**:
  - Activates `sctk-adwaita` + `crossfont` ONLY on Linux targets (zero impact on Windows/macOS dependency graphs).
  - Draws proper GNOME Adwaita CSD (title text `"EqnTide — Equation Editor"`, rounded corners, shadow, Light/Dark styling, Adwaita buttons) when the Wayland compositor does not advertise `xdg-decoration`, and stays completely inactive when SSD is provided (KDE KWin).
  - Avoids `ab_glyph` and `ttf-parser` so `workspace-dependency-policy` remains satisfied.
- **Verification fallback**: During implementation, verify `cargo deny --all-features --workspace --locked check advisories licenses bans sources` and `python3 scripts/checks/check_workspace.py` immediately after updating `Cargo.toml`/`Cargo.lock`. If `crossfont` introduces any unexpected advisory/ban failure, halt and surface it before shipping.

### 2. Declare Fontconfig & FreeType Build and Runtime Dependencies
- Add `libfontconfig1-dev` and `libfreetype-dev` to the Linux `apt-get install` lines in `.github/workflows/ci.yml` and `.github/workflows/build-native.yml` so `crossfont`'s `pkg-config` probes succeed reliably on every Linux CI runner.
- Add `libfontconfig1, libfreetype6` to the `.deb` `Depends:` line in `scripts/packaging/package_native.py`. (RPM already runs automatic ELF SONAME dependency generation for linked shared libraries.)

### 3. Synchronize Native Window Frame Theme (`Light` / `Dark` / `System`)
- Map `ThemeMode` to `Option<winit::window::Theme>` / `egui::SystemTheme`:
  - `ThemeMode::System` -> `None` / `egui::SystemTheme::SystemDefault`
  - `ThemeMode::Light` -> `Some(winit::window::Theme::Light)` / `egui::SystemTheme::Light`
  - `ThemeMode::Dark` -> `Some(winit::window::Theme::Dark)` / `egui::SystemTheme::Dark`
- Emit `egui::ViewportCommand::SetTheme(...)` (or call `window.set_theme(...)` directly in `wgpu_runner`) on initial `apply_settings` and whenever the user clicks **Light** or **Dark** in `draw_settings_tab`.
- Verify `wgpu_runner` handles `ViewportCommand::SetTheme` (via `egui_winit::process_viewport_commands` or explicit dispatch to `window.set_theme(...)`) so both the custom wgpu/winit runner and `eframe` software/glow fallback stay in sync—and avoid redundant `set_theme` calls when idle!
- **Why**: Ensures GNOME Adwaita CSD and Windows title bars visually match the app's Light/Dark setting immediately without waiting for a restart.

## Risks / Trade-offs

- **[Risk] `crossfont` or `sctk-adwaita` transitive crate triggers a `cargo-deny` advisory or license check**: -> **Mitigation**: Run `cargo deny --all-features --workspace --locked check advisories licenses bans sources` as Task 1.1 right after updating `Cargo.lock`, before touching anything else.
- **[Risk] Calling `window.set_theme` repeatedly on every frame could trigger unnecessary redraws or Wayland CSD repaints during idle**: -> **Mitigation**: Only emit `SetTheme` when `ThemeMode` changes (initial `apply_settings` and explicit Settings click), preserving idle zero-redraw invariance.
- **[Risk] Minimal Linux container/VM without `fontconfig` or `freetype` installed**: -> **Mitigation**: Declare `libfontconfig1, libfreetype6` in `.deb` `Depends` and rely on RPM ELF auto-requires (both libraries are universally present on desktop Linux distributions including Ubuntu and Fedora).

## Migration Plan

1. Add Linux-only `winit` feature `wayland-csd-adwaita-crossfont` in `apps/desktop/Cargo.toml`, update `Cargo.lock`, and immediately verify `cargo deny` and `check_workspace.py`.
2. Add `libfontconfig1-dev libfreetype-dev` to `.github/workflows/ci.yml` and `.github/workflows/build-native.yml`, and `libfontconfig1, libfreetype6` to `.deb` `Depends` in `scripts/packaging/package_native.py`.
3. Wire `ThemeMode` -> native window frame theme synchronization on startup and Settings toggles across `settings_ui.rs` and `wgpu_runner`.
4. Add unit/packaging tests and run full pre-commit and release validation gates.

## Open Questions

None — all design decisions are confirmed.
