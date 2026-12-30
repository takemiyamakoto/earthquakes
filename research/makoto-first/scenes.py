"""September and two contrasting issues from the earlier 30-day evaluation."""

from datetime import date, timedelta
import sys
import numpy as np
import observations as o
from observations import a, c, HERE, OUT, READ, SAVE, MODES, past


def around(i):
    ring = int(a.START.searchsorted(i, side="right") - 1)
    cells = []
    for j in range(ring + 4, ring - 5, -1):
        width = int(a.WIDTH[j])
        lat = np.rad2deg(np.arcsin((2 * a.START[j] + width) / o.N - 1))
        mid = int((a.LONG[i] + 180) / 360 * width)
        for dx in range(-5, 6):
            k = int(a.START[j] + (mid + dx) % width)
            cells.append([k, float(lat), float(a.LONG[k])])
    assert cells[49][0] == i
    return cells


def loggain(m, ref, y):
    return y * np.log(m / ref) + ref - m


def measures(m, p, y, soon):
    return [m.sum(), loggain(m, soon, y).sum(), np.sum((p - (y > 0)) ** 2), p.sum()]


def snapshots(new):
    assert a.digest(HERE / "VIEW.md") == (HERE / "VIEW.sha256").read_text().split()[0]
    earlier = READ(HERE / "why/results.json")["extension"]
    comparison = earlier["revised"]["comparisons"]["matched"]["issues"]
    order = sorted(range(len(comparison)), key=lambda i: comparison[i][3])
    choices = {"worst": order[0], "middle": order[len(order) // 2], "best": order[-1]}
    out = {k: dict(start=v, frames=[]) for k, v in choices.items()}
    with np.load(past.path(30, 2026)) as saved:
        old = saved["daily"]
    if new:
        from fit import tables
        from evaluate import path
        from seal import check

        assert (OUT / "extension.json").is_file()
        selected = check()
        scale = 0.5 if selected == "half" else 1.0
        rates, marks = tables(2026, 30)
        with np.load(path(30, 2026)) as saved:
            current = saved["daily"][:, :, 11 if scale == 0.5 else 14]
    theta = c.curves(30, 2026)
    frames = []
    for j, row in enumerate(o.grids(30, 2026)):
        s, d, soon, factors, ratio, blend, hot, rel, report, profile = row
        y = a.actual(d)
        m = soon * factors[:, 3]
        p = c.p0(30, m, theta[s])
        data = [
            (soon, -np.expm1(-theta[s, 0] * soon)),
            (
                soon * factors[:, 0],
                -np.expm1(
                    -np.log1p(theta[s, 2] * theta[s, 1] * soon * factors[:, 0])
                    / theta[s, 2]
                ),
            ),
        ]
        for k in (0, 2):
            prob = p + p * (1 - p) * (ratio[:, k] - 1)
            data.append((prob + (m - p) * ratio[:, 3 + k], prob))
        i = j // 2

        def check_scores(values, score):
            np.testing.assert_allclose(
                values,
                [score[0], score[1], score[4], score[9::3].sum()],
                rtol=0,
                atol=1.0e-8,
            )

        for k, (mean, prob) in zip((0, 1, 5, 7), data, strict=True):
            check_scores(measures(mean, prob, y, soon), old[s, i, k])
        delta = loggain(data[3][0], data[2][0], y)
        np.testing.assert_allclose(
            delta.sum(),
            earlier[MODES[s]]["comparisons"]["matched"]["issues"][i][3],
            atol=1e-8,
            rtol=0,
        )
        if new:
            shift = np.where(hot, rates[:, 5], rates[:, 2])
            forecast = blend * np.exp(shift * scale)
            q = marks[o.mark_code(forecast, rel, report, profile), 2]
            prob = -np.expm1(-forecast) * q
            check_scores(measures(forecast, prob, y, soon), current[s, i])
            data.append((forecast, prob))
        if s == 0:
            for k, v in choices.items():
                if v == i:
                    out[k]["cells"] = around(int(np.argmax(abs(delta))))
        frames.append(
            (s, d["t"], y, np.column_stack([v for pair in data for v in pair]))
        )
    for scene in out.values():
        ix = np.array([r[0] for r in scene["cells"]])
        for left, right in zip(frames[::2], frames[1::2], strict=True):
            assert left[1] == right[1] and np.array_equal(left[2], right[2])
            dt = (date(1970, 1, 1) + timedelta(days=int(left[1]))).isoformat()
            scene["frames"].append(
                dict(
                    date=dt,
                    n=left[2][ix].tolist(),
                    revised=left[3][ix].tolist(),
                    delayed=right[3][ix].tolist(),
                )
            )
    assert out["worst"]["cells"][49][0] == 49330
    return out


if __name__ == "__main__":
    preview = sys.argv[1:] == ["preview"]
    data = snapshots(not preview)
    for k, obj in data.items():
        i = obj["start"]
        print(k, obj["frames"][i]["date"], obj["cells"][49], obj["frames"][i]["n"][49])
    SAVE((o.CACHE if preview else OUT) / "scenes.json", data)
