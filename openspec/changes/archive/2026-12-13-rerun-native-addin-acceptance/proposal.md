# Proposal

## Why

The Run record in `docs/OFFICE_ADDIN_NATIVE_TESTS.md` was last verified against v1.6.x add-ins. Since then (v1.8.0, v1.9.0-beta.1, and commit `6c4cc3a`), the add-ins and test requirements changed significantly: binary hashing and buffer release (Word/PPT), uniform-run snapshots (PPT/WPS Slides), idle-poll removal and chunk release (WPS Writer), mixed OMML/MathType Toggle fixes (`MX1`–`MX5`, never run natively), and the new `BL07` caret re-entry baseline case. The previous `~/Public/eqntide-win-test` harness and fixtures have been cleared, so a clean, fully automated end-to-end native verification from scratch is needed.

## What Changes

- Build fresh v1.9.0 add-in packages (`EqnTide.dotm`, `EqnTide.ppam`, `addins/wps-docs`, `addins/wps-slides`) and bridge binaries (`eqntide-cli.exe` for Windows, `eqntide-cli` for Linux), recording their SHA-256 hashes and sizes.
- Create a clean, fully automated test harness and fresh DOCX/PPTX fixture suite under `~/Public/eqntide-win-test` (`Z:\eqntide-win-test` in the `win10` VM), bootstrapping the VM worker automatically via `virsh send-key` with zero manual user steps.
- Run the full native acceptance checklist across all 6 target hosts: Microsoft Word, Microsoft PowerPoint, WPS Writer, and WPS Presentation on Windows 10 VM; WPS Writer and WPS Presentation on Fedora Linux.
- Cover all checklist suites: Run-record suites (`B1`–`B6`, `D1`–`D4`, `S1`–`S4`, `F1`–`F9`, `R1`–`R4`), hardening matrix (`ST01`–`ST05`, `BL01`–`BL07`, `RB01`–`RB09`, `CO01`–`CO03`, `SE01`–`SE08`, `SV01`–`SV06`), mixed OMML/MathType Toggle (`MX1`–`MX5`), VBE compilation, and follow-up probes (`FU01`, `FU02`).
- Record every case honestly as `PASS` / `FAIL` / `UNTESTED` with evidence in a structured ledger, produce a consolidated bug/failure report, restore clean add-in installations, and update the repository docs.
- No product code changes. Bugs discovered are reported with verbatim errors and reproduction evidence as follow-ups, not fixed in this change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. This is a native verification and documentation change (`skip_specs: true`).

## Impact

- `docs/OFFICE_ADDIN_NATIVE_TESTS.md` (Run record for all 6 hosts, `BL07`, `MX1`–`MX5`, and `FU01`/`FU02` notes).
- `docs/KNOWN_ISSUES.md` (and `docs/OFFICE_ADDIN_FOLLOWUPS.md` if probe findings add native evidence) for verified failures.
- Clean test harness, generated fixtures, evidence, and reports under `~/Public/eqntide-win-test` (outside the repository).
- Runs unattended against the already-open `win10` VM (`qemu:///system`, shared folder `~/Public` ↔ `Z:\`) and local Fedora Linux desktop (`ydotool`, `spectacle`, WPS `12.1.2.29182`).
