"""Replay earlier reduced fits without loading any one-day forecasts."""

from concurrent.futures import ProcessPoolExecutor
import hashlib
import numpy as np
import fields as f
import learn as l
import native
import run
import report
import study


def score(year):
    h = 7
    fit = f.data.read(f.OUT / f"model-{year}.json")["reduced"]
    assert fit["beta"][1:3] == [0.0, 0.0]
    assert fit["fields"][0]["axes"] == [2, 3]
    beta, grid = map(np.stack, zip(*l.daily(dict(full=fit, reduced=fit)), strict=True))
    assert np.all(grid[:, 0] == 0)
    ledger = f.data.ledger(h, year)
    b = f.data.table("background", h, year)
    z0 = f.base(b["x"])
    active = [f.data.table(k, h, year) for k in ("active", "delayed")]
    times = np.array([d["t"] for d in ledger])
    quarters, tix = np.unique((times / 91.3125).astype(int), return_inverse=True)
    area = np.zeros((2, len(quarters), f.NREG, 3))
    daily = np.zeros((2, len(times), 3))
    hist = np.zeros(f.HIST)
    err = np.zeros(2)
    for i, (d, m, _) in enumerate(native.source(h, year, False)):
        z = z0.copy()
        log = np.log(m / h)
        z[:, 2:4] = f.quantize(
            np.column_stack(((log + 8) / 2, (log - b["x"][:, 0]) / 2))
        )
        rows = []
        for table in active:
            start, end = table["day"].searchsorted([d["t"], d["t"] + 1])
            rows.append(table[start:end][["cell", "x"]])
        z, cells, q = f.combine(z, *rows)
        assert np.all(z[:, :2] == 0) and np.all(q[:, :2] == 0)
        result = np.zeros((2, f.NREG, 8))
        gains = np.zeros((2, 8))
        native.evaluate(
            z, m, f.data.actual(d), beta, grid, cells, q, hist, result, gains, err
        )
        area[:, tix[i]] += result[:, :, :3]
        daily[:, i] = gains[:, :3]
    with (
        np.load(run.path(h, year)) as original,
        np.load(f.data.C / f"scores-7-{year}.npz") as counts,
    ):
        np.testing.assert_array_equal(times, original["t"])
        np.testing.assert_array_equal(quarters, original["quarters"])
        diff = float(np.max(abs(original["coarse"][:, :, :, 3] - area[:, :, :, 0])))
        assert diff < 1e-8
        np.testing.assert_allclose(
            daily[:, :, 0], original["gains"][:, :, 3], atol=1e-8, rtol=0
        )
        increments = original["coarse"][:, :, :, :3] - area
        n = counts["coarse"][:, :, :, :1]
        rows = np.concatenate((n, increments, area), axis=3)
        diffs = original["gains"][:, :, :3] - daily
        annual = {}
        for y in (year, year + 1):
            selection = (times >= f.data.daynum(y)) & (times < f.data.daynum(y + 1))
            if selection.any():
                annual[y] = diffs[:, selection, :].sum(1)
    print("No daily grids", year, diff, flush=True)
    return quarters, rows, annual, diff


def result(records, s, phase):
    sectors = {}
    total = []
    years = {}
    highest = 0.0
    for quarters, rows, annual, diff in records:
        highest = max(highest, diff)
        total.append(rows[s].sum((0, 1)))
        for j, k in enumerate(quarters):
            sectors[k] = sectors.get(k, 0) + rows[s, j]
        for y, v in annual.items():
            years[y] = v[s]
    block = np.concatenate(list(sectors.values()))
    windows = np.stack(total)
    points = windows.sum(0)
    geo = report.draws(block)
    temporal = report.draws(windows, True)
    t = points[1:] / points[0]
    stats = {}
    primary = f.data.read(f.OUT / f"{phase}.json")["7"][f.data.SCENARIOS[s]]
    for j, method in enumerate(("mix", "ridge", "cart")):
        assert abs(primary["gains"]["local_" + method] - t[j + 3] - t[j]) < 1e-8
        stats[method] = dict(
            reduced=float(t[3 + j]),
            increment=float(t[j]),
            positiveYears=int(sum(v[j] > 0 for v in years.values())),
            geographic=report.band(geo[:, j]),
            windows=None if temporal is None else report.band(temporal[:, j]),
            extraMixIncrement=float(t[0] - t[j]),
            pairedGeographic=report.band(geo[:, 0] - geo[:, j]),
            pairedWindow=None
            if temporal is None
            else report.band(temporal[:, 0] - temporal[:, j]),
        )
    return dict(maxError=highest, methods=stats)


if __name__ == "__main__":
    study.check()
    assert f.data.read(f.LOCK)["choice"] == "local"
    assert (
        hashlib.sha256((f.HERE / "CONTROL.md").read_bytes()).hexdigest()
        == (f.HERE / "CONTROL.sha256").read_text().split()[0]
    )
    if not native.SO.exists():
        native.compile_native()
    results = {}
    with ProcessPoolExecutor(2) as pool:
        for phase in ("replay", "extension"):
            loaded = list(pool.map(score, f.data.PHASES[phase]))
            results[phase] = {
                s: result(loaded, i, phase) for i, s in enumerate(f.data.SCENARIOS)
            }
    f.data.save(f.OUT / "control.json", results)
