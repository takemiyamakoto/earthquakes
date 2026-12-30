"""Check the previous forecasts under length-matched masking at the 2012 boundary."""

import json

import deletion as probe
import numpy as np
from reconstruct import HERE, digest, error, read, require


def pad(first, removed):
    data = np.zeros(len(first) + removed, dtype=first.dtype)
    data[: len(first)] = first
    data["day"][len(first) :] = probe.T + 1
    return data


def run():
    plan = digest(HERE / "PADDING.md")
    require(plan == (HERE / "PADDING.sha256").read_text().split()[0], "padding plan")
    original = read(HERE / "deletion.json")
    recorded = {}
    for h in probe.HORIZONS:
        by_mode = {}
        for s, name in enumerate(("revised", "delayed")):
            full, first, fixed, dropped = probe.issue_inputs(h, s)
            short = probe.masked(h, s, first, fixed)
            blank = probe.masked(h, s, pad(first, dropped), fixed)
            peak = error(full, short, 1e-12)
            previous = original["horizons"][str(h)]["comparisons"][name]
            require(previous["discardedLaterRows"] == dropped, "size mismatch")
            require(previous["offsetError"] == peak, "did not reproduce")
            by_mode[name] = dict(
                shortError=peak,
                shortDifferences=int(np.count_nonzero(short != full)),
                paddedError=error(full, blank, 1e-12),
                paddedDifferences=int(np.count_nonzero(blank != full)),
            )
            print(h, name, by_mode[name], flush=True)
        recorded[str(h)] = by_mode
    out = (
        json.dumps(
            dict(plan=plan, horizons=recorded), separators=(",", ":"), allow_nan=False
        )
        + "\n"
    ).encode()
    path = HERE / "padding.json"
    if path.exists():
        require(path.read_bytes() == out, "different padding record")
    else:
        with path.open("xb") as f:
            f.write(out)


if __name__ == "__main__":
    run()
