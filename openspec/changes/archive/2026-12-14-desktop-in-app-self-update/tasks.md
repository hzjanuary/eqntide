# Tasks

## 1. CI `SHA256SUMS.txt` Generation and Validation

- [x] 1.1 Update `.github/workflows/release.yml` to generate `dist/SHA256SUMS.txt` (`<64-hex>  <basename>`) for all four native release assets (`.tar.gz`, `.deb`, `.rpm`, `-setup.exe`) and attach it to the GitHub Release; validate workflow YAML syntax
- [x] 1.2 Extend `scripts/packaging/check_release.py` (`--artifacts`) to verify `SHA256SUMS.txt` exists, covers all four expected assets without malformed lines, and matches recomputed SHA-256 digests; add unit tests in `tests/python/` covering valid, missing, incomplete, and mismatched checksum manifests and verify via `python3 -m unittest discover -s tests/python -p "test_*.py"`

## 2. Modular Desktop Updater, Streaming Download, and SHA-256 Verification

- [x] 2.1 Split `apps/desktop/src/update.rs` into `apps/desktop/src/update/` (`mod.rs`, `check.rs`, `download.rs`, `install.rs`), adding `InstallMode`, `UpdateAsset`, `UpdateProgress`, `SHA256SUMS.txt` asset discovery, and runtime `detect_install_mode` (`WindowsNsis`, `LinuxDeb`, `LinuxRpm`, `LinuxPortableTarGz`, `ManualFallback` for dev/unknown installs); verify unit tests pass via `cargo test -p eqntide-desktop update`
- [x] 2.2 Implement streaming HTTPS download in `apps/desktop/src/update/download.rs` with `Arc<AtomicBool>` cancellation, manual redirect loop enforcing HTTPS + GitHub asset host allowlist (`github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com`), atomic staging under `<data_local_dir>/updates/`, `SHA256SUMS.txt` parsing, and SHA-256 verification (deleting staged file on mismatch/cancel); verify mock-HTTP unit tests for progress, cancel, valid SHA-256, mismatch rejection, and untrusted redirect rejection via `cargo test -p eqntide-desktop update`

## 3. Cross-Platform Installation, Restart Handoff, and Startup Cleanup

- [x] 3.1 Implement Windows NSIS handoff (`Start-Process -Verb RunAs` with `/S /RESTART /D=<install_dir>` unquoted and last, preserving `#![forbid(unsafe_code)]`, detecting UAC cancellation cleanly) and Linux `.deb` (`pkexec apt-get install -y` / `dpkg -i`) & `.rpm` (`pkexec rpm -U --replacepkgs`, handling exit `126`/`127` cancellation) runners in `apps/desktop/src/update/install.rs`; verify argument formatting and exit-code unit tests via `cargo test -p eqntide-desktop update`
- [x] 3.2 Implement Linux portable `.tar.gz` safe staging extraction (rejecting `..`, absolute paths, and escaping symlinks), atomic directory replacement, best-effort WPS add-in & user bridge service refresh, and startup cleanup of `<data_local_dir>/updates/`; verify Tar-Slip rejection, portable swap, and cache cleanup unit tests via `cargo test -p eqntide-desktop update`
- [x] 3.3 Wire single-instance lock teardown (`self._instance.take()`) prior to spawning the restarted binary (Linux) or exiting for NSIS `/RESTART` (Windows) in `apps/desktop/src/app/events.rs` & `mod.rs`, and run startup cache cleanup on launch; verify unit tests pass via `cargo test -p eqntide-desktop update_tests`

## 4. About UI States, Session/Draft Guard, and Workspace Verification

- [x] 4.1 Update `apps/desktop/src/app/about_ui.rs` to render **Update & Restart** (or **Open release** fallback), inline confirmation warning when `self.session.is_some() || self.draft_dirty`, Windows Office-close hint, streaming progress bar + **Cancel**, verifying/installing status, and inline error/cancel recovery; add UI state tests in `apps/desktop/src/app/tests/update_tests.rs` and verify via `cargo test -p eqntide-desktop update_tests`
- [x] 4.2 Run full workspace pre-commit and policy verification (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --all-targets --locked`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, `cargo deny --all-features --workspace --locked check advisories licenses bans sources`, and `python3 -m unittest discover -s tests/python -p "test_*.py"`) and confirm zero warnings or failures
