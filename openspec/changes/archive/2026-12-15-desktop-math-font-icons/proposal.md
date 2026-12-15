# Proposal

## Why

The desktop equation editor's sidebar category buttons and palette tiles currently render exclusively with geometric Tabler-style outline strokes. Adding a font-derived **Math** icon style (using bundled STIX Two Math for mathematical symbols and Nunito Bold for function names and compact labels) as the new default—while retaining **Outline** as a Settings toggle—delivers authentic mathematical typography that remains legible at small DIP scales.

## What Changes

- Add a persisted `icon_style` setting (`Math` default, `Outline` option) in desktop application settings and expose an **Icon style** binary-choice card in the **Settings** tab immediately below **Appearance**.
- Generate static SVG icon sets for `Math` mode using STIX Two Math and Nunito Bold: 13 category icons (`24x24`) for the left sidebar and 524 palette icons (`40x26`) matching the canonical catalog, while preserving existing Tabler `Outline` SVGs untouched.
- Wire `IconCache`, `PaletteAtlas`, sidebar rendering, palette ribbon rendering, and Settings Keyboard Shortcuts previews to render and hot-swap artwork according to `icon_style`, while keeping UI chrome icons (Settings, About, Batch DOCX, Back, checkboxes, folders, and Batch's convert icon) on Tabler.
- Extend `scripts/assets/generate_palette_icons.py` and Python/Rust test suites to validate both `Math` and `Outline` SVG sets deterministically.

## Capabilities

### New Capabilities
- None.

### Modified Capabilities
- `desktop-palette-navigation`: Sidebar category buttons, top palette tiles, Keyboard Shortcuts palette previews, and icon asset verification support selectable `Math` (default, STIX Two Math + Nunito Bold) and `Outline` (Tabler) SVG icon sets.
- `desktop-settings-persistence`: Desktop settings persist, validate, and expose `icon_style` (`"math"` default or `"outline"`) in **Settings**.

## Impact

- `apps/desktop/src/settings/` (`mod.rs`, `schema.rs`, `tests.rs`)
- `apps/desktop/src/app/` (`mod.rs`, `settings_ui.rs`, `shell.rs`, `palette_ui.rs`, and desktop UI/icon tests)
- `apps/desktop/src/ui/icons.rs`, `apps/desktop/src/palette.rs`, and `apps/desktop/src/palette/svg_sources/`
- `assets/icons/sources/sidebar-math/`, `assets/icons/sources/palette-math/`
- `scripts/assets/generate_palette_icons.py`, `scripts/assets/math_svg_builders.py`, and `tests/python/test_icons.py`
