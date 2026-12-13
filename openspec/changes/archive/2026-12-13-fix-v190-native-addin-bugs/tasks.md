# Tasks

## 1. PowerPoint VBA: fix `Subscript out of range` on LaTeX-to-picture Toggle

- [x] 1.1 Split the non-short-circuiting `If uniqueCount = 0 Or cuts(leftIdx) <> cuts(uniqueCount - 1) Then` deduplication check in `CollectPptRunCuts` inside `addins/powerpoint/EqnTide.bas`, audit all other VBA `Or`/`And` array-bounds expressions in `addins/powerpoint/EqnTide.bas`, and rebuild `addins/powerpoint/EqnTide.ppam` via `python3 addins/powerpoint/build_ppam.py`; verify no non-short-circuiting negative-index checks remain.
- [x] 1.2 Add a regression test in `tests/python/test_powerpoint_ribbon.py` guarding against eager `Or` array indexing in `CollectPptRunCuts` and verifying the rebuilt `EqnTide.ppam`; verify `python3 -m unittest tests/python/test_powerpoint_ribbon.py` passes.

## 2. Word VBA: fix `D1` unsupported story deletion and `D4` native OMML Edit

- [x] 2.1 Add a preflight check in `addins/word/EqnTide.bas` declining Flat OPC `InsertXML` imports in unsupported Word stories (Footnote `2`, Endnote `3`, TextFrame `5`, and separator stories `6`–`11`) before any text deletion, and add a source-text restoration fallback in `RestoreWordMutation` if `probe.InsertXML snapshot.SourceXml` fails on a text snapshot; verify via `tests/python/test_word_ribbon.py` regression assertions.
- [x] 2.2 Fix native `OMath` replacement in `InsertFlatOpcInline` (`addins/word/EqnTide.bas`) so `nativeMath.Remove` unwraps/removes the `OMath` container cleanly before deleting any residual range text and calling `target.InsertXML flatOpc` (avoiding `Cannot edit Range`); rebuild `addins/word/EqnTide.dotm` via `python3 addins/word/build_dotm.py` and verify `python3 -m unittest tests/python/test_word_ribbon.py` passes.

## 3. WPS Presentation: fix `S2_CO02` linked-picture and multiline-bullet declines

- [x] 3.1 Update `isGroupedOrLinkedShape` in `addins/wps-slides/scripts/mutation.js` to also detect linked shapes via guarded `shape.LinkFormat` inspection (such as `Type === 13` pictures with non-empty `SourceFullName`), and enforce the grouped/linked check before reading `shapeMeta` in `addins/wps-slides/scripts/toggle.js` and `editing.js`; verify existing ordinary pictures and normal tagged equations remain unaffected.
- [x] 3.2 Update multiline-bullet detection in `addins/wps-slides/scripts/editing.js` to reject single-line LaTeX spans residing inside multiline bulleted textboxes (`original` contains line breaks and bullet formatting is active on the container/target paragraph) before any destructive deletion.
- [x] 3.3 Add Node regression tests in `tests/wps/test_slides_mutation.js` and `tests/wps/test_wps_slides.js` covering linked pictures (`Type === 13` + `LinkFormat.SourceFullName` with `EQNTIDE_*` tags) and multiline bulleted textboxes with single-line `$...$` spans; verify `node --test tests/wps/*.js` passes.

## 4. WPS Writer: fix Windows `F1` rotated `bridge.token` reload on HTTP 401/403

- [x] 4.1 Diagnose and fix rotated token reload on Windows in `addins/wps-docs/scripts/bridge.js` (and `crates/eqntide-bridge/src/server/auth.rs` if Windows `jsaddons` sync misses a path): align `refreshBridgeToken(..., true)` with `wps-slides/scripts/bridge.js`, add Windows `<home>\AppData\Local\eqntide\EqnTide\data\bridge.token` fallback alongside `GetTempPath()`, and ensure forced refresh does not return a cached stale token.
- [x] 4.2 Add Node unit tests in `tests/wps/` simulating HTTP 401 after `bridge.token` rotation on Windows paths (covering both `wps.FileSystem.ReadFile` and `<script src="bridge-token.js?t=...">` reload paths); verify `node --test tests/wps/*.js` passes.

## 5. WPS Writer: fix `BL07` bare-equation reopen baseline drop (`-54pt`)

- [x] 5.1 Implement bare-equation reopen baseline protection (testing OOXML field-end persistence in `crates/eqntide/src/docx/ole_xml.rs` / `flat_opc/` first, or falling back to a strictly scoped verified-`EMBED Equation.DSMT4`-terminator-only reset in `addins/wps-docs/scripts/ribbon.js` that preserves `BL01`/`BL02`/`BL04` and document dirty state) so typing after `Left`, `Right`, `Space` on a reopened bare 72pt equation stays at `Position = 0` and `Size = 72`.
- [x] 5.2 Add regression tests in `tests/wps/test_baseline_ownership.js` and `tests/wps/test_caret_formatting.js` (plus Rust unit tests in `crates/eqntide` if OOXML changes) verifying reopened bare-equation `BL07` stays at `0pt` while intentional `+3pt`/`-3pt` prose, suffixes, and paragraph formatting remain untouched; verify `node --test tests/wps/*.js` and `cargo test --workspace --all-targets --locked` pass.
- [x] 5.3 Fix non-zero global story-start prefix bounds for WPS Writer headers/footers via `getDocStart(doc)` in `addins/wps-docs/scripts/{document.js,mutation.js,replacement.js,insertion.js}`, add regression coverage in `tests/wps/test_story_safety.js`, and verify live two-way Header (`ST01-ST02`) and Footer (`ST03_Footer`) Toggle LaTeX on both Windows 10 and Fedora Linux WPS Writer.

## 6. Workspace quality gates, live native re-verification, and docs

- [x] 6.1 Run all mandatory repository checks with zero warnings: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --all-targets --locked`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, `python3 -m unittest discover -s tests/python`, and `node --test tests/wps/*.js`.
- [x] 6.2 Rebuild fresh Windows/Linux artifacts and re-run native verification on the Win10 VM (Word `D1`/`D4`/`BL07`/`MX1`–`MX5`, PowerPoint `B3`/`B5`/`S2_CO02`/`R3`/`FU02`, WPS Writer `F1`/`BL07`/`D1`/`D2`, WPS Presentation `S2_CO02`) and Fedora Linux (WPS Writer `BL07`/`D1`/`D2`/`F1`, WPS Presentation `S2_CO02`); verify all six previously failing cases now PASS.
- [x] 6.3 Update `docs/OFFICE_ADDIN_NATIVE_TESTS.md` (new artifact hashes and PASS results) and `docs/KNOWN_ISSUES.md` (remove/close the resolved v1.9.0 defects); verify docs match the new native ledger.

## Workflow follow-up

- Archive `rerun-native-addin-acceptance` and `fix-v190-native-addin-bugs` once fixes and native re-verification are reviewed.
