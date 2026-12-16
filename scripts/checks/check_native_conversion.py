"""Compare an installed desktop batch worker and CLI on the same OMML document."""

import argparse
import json
from pathlib import Path
import subprocess
import tempfile
from zipfile import ZipFile


def check(cli, desktop):
    with tempfile.TemporaryDirectory() as scratch:
        work = Path(scratch)
        source = work / "equation.docx"
        with ZipFile(source, "w") as document:
            document.writestr("[Content_Types].xml", '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/></Types>')
            document.writestr("word/document.xml", '<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><w:body><w:p><m:oMath><m:r><m:t>x</m:t></m:r></m:oMath></w:p></w:body></w:document>')
        original = source.read_bytes()
        cli_output = work / "cli.docx"
        subprocess.run([cli, source, "--output", cli_output], check=True, timeout=60)
        request = dict(items=[[0, dict(input=str(source), source_root=None)]],
                       target="mathtype", font_pt=None, overwrite=False, timestamp="")
        check_worker(desktop, request)
        if source.read_bytes() != original:
            raise RuntimeError("Conversion modified the input document")
        with ZipFile(cli_output) as first, ZipFile(work / "equation_mathtype.docx") as second:
            def equations(archive):
                return [archive.read(path) for path in archive.namelist() if path.startswith("word/embeddings/") and path.endswith(".bin")]
            if not equations(first) or equations(first) != equations(second):
                raise RuntimeError("Expected matching embedded MathType equations")


def check_worker(desktop, request):
    # EOF on stdin cancels the worker. Capture stdout in a file so the worker
    # cannot block on a full pipe while the parent waits with stdin open.
    with tempfile.TemporaryFile(mode="w+", encoding="utf-8") as events:
        with subprocess.Popen([desktop, "--batch-worker"], stdin=subprocess.PIPE,
                              stdout=events, text=True, encoding="utf-8") as worker:
            try:
                worker.stdin.write(json.dumps(request) + "\n")
                worker.stdin.flush()
                exit_code = worker.wait(timeout=60)
            except (BrokenPipeError, subprocess.TimeoutExpired) as exc:
                raise RuntimeError("Desktop batch worker did not complete the request") from exc
            finally:
                if worker.poll() is None:
                    worker.kill()
                    worker.wait()
        events.seek(0)
        if exit_code:
            raise RuntimeError(f"Desktop batch worker exited with code {exit_code}: {events.read().strip()}")
        try:
            records = [json.loads(line) for line in events if line.strip()]
            if len(records) != 1:
                raise ValueError(f"expected one result, received {len(records)}")
            item = records[0]["Item"]
            if item["orig_idx"] != 0:
                raise ValueError("result was not for the requested item")
            result = item["result"]
            if "Err" in result:
                raise ValueError(result["Err"])
            output = result["Ok"]
            if output["status"] != "ok" or output["converted"] != 1 or output["errors"] != 0:
                raise ValueError("expected one converted equation and zero errors")
        except (ValueError, KeyError, TypeError) as exc:
            raise RuntimeError(f"Invalid desktop batch result: {exc}") from exc


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path)
    parser.add_argument("desktop", type=Path)
    args = parser.parse_args()
    check(args.cli, args.desktop)
