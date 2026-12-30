"""Withhold future rows and make outcome access fail during earlier prediction."""

from pathlib import Path
import csv
from tempfile import TemporaryDirectory
from unittest.mock import patch
from itertools import islice
import hashlib

import numpy as np

import observations as o
import history
import fit


def truncate(root):
    files = []
    removed = 0
    for source in o.spatial.CATALOGS:
        path = root / source.name
        files.append(path)
        with source.open() as f, path.open("w") as g:
            rows = csv.reader(f)
            writer = csv.writer(g)
            header = next(rows)
            writer.writerow(header)
            t = header.index("time")
            for row in rows:
                if row[t][:10] < "2012-01-01":
                    writer.writerow(row)
                else:
                    removed += 1
    with patch.object(o.spatial, "CATALOGS", files):
        catalog = o.spatial.earlier(2012)
    return removed, history.features(2012, catalog)


def forecast(row, effects, marks):
    _, _, _, _, _, anchor, hot, relative, report, profile = row
    out = []
    for k in range(3):
        m = anchor * np.exp(0.5 * np.where(hot, effects[:, 3 + k], effects[:, k]))
        q = marks[o.mark_code(m, relative, report, profile), k]
        out.extend([m, -np.expm1(-m) * q])
    return np.column_stack(out)


def check(root):
    assert (
        o.a.digest(o.HERE / "DELETION.md")
        == (o.HERE / "DELETION.sha256").read_text().split()[0]
    )
    removed, x = truncate(root)
    original = history.load(2012)
    np.testing.assert_array_equal(x, original)
    oracle = o.a.grids

    def poisoned(*args):
        for d, m, z in oracle(*args):
            yield dict(d, n=-7, occupied=-11), m, z

    record = {}
    count = 0
    for h in o.DAYS:
        args = fit.tables(2012, h)
        normal = [forecast(v, *args) for v in islice(o.grids(h, 2012), 2)]
        with (
            patch.object(o.a, "grids", poisoned),
            patch.object(o.a, "actual", side_effect=ValueError("Future outcome")),
            patch.object(o.a, "labels", side_effect=ValueError("Future labels")),
            patch.object(history, "load", return_value=x.astype(float)),
        ):
            rates, tbl = fit.tables(2012, h)
            for k, row in enumerate(islice(o.grids(h, 2012), 2)):
                assert row[1]["n"] < 0 and row[1]["occupied"] < 0
                alt = forecast(row, rates, tbl)
                np.testing.assert_array_equal(alt, normal[k])
                count += alt.size
                record[f"{h}-{o.MODES[k]}"] = hashlib.sha256(alt.tobytes()).hexdigest()
        print(h, count, flush=True)
    assert count == o.N * 36
    return dict(
        removed=removed, features=x.size, compared=count, maxAbsolute=0.0, sha256=record
    )


if __name__ == "__main__":
    with TemporaryDirectory(dir=o.CACHE) as folder:
        output = check(Path(folder))
    o.SAVE(o.OUT / "deletion.json", output)
    print(output["removed"], output["compared"])
