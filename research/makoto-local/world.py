"""Combine independently compressed weekly rings with the portable viewer."""

from pathlib import Path
import json
import sys
import zlib
from base64 import b64decode
from hashlib import sha256
import viewer


def build(path, out):
    raw = path.read_text()
    if "<" in raw:
        raise ValueError("Invalid encoding")
    for chunk, w in zip(
        json.loads(raw), viewer.read("results/snapshot")["widths"], strict=True
    ):
        if (
            len(zlib.decompress(b64decode(chunk, validate=True), wbits=31))
            != 35 * 50 * 4 * w
        ):
            raise ValueError("Volume")
    code = (viewer.HERE / "wide.js").read_text()
    page = (
        viewer.render()
        .replace(
            "</body>",
            f'<script id="rings" type="application/json">{raw}</script><script>{code}</script></body>',
        )
        .replace("<title>Makoto Local", "<title>Makoto Local Worldwide")
    )
    with out.open("x") as f:
        f.write(page)
    print(out, out.stat().st_size, sha256(out.read_bytes()).hexdigest())


if __name__ == "__main__":
    build(*map(Path, sys.argv[1:]))
