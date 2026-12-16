"""Exercise Apple Silicon staging and distribution metadata without Xcode."""

from pathlib import Path
import plistlib
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/packaging"))
import package_macos as mac
import package_native


class MacPackageTests(unittest.TestCase):
    def test_native_dispatch_and_prerelease_label(self):
        with tempfile.TemporaryDirectory() as temporary, patch.object(mac, "package") as package:
            with patch.object(sys, "argv", ["pack", "--target", mac.TARGET, "--output", temporary]), \
                    patch.object(package_native, "resolve_release_version", return_value="1.2.3-beta.1"):
                package_native.main()
            package.assert_called_once_with(ROOT, ROOT / "target" / mac.TARGET / "release",
                                            Path(temporary), "1.2.3-beta.1")

    @unittest.skipIf(sys.platform == "win32", "POSIX symlink layout")
    def test_payload_contains_no_user_credentials(self):
        with tempfile.TemporaryDirectory() as temporary:
            work = Path(temporary)
            binaries = work / "bin"
            binaries.mkdir()
            for name in ("eqntide-cli", "eqntide-desktop"):
                (binaries / name).write_bytes(b"test")
            payload = work / "root"
            contents = mac.stage(ROOT, binaries, payload, "1.2.3-beta.1")
            info = plistlib.loads((contents / "Info.plist").read_bytes())
            self.assertEqual(info["CFBundleShortVersionString"], "1.2.3")
            self.assertEqual(info["CFBundleURLTypes"][0]["CFBundleURLSchemes"], ["eqntide"])
            for host in ("wps-docs", "wps-slides"):
                self.assertTrue((contents / "Resources" / host / "index.html").is_file())
            self.assertEqual(list(contents.rglob("bridge-token.js")), [])
            self.assertEqual(list(contents.rglob("bridge.token")), [])
            self.assertEqual(str((payload / "usr/local/bin/eqntide-cli").readlink()), mac.CLI)
            for script in ("probe_macos_wps.sh", "uninstall-macos.sh"):
                self.assertTrue((contents / "Resources" / script).is_file())
            agent = next((payload / "Library/LaunchAgents").glob("*.plist"))
            self.assertEqual(plistlib.loads(agent.read_bytes())["ProgramArguments"], [mac.CLI, "--server"])
            self.assertTrue((contents / "MacOS/eqntide-cli").is_file())
            self.assertTrue((contents / "MacOS/eqntide-desktop").is_file())

    def test_architecture_gate(self):
        for slices in ["x86_64", "arm64 x86_64", "arm64e", ""]:
            with patch("subprocess.check_output", return_value=slices), self.assertRaises(ValueError):
                mac.require_arm64("binary")
        with patch("subprocess.check_output", return_value="arm64\n"):
            mac.require_arm64("binary")

    def test_upgrade_order(self):
        labels = ["1.2.3-beta.1", "1.2.3-beta.2", "1.2.3-rc.1", "1.2.3", "1.2.4-beta.1"]
        versions = [tuple(map(int, mac.receipt_version(label).split("."))) for label in labels]
        self.assertEqual(versions, sorted(set(versions)))

    @unittest.skipIf(sys.platform == "win32", "POSIX symlink layout")
    def test_package_tool_sequence_and_atomic_failure(self):
        with tempfile.TemporaryDirectory() as temporary:
            work = Path(temporary)
            for name in ("eqntide-cli", "eqntide-desktop"):
                (work / name).write_bytes(b"arm64 fixture")
            calls = []

            def simulate(*args):
                calls.append(args[:2])
                if args[:2] == ("pkgbuild", "--analyze"):
                    args[-1].write_bytes(plistlib.dumps([{"BundleIsRelocatable": True}]))
                if args[:2] == ("pkgbuild", "--root"):
                    components = plistlib.loads(args[args.index("--component-plist") + 1].read_bytes())
                    self.assertFalse(components[0]["BundleIsRelocatable"])
                    args[-1].touch()
                if args[:2] == ("productbuild", "--synthesize"):
                    self.assertEqual(plistlib.loads(args[3].read_bytes()), {"arch": ["arm64"], "os": ["11.0"]})
                    self.assertTrue(args[5].is_file())
                    args[-1].touch()
                if args[:2] == ("productbuild", "--distribution"):
                    self.assertTrue(args[2].is_file())
                    args[-1].write_bytes(b"fixture package")

            release = "1.2.3-beta.1"
            output = work / "dist"
            destination = package_native.output_directory(output, mac.TARGET, release)
            artifact = destination / "eqntide-1.2.3-beta.1-macos-arm64.pkg"
            with patch.object(mac.platform, "system", return_value="Darwin"), \
                    patch.object(mac.platform, "machine", return_value="arm64"), \
                    patch.object(mac, "require_arm64"), patch.object(mac, "run", side_effect=simulate):
                mac.package(ROOT, work, output, release)
                self.assertEqual(artifact.read_bytes(), b"fixture package")
                self.assertEqual(calls.count(("codesign", "--force")), 3)
                self.assertLess(calls.index(("codesign", "--verify")), calls.index(("pkgbuild", "--root")))
                with patch.object(mac, "run", side_effect=OSError("failure")), self.assertRaises(OSError):
                    mac.package(ROOT, work, output, release)
                self.assertEqual(list(destination.iterdir()), [artifact])
                self.assertEqual(artifact.read_bytes(), b"fixture package")

    def test_macos_wps_bundle_and_independent_probe(self):
        import shutil
        import subprocess
        import xml.etree.ElementTree as elements
        with tempfile.TemporaryDirectory() as temporary:
            resources = Path(temporary)
            mac.stage_wps(ROOT, resources)
            for host in ("wps-docs", "wps-slides", "wps-probe"):
                directory = resources / host
                ribbon = elements.parse(directory / "ribbon.xml")
                buttons = ribbon.findall(".//{*}button")
                self.assertEqual(len(buttons), 1 if host == "wps-probe" else 4)
                self.assertTrue((directory / "main.js").is_file())
                self.assertFalse((directory / "bridge-token.js").exists())
            if shutil.which("node"):
                subprocess.run(["node", ROOT / "tests/wps/test_macos_payload.js", resources], check=True)
