"""Check collision refusal, fresh install and reinstall on a clean hosted macOS runner."""

import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile


def check(package):
    if (os.getenv("GITHUB_ACTIONS") != "true" or os.getenv("RUNNER_ENVIRONMENT") != "github-hosted"
            or platform.system() != "Darwin" or platform.machine() != "arm64"):
        raise RuntimeError("Installer checks require an isolated GitHub-hosted Apple Silicon runner")
    app = Path("/Applications/EqnTide.app")
    link = Path("/usr/local/bin/eqntide-cli")
    agent = Path("/Library/LaunchAgents/com.eqntide.EqnTide.bridge.plist")
    if any(os.path.lexists(path) for path in [app, link, agent]):
        raise RuntimeError("Expected a clean runner")
    command = ["sudo", "/usr/sbin/installer", "-pkg", package.resolve(), "-target", "/"]
    subprocess.run(["sudo", "mkdir", "-p", link.parent], check=True)
    with tempfile.TemporaryDirectory() as temporary:
        unrelated = Path(temporary) / "unrelated"
        unrelated.touch()
        subprocess.run(["sudo", "ln", "-s", unrelated, link], check=True)
        try:
            if subprocess.run(command, check=False).returncode == 0:
                raise RuntimeError("Installer accepted a conflicting CLI")
            if link.readlink() != unrelated or app.exists() or agent.exists():
                raise RuntimeError("Collision modified the installation")
        finally:
            if link.is_symlink() and link.readlink() == unrelated:
                subprocess.run(["sudo", "unlink", link], check=True)
    for _ in range(2):
        subprocess.run(command, check=True)
        if not agent.is_file() or link.readlink() != app / "Contents/MacOS/eqntide-cli":
            raise RuntimeError("Missing login agent or unexpected CLI link")
        subprocess.run(["plutil", "-lint", agent, app / "Contents/Info.plist"], check=True)


if __name__ == "__main__":
    check(Path(sys.argv[1]))
