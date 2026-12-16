"""Build the unsigned Apple Silicon installer on a native macOS host."""

from pathlib import Path
import platform
import plistlib
import re
import shutil
import subprocess
import tempfile

from macos_wps import stage_wps

TARGET = "aarch64-apple-darwin"
MIN_OS = "11.0"
BUNDLE = "com.eqntide.EqnTide"
APP = Path("Applications/EqnTide.app/Contents")
CLI = "/" + str(APP / "MacOS/eqntide-cli")


def receipt_version(release):
    """Order beta, rc and stable receipts while retaining the tag on the asset."""
    base, _, suffix = release.partition("-")
    match = re.fullmatch(r"(beta|rc)\.(\d+)", suffix)
    rank = 999999 if not suffix else 0
    if match:
        serial = int(match[2])
        if serial >= 400000:
            raise ValueError("Pre-release serial exceeds installer range")
        rank = (1 if match[1] == "beta" else 400001) + serial
    return f"{base}.{rank}"


def require_arm64(binary):
    """Reject universal binaries as well as Intel-only builds."""
    slices = subprocess.check_output(["lipo", "-archs", binary], text=True).split()
    if slices != ["arm64"]:
        raise ValueError(f"Expected only arm64 in {binary}, found {slices}")


def stage(root, binaries, payload, release):
    """Populate the temporary installer tree without any user state."""
    contents = payload / APP
    executables = contents / "MacOS"
    resources = contents / "Resources"
    executables.mkdir(parents=True)
    for name in ("eqntide-cli", "eqntide-desktop"):
        shutil.copy2(binaries / name, executables / name)
    stage_wps(root, resources)
    for script in ("checks/probe_macos_wps.sh", "install/uninstall-macos.sh"):
        shutil.copy2(root / "scripts" / script, resources)
    for name in ("LICENSE", "NOTICE"):
        shutil.copy2(root / name, resources)
    info = dict(CFBundleIdentifier=BUNDLE, CFBundleName="EqnTide",
                CFBundleExecutable="eqntide-desktop", CFBundlePackageType="APPL",
                CFBundleShortVersionString=release.split("-")[0],
                CFBundleVersion=release.split("-")[0], CFBundleIconFile="EqnTide.icns",
                LSMinimumSystemVersion=MIN_OS, NSHighResolutionCapable=True,
                CFBundleURLTypes=[dict(CFBundleURLName=BUNDLE, CFBundleURLSchemes=["eqntide"])])
    (contents / "Info.plist").write_bytes(plistlib.dumps(info))
    link = payload / "usr/local/bin/eqntide-cli"
    link.parent.mkdir(parents=True)
    link.symlink_to(CLI)
    agent = payload / f"Library/LaunchAgents/{BUNDLE}.bridge.plist"
    agent.parent.mkdir(parents=True)
    agent.write_bytes(plistlib.dumps(dict(Label=BUNDLE + ".bridge", RunAtLoad=True,
                                         LimitLoadToSessionType="Aqua", ProgramArguments=[CLI, "--server"])))
    return contents


def run(*args):
    subprocess.run(args, check=True)


def package(root, binaries, output, release):
    """Stage, sign from the inside out and publish the completed package atomically."""
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise ValueError("Packaging requires an Apple Silicon Mac")
    for name in ("eqntide-cli", "eqntide-desktop"):
        require_arm64(binaries / name)
    destination = output.resolve() / "macos" / release
    destination.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination) as temporary:
        work = Path(temporary)
        payload = work / "root"
        contents = stage(root, binaries, payload, release)
        icons = work / "EqnTide.iconset"
        icons.mkdir()
        for size in (16, 32, 128, 256, 512):
            for scale, suffix in ((1, ""), (2, "@2x")):
                pixels = str(size * scale)
                run("sips", "-z", pixels, pixels, root / "assets/brand/icon.png",
                    "--out", icons / f"icon_{size}x{size}{suffix}.png")
        run("iconutil", "-c", "icns", icons, "-o", contents / "Resources/EqnTide.icns")
        for executable in sorted((contents / "MacOS").iterdir()):
            run("codesign", "--force", "--sign", "-", executable)
        run("codesign", "--force", "--sign", "-", contents.parent)
        run("codesign", "--verify", "--strict", "--deep", contents.parent)
        components = work / "components.plist"
        run("pkgbuild", "--analyze", "--root", payload, components)
        entries = plistlib.loads(components.read_bytes())
        for entry in entries:
            entry.update(BundleIsRelocatable=False, BundleOverwriteAction="upgrade")
        components.write_bytes(plistlib.dumps(entries))
        run("pkgbuild", "--root", payload, "--component-plist", components,
            "--identifier", BUNDLE + ".pkg", "--version", receipt_version(release),
            "--scripts", root / "scripts/packaging/macos-scripts",
            "--install-location", "/", work / "payload.pkg")
        requirements = work / "requirements.plist"
        requirements.write_bytes(plistlib.dumps({"arch": ["arm64"], "os": [MIN_OS]}))
        artifact = work / f"eqntide-{release}-macos-arm64.pkg"
        distribution = work / "Distribution.xml"
        run("productbuild", "--synthesize", "--product", requirements,
            "--package", work / "payload.pkg", distribution)
        run("productbuild", "--distribution", distribution, "--package-path", work, artifact)
        print(artifact.replace(destination / artifact.name))
