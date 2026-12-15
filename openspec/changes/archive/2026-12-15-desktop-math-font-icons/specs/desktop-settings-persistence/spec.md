# Spec Delta

## MODIFIED Requirements

### Requirement: Persisted user settings scope and validation
The desktop application SHALL persist and restore editor, appearance, icon style, background, palette, shortcut, and batch preferences, safely clamp finite out-of-range numbers or default invalid/unknown discrete choices and wrong-type fields independently per field, and drop unknown or legacy keys such as canvas preset and palette history keys.

#### Scenario: Persisted preferences retain their complete scope and numeric constraints
- **WHEN** the desktop application saves, migrates, or restores user preferences, including legacy, missing, invalid, wrong-type, or non-finite values
- **THEN** the desktop application SHALL persist and restore canvas zoom (clamped to `1.5..=4.0` and snapped to `0.01` / `1%` increments), LaTeX source font size (`latex_font_pt`, clamped to `8.0..=32.0`, snapped to `0.5 pt` increments, and defaulting to `13.0` when omitted, wrong-type, or non-finite), appearance theme, icon style (`icon_style`, defaulting to `math` when omitted, wrong-type, or unknown), custom app background settings (`background_mode`, `background_image`, `background_opacity`, `canvas_opacity`, `background_accent_enabled`, `background_accent`), startup focus target, active region underline (`caret_underline`), font size, batch font size (`batch_font_pt`), equation output target, active palette category, sidebar label visibility (`sidebar_collapsed`, default `false`), customized palette shortcut overrides (`palette_shortcuts`), batch conversion target, batch overwrite option, and error report directory (`error_report_dir`), clamping finite numeric values or defaulting invalid/out-of-choice fields independently per field while dropping unknown or legacy keys (`recent_palette`, `canvas_light`, `canvas_dark`)

#### Scenario: Valid persisted settings restore on launch
- **WHEN** the preferences file contains valid values for zoom, LaTeX source font size, theme, icon style, custom app background settings, startup focus target, active region underline, font size, batch font size, output target, category, sidebar label visibility, palette shortcut overrides, batch target, batch overwrite, and error report directory
- **THEN** the desktop application launches with those values applied

#### Scenario: Corrupt or out-of-range preferences fall back without failing
- **WHEN** the preferences file is missing, contains invalid JSON, or contains out-of-range or off-step numbers, wrong-type values, or unknown identifiers
- **THEN** the application starts normally with safe clamped/snapped or default values (`zoom` snapped to `1%` increments, `font_pt` snapped to `0.5 pt` increments, and `latex_font_pt` clamped to `8.0..=32.0` snapped to `0.5 pt` increments or defaulting to `13.0` when non-finite/omitted/wrong-type) without reporting a startup crash

#### Scenario: Empty Recent category does not trap startup
- **WHEN** the saved category is the removed `Recent` identifier, with any stored history
- **THEN** the application starts on the default populated Fractions category and preserves other valid preferences

#### Scenario: Per-mode canvas color presets persist and sanitize
- **WHEN** an older preferences file contains legacy `canvas_light` or `canvas_dark` keys
- **THEN** the application drops those legacy keys without failing and uses `Ayu light` in Light mode and `Ayu dark` in Dark mode while preserving all other preferences

#### Scenario: Startup focus target defaults safely when missing or invalid
- **WHEN** the preferences file omits `startup_focus` or stores an unrecognized value
- **THEN** the application safely defaults `startup_focus` to `Equation canvas`

#### Scenario: Background opacity clamps and defaults safely
- **WHEN** `background_opacity` is non-finite, wrong-type, or out of range
- **THEN** finite out-of-range `background_opacity` clamps safely into the valid range (`0.38..=1.00`, snapped to `0.01` / `1%` increments) and non-finite or wrong-type values default to a readable default

#### Scenario: Canvas opacity defaults to 100% and clamps safely
- **WHEN** `canvas_opacity` is omitted from an existing settings file, non-finite, wrong-type, or out of range
- **THEN** `canvas_opacity` defaults to `1.0` (`100%`) when omitted, non-finite, or wrong-type and clamps safely into `0.38..=1.00` (snapped to `0.01` / `1%` increments) when finite and out of range

#### Scenario: Legacy settings without background mode migrate seamlessly
- **WHEN** an existing settings file specifies a valid `background_image` without `background_mode`
- **THEN** the desktop application defaults `background_mode` to `image` when `background_image` is present and `solid` when `background_image` is absent, and defaults `background_accent_enabled` to `true`

#### Scenario: Switching to solid mode preserves saved background image and accent seed
- **WHEN** the user switches `background_mode` from `image` to `solid`
- **THEN** `background_mode` persists as `solid`, `background_image`, `background_accent`, `background_opacity`, and `canvas_opacity` remain saved in the active versioned settings file, and the managed PNG file remains on disk for instant re-enabling

#### Scenario: Customized and cleared palette shortcuts persist and sanitize safely
- **WHEN** a settings file omits `palette_shortcuts`, clears a default shortcut explicitly (for example setting `\frac{#?}{#?}` to `null`), or contains unknown palette sources, invalid chords, system-reserved chords, wrong-type entries, or duplicate shortcut chords
- **THEN** missing `palette_shortcuts` falls back to the default shortcut set, explicit `null` overrides keep cleared default shortcuts unassigned across restarts, and invalid, wrong-type, system-reserved, or duplicate entries are sanitized per entry without resetting valid shortcuts or crashing

#### Scenario: Saving preferences omits legacy palette history
- **WHEN** the application saves or migrates preferences after loading legacy `recent_palette` data
- **THEN** the saved JSON omits `recent_palette` and retains the user's other valid settings

## ADDED Requirements

### Requirement: Configurable icon style preference in Settings
The Settings view SHALL provide an `Icon style` control directly after `Appearance` with `Math` (default) and `Outline` choices, persisting `icon_style` atomically in `settings.<version>.json`, applying changes immediately to sidebar category buttons, palette tiles, and Keyboard Shortcuts previews, and defaulting omitted, unknown, or wrong-type stored values to `math`.

#### Scenario: Selecting Outline or Math in Settings updates icons immediately and persists
- **WHEN** the user switches `Icon style` in **Settings** between `Math` and `Outline`
- **THEN** `icon_style` is persisted atomically (`"math"` or `"outline"`) and the sidebar category icons, palette tile artwork, and Keyboard Shortcuts icon previews immediately update without restarting

#### Scenario: Missing or invalid icon_style defaults safely to Math
- **WHEN** an existing settings file omits `icon_style` or stores an unknown string or non-string value alongside valid settings
- **THEN** the desktop application defaults `icon_style` to `Math` while preserving all other valid settings
