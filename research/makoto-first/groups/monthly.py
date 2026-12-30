"""Post hoc full-grid reconstruction for the 30-day horizon."""

from pathlib import Path
from concurrent.futures import ProcessPoolExecutor
import hashlib
import sys
import numpy as np

HERE = Path(__file__).resolve().parent
STUDY = HERE.parent
WORK = STUDY.parents[1] / ".cache/makoto-first/v1/groups"
sys.path.insert(0, str(STUDY))
import observations as obs  # noqa: E402
import fit  # noqa: E402
import evaluate  # noqa: E402

MODELS = ("oldMakoto", "halfMarkRidge", "halfMarkCart", "halfMakoto")
EDGES = [0.0001, 0.5]


def one(year):
    effect, tables = fit.tables(year, 30)
    pars = obs.c.curves(30, year)
    indices = [evaluate.NAMES.index(k) for k in MODELS]
    with np.load(evaluate.path(30, year), allow_pickle=False) as tape:
        days = tape["t"]
        checks = tape["daily"][:, :, indices]
    totals = np.zeros((2, 3, 18))
    peak = 0.0
    for j, row in enumerate(obs.grids(30, year)):
        mode, d, soon, factor, ratios, anchor, hot, relative, reports, profile = row
        assert d["t"] == days[j // 2] and mode == j % 2
        hazard = pars[mode, 0] * soon * factor[:, 3]
        b = -np.expm1(-hazard)
        shift = ratios[:, 2] - 1
        old = b + b * (1 - b) * shift
        old_void = -hazard + np.log1p(-b * shift)
        original_mean = old + (soon * factor[:, 3] - b) * ratios[:, 5]
        group = np.searchsorted(EDGES, old, side="right")
        mean = anchor * np.exp(0.5 * np.where(hot, effect[:, 5], effect[:, 2]))
        slot = obs.mark_code(mean, relative, reports, profile)
        probs = tables[slot] * (-np.expm1(-mean))[:, None]
        assert np.all((probs > 0) & (probs < 1) & (probs <= mean[:, None]))
        z = (obs.a.actual(d) > 0).astype(float)

        def sums(v):
            return np.bincount(group, weights=v, minlength=3)

        record = [sums(None), sums(z)]
        for k, p in enumerate((old, *probs.T)):
            m = original_mean if k == 0 else mean
            void = old_void if k == 0 else np.log1p(-p)
            record.extend(
                (
                    sums(m),
                    sums(p),
                    sums((p - z) ** 2),
                    sums(np.where(z, np.log(p), void)),
                )
            )
            saved = checks[mode, j // 2, k]
            delta = max(
                abs(sum(record[-4 + i]) - val)
                for i, val in enumerate(
                    (saved[0], saved[9::3].sum(), saved[4], saved[5])
                )
            )
            assert delta < 1e-7, (year, j, k, delta)
            peak = max(peak, float(delta))
        totals[mode] += np.asarray(record).T
    assert j + 1 == 2 * len(days)
    result = dict(issues=len(days), rows=totals.tolist(), issueError=peak)
    obs.SAVE(WORK / f"{year}.json", result)
    print("checked", year, len(days), peak, flush=True)
    return result


def main():
    sha = hashlib.sha256((HERE / "PLAN.md").read_bytes()).hexdigest()
    assert sha == (HERE / "PLAN.sha256").read_text().split()[0]
    assert obs.READ(STUDY / "results/choice.json")["choice"] == "half"
    WORK.mkdir(exist_ok=True, parents=True)
    years = list(range(2014, 2026, 2)) + [2026]
    with ProcessPoolExecutor(5) as pool:
        rows = dict(zip(map(str, years), pool.map(one, years), strict=True))
    obs.SAVE(HERE / "blocks.json", dict(plan=sha, models=list(MODELS), blocks=rows))


if __name__ == "__main__":
    main()
