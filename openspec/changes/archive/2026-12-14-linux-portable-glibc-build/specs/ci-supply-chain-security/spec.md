# Spec Delta: ci-supply-chain-security

## ADDED Requirements

### Requirement: Container images used in packaging and CI are pinned to immutable digests
Every container base image (`FROM`) in repository packaging Containerfiles and every container image reference invoked in `.github/workflows/*.yml` SHALL specify an immutable `@sha256:<64-hex>` digest rather than a mutable tag alone, and any external installer binary downloaded inside a packaging Containerfile SHALL be verified against a committed SHA-256 digest before execution.

#### Scenario: Packaging Containerfile pins base image digest and verifies downloaded rustup-init
- **WHEN** repository security tests inspect `scripts/packaging/linux-build.Containerfile`
- **THEN** the `FROM` instruction references an immutable `@sha256:<64-hex>` digest and any downloaded `rustup-init` binary is verified against an inline committed SHA-256 digest before execution

#### Scenario: CI cross-distro smoke containers pin immutable image digests
- **WHEN** repository security tests inspect `.github/workflows/build-native.yml`
- **THEN** every `ubuntu:22.04` and `debian:trixie` container image reference includes an immutable `@sha256:<64-hex>` digest
