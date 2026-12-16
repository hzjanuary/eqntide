"""Prepare self-contained JavaScript entry points for WPS on macOS."""

from html.parser import HTMLParser
from pathlib import Path
import shutil
from xml.etree import ElementTree

HOSTS = ("wps-docs", "wps-slides")
ICONS = {
    "btnInsertEquation": ("pencil-plus-32.png", "insert.png"),
    "btnEditEquation": ("edit-32.png", "edit.png"),
    "btnToggleLatex": ("tex-32.png", "latex.png"),
    "btnBatchConverter": ("file-type-docx-32.png", "batch.png"),
}


class Scripts(HTMLParser):
    """Read the same ordered script list used by the other platforms."""

    def __init__(self):
        super().__init__()
        self.sources = []

    def handle_starttag(self, tag, attrs):
        if tag == "script":
            self.sources.append(dict(attrs)["src"])


def stage_wps(root: Path, resources: Path):
    """Generate macOS-only payloads. Keep source JS and other distributions unchanged."""
    support = root / "scripts/packaging/macos-wps"
    for host in HOSTS:
        source = root / "addins" / host
        destination = resources / host
        destination.mkdir(parents=True)
        scripts = Scripts()
        scripts.feed((source / "index.html").read_text(encoding="utf-8"))
        if scripts.sources[-1:] != ["main.js"] or len(set(scripts.sources)) != len(scripts.sources):
            raise ValueError(f"Unexpected WPS entry order for {host}")
        parts = []
        for relative in scripts.sources[:-1]:
            script = (source / relative).resolve()
            if script.parent != (source / "scripts").resolve() or script.suffix != ".js":
                raise ValueError(f"Unexpected WPS script {relative}")
            parts.append(script.read_text(encoding="utf-8"))
        parts.append((support / "callbacks.js").read_text(encoding="utf-8"))
        bundle = "\n;\n".join(parts)
        ribbon = ElementTree.parse(source / "ribbon.xml")
        buttons = {button.attrib["id"]: button for button in ribbon.iterfind(".//{*}button")}
        if buttons.keys() != ICONS.keys():
            raise ValueError(f"Unexpected WPS buttons for {host}")
        for control, (filename, alias) in ICONS.items():
            buttons[control].set("getEnabled", "EqnTideEnabled")
            original = "assets/icons/" + filename
            if original not in bundle:
                raise ValueError(f"Missing WPS image mapping for {control}")
            shutil.copyfile(source / original, destination / alias)
            bundle = bundle.replace(original, alias)
        (destination / "main.js").write_text(bundle, encoding="utf-8")
        ElementTree.register_namespace("", "http://schemas.microsoft.com/office/2006/01/customui")
        ribbon.write(destination / "ribbon.xml", encoding="utf-8")
        if (source / "toggle-progress.html").exists():
            shutil.copyfile(source / "toggle-progress.html", destination / "toggle-progress.html")
            (destination / "scripts").mkdir()
            shutil.copyfile(source / "scripts/progress.js", destination / "scripts/progress.js")
        shutil.copyfile(support / "index.html", destination / "index.html")
    shutil.copytree(support / "probe", resources / "wps-probe")
    shutil.copyfile(support / "index.html", resources / "wps-probe/index.html")


def make_trial(root: Path, destination: Path):
    """Build a token-free diagnostic archive for Macs using an older installer."""
    import tempfile
    import zipfile

    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination.parent) as temporary:
        work = Path(temporary)
        resources = work / "trial"
        stage_wps(root, resources)
        shutil.copyfile(root / "scripts/packaging/macos-wps/TESTING.vi.md", resources / "README.vi.md")
        for name in ("LICENSE", "NOTICE"):
            shutil.copyfile(root / name, resources / name)
        archive = work / "trial.zip"
        with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as bundle:
            for entry in sorted(resources.rglob("*")):
                if entry.is_file():
                    bundle.write(entry, entry.relative_to(resources))
        archive.replace(destination)


if __name__ == "__main__":
    repo = Path(__file__).resolve().parents[2]
    output = repo / "dist/eqntide-wps-macos-test.zip"
    make_trial(repo, output)
    print(output)
