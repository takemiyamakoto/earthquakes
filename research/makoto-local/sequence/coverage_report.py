"""Fixed-area hit counts and paired two-year resamples."""

from itertools import product
import numpy as np
import trail as t
import seal_sequence
import sequence_report as sr
import score_path as s
import coverage_path as cover


def summarize(phase, h, i):
    choice = sr.selection()["choice"]
    keys = (
        "Soon",
        "halfMakoto",
        *[f"sequence-{choice}-{k}" for k in ("ridge", "cart", "makoto")],
    )
    windows = []
    err = []
    for y in t.PHASES[phase]:
        with np.load(s.prior(h, y)) as old, np.load(cover.path(y)) as d:
            hits = d[str(h)][i]
            totals = old["labels"][:, :2].sum(0)
            baseline = old["daily"][i]
            np.testing.assert_array_equal(hits[:, 2:4], baseline[:, s.SOURCE, 6:8])
            err.append(np.abs(hits[:, :2] - baseline[:, s.SOURCE, :2]).max())
            windows.append(
                np.r_[totals, baseline[:, 0, 6:8].sum(0), hits[:, 2:].sum(0)]
            )
    windows = np.array(windows).astype(int)
    data = windows.sum(0)
    total, occupied = map(int, data[:2])
    each = data[2:].reshape(len(keys), 2)
    result = {}
    draws = None
    if len(windows) > 1:
        n = len(windows)
        ix = np.asarray(list(product(range(n), repeat=n)))
        sums = windows[ix].sum(1)
        draws = sums[:, 2::2] / sums[:, [0]]
    for j, k in enumerate(keys):
        events, cells = map(int, each[j])
        result[k] = dict(
            hits=events,
            occupiedHits=cells,
            misses=total - events,
            occupiedMisses=occupied - cells,
            share=events / total,
            difference=(int(each[-1, 0]) - events) / total,
            window=None
            if draws is None
            else np.quantile(draws[:, -1] - draws[:, j], [0.025, 0.975]).tolist(),
        )
    return dict(
        events=total,
        occupied=occupied,
        areaCells=6520,
        maximumError=float(max(err)),
        methods=result,
    )


if __name__ == "__main__":
    seal_sequence.check()
    results = {
        p: {
            mode: {str(h): summarize(p, h, i) for h in t.DAYS}
            for i, mode in enumerate(t.SCENARIOS)
        }
        for p in t.PHASES
    }
    t.c.save(t.OUT / "coverage.json", results)
