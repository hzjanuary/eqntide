# Tasks

## 1. Preflight, build, and harness bootstrap

- [x] 1.1 Build fresh v1.9.0 `EqnTide.dotm`, `EqnTide.ppam`, `addins/wps-docs`, `addins/wps-slides`, `eqntide-cli.exe`, and Linux `eqntide-cli`; copy Windows artifacts into `~/Public/eqntide-win-test/artifacts/`; verify SHA-256 hashes and byte sizes are recorded in `results/ledger.json`.
- [x] 1.2 Create the clean harness (`agent_worker.ps1`, `win_helpers.ps1`, `wps_rpc.js`) under `~/Public/eqntide-win-test/harness/`, bootstrap `agent_worker.ps1` inside `win10` via `virsh send-key`, and verify `heartbeat.txt`, `env.json`, and a probe job reporting OS plus exact Word, PowerPoint, and WPS Win builds.
- [x] 1.3 Verify Linux input/capture tooling (`ydotoold` on `/tmp/.ydotool_socket`, `ydotool`, `spectacle`) and Linux WPS build (`12.1.2.29182`) with a clean bridge instance.
- [x] 1.4 Generate all fresh DOCX and PPTX test fixtures into `~/Public/eqntide-win-test/fixtures/` (covering Writer/Word `B5`, `D1`–`D4`, `ST01`–`ST05`, `BL01`–`BL07`, MathType OLE, `MX1`–`MX5`, and Presentation `B5`, `S1`–`S4`, `CO01`–`CO03`, `FU01`–`FU02`) and write `results/fixture_inventory.md`.
- [x] 1.5 Initialize `~/Public/eqntide-win-test/results/ledger.json` with artifact hashes, host builds, revision, and case-entry schema (`case`, `host`, `build`, `revision`, `status`, `evidence`, `detail`).

## 2. Microsoft Word and PowerPoint on Win10 VM

- [x] 2.1 Word: compile/verify packaged `EqnTide.dotm` macros, then run `B1`–`B5`, `D1`–`D4`, `F1`–`F2`/`F5`–`F9`, `R1`–`R4`, `ST01`–`ST05`, `BL01`–`BL07` (including real `Left`/`Right`/`Space`/type caret re-entry baseline check after Insert, Edit, and both Toggle directions at 12pt/24pt/72pt and after save/reopen), `RB01`–`RB03`/`RB06`–`RB09`, and `MX1`–`MX5` on fixture copies; record ledger rows and evidence.
- [x] 2.2 PowerPoint: compile/verify packaged `EqnTide.ppam` macros, then run `B1`–`B5`, `S1`–`S4`, `F1`–`F9` (including 34.5s `F7` snapshot probe and `F8` fault listener), `R1`/`R3`/`R4` (`R2` N/A), `CO01`–`CO03`, `RB01`–`RB09`, and `FU01`/`FU02` on fixture copies; record ledger rows and evidence.
- [x] 2.3 Run Word/PowerPoint session and source checks (`SE01`–`SE08`, `SV01`–`SV06` applicable native cells, and disposable bridge response fixture for reordered/missing/duplicate `/convert/snippets` IDs in VBA); record ledger rows and evidence.

## 3. WPS Writer and Presentation on Win10 VM

- [x] 3.1 WPS Writer (Win10): install v1.9.0 `addins/wps-docs` + test RPC sidecar, restart WPS, and run `B1`–`B6` (including real 315s `B6`), `D1`–`D4`, `F1`–`F2`/`F5`–`F9`, `R1`–`R4`, `ST01`–`ST05`, `BL01`–`BL07` (including caret re-entry baseline after Insert/Edit/Toggle and save/reopen), `RB01`–`RB03`/`RB06`–`RB09`, applicable `SE`/`SV` checks, and `MX1`–`MX3`; record ledger rows and evidence.
- [x] 3.2 WPS Presentation (Win10): install v1.9.0 `addins/wps-slides` + test RPC sidecar, restart WPS, and run `B1`–`B6` (including real 315s `B6`), `S1`–`S4`, `F1`–`F9` (including 15-min recovery expiry), `R1`/`R3`/`R4` (`R2` N/A), `CO01`–`CO03`, `RB01`–`RB09`, applicable `SE`/`SV` checks, and `FU01`/`FU02`; record ledger rows and evidence.

## 4. WPS Writer and Presentation on Fedora Linux

- [x] 4.1 WPS Writer (Linux `12.1.2.29182`): install v1.9.0 `addins/wps-docs` + test RPC sidecar, restart WPS, and run the full Writer suite (`B1`–`B6`, `D1`–`D4`, `F1`–`F2`/`F5`–`F9`, `R1`–`R4`, `ST01`–`ST05`, `BL01`–`BL07` + keyboard re-entry table via `ydotool`/`spectacle`, `RB01`–`RB03`/`RB06`–`RB09`, applicable `SE`/`SV`, `MX1`–`MX3`); record ledger rows and screenshots.
- [x] 4.2 WPS Presentation (Linux `12.1.2.29182`): install v1.9.0 `addins/wps-slides` + test RPC sidecar, restart WPS, and run the full Presentation suite (`B1`–`B6` including 375s `B6`, `S1`–`S4`, `F1`–`F9`, `R1`/`R3`/`R4`, `CO01`–`CO03`, `RB01`–`RB09`, applicable `SE`/`SV`, `FU01`/`FU02`); record ledger rows and screenshots.

## 5. Teardown, bug report, and docs

- [x] 5.1 Restore clean unmodified v1.9.0 `EqnTide` and `EqnTideSlides` add-ins (removing any test RPC sidecar and disposable debug copies) on both Win10 VM and Fedora Linux; stop temporary test bridges.
- [x] 5.2 Aggregate `results/ledger.json` into `~/Public/eqntide-win-test/results/failure_report.md` (every `FAIL` and `UNTESTED` grouped by host, case ID, verbatim first error, and evidence path); verify totals match the ledger.
- [x] 5.3 Update the 6-host Run record and `BL07` / `MX1`–`MX5` / `FU01`–`FU02` notes in `docs/OFFICE_ADDIN_NATIVE_TESTS.md`, and record every confirmed `FAIL` with case ID and evidence in `docs/KNOWN_ISSUES.md` (and `docs/OFFICE_ADDIN_FOLLOWUPS.md` if applicable).
- [x] 5.4 Run `openspec validate "rerun-native-addin-acceptance"` and repository checks (`cargo fmt --all --check` if any non-doc files changed; confirm `git diff` touches only docs/openspec); verify clean output.

## Workflow follow-up

- Archive the change once the bug report and docs updates are reviewed.
