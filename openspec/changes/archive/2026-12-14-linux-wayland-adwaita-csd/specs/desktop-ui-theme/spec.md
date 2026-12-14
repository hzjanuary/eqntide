# Spec Delta

## ADDED Requirements

### Requirement: Titled Adwaita client-side decorations on GNOME Wayland
On Linux Wayland compositors that do not provide server-side window decorations (such as GNOME Mutter), the desktop application SHALL render titled Adwaita client-side decorations via `winit`'s `wayland-csd-adwaita-crossfont` backend without introducing unmaintained `ab_glyph` or `ttf-parser` crates, while preserving native server-side decorations on KDE Plasma and Windows.

#### Scenario: GNOME Wayland renders titled Adwaita window frame instead of FallbackFrame
- **WHEN** `eqntide-desktop` runs on a Linux Wayland session whose compositor declines `xdg-decoration` (such as Ubuntu GNOME)
- **THEN** the window frame renders Adwaita client-side decorations displaying the window title (`EqnTide — Equation Editor`) and standard Adwaita controls rather than `winit`'s untitled fallback bar

#### Scenario: Wayland CSD dependency choice preserves workspace dependency policy
- **WHEN** `cargo deny --all-features --workspace --locked check advisories licenses bans sources` and `python3 scripts/checks/check_workspace.py` run after enabling `wayland-csd-adwaita-crossfont`
- **THEN** both checks pass with zero errors and neither `ab_glyph` nor `ttf-parser` appears in the workspace dependency graph

### Requirement: Native window frame theme synchronizes with appearance preference
The desktop application SHALL synchronize the persisted `ThemeMode` (`System`, `Light`, or `Dark`) to the native window frame theme on startup and whenever the user switches **Light** or **Dark** in **Settings**, without emitting redundant theme updates during idle rendering.

#### Scenario: Switching Light and Dark in Settings updates native window frame theme
- **WHEN** the user switches **Appearance** in **Settings** between **Light** and **Dark** (or launches with a saved Light/Dark preference)
- **THEN** the desktop application updates both the `egui` theme and the native window frame theme (`SystemDefault`, `Light`, or `Dark`) so Wayland Adwaita CSD and Windows title bars match the selected mode
