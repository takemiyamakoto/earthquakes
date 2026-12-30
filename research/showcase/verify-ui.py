"""Exercise the compiled offline replay under a non-root prefix with Playwright CLI."""

import http.server
import os
from pathlib import Path
import shutil
import subprocess
import threading

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / ".cache/showcase/v1/ui-check"
PREFIX = "/seismic-atlas/"


class Handler(http.server.SimpleHTTPRequestHandler):
    def translate_path(self, path):
        # Expose only the offline study and its local typeface.
        url = path.split("?", 1)[0]
        if url.startswith(PREFIX):
            f = (ROOT / url[len(PREFIX) :]).resolve()
            if f.is_relative_to(HERE / "replay") or f in {
                HERE / "README.md",
                HERE / "METHODS.md",
                HERE / "CREDITS.md",
                HERE / "results/verdict.json",
                HERE / "tides/viewer.html",
            }:
                return str(f)
        return str(OUT / "missing")

    def log_message(self, *args):
        pass


def browser(*args):
    cli = os.environ.get("PLAYWRIGHT_CLI") or shutil.which("playwright-cli")
    if not cli:
        raise SystemExit(
            "Install the Playwright CLI or set PLAYWRIGHT_CLI to the executable."
        )
    result = subprocess.run(
        [cli, "-s=atlas-forecast-offline", *args],
        cwd=OUT,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )
    print(result.stdout)
    if result.returncode or "### Error" in result.stdout:
        raise RuntimeError(args)
    return result.stdout


def main():
    (OUT / "output/playwright").mkdir(parents=True, exist_ok=True)
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            browser(
                "open",
                f"http://127.0.0.1:{server.server_port}{PREFIX}research/showcase/replay/",
            )
            result = browser("run-code", "--filename=" + str(HERE / "verify-ui.js"))
            if "Verified synchronized" not in result:
                raise RuntimeError("incomplete checks")
        finally:
            server.shutdown()
            browser("close")


if __name__ == "__main__":
    main()
