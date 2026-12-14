# Portable Linux x86_64 release builder targeting the AlmaLinux 9 (glibc 2.34) ABI baseline.
# Pin base image digest and rustup-init checksum per ci-supply-chain-security.
FROM docker.io/library/almalinux:9@sha256:02df05719ef287ebd0df0a1eedb9172a00bd70703aed7b25660e426b8e0d6047

ARG RUSTUP_VERSION=1.29.3
ARG RUSTUP_SHA256=b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55
ARG RUST_TOOLCHAIN=stable

ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin

RUN dnf install -y \
        ca-certificates \
        fontconfig-devel \
        freetype-devel \
        gcc \
        gcc-c++ \
        gzip \
        libX11-devel \
        libXi-devel \
        libXrandr-devel \
        libxkbcommon-devel \
        mesa-libGL-devel \
        pkgconf-pkg-config \
        tar \
        wayland-devel \
    && dnf clean all \
    && rm -rf /var/cache/dnf

RUN set -euo pipefail \
    && curl -fsSL "https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/x86_64-unknown-linux-gnu/rustup-init" -o /tmp/rustup-init \
    && echo "${RUSTUP_SHA256}  /tmp/rustup-init" | sha256sum --check - \
    && chmod +x /tmp/rustup-init \
    && /tmp/rustup-init -y --no-modify-path --profile minimal --default-toolchain "${RUST_TOOLCHAIN}" --target x86_64-unknown-linux-gnu \
    && rm -f /tmp/rustup-init \
    && chmod -R a+rX /usr/local/rustup /usr/local/cargo \
    && rustc --version \
    && cargo --version

WORKDIR /workspace
