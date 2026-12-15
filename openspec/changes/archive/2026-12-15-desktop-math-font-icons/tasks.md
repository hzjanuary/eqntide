# Tasks

## 1. Math Font SVG Generation & Asset Verification

- [x] 1.1 Create `scripts/assets/math_svg_builders.py` to build all 13 `24x24` Math sidebar icons and all 524 `40x26` Math palette icons using STIX Two Math (plus Nunito Bold for `Functions` and compact sidebar text), keeping `#?` placeholders as rounded-rect outlines and preserving clockwise/anticlockwise contour integral directions; verify `python3 -m py_compile scripts/assets/math_svg_builders.py` passes.
- [x] 1.2 Extend `scripts/assets/generate_palette_icons.py` to generate `assets/icons/sources/sidebar-math/` (13 SVGs + `manifest.json`), `assets/icons/sources/palette-math/` (524 SVGs + `manifest.json`), and `apps/desktop/src/palette/svg_sources/` (`mod.rs`, `part_*.rs`, `math_part_*.rs` exposing `source_svg` and `source_svg_math`), keeping Outline SVGs and `tabler/` untouched; verify `python3 scripts/assets/generate_palette_icons.py` and `python3 scripts/assets/generate_palette_icons.py --check` exit 0.
- [x] 1.3 Extend `tests/python/test_icons.py` to assert all 524 Math palette SVGs, 13 Math sidebar SVGs, manifests, and `--check` rejections for stale/missing Math assets; verify `python3 -m unittest discover -s tests/python -p "test_icons.py"` passes.

## 2. Settings Persistence & Settings UI Control

- [x] 2.1 Add `IconStyle` (`Math` default, `Outline`) to `apps/desktop/src/settings/mod.rs` and register `"icon_style"` in `apps/desktop/src/settings/schema.rs` (`SETTINGS_SCHEMA`), with unit tests in `apps/desktop/src/settings/tests.rs` covering defaults, round-trip persistence, and invalid/missing field fallback; verify `cargo test -p eqntide-desktop settings::tests` passes.
- [x] 2.2 Add `icon_style: IconStyle` to `App` in `apps/desktop/src/app/mod.rs`, sync it in `apply_settings`, and render the **Icon style** (`Math` / `Outline`) binary-choice card directly after **Appearance** in `apps/desktop/src/app/settings_ui.rs`; verify `cargo test -p eqntide-desktop settings::tests` passes.

## 3. Icon Cache, Palette Atlas, and Desktop UI Wiring

- [x] 3.1 Update `apps/desktop/src/palette.rs` to add `source_svg_for_style` and verify in `palette::tests` that both `Outline` and `Math` sets cover all 524 `PALETTE` entries and all 13 sidebar icons rasterize non-empty; verify `cargo test -p eqntide-desktop palette::tests` passes.
- [x] 3.2 Update `apps/desktop/src/ui/icons.rs` with `IconKey::Tabler` vs `IconKey::SidebarMath`, `sidebar_math_icon_source`, `set_sidebar_style`, and `sidebar_image` so Batch's `16px` `"arrows-left-right"` never collides with Sidebar's `20px` `"arrows-left-right"`, and wire `draw_sidebar` in `apps/desktop/src/app/shell.rs`; verify `cargo test -p eqntide-desktop svg_icon_tests` passes.
- [x] 3.3 Add `icon_style: IconStyle` to `PaletteAtlas` in `apps/desktop/src/app/mod.rs`, wire `palette_ui.rs` (`ensure_palette_sources` and `build_palette_atlas`) and `settings_ui.rs` (`ui_icons.set_sidebar_style`), and update `svg_paint_tests.rs`, `icon_benchmark.rs`, `svg_icon_tests.rs`, and `batch_settings_tests/preferences_cases.rs` to test immediate switching, bounded cache eviction, fractional-DPI painting, and persistence; verify `cargo test -p eqntide-desktop` passes.

## 4. Full Workspace Verification & Pre-Commit Gate

- [x] 4.1 Run Python and OpenSpec checks (`python3 scripts/assets/generate_palette_icons.py --check`, `python3 -m py_compile scripts/assets/generate_palette_icons.py scripts/assets/math_svg_builders.py`, `python3 -m unittest discover -s tests/python -p "test_*.py"`, and `openspec validate "desktop-math-font-icons" --strict`) and confirm all pass.
- [x] 4.2 Run all EqnTide pre-commit checks (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --all-targets --locked`, and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`) and confirm zero warnings or failures.
