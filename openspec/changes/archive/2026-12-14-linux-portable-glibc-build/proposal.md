# Proposal

## Why

Linux native binaries built directly on Fedora 45 (glibc 2.44) or on GitHub Actions `ubuntu-latest` (migrated to Ubuntu 26.04 with glibc 2.43) dynamically link newer `libm.so.6` symbol versions (`GLIBC_2.43` / `GLIBC_2.44`). Because glibc is backward-compatible but never forward-compatible, distributed `.deb`, `.rpm`, and `.tar.gz` packages fail to launch on widely used distributions such as LMDE 7 / Debian 13 (glibc 2.41), Ubuntu 24.04 / Linux Mint 22 (glibc 2.39), Debian 12 / LMDE 6 (glibc 2.36), and Ubuntu 22.04 / Linux Mint 21 (glibc 2.35).

## What Changes

- Introduce a single reproducible Linux portable build container based on `almalinux:9` (glibc 2.34, security-supported through May 2032) and a shared build helper script that auto-detects `podman` (local Fedora) or `docker` (Ubuntu / GitHub CI) to compile `eqntide-cli` and `eqntide-desktop` with a fixed glibc `<= 2.34` ABI ceiling.
- Add a mandatory Linux ELF ABI gate in `scripts/packaging/package_native.py` that inspects `eqntide-cli` and `eqntide-desktop` with `readelf`, failing packaging before staging if any `GLIBC_*` symbol exceeds `2.34` or if unexpected shared libraries appear in `DT_NEEDED` (with an explicit opt-in `--allow-host-glibc` escape hatch for local-only developer builds).
- Update Linux `.deb` package metadata in `scripts/packaging/package_native.py` to declare `libc6 (>= 2.34)` instead of unversioned `libc6`.
- Update `.github/workflows/build-native.yml` to compile Linux release binaries inside the pinned `almalinux:9` container, preserve all four existing release asset names (`-linux-x64.{tar.gz,deb,rpm}` and `-windows-x64-setup.exe`) and in-app self-update compatibility, and run a cross-distro container smoke test (`ubuntu:22.04` and `debian:trixie`) verifying that the packaged `.deb` installs and both binaries execute `--version`.
- Extend supply-chain security verification to require immutable `@sha256:` image digests for all container base images referenced in packaging build files and GitHub Actions workflows.
- Document the portable Linux local build command in `README.md` and `.agents/skills/eqntide-release/SKILL.md` while keeping everyday local `cargo run` / `cargo test` workflows unchanged.

## Capabilities

### New Capabilities

<!-- None: requirements extend the existing release-packaging and ci-supply-chain-security capabilities. -->

### Modified Capabilities

- `release-packaging`: Add Linux portable glibc `<= 2.34` build baseline, mandatory ELF ABI ceiling and `DT_NEEDED` validation during Linux packaging, versioned `libc6 (>= 2.34)` DEB dependency metadata, and cross-distro CI smoke testing for Linux `.deb` packages.
- `ci-supply-chain-security`: Require container base images referenced by packaging build files and GitHub Actions workflows to be pinned to immutable `@sha256:` digests.

## Impact

- Packaging scripts and container build files: new `scripts/packaging/linux-build.Containerfile`, new `scripts/packaging/build_linux_portable.py` (or `.sh`), updated `scripts/packaging/package_native.py`.
- GitHub Actions: `.github/workflows/build-native.yml` (Linux packaging job only; `ci.yml` lint/test/clippy/doc/license jobs remain host-native and unaffected).
- Automated tests: `tests/python/test_native_integration.py`, `tests/python/test_workflow_security.py`.
- Documentation: `README.md`, `.agents/skills/eqntide-release/SKILL.md`.
- Release artifact filenames, `SHA256SUMS.txt` schema, and `apps/desktop/src/update/` in-app self-update remain 100% unchanged and backward-compatible.
