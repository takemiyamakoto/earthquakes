"""Run the standalone comparison page with Playwright CLI at a project prefix."""

import http.server
import json
from snapshot import fixtures
import os
from pathlib import Path
import shutil
import subprocess
import threading

HERE = Path(__file__).resolve().parent
OUT = HERE.parents[1] / ".cache/makoto-local/v1/ui"
CLI = os.environ.get("PLAYWRIGHT_CLI") or shutil.which("playwright-cli")
if not CLI:
    raise SystemExit("Set PLAYWRIGHT_CLI to a local executable")


class Handler(http.server.SimpleHTTPRequestHandler):
    def translate_path(self, path):
        return str(
            HERE / "index.html" if path == "/atlas/makoto-local/" else OUT / "missing"
        )

    def log_message(self, *args):
        pass


def run(*args):
    p = subprocess.run(
        [CLI, "-s=atlas-study-06", *args],
        cwd=OUT,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    print(p.stdout)
    if p.returncode or "### Error" in p.stdout:
        raise RuntimeError("Viewer test failed")
    return p.stdout


if __name__ == "__main__":
    (OUT / "output/playwright").mkdir(parents=True, exist_ok=True)
    script = OUT / "check.js"
    script.write_text(
        (HERE / "check-view.js")
        .read_text()
        .replace("FIXTURE_LIST", json.dumps(fixtures()))
    )
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            run("open", f"http://127.0.0.1:{server.server_port}/atlas/makoto-local/")
            if "Verified selection" not in run("run-code", "--filename=" + str(script)):
                raise ValueError("Missing result")
        finally:
            server.shutdown()
            run("close")
