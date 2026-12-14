"""Supply-chain security checks for GitHub Actions workflows."""

from __future__ import annotations

import pathlib
import re
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
WORKFLOWS_DIR = ROOT / ".github" / "workflows"
LINUX_CONTAINERFILE = ROOT / "scripts" / "packaging" / "linux-build.Containerfile"

USES_LINE_RE = re.compile(r"^\s*(?:-\s*)?uses:\s*([^\s#]+)")
PINNED_ACTION_RE = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_./-]+)?@[0-9a-f]{40}$")
INLINE_SHA256_RE = re.compile(r'echo\s+"[0-9a-f]{64}\s+\$archive"\s*\|\s*sha256sum\s+--check')
PINNED_NSIS_RE = re.compile(r"choco\s+install\s+nsis\s+.*--version=[0-9]+(?:\.[0-9]+)+")
FROM_LINE_RE = re.compile(r"^\s*FROM\s+(?:--\S+\s+)*([^\s]+)", re.IGNORECASE)
PINNED_IMAGE_DIGEST_RE = re.compile(r"^[^\s@]+@sha256:[0-9a-f]{64}$")
REGISTRY_IMAGE_RE = re.compile(r"docker\.io/[A-Za-z0-9_./:-]+(?:@sha256:[0-9a-f]{64})?")
RUSTUP_SHA256_ARG_RE = re.compile(r"^\s*ARG\s+RUSTUP_SHA256=[0-9a-f]{64}\s*$", re.MULTILINE)
RUSTUP_CHECKSUM_RE = re.compile(r'echo\s+"\$\{RUSTUP_SHA256\}\s+/tmp/rustup-init"\s*\|\s*sha256sum\s+--check')


class WorkflowSecurityTests(unittest.TestCase):
    """Verify workflow action pinning, inline tool checksums, and pinned package versions."""

    def test_all_external_uses_are_pinned_to_40_char_commit_shas(self) -> None:
        workflow_files = sorted(WORKFLOWS_DIR.glob("*.yml"))
        expected = {"ci.yml", "build-native.yml", "release.yml"}
        self.assertTrue(
            expected.issubset({path.name for path in workflow_files}),
            f"missing expected workflows in {WORKFLOWS_DIR}",
        )

        external_count = 0
        for workflow in workflow_files:
            lines = workflow.read_text(encoding="utf-8").splitlines()
            for line_num, line in enumerate(lines, start=1):
                match = USES_LINE_RE.match(line)
                if not match:
                    continue
                target = match.group(1).strip("'\"")
                if target.startswith("./"):
                    continue
                external_count += 1
                self.assertRegex(
                    target,
                    PINNED_ACTION_RE,
                    f"{workflow.name}:{line_num} must pin external action to a 40-char lowercase hex SHA: {target}",
                )

        self.assertGreaterEqual(external_count, 10)

    def test_actionlint_verifies_inline_sha256_without_remote_checksums_file(self) -> None:
        ci_text = (WORKFLOWS_DIR / "ci.yml").read_text(encoding="utf-8")
        self.assertNotIn("checksums.txt", ci_text)
        self.assertRegex(
            ci_text,
            INLINE_SHA256_RE,
            "ci.yml must verify actionlint archive against an inline committed SHA-256 digest",
        )

    def test_nsis_fallback_install_pins_explicit_version(self) -> None:
        build_text = (WORKFLOWS_DIR / "build-native.yml").read_text(encoding="utf-8")
        self.assertRegex(
            build_text,
            PINNED_NSIS_RE,
            "build-native.yml must pass an explicit --version to choco install nsis",
        )

    def test_linux_builder_containerfile_pins_base_digest_and_verifies_rustup_sha256(self) -> None:
        text = LINUX_CONTAINERFILE.read_text(encoding="utf-8")
        from_images = []
        for line_num, line in enumerate(text.splitlines(), start=1):
            match = FROM_LINE_RE.match(line)
            if not match:
                continue
            image = match.group(1)
            from_images.append(image)
            self.assertRegex(
                image,
                PINNED_IMAGE_DIGEST_RE,
                f"{LINUX_CONTAINERFILE.name}:{line_num} FROM must pin an immutable @sha256 digest: {image}",
            )
        self.assertGreaterEqual(len(from_images), 1)
        self.assertTrue(
            any("almalinux:9@sha256:" in image for image in from_images),
            "linux-build.Containerfile must pin the AlmaLinux 9 base image digest",
        )
        self.assertRegex(
            text,
            RUSTUP_SHA256_ARG_RE,
            "linux-build.Containerfile must commit a 64-char hex RUSTUP_SHA256 digest",
        )
        self.assertRegex(
            text,
            RUSTUP_CHECKSUM_RE,
            "linux-build.Containerfile must verify /tmp/rustup-init against RUSTUP_SHA256 via sha256sum --check",
        )

    def test_workflow_container_images_are_pinned_to_sha256_digests(self) -> None:
        found_images = []
        for workflow in sorted(WORKFLOWS_DIR.glob("*.yml")):
            text = workflow.read_text(encoding="utf-8")
            for image in REGISTRY_IMAGE_RE.findall(text):
                found_images.append((workflow.name, image))
                self.assertRegex(
                    image,
                    PINNED_IMAGE_DIGEST_RE,
                    f"{workflow.name} must pin container image to an immutable @sha256 digest: {image}",
                )

        build_images = [img for name, img in found_images if name == "build-native.yml"]
        self.assertTrue(
            any("ubuntu:22.04@sha256:" in img for img in build_images),
            "build-native.yml must run cross-distro smoke tests with a digest-pinned ubuntu:22.04 image",
        )
        self.assertTrue(
            any("debian:trixie@sha256:" in img for img in build_images),
            "build-native.yml must run cross-distro smoke tests with a digest-pinned debian:trixie image",
        )


if __name__ == "__main__":
    unittest.main()
