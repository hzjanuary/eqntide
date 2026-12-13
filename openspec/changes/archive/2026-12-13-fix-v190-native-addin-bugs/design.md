# Design

## Context

See `proposal.md` for motivation and native test evidence (`rev 6c4cc3a`, 79 PASS / 12 FAIL across 6 hosts, documented in `docs/OFFICE_ADDIN_NATIVE_TESTS.md` and `docs/KNOWN_ISSUES.md`). Code inspection of the six failures isolated the exact root causes across PowerPoint VBA, Word VBA, WPS Writer JS / OOXML, and WPS Presentation JS.

## Goals / Non-Goals

**Goals:**
- Resolve all six confirmed v1.9.0 native add-in defects with minimal, surgical fixes that preserve all existing mutation-safety, performance, and formatting invariants.
- Add automated regression tests (Python VBA tests, Node WPS mock tests, and Rust unit tests) for every fixed defect so they cannot regress silently.
- Rebuild `EqnTide.dotm` and `EqnTide.ppam`, then re-verify all six fixes natively on the Win10 VM and Fedora Linux hosts.

**Non-Goals:**
- Addressing separate follow-up items (`FU01` cross-host tag interoperability redesign, `FU02` exact UTF-8 byte-budget redesign).
- Broad refactoring of add-in architectures or reintroducing global selection-change baseline normalization that would violate `BL01`/`BL02`/`BL04`.

## Decisions

### 1. PowerPoint `Subscript out of range` (`addins/powerpoint/EqnTide.bas`)
- **Root cause:** `CollectPptRunCuts` uses `If uniqueCount = 0 Or cuts(leftIdx) <> cuts(uniqueCount - 1) Then`. VBA evaluates both sides of `Or` eagerly (no short-circuiting), so `cuts(-1)` throws Error 9 (`Subscript out of range`) on every single call to `CapturePptText`.
- **Fix:** Replace with a short-circuit-safe `If uniqueCount = 0 Then ... ElseIf cuts(leftIdx) <> cuts(uniqueCount - 1) Then ...` structure, and audit `addins/powerpoint/EqnTide.bas` and `addins/word/EqnTide.bas` for any other eager `Or`/`And` array-index expressions.
- **Alternative rejected:** Catching Error 9 or reverting commit `afd48df` — uniform-run snapshotting itself is sound and preserves the memory/speed gains once the bounds check is split.

### 2. Word `D1` unsupported stories & recovery fallback (`addins/word/EqnTide.bas`)
- **Root cause:** Word rejects Flat OPC MathType `InsertXML` inside Footnote (`wdFootnotesStory = 2`), Endnote (`wdEndnotesStory = 3`), and Textbox (`wdTextFrameStory = 5`, plus separator stories `6`–`11`), deleting the selected LaTeX range *before* raising `"XML markup cannot be inserted in the specified location"`. `RestoreWordMutation` then tries `probe.InsertXML snapshot.SourceXml`, which fails for the same reason.
- **Fix:**
  1. Add a story-capability preflight in `CaptureWordMutation` / `InsertFlatOpcInline` that declines Flat OPC `InsertXML` imports in unsupported Word stories (`StoryType` in `{2, 3, 5, 6, 7, 8, 9, 10, 11}`) *before* any mutation with a clear, non-destructive decline error.
  2. In `RestoreWordMutation`, if `probe.InsertXML snapshot.SourceXml` fails and `Len(snapshot.SourceText) > 0` (plain/delimited LaTeX source with no embedded shapes/OMaths), fall back to inserting `snapshot.SourceText` at the verified range bounds and verifying `probe.Text = snapshot.SourceText`.
- **Alternative rejected:** Relying solely on post-failure rollback — preflight decline prevents any destructive touch on unsupported stories, matching `office-addin-mutation-safety` and avoiding stray Undo entries.

### 3. Word `D4` native OMML Edit replacement (`addins/word/EqnTide.bas`)
- **Root cause:** In `InsertFlatOpcInline`, when `editNativeMath` (`OMath`) is passed, the code executes `target.Delete` *before* `nativeMath.Remove`. On Word 16.0, deleting an `OMath.Range` directly raises `"Cannot edit Range"` because the range is bound to the live `OMath` object.
- **Fix:** When replacing a `nativeMath` (`OMath`) object in `InsertFlatOpcInline`, remove the `OMath` container first (`nativeMath.Remove`), verify/delete any remaining formula text in the unwrapped range, collapse `target` to `insertPos`, and then invoke `target.InsertXML flatOpc`. Verify rollback also handles an unwrapped/removed `OMath` cleanly.
- **Alternative rejected:** Toggling OMML to LaTeX before editing — would break direct MathML/OMML round-tripping and double-mutate the document.

### 4. WPS Writer `BL07` bare-equation reopen baseline drop (`crates/eqntide/src/docx/` and `addins/wps-docs/scripts/`)
- **Root cause:** On save/close/reopen of a bare MathType equation (`<w:r><w:rPr><w:position w:val="-108"/></w:rPr><w:object .../></w:r>`), WPS Writer reconstructs the `EMBED Equation.DSMT4` field terminator inheriting the object run's negative `Font.Position` (`-54pt` at 72pt). Pressing `Left → Right → Space → type` inherits `-54pt` from that terminator.
- **Fix (two-stage verification, preferring OOXML persistence first):**
  1. First test emitting explicit OOXML field or carrier structure (e.g., explicit `fldChar begin/separate/end` with `<w:rPr><w:position w:val="0"/></w:rPr>` on the `end` run, or carrier run formatting that survives WPS save/reopen without adding visible characters or U+200C cursor-trap issues) in `crates/eqntide/src/docx/ole_xml.rs` / `flat_opc/` and verify natively on both Windows and Linux WPS Writer + Word 16.0.
  2. If WPS Writer still overwrites the field terminator position on file open regardless of OOXML `fldChar` markup, add a strictly scoped field-terminator-only correction in `addins/wps-docs/scripts/ribbon.js` (`WindowSelectionChange` / `DocumentOpen`) that inspects *only* a verified `EMBED Equation.DSMT4` field's own hidden terminator character (`complete.End - 1 .. complete.End`) immediately adjacent to a collapsed caret (never touching ordinary text, `+3pt`/`-3pt` prose, suffixes, or paragraph marks) and resets that hidden terminator to `Font.Position = 0` while preserving the document's `Saved` state if it was clean.
- **Alternative rejected:** Trailing `U+200C` (already shown in `docs/OFFICE_ADDIN_NATIVE_TESTS.md` to trap the returning caret before the anchor) or global `Font.Position < 0` scanning (violates `BL01`/`BL02`/`BL04`).

### 5. WPS Writer Windows `F1` rotated `bridge.token` reload (`addins/wps-docs/scripts/bridge.js`, `crates/eqntide-bridge/src/server/auth.rs`)
- **Root cause:** On Windows WPS Writer, after `bridge.token` rotates and `eqntide-cli.exe` restarts, `refreshBridgeToken(..., true)` clears `g_bridgeToken` and `window.EQNTIDE_BRIDGE_TOKEN`, yet `tokReloaded` remained `False` and the retry failed (`eq=0`). Possible factors to diagnose and eliminate together: (a) `wps.Env.GetTempPath()` path derivation on Windows (trailing slashes / 8.3 short paths / different `LOCALAPPDATA` vs `TEMP`), (b) `wps.FileSystem.ReadFile` vs `<script src="bridge-token.js?t=...">` caching or `onerror` path differences between `wps-docs/scripts/bridge.js` and `wps-slides/scripts/bridge.js`, and (c) `sync_wps_addin_token` syncing all Windows `jsaddons` folders (`EqnTide`, `EqnTide_1.0.0`).
- **Fix:** Align `addins/wps-docs/scripts/bridge.js` token refresh logic with `wps-slides/scripts/bridge.js`, make Windows `bridge.token` path resolution check `LOCALAPPDATA` / `GetHomePath()` (`<home>\AppData\Local\eqntide\EqnTide\data\bridge.token`) in addition to `GetTempPath()`, ensure `refreshBridgeToken(..., true)` does not short-circuit on a stale global or stale `bridge-token.js` cache, and add a Windows-path unit test in `tests/wps/`.

### 6. WPS Presentation `S2_CO02` linked picture & multiline bullet declines (`addins/wps-slides/scripts/`)
- **Root cause:**
  1. `isGroupedOrLinkedShape(shape)` in `mutation.js` checks only `shape.Type` (`6, 10, 11, 28, 29`), missing linked pictures exposed by WPS as `Type === 13` with `shape.LinkFormat.SourceFullName`. Furthermore, `toggle.js` reads `shapeMeta` and pushes tagged shapes to `equationShapes` *before* checking `isGroupedOrLinkedShape`.
  2. `editing.js` only checks `ParagraphFormat.Bullet.Type !== 0` inside `if (/[\r\n]/.test(raw))`. When a multiline bulleted textbox contains single-line LaTeX spans (`$u_1$`, `$u_2$`), `raw` has no `\r`/`\n`, so the check is skipped completely.
- **Fix:**
  1. Extend `isGroupedOrLinkedShape(shape)` to also detect linked shapes via `shape.LinkFormat` (non-empty `SourceFullName` or `Type` indicating linked media) safely inside `try/catch`, and enforce the grouped/linked check *before* accepting `shapeMeta` in `toggle.js` and `editing.js`.
  2. In `editing.js`, check multiline bullets against the enclosing container text (`original` containing `\r` or `\n` AND any paragraph in `full` or the target span's paragraph having `Bullet.Type !== 0` or `Bullet.Visible` truthy), declining before any text deletion.

## Risks / Trade-offs

- [Word `InsertFlatOpcInline` OMath removal order may behave differently across inline vs display `oMathPara`] → Test both inline `<m:oMath>` and display `<m:oMathPara>` / `eqArr` Edit flows live on Word 16.0.
- [OOXML explicit `fldChar` markup for WPS `BL07` could affect Word 16.0 or WPS Writer `Fields.Count` / `InlineShapes` discovery] → Verify `BL07`, `D2`, `D3`, `MX1`–`MX5`, and `B1`–`B5` on Word 16.0 AND both Windows/Linux WPS Writer before finalizing Option A vs Option B.
- [WPS Presentation `shape.LinkFormat` getter throws on non-linked shapes in WPS JSAPI] → Wrap `LinkFormat` probing in a guarded `try/catch` helper and verify ordinary pictures (`OrdinaryPicture`) and normal tagged equations remain unaffected.
- [WPS Presentation `ParagraphFormat.Bullet` API values may differ between Windows and Linux builds (`Visible = -1/1/true` vs `Type !== 0`)] → Treat either `Number(Bullet.Type) !== 0` or `Bullet.Visible === -1 || Bullet.Visible === true` as bulleted, while keeping non-bulleted multiline textboxes convertible.
