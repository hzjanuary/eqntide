# Design

## Context

See `proposal.md` for the problem statement and motivation. Currently:
- Local development runs on Fedora 45 (glibc 2.44), which has `podman` preinstalled.
- `.github/workflows/build-native.yml` runs on `ubuntu-latest` (Ubuntu 26.04, glibc 2.43) and builds `.tar.gz`, `.deb`, and `.rpm` via `scripts/packaging/package_native.py`.
- `readelf -d -V` on `eqntide-desktop` confirms only five direct ELF `DT_NEEDED` libraries (`libc.so.6`, `libm.so.6`, `libgcc_s.so.1`, `libfreetype.so.6`, `libfontconfig.so.1`); X11, Wayland, OpenGL, Vulkan, and DBus are loaded dynamically at runtime via `dlopen()`. Only `libc.so.6` and `libm.so.6` carry modern `GLIBC_2.xx` symbol versions.
- `apps/desktop/src/update/check.rs` selects unified `-linux-x64.{deb,rpm,tar.gz}` release assets and verifies `SHA256SUMS.txt`.
- `tests/python/test_workflow_security.py` enforces strict supply-chain pinning across workflows (`ci-supply-chain-security`).

## Goals / Non-Goals

**Goals:**
- Produce a single universal Linux `x86_64` binary pair (`eqntide-cli`, `eqntide-desktop`) compatible with glibc >= 2.34 distributions (RHEL/Rocky/AlmaLinux 9+, Ubuntu 22.04/24.04/26.04, Linux Mint 21/22, Debian 12/13, LMDE 6/7, Fedora, Arch, openSUSE).
- Keep the exact same build container and glibc floor across both GitHub CI (`docker`) and local developer packaging (`podman` or `docker`).
- Prevent host-linked binaries from ever silently reaching `.tar.gz`, `.deb`, or `.rpm` release artifacts via a hard ELF ABI gate.
- Keep `ci.yml` lint/unit-test/clippy/doc/license jobs host-native (zero added latency) and keep everyday local `cargo run`/`cargo test` workflows unchanged.
- Preserve existing unified release asset filenames, `SHA256SUMS.txt` format, and in-app self-update compatibility.

**Non-Goals:**
- Splitting Linux releases into per-distro codename `.deb`/`.rpm` matrices (unnecessary given EqnTide's minimal ELF surface and disruptive to in-app self-update).
- Static `musl` compilation for `eqntide-desktop` (incompatible with `dlopen()` of host glibc GPU/Mesa/Wayland/X11 libraries).
- Flatpak or AppImage packaging formats.
- Linux `arm64` packaging (existing scope remains `x86_64` / `x64` and Windows `x64`).

## Decisions

### Decision 1: Use `almalinux:9` (glibc 2.34) as the single Linux build container baseline
- **Choice:** Pin `docker.io/library/almalinux:9@sha256:<digest>` in `scripts/packaging/linux-build.Containerfile`.
- **Rationale:** AlmaLinux 9 ships glibc 2.34 (covering Ubuntu 22.04 [2.35], Debian 12 [2.36], Ubuntu 24.04 [2.39], LMDE 7 / Debian 13 [2.41], Ubuntu 26.04 [2.43], Fedora, Arch, and RHEL/Rocky/Alma 9) and receives security maintenance until May 31, 2032. All native C dev headers needed by `eqntide-desktop` (`gcc`, `pkgconf-pkg-config`, `freetype-devel`, `fontconfig-devel`, `libX11-devel`, `libXi-devel`, `libXrandr-devel`, `libxkbcommon-devel`, `mesa-libGL-devel`, `wayland-devel`) are available in standard AlmaLinux 9 repos, and official `x86_64-unknown-linux-gnu` Rust toolchains target glibc >= 2.17 so they run natively inside AlmaLinux 9.
- **Alternatives considered:**
  - *`ubuntu:22.04` (glibc 2.35)*: Standard free support ends May 2027 (~5 months away) and excludes RHEL/Rocky/Alma 9 (glibc 2.34).
  - *`debian:bookworm` (glibc 2.36)*: Excludes Ubuntu 22.04 / Linux Mint 21 (glibc 2.35) and RHEL 9.
  - *Pinning CI to `runs-on: ubuntu-24.04`*: Does not fix local Fedora 45 packaging, excludes Ubuntu 22.04 / Debian 12 / LMDE 6, and remains vulnerable to runner sunset schedules.
  - *`cargo-zigbuild`*: Avoids containers but introduces linker/header mismatch risk with system `pkg-config` C dependencies (`freetype-sys`, `fontconfig`, `ring` + `lto = true`) and adds two unpinned external toolchains to maintain.

### Decision 2: Compile only Rust binaries inside the container; keep packaging on the host
- **Choice:** Run only `cargo build --workspace --release --locked --target x86_64-unknown-linux-gnu` inside the `almalinux:9` container, writing directly to `target/x86_64-unknown-linux-gnu/release/`. Keep Python 3.12, VBA add-in rebuilds, `package_native.py`, `dpkg-deb`, and `rpmbuild` on the host (Fedora local / `ubuntu-latest` CI).
- **Rationale:**
  - Avoids installing Python 3.12, `dpkg`, or `rpm-build` inside the build container and keeps `.github/workflows/build-native.yml` actions (`actions/setup-python`, `unittest`, etc.) untouched.
  - `rpmbuild` derives ELF `GLIBC_*` dependencies by inspecting the compiled binaries themselves, so RPMs built on Fedora 45 or Ubuntu 26.04 from container-compiled binaries inherit `GLIBC_2.34`, not the host's glibc.
  - Everyday local `cargo build` / `cargo run` writes to `target/debug/` or `target/release/`, so `target/x86_64-unknown-linux-gnu/release/` stays dedicated to portable release packaging.
- **Permission & SELinux handling:**
  - Store `RUSTUP_HOME=/usr/local/rustup` (world-readable inside the image) and pass a writable `CARGO_HOME` cache volume mounted from the host/runner.
  - Under `podman` (Fedora): run with `--userns=keep-id` and `:Z` volume relabeling when SELinux is enabled so `target/` files retain the invoking user's UID/GID and SELinux context.
  - Under `docker` (Ubuntu / GitHub CI): run with `-u "$(id -u):$(id -g)"` so `target/` files are owned by the runner user rather than `root`.

### Decision 3: Single shared Python build helper (`scripts/packaging/build_linux_portable.py`)
- **Choice:** Implement the container build & run wrapper in Python 3 (`scripts/packaging/build_linux_portable.py`) using only the standard library.
- **Rationale:** Matches existing packaging tooling (`package_native.py`, `check_release.py`, `workspace_version.py`), is easily unit-tested under `tests/python/`, and automatically supports both `podman` and `docker` (`EQNTIDE_CONTAINER_ENGINE` override -> `podman` -> `docker`).
- **Image freshness:** Tag the built container image with a content hash of `scripts/packaging/linux-build.Containerfile` (e.g., `eqntide-linux-builder:<sha256-12>`) so local developers automatically rebuild the image whenever `Containerfile` changes, without rebuilding on unchanged runs.
- **CI caching:** In `.github/workflows/build-native.yml`, cache the container image layers (e.g., via `docker/setup-buildx-action` + `docker/build-push-action` pinned to 40-char commit SHAs with `cache-from: type=gha` / `cache-to: type=gha,mode=max`, `load: true`) and Cargo registry/target cache so repeated CI runs incur minimal container setup overhead.

### Decision 4: Mandatory ELF ABI gate inside `scripts/packaging/package_native.py`
- **Choice:** Add `validate_linux_elf_abi(binary_dir, allow_host_glibc=False)` called from `main()` before staging Linux packages:
  - Uses `readelf -d -V` (from `binutils`) on both `eqntide-cli` and `eqntide-desktop`.
  - Extracts all `GLIBC_<major>.<minor>[.<patch>]` version needs from `.gnu.version_r` and fails if any version exceeds `(2, 34)`.
  - Extracts all `DT_NEEDED` shared library names and fails if any library is outside the per-binary allowlist (`eqntide-cli`: `libc.so.6`, `libm.so.6`, `libgcc_s.so.1`; `eqntide-desktop`: those plus `libfreetype.so.6`, `libfontconfig.so.1`).
  - Supports `--allow-host-glibc` to downgrade the glibc ceiling check to a printed warning for local-only developer builds; CI never passes this flag.
- **Rationale:** Putting the gate in `package_native.py` protects both GitHub CI and local developer packaging from silently shipping host-linked binaries. Keeping `populate()` independent of `readelf` preserves existing stub-binary unit tests in `tests/python/test_native_integration.py`, while dedicated unit tests validate `parse_readelf_output()` / `validate_linux_elf_abi()` against real and synthetic `readelf` fixtures.

### Decision 5: Cross-distro `.deb` smoke tests in `.github/workflows/build-native.yml`
- **Choice:** After `package_native.py --format all` completes in `build-native.yml`, run two lightweight `docker run` checks against digest-pinned `ubuntu:22.04@sha256:...` (glibc 2.35) and `debian:trixie@sha256:...` (glibc 2.41, matching LMDE 7):
  - Mount the emitted `.deb` read-only into the container.
  - Install it via `apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y /pkg/*.deb`.
  - Execute `/usr/bin/eqntide-cli --version` and `/usr/bin/eqntide-desktop --version` and assert both exit `0` and output the expected workspace version.
- **Rationale:** Proves both package dependency resolution (`DEBIAN/control` including `libc6 (>= 2.34)`) and runtime dynamic-linker compatibility on the exact target distro families before artifacts are uploaded or published. Running on every `build-native.yml` invocation (PR + release) adds ~20–40 seconds in parallel with the slower Windows job.

### Decision 6: Supply-chain pinning for Containerfiles and workflow container images
- **Choice:**
  - Pin `FROM` in `scripts/packaging/linux-build.Containerfile` and smoke-test images in `.github/workflows/build-native.yml` to immutable `@sha256:<64-hex>` digests (with human-readable tag comments, e.g., `almalinux:9@sha256:...`).
  - Download `rustup-init` in `linux-build.Containerfile` from a fixed release version URL and verify it against a committed inline SHA-256 digest before executing it.
  - Pin any newly added GitHub Actions (`docker/setup-buildx-action`, `docker/build-push-action`, etc.) to 40-character commit SHAs.
  - Extend `tests/python/test_workflow_security.py` to enforce all three invariants automatically in CI.

## Risks / Trade-offs

- **[Risk] Rust toolchain inside `linux-build.Containerfile` drifts behind `ci.yml`'s `stable` MSRV** -> **Mitigation:** Install `rustup` default `stable` (or allow passing `--rust-version` build arg aligned with CI) and cache layers cleanly; if a Cargo crate requires a newer Rust version, updating the build arg or refreshing the container cache immediately picks it up.
- **[Risk] AlmaLinux 9 `libfreetype.so.6` / `libfontconfig.so.1` minor API differences vs newer distros** -> **Mitigation:** Both libraries maintain strict backward-compatible SONAMEs (`libfreetype.so.6`, `libfontconfig.so.1`) with unversioned symbols verified by `readelf`, and the CI smoke tests verify linking and startup on Ubuntu 22.04 and Debian 13 (Trixie).
- **[Risk] SELinux or rootless `podman` permission issues on Fedora local builds** -> **Mitigation:** Explicitly detect `podman` + SELinux (`selinuxenabled` / `/sys/fs/selinux/enforce`) to apply `:Z` and `--userns=keep-id`, and verify end-to-end on Fedora 45 during implementation.
- **[Risk] `apt-get` in `ubuntu:22.04` / `debian:trixie` smoke containers adds transient network flakiness in CI** -> **Mitigation:** Use `DEBIAN_FRONTEND=noninteractive`, `--no-install-recommends`, and standard `apt-get` retry flags (`-o Acquire::Retries=3`) so transient mirror blips do not break releases.
- **[Risk] Future legitimate `DT_NEEDED` change (e.g., new Linux UI dependency)** -> **Mitigation:** The allowlist error message explicitly prints the newly introduced library so any intentional ABI surface expansion is consciously reviewed and updated in `package_native.py`, `DEBIAN/control`, and RPM `Requires`.
