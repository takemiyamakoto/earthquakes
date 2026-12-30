"""Repeat the January 2012 forecast on in-memory prefixes with labels removed."""

from contextlib import ExitStack
from datetime import date
import csv
import hashlib
import io
import json
import sys
from unittest.mock import patch

import reconstruct as check
import numpy as np

sys.path.insert(0, str(check.WORK))
import common  # noqa: E402
import learn  # noqa: E402
import spatial  # noqa: E402

YEAR = 2012
DAY = date(YEAR, 1, 1)
T = check.source.daynum(YEAR)
HORIZONS = (1, 7, 30)


class Prefix:
    """File-like substitute, never exposing rows on or after the issue."""

    def __init__(self, path):
        self.path = path
        self.removed = 0
        self.kept = 0

    def open(self):
        data = io.StringIO()
        writer = csv.writer(data)
        with self.path.open() as f:
            rows = csv.reader(f)
            header = next(rows)
            writer.writerow(header)
            ix = header.index("time")
            for row in rows:
                if date.fromisoformat(row[ix][:10]) >= DAY:
                    self.removed += 1
                else:
                    writer.writerow(row)
                    self.kept += 1
        data.seek(0)
        return data


def refit():
    fits = {}
    allowed = {
        check.CACHE / f"{name}-{year}.npz"
        for year in range(2004, YEAR, 2)
        for name in ("mass", "spatial")
    }
    requested = set()
    loader = np.load
    ledger = check.source.ledger

    def earlier(path, *args, **kw):
        check.require(path in allowed, "current or later training input")
        requested.add(path)
        return loader(path, *args, **kw)

    def earlier_days(h, y):
        check.require(y < YEAR, "current or later training labels")
        days = ledger(h, y)
        check.require(days[-1]["ends"] <= T, "late training label")
        return days

    def output(path, value):
        check.require(
            path == learn.OUT / f"fits/{YEAR}-{value['head']}.json", "unexpected write"
        )
        fits[path] = value

    with (
        patch.object(learn, "save", output),
        patch.object(np, "load", earlier),
        patch.object(check.source, "ledger", earlier_days),
    ):
        for name in check.HEADS:
            learn.fit((YEAR, name))
    check.require(allowed == requested and len(fits) == 3, "missing history or fit")
    for path, model in fits.items():
        encoded = (
            json.dumps(model, separators=(",", ":"), allow_nan=False) + "\n"
        ).encode()
        check.require(encoded == path.read_bytes(), ("changed fit", model["head"]))
    return fits


def without_labels(rows):
    cleared = rows.copy()
    for k in ("mu", "y", "n"):
        if k in rows.dtype.names:
            cleared[k] = 0
    return cleared


def temporal_inputs(prefix):
    matrices = {}
    a = check.source
    table = a.table

    def in_memory(path, **values):
        check.require(path == check.CACHE / f"spatial-{YEAR}.npz", "unexpected output")
        matrices.update(values)

    def background(part, h, y):
        check.require((part, h, y) == ("background", 1, YEAR), "wrong static input")
        return without_labels(table(part, h, y))

    with (
        patch.object(spatial, "CATALOGS", prefix),
        patch.object(spatial, "pack", in_memory),
        patch.object(a, "table", background),
    ):
        spatial.prepare(YEAR)
    with np.load(check.CACHE / f"spatial-{YEAR}.npz", allow_pickle=False) as original:
        check.require(
            int(matrices["last"]) == int(original["last"]) < T - 2,
            "wrong historical boundary",
        )
        check.require(
            original["x"].tobytes() == matrices["x"].tobytes(),
            "changed spatial features",
        )
    return matrices["x"].astype(float)


def issue_inputs(h, s):
    a = check.source
    prior = common.factor(common.old(h, YEAR, s, True), T)
    rows = a.dynamic(h, YEAR, s)
    mask = rows["day"] == T
    first = without_labels(rows[mask])
    fixed = without_labels(a.table("background", h, YEAR))
    check.require(np.all(first["day"] == T), "late report")
    return prior, first, fixed, int((~mask).sum())


def forecast(mu, offset, ratios, params, h):
    old = mu * offset.T
    shape = ratios.T.reshape(3, 3, check.N)
    for j, (m, p, _) in enumerate(
        check.forecasts(mu, old, shape, h, params["q"], params["parameters"])
    ):
        if j >= 5:
            yield np.stack([m, p])


def masked(h, scenario, first, fixed):
    def static(part, span, y):
        check.require((part, span, y) == ("background", h, YEAR), "wrong source")
        return fixed

    def dynamic(span, y, s):
        check.require((span, y, s) == (h, YEAR, scenario), "wrong active data")
        return first

    def forbidden(*args):
        raise ValueError("requested label")

    with ExitStack() as stack:
        for key, operation in (
            ("table", static),
            ("dynamic", dynamic),
            ("labels", forbidden),
            ("actual", forbidden),
            ("ledger", forbidden),
        ):
            stack.enter_context(patch.object(check.source, key, operation))
        return common.factor(common.old(h, YEAR, scenario, True), T)


def run():
    plan = check.digest(check.HERE / "DELETION.md")
    check.require(
        plan == (check.HERE / "DELETION.sha256").read_text().split()[0], "deletion plan"
    )
    files = [Prefix(p) for p in spatial.CATALOGS]
    x = temporal_inputs(files)
    fits = refit()
    normal = learn.ratios(YEAR)
    with (
        patch.object(learn, "read", fits.__getitem__),
        patch.object(learn, "load", lambda y: {YEAR: x}[y]),
    ):
        repeated = learn.ratios(YEAR)
    np.testing.assert_array_equal(normal, repeated)
    stored = check.read(check.PREVIOUS / "results/dev.json")
    params = {
        (h, i): stored[s][str(h)]["curves"][str(YEAR)]
        for h in HORIZONS
        for i, s in enumerate(("revised", "delayed"))
    }
    del stored
    summary = {}
    total = 0
    for h in HORIZONS:
        day, mu, _ = next(check.source.grids(h, YEAR, False))
        check.require(day["t"] == T, "wrong issue")
        rows = {}
        for i, name in enumerate(("revised", "delayed")):
            old, first, background, dropped = issue_inputs(h, i)
            alternate = masked(h, i, first, background)
            prior_error = check.error(old, alternate, 1e-12)
            expected = forecast(mu, old, normal, params[h, i], h)
            actual = forecast(mu, alternate, repeated, params[h, i], h)
            differences = 0
            peak = 0.0
            hash_values = hashlib.sha256()
            for before, after in zip(expected, actual, strict=True):
                total += check.N
                peak = max(peak, check.error(before, after, 1e-12))
                differences += int(np.count_nonzero(before != after))
                hash_values.update(after.tobytes())
            rows[name] = dict(
                currentRows=len(first),
                discardedLaterRows=dropped,
                offsetError=prior_error,
                changedValues=differences,
                maximum=peak,
                sha256=hash_values.hexdigest(),
            )
        summary[str(h)] = dict(targetLabels=day["n"], comparisons=rows)
        print("checked", h, flush=True)
    check.require(total == check.N * 36, "incomplete probe")
    out = dict(
        plan=plan,
        issue=str(DAY),
        removed={v.path.name: v.removed for v in files},
        exactSpatialMatrix=True,
        exactRefits=3,
        exactMultipliers=True,
        countProbabilityPairs=total,
        horizons=summary,
    )
    raw = (json.dumps(out, separators=(",", ":"), allow_nan=False) + "\n").encode()
    dest = check.HERE / "deletion.json"
    if dest.exists():
        check.require(dest.read_bytes() == raw, "existing deletion probe differs")
    else:
        with dest.open("xb") as f:
            f.write(raw)
    print("Verified", total, "count/probability pairs")


if __name__ == "__main__":
    run()
