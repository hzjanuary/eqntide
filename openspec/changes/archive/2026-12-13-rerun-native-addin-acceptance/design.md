# Design

## Context

See `proposal.md` for motivation. The native acceptance checklist lives in `docs/OFFICE_ADDIN_NATIVE_TESTS.md`, the detailed mutation-hardening matrix is in `openspec/changes/archive/2026-12-07-harden-office-addin-mutations/design.md`, and follow-up probes are in `docs/OFFICE_ADDIN_FOLLOWUPS.md`.

The user cleared `~/Public/eqntide-win-test` (`Z:\eqntide-win-test` via `virtiofs` mount `fedora` in VM `win10` on `qemu:///system`), left the `win10` VM running and logged into the Windows desktop, and asked for a completely unattended rebuild, harness setup, fixture generation, full 6-host test run, and bug report.

Target architecture (built cleanly from scratch):

```text
Linux host (Fedora, Wayland)                        VM win10 (qemu:///system, VirtIO-FS)
----------------------------                        ------------------------------------
1. Bootstrap once via `virsh send-key` (Win+R) ---> agent_worker.ps1 (polls inbox/, writes heartbeat.txt)
2. Write inbox/<id>.ps1 + <id>.ready           ---> executes PS 5.1 job (Word/PPT COM, Win32 SendInput, WPS)
3. Read outbox/<id>.json                       <--- {ok, exitCode, stdout, stderr, data}
4. Linux WPS Writer / Presentation:
   - Installed test copy + local RPC hook (127.0.0.1) + `ydotool` (/tmp/.ydotool_socket) + `spectacle`
5. Shared folder ~/Public/eqntide-win-test/ (= Z:\eqntide-win-test\):
   - artifacts/     (fresh v1.9.0 .dotm, .ppam, wps-docs, wps-slides, eqntide-cli.exe)
   - harness/       (agent_worker.ps1, win_helpers.ps1, wps_rpc.js, fixtures_gen.py)
   - fixtures/      (generated DOCX/PPTX source fixtures, never mutated in place)
   - inbox/, outbox/
   - results/       (ledger.json, failure_report.md, evidence/)
```

Linux environment verified at preflight:
- `win10` VM running under `qemu:///system` with `virtiofs` (`~/Public` ↔ `Z:\`), SPICE GL display open in `virt-manager`.
- `/dev/uinput` grants `rw-` ACL to current user; `/tmp/.ydotool_socket` available; `ydotool`, `ydotoold`, `spectacle`, `wps`, `wpp` (`wps-office-12.1.2.29182`) installed.
- `cargo`, `cargo-xwin`, `lld-link`, `clang`, and `x86_64-pc-windows-msvc` target installed for building fresh Windows and Linux bridge binaries.

## Goals / Non-Goals

**Goals:**
- Unattended end-to-end execution with zero manual user steps.
- Native `PASS` / `FAIL` / `UNTESTED` result per case ID across all **6** Run-record rows (Word Win, PowerPoint Win, WPS Writer Win, WPS Writer Linux, WPS Presentation Win, WPS Presentation Linux) plus `BL07`, `MX1`–`MX5`, `ST`/`BL`/`RB`/`CO`, `SE`/`SV`, and `FU01`/`FU02`.
- Reproducible evidence per case (stdout/JSON logs, artifact SHA-256 hashes, screenshots) and a consolidated bug/failure report.

**Non-Goals:**
- Fixing product bugs or modifying any add-in / Rust product source code.
- Leaving test RPC hooks or disposable fault-injection copies installed after the run.
- Claiming `PASS` for any case that was not actually executed and asserted natively.

## Decisions

1. **Zero-touch VM bootstrap via `virsh send-key`.** Write `agent_worker.ps1` into `~/Public/eqntide-win-test/harness/`, then launch it inside the already-logged-in `win10` VM using `virsh --connect qemu:///system send-key win10 KEY_LEFTMETA KEY_R` followed by the PowerShell command line, verified via `heartbeat.txt` and `env.json`. Avoids any manual click by the user.
2. **Programmatic control first, real input where required.**
   - **Word & PowerPoint (Win10):** COM automation (`Word.Application`, `PowerPoint.Application`), VBE compilation check, VBA macro invocation, local disposable fault `HttpListener` for `F8` / `/convert/snippets` ID mismatch, and Win32 `SendInput` for `BL07` / `B2`–`B3` / `B4` window operations.
   - **WPS Writer & Presentation (Win10 & Linux):** Install exact v1.9.0 add-in copies into WPS `jsaddons` with a single sidecar `<script src="test_rpc.js">` appended after `main.js` (never editing repo add-in files, and restoring clean copies at teardown). The sidecar exposes a localhost HTTP eval/command endpoint inside the live WPS JSAPI runtime so scripts can invoke real add-in entry points, inspect host objects (`Fields`, `InlineShapes`, `OMaths`, `Font.Position`, `Font.Size`, `Shapes`, `Tags`, `AlternativeText`, `Undo`/`Redo`), and pair with real keyboard events (`SendInput` on Win10, `ydotool` + `spectacle` on Linux).
3. **Fresh v1.9.0 build and clean fixture generation.** Build `EqnTide.dotm` (`addins/word/build_dotm.py`), `EqnTide.ppam` (`addins/powerpoint/build_ppam.py`), `eqntide-cli.exe` (`cargo xwin`), and Linux `eqntide-cli` (`cargo build --release`), copy to `artifacts/`, and record SHA-256 + byte sizes in `results/ledger.json`. Generate all DOCX/PPTX fixtures programmatically (via Python + Word/PowerPoint COM + bridge `/convert` for real MathType OLE payloads) into `fixtures/` and always test on temp copies.
4. **Disposable fault-injection copies for `RB*` and `F8`.** Run rollback/failure-injection tests (`RB01`–`RB09`) using disposable runtime wrappers (WPS JS proxy wrappers on the test copy; temporary VBA fault copy or mock bridge for Word/PPT) without altering normal packages or source fixtures.
5. **Structured ledger and honest reporting.** Record every executed case in `~/Public/eqntide-win-test/results/ledger.json` (schema: `case`, `host`, `build`, `revision`, `status`, `evidence`, `detail`) and generate `~/Public/eqntide-win-test/results/failure_report.md` summarizing every `FAIL` and `UNTESTED` item with verbatim first error and evidence path. Never inflate partial passes into full PASS.
6. **Execution order and timing strategy.** Run in order: Preflight & build → Fixture generation → Win10 Word & PowerPoint → Win10 WPS Writer & Presentation → Linux WPS Writer & Presentation → Teardown, report & docs. Execute long timing tests (`B6` 315s/375s wait, `F7` 34.5s snapshot probe, 15-minute WPS recovery expiry) concurrently or via dedicated background jobs where safe so total runtime stays practical.

## Risks / Trade-offs

- [Win10 Run dialog misses keys or hits wrong window] → Verify `desktop.png` via `spectacle` before sending keys; verify `heartbeat.txt` appears within 15s and retry bootstrap once cleanly if needed.
- [Word/PPT VBA VBE programmatic access disabled by Trust Center] → Attempt `VBProject` compile; if Trust Center blocks programmatic VBE access, record exact error and verify compilation by invoking all packaged macros and recording any VBA compile/runtime error verbatim.
- [Wayland focus / keyboard routing for Linux WPS] → Ensure `ydotoold` is running on `/tmp/.ydotool_socket`, maximize/focus the WPS window before sending `ydotool` key events, capture `spectacle` screenshots as visual evidence, and cross-check via live WPS JSAPI inspection.
- [Host state leaks or lingering processes between suites] → Kill/close host processes (`WINWORD`, `POWERPNT`, `wps`, `wpp`) and clear temporary bridge sessions between suites; always run against fresh copies of fixtures.
- [15-minute WPS recovery expiry & 315s/375s `B6` long waits] → Schedule long-wait checks without blocking short functional cases; if a host API cannot be probed without risking OOM/crash, record the exact observation honestly.
- [Clean teardown] → Restore unmodified v1.9.0 `EqnTide` and `EqnTideSlides` into both Win10 and Linux WPS `jsaddons` after tests complete so no test RPC script remains installed.
