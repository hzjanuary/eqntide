# Spec Delta

## MODIFIED Requirements

### Requirement: Single-column category navigation in sidebar
The desktop editor sidebar SHALL display 13 palette categories in their existing order in one column of full-width buttons. Each button SHALL show its first assigned category icon in the active `icon_style` (`Math` font SVG by default or `Outline` Tabler icon) and, when labels are enabled, its full category name on a single line. All visible categories SHALL fit without vertical scrolling at the supported minimum window size.

#### Scenario: All categories and navigation buttons fit without vertical scrolling
- **WHEN** the editor is displayed at the supported minimum window size
- **THEN** all 13 category buttons are visible from **Fractions & Radicals** through **Greek Letters**, there is no Recent category, and every label fits without clipping, wrapping, or vertical scrolling
- **AND** the three secondary view buttons are visible in the status bar
- **AND** the category buttons are `34` logical pixels tall with `6` logical pixels between rows with `12` logical pixels of horizontal button padding and `4` logical pixels of vertical button padding
- **AND** the panel uses `12` logical pixels of horizontal margin and `8` logical pixels of vertical margin
- **AND** the `210` logical-pixel sidebar width fits the widest label with approximately `12` logical pixels to the button's right edge

#### Scenario: Selecting a consolidated category displays its mapped items
- **WHEN** the user clicks a category button in the sidebar
- **THEN** that category button becomes selected and the top three-row palette displays the symbols and templates belonging to the catalog groups mapped to that category

#### Scenario: Sidebar category icons share a uniform base typographic scale
- **WHEN** the sidebar renders at any supported DPI under either `Math` or `Outline` icon style
- **THEN** each assigned category icon renders at a uniform `20x20` logical pixels without clipping or distortion
- **AND** every row shows only its first assigned icon, including **Fractions & Radicals** (`math-x-divide-y`), **Accents & Bars** (`overline`), and **Greek Letters** (`alpha`)
- **AND** the icons are left-aligned and all labels share a common left edge, with `12` logical pixels between each icon and its label, matching the icon's left padding

#### Scenario: Compact sidebar balances padding around a single icon
- **WHEN** the user hides sidebar labels
- **THEN** the sidebar is `68` logical pixels wide with `12`-pixel panel margins on each side
- **AND** each category button is `44 x 34` logical pixels with a `20 x 20` icon and `12` logical pixels of padding on each side of the icon
- **AND** the selected category, equation, and active editor focus survive the mode change

### Requirement: Category icon tooltips and accessibility labels
Each category button in the sidebar SHALL render its first assigned category icon for the active `icon_style` and expose the category name as its accessible name in both sidebar modes. Category-name hover tooltips SHALL appear only when the sidebar is collapsed and labels are hidden; expanded sidebar category buttons SHALL NOT show hover tooltips.

#### Scenario: Hovering over a category icon reveals its category name
- **WHEN** the sidebar is collapsed and the user hovers the pointer over any category button
- **THEN** a tooltip displays the same human-readable category name used by the expanded button label

#### Scenario: Hovering over an expanded category button does not show a tooltip
- **WHEN** the sidebar is expanded and the user hovers the pointer over any category button, including its icon or label
- **THEN** no hover tooltip is displayed for that button
- **AND** its category name remains visible beside the icon

#### Scenario: Category accessible names remain available in both modes
- **WHEN** the sidebar is rendered in expanded or collapsed mode
- **THEN** every category button exposes its human-readable category name to assistive technology

#### Scenario: Tooltip behavior follows sidebar mode changes
- **WHEN** the user changes the sidebar between expanded and collapsed mode and then hovers a category button
- **THEN** the button shows a category-name tooltip only in collapsed mode, without requiring an application restart

### Requirement: Uniform palette tile dimensions and icon scale
Every catalog item button SHALL use uniform `46x32` tiles with `4px` spacing and centered `40x26` SVG-derived icons matching the active `icon_style` (`Math` using STIX Two Math and Nunito Bold by default, or `Outline` using Tabler-consistent geometric artwork), preserving the specified glyph styles and remaining unclipped at `1058x570` and across DPI changes.

#### Scenario: Catalog icon artwork preserves dimensions and typography
- **WHEN** any catalog entry is rendered in the top three-row palette at minimum window size or after a DPI change
- **THEN** under `Math` style, mathematical symbols, operators, relations, arrows, integrals, big operators, fences, accents, and Greek/script/fraktur/blackboard letters use STIX Two Math outlines, `Functions` labels use Nunito Bold outlines, and empty placeholders use crisp rounded-rect outlines
- **AND** under `Outline` style, icons preserve Tabler-style geometric strokes, STIX Two Math angle forms, circular-arc parentheses, clear arrowheads, Nunito Bold outlines for `Functions`, and STIX outlines for `Greek` and `Symbols`

#### Scenario: Palette tiles remain uniformly sized and unclipped at minimum width
- **WHEN** any palette category is displayed at `1058x570`
- **THEN** all `46x32` catalog buttons fit within three rows and show centered, unclipped `40x26` icons tinted with the active theme's icon color
- **AND** vertical placement preserves the typographic baselines for `Functions` and positions `\ldots` below the centerline

#### Scenario: Geometric artwork uses consistent strokes and placeholders
- **WHEN** palette SVGs are generated for structural templates and mathematical symbols
- **THEN** `Outline` geometric strokes use `1.7`, `1.4`, or `1.15` in the `40x26` viewBox with round caps and joins, and `Math` structural strokes use consistent optical weights paired with STIX Two Math glyph outlines
- **AND** placeholder boxes use a solid subtle stroke (`1.05`–`1.15`), a corner radius of `1.0`, and an opacity of `0.68`
- **AND** placeholders keep their centers when their dimensions snap to standard sizes within one viewBox unit on both axes

#### Scenario: Function names follow baselines suited to their templates
- **WHEN** the `Functions` palette displays plain names and the `\lim`, `\min`, and `\max` templates
- **THEN** plain names share a baseline and the three limit and extremum labels share a higher baseline with their placeholders below

#### Scenario: Multiple integral signs remain distinct
- **WHEN** the `Integrals` palette displays double or triple integral signs in standalone or limit-bearing icons
- **THEN** the spacing between signs accounts for their height so their stems remain distinct inside the icon frame

#### Scenario: Matrix palette buttons render hollow square grids at all catalog dimensions
- **WHEN** the user selects `MatricesAndBoxes`
- **THEN** every matrix grid from `1x2` through `4x4` displays hollow slot boxes
- **AND** matrix grids and the dotted-matrix template preserve their authored cell dimensions and spacing inside the `40x26` frame

### Requirement: Deterministic synchronization between palette catalog and generated SVG icons
Every `ENTRIES` item defined in `crates/eqntide/src/catalog/lookup.rs` SHALL have a corresponding generated `40x26` SVG asset in both `Outline` and `Math` icon sets plus 13 `24x24` `Math` sidebar category SVGs and deterministic embedded source mappings, verified by automated icon checks without requiring a committed PNG sprite atlas or fixed-resolution UV manifest.

#### Scenario: Icon verification detects missing or stale palette SVGs or atlas data
- **WHEN** the icon verification test or script runs after catalog or SVG changes
- **THEN** it verifies a 1-to-1 match between all catalog `ENTRIES` IDs/sources, committed `assets/icons/sources/palette/*.svg` and `assets/icons/sources/palette-math/*.svg` files, the 13 `assets/icons/sources/sidebar-math/*.svg` files, and the desktop's embedded SVG source mappings
- **AND** the asset check verifies SVG frame dimensions, allowed stroke widths, path-based lettering (zero `<text>` nodes), and recorded SVG checksums
- **AND** ordinary desktop compilation requires neither an installed SVG conversion executable nor a committed PNG palette atlas

### Requirement: DPI-aware palette artwork with bounded on-demand rendering
The palette SHALL derive icon pixels from bundled SVGs for the active `icon_style` at the effective display scale, prepare artwork on demand by category, and reuse a bounded working set of category atlases. Switching `icon_style` in Settings SHALL immediately refresh sidebar category buttons, palette tiles, and Settings shortcut previews while releasing obsolete icon resources.

#### Scenario: Startup prepares only the requested category
- **WHEN** the editor first displays a palette category
- **THEN** artwork for that category is prepared using the active `icon_style` without rasterizing all catalog categories
- **AND** icons remain centered inside their existing `40x26` logical frames on `46x32` tiles

#### Scenario: Switching icon style updates sidebar, palette, and shortcut previews immediately
- **WHEN** the user switches `Icon style` between `Math` and `Outline` in **Settings**
- **THEN** sidebar category icons, palette tile atlases, and visible Keyboard Shortcuts preview icons immediately switch to the newly selected style without restarting the application
- **AND** system chrome icons (status navigation, Back, Batch DOCX controls, checkboxes, and folder icons) remain Tabler outline icons

#### Scenario: Fractional-scale palette and shortcut previews avoid resampling
- **WHEN** palette tiles or visible shortcut previews render at a fractional display scale
- **THEN** each image is painted at its rasterized physical dimensions within its unchanged logical layout slot
- **AND** rounding the destination origin does not shrink or stretch the cached image by one pixel

#### Scenario: Warm interaction reuses palette artwork
- **WHEN** the user hovers, scrolls, changes theme, or revisits a still-cached category at the same display scale
- **THEN** no SVG rasterization or replacement atlas pixel upload is caused solely by that interaction
- **AND** color changes reuse the existing monochrome atlas

#### Scenario: Scale transitions preserve palette content and release old resources
- **WHEN** the palette moves between 100%, 125%, 150%, 200%, and 300% display scales
- **THEN** its artwork is regenerated from SVG at the new physical dimensions while category selection, scroll behavior, tooltip text, and insertion actions remain correct
- **AND** obsolete scale resources are released and repeated category cycling stays within the documented cache bound

#### Scenario: Atlas size limits preserve all category artwork
- **WHEN** a category's physical atlas would exceed the active renderer's texture-size limit
- **THEN** its artwork is divided into supported atlas pages without missing, clipped, or substituted catalog icons
