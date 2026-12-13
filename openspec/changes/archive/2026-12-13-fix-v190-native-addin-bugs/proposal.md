# Proposal

## Why

Live native acceptance testing of v1.9.0 (`rev 6c4cc3a`) across all six target environments (Microsoft Word, Microsoft PowerPoint, WPS Writer, and WPS Presentation on Windows 10; WPS Writer and WPS Presentation on Fedora Linux) uncovered six confirmed defects: PowerPoint crashes with VBA `Subscript out of range` on every LaTeX-to-picture Toggle; Word deletes source LaTeX in Footnote/Endnote/Textbox stories before `InsertXML` fails and fails to edit native OMML equations (`Cannot edit Range`); WPS Writer drops typed text to `-54pt` after reopening a bare 72pt equation (`BL07`) and fails to reload a rotated `bridge.token` without restart on Windows (`F1`); and WPS Presentation fails to decline linked pictures and multiline bulleted textboxes (`S2_CO02`) on both Windows and Linux. Fixing these six regressions is required before shipping v1.9.0.

## What Changes

- **PowerPoint VBA (`addins/powerpoint/EqnTide.bas`, rebuilt `EqnTide.ppam`)**: Fix non-short-circuiting `Or` array indexing (`cuts(uniqueCount - 1)` when `uniqueCount = 0`) in `CollectPptRunCuts` and audit VBA array-bounds checks so LaTeX-to-picture Toggle, `S2_Font2Shadow`, `S2_MultilineBullets`, `S2_NormalAfterGroup`, `R3`, and `FU02` no longer crash with `Subscript out of range`.
- **Word VBA (`addins/word/EqnTide.bas`, rebuilt `EqnTide.dotm`)**:
  - Preflight unsupported Word stories (`wdFootnotesStory`, `wdEndnotesStory`, `wdTextFrameStory`, separator stories) before destructive Flat OPC `InsertXML` insertion so unsupported stories decline cleanly with source intact, and add a plain/formatted text restoration fallback in `RestoreWordMutation` when `InsertXML` recovery itself fails on a text snapshot (`D1`).
  - Fix native OMML edit replacement in `InsertFlatOpcInline` so replacing an `OMath` equation removes the `OMath` container cleanly instead of calling `target.Delete` on a protected `OMath.Range` (`D4`: `Cannot edit Range`).
- **WPS Writer (`addins/wps-docs/scripts/` and/or `crates/eqntide/src/docx/`)**:
  - Fix bare-equation save/close/reopen caret re-entry baseline drop (`BL07` `Reopen_72pt`, `Position = -54pt` on both Windows and Linux) without breaking `BL01`/`BL02`/`BL04` intentional text positioning.
  - Fix Windows rotated `bridge.token` reload on HTTP 401/403 in `addins/wps-docs/scripts/bridge.js` (and token sync in `crates/eqntide-bridge/src/server/auth.rs` if applicable) so WPS Writer recovers without restart (`F1`).
- **WPS Presentation (`addins/wps-slides/scripts/`)**:
  - Detect linked pictures via `shape.LinkFormat` (including `Type === 13` pictures with a non-empty `SourceFullName`) in `isGroupedOrLinkedShape` and run the grouped/linked guard before reading equation metadata in `toggle.js` and `editing.js` (`S2_LinkedPic`).
  - Decline multiline bulleted textboxes before destructive replacement even when individual LaTeX spans are single-line (`S2_MultilineBullets`).
- **Regression tests & native re-verification**: Add unit/mock regression tests covering all six bugs across Python VBA checks, Node WPS suites, and Rust tests, rebuild `.dotm`/`.ppam`, and re-run native verification on the affected hosts to update `docs/OFFICE_ADDIN_NATIVE_TESTS.md` and `docs/KNOWN_ISSUES.md`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `powerpoint-macro-addin`: Require LaTeX-to-picture uniform-run snapshotting to handle initial cut deduplication without raising VBA `Subscript out of range`, preserving clean conversion and preflight declines.
- `office-addin-mutation-safety`: Require Word to decline unsupported Flat OPC stories before deletion with text-recovery fallback (`D1`), replace native OMML equations cleanly during Edit (`D4`), and require WPS Presentation to decline linked pictures exposed with `LinkFormat` and multiline bulleted containers before destructive replacement (`S2_CO02`).
- `office-inline-equation-formatting`: Extend WPS Writer caret re-entry baseline protection (`BL07`) so typing after `Left`, `Right`, `Space` on a reopened bare equation remains at `0pt` while keeping unrelated raised/lowered prose and suffixes untouched.
- `office-addin-batch-reliability`: Require WPS Writer on Windows (matching Linux and WPS Presentation) to reload a rotated `bridge.token` automatically on HTTP 401/403 without restarting WPS (`F1`).

## Impact

- `addins/powerpoint/EqnTide.bas`, `addins/powerpoint/EqnTide.ppam`, `tests/python/test_powerpoint_ribbon.py`
- `addins/word/EqnTide.bas`, `addins/word/EqnTide.dotm`, `tests/python/test_word_ribbon.py`
- `addins/wps-docs/scripts/bridge.js`, `addins/wps-docs/scripts/insertion.js`, `addins/wps-docs/scripts/ribbon.js`, `tests/wps/`
- `addins/wps-slides/scripts/mutation.js`, `addins/wps-slides/scripts/editing.js`, `addins/wps-slides/scripts/toggle.js`, `tests/wps/`
- Potentially `crates/eqntide/src/docx/ole_xml.rs` / `flat_opc/` (if OOXML field-end persistence resolves WPS reopen `BL07`) and `crates/eqntide-bridge/src/server/auth.rs` (if Windows token sync path adjustment is needed for `F1`)
- `docs/OFFICE_ADDIN_NATIVE_TESTS.md` and `docs/KNOWN_ISSUES.md` after native re-verification
