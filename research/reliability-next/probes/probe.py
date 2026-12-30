"""Development-only end-of-history deletion probe. No model fitting or scoring."""

from contextlib import ExitStack
from datetime import date, timedelta
import hashlib
import os
from pathlib import Path
import subprocess
import sys
from unittest.mock import patch

os.environ["OMP_NUM_THREADS"] = "1"
os.environ["OPENBLAS_NUM_THREADS"] = "1"
os.environ["VECLIB_MAXIMUM_THREADS"] = "1"
os.environ["MKL_NUM_THREADS"] = "1"
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import numpy as np
import archive as a
import model
import score
import study

HERE = Path(__file__).resolve().parent
EARLY = a.PHASES["dev"]
EPOCH = date(1970, 1, 1)


def need(ok, reason):
    if not ok:
        raise ValueError(reason)


def equal(left, right):
    need(
        left.shape == right.shape
        and left.dtype == right.dtype
        and left.tobytes() == right.tobytes(),
        "Vectors differ",
    )


def segment(rows, t):
    lo, hi = rows["day"].searchsorted([t, t + 1])
    return rows[lo:hi].copy()


def sample_grids(h, y):
    days = a.ledger(h, y)
    start = list(
        np.searchsorted([d["t"] for d in days], [a.daynum(y), a.daynum(y + 1)])
    )
    for d in start:
        if not d:
            stream = a.grids(h, y)
            previous = None
            for _ in range(2):
                info, mu, refs = next(stream)
                yield info, mu, refs, previous
                previous = mu
            stream.close()
            continue
        # Seek directly to the second January's chunk without traversing the world.
        begin = int(d // 24) * 24
        block = days[begin : begin + 24]
        raw = subprocess.check_output(
            ["zstd", "-dcq", a.SHOWCASE / f"world-{h}-{y}-{begin:03d}.zst"]
        )
        enc = np.frombuffer(raw, dtype="<u4").reshape(5, a.N, len(block))
        need(1 <= d - begin < len(block) - 1, "Missing previous or next row")

        def field(index, j):
            return np.bitwise_xor.reduce(enc[index, :, : j + 1], axis=1).view("<f4")

        def soon(j):
            v = field(4, j).astype(float)
            need(abs(v.sum() - block[j]["due"][1]) < 1e-9, "Invalid Soon sum")
            return v * block[j]["level"][1]

        for idx in [int(d - begin), int(d - begin + 1)]:
            yield block[idx], soon(idx), [field(1, idx), field(3, idx)], soon(idx - 1)


def training(h):
    # Tiny real rows include first and last labels of every cached dynamic block.
    material = {}
    for b in (2000, 2002) + EARLY:
        for s in (0, 1):
            rows = a.dynamic(h, b, s)
            material[b, s] = (
                rows[[0, -1]].copy(),
                a.fixed(h, b, s)[[0, -1]].copy(),
                a.table("background", h, b)[[0, -1]].copy(),
            )
            del rows
    seen = []
    for y in EARLY:
        for part in ("fixed", "dynamic"):
            touched = []

            def access(day, block, scenario, index):
                need(day == h and block < y, "Out-of-prefix training access")
                need(
                    a.ledger(h, block)[-1]["ends"] <= a.daynum(y),
                    "Overlapping training issue",
                )
                touched.append((block, scenario, index))
                return material[block, scenario][index]

            with (
                patch.object(model, "dynamic", lambda day, b, s: access(day, b, s, 0)),
                patch.object(model, "fixed", lambda day, b, s: access(day, b, s, 1)),
                patch.object(model, "table", lambda name, day, b: access(day, b, 0, 2)),
            ):
                x, m, n = model.training(h, y, part)
            calls = [(b, s) for b, s, i in touched if i != 2]
            need(
                calls == [(b, s) for b in range(2000, y, 2) for s in (0, 1)],
                "Training skipped a prefix",
            )
            need(
                len(x) == len(m) == len(n)
                and len(x) == len(calls) * (2 if part == "dynamic" else 1),
                "Traced wrong shape",
            )
            seen.append(
                dict(
                    horizon=h,
                    year=y,
                    part=part,
                    blocks=sorted(set(b for b, s in calls)),
                    accesses=len(calls),
                )
            )
    return seen


def curves(h, y, s, history):
    allowed = {b: v[s] for b, v in history.items() if b < y}
    original = score.calibrate(allowed, y)
    for b in [y, y + 2]:
        # Do not open a later file. A nonempty counterfeit summary must be rejected.
        try:
            score.calibrate({**allowed, b: np.ones(score.HIST)}, y)
        except AssertionError:
            pass
        else:
            raise ValueError("calibrate accepted a current or later block")
    # The production replay chooses consecutive complete pairs. Check both
    # the archived curve and the curve recomputed after removing later records.
    with np.load(score.blockpath(h, y), allow_pickle=False) as recorded:
        equal(original, recorded["curves"][s])
    stale = {b: v[s].copy() for b, v in history.items()}
    for b in list(stale):
        if b >= y:
            stale[b][:, :, 2] = 0.0
            del stale[b]
    cleaned = score.calibrate(stale, y)
    equal(original, cleaned)
    return original, cleaned


def inference(
    h,
    y,
    s,
    chosen,
    background,
    active,
    tape,
    mu,
    refs,
    previous,
    d,
    fixed,
    labels,
    pars,
    erase,
):
    info = d.copy()
    t = d["t"]
    raw = segment(active, t)
    dynamic = segment(tape, t)
    mask = {k: v for k, v in labels.items() if k < t} if erase else labels
    if erase:
        info.update(n=0, occupied=0)
        raw["y"] = 0
        dynamic["n"] = 0
    with patch.object(a, "labels", lambda: mask):
        actual = a.actual(info)
        need(np.array_equal(actual[raw["cell"]], raw["y"]), "Recent targets disagree")
        need(
            np.array_equal(actual[dynamic["cell"]], dynamic["n"]),
            "Dynamic targets disagree",
        )
        idx, z = a.inputs(
            raw[["cell", "x"]], background["x"], mu, refs, previous, info, h, s
        )
        need(np.array_equal(idx, dynamic["cell"]), "Wrong gate")
        equal(z, dynamic["z"])
        equal(mu[idx], dynamic["mu"])
        dynamic["z"] = z
        # Compact global cell IDs only after computing all spatial predictors.
        # All dynamic cells and every 127th cell feed the real correction code.
        cells = np.union1d(idx, np.arange(0, a.N, 127))
        bg = background[cells].copy()
        static = fixed[cells].copy()
        if erase:
            bg["y"] = 0
            static[:, 1] = 0.0
        raw["cell"] = cells.searchsorted(raw["cell"])
        dynamic["cell"] = cells.searchsorted(idx)
        bg["cell"] = np.arange(len(cells))

        def table(key, day, year):
            need(day == h and year == y, "Unexpected table")
            return bg if key == "background" else raw

        with ExitStack() as stack:
            for module in (score, model):
                stack.enter_context(patch.object(module, "table", table))
                stack.enter_context(patch.object(module, "dynamic", lambda *_: dynamic))
            stack.enter_context(patch.object(model, "fixed", lambda *_: static))
            bx, bm, by = model.samples(h, y, "fixed", s)
            ax, am, ay = model.samples(h, y, "dynamic", s)
            if erase:
                need(by.sum() == ay.sum() == 0.0, "Surviving labels")
            base, rows, changes = score.correction(h, y, s, chosen)
            base[rows["cell"]] = changes
            rates = mu[cells, None] * base[:, :3]
            prob = np.stack(
                [-np.expm1(-score.hazard(rates[:, k], pars[k])) for k in range(3)],
                axis=1,
            )
            need(
                (rates > 0).all() and np.all((prob > 0) & (prob <= 1)),
                "Invalid forecast",
            )
    digest = hashlib.sha256()
    for arr in [idx, z, bx, bm, ax, am, base, rates, prob]:
        digest.update(arr.tobytes())
    return digest.hexdigest(), dict(
        cells=len(cells),
        recent=len(raw),
        dynamic=len(idx),
        missingRecent=len(idx) - len(raw),
        occupied=int(np.count_nonzero(actual)),
        events=int(actual.sum()),
        changed=int(np.count_nonzero(base[:, 2] != 1.0)),
    )


def main():
    need(__debug__, "Assertions required")
    need(
        a.digest(HERE / "PLAN.md") == (HERE / "PLAN.sha256").read_text().split()[0],
        "Plan differs",
    )
    chosen = study.check()
    labels = a.labels()
    cases = []
    traces = []
    for h in a.HORIZONS:
        traces.extend(training(h))
        history = {b: np.load(score.histpath(h, b), allow_pickle=False) for b in EARLY}
        for y in EARLY:
            bg = a.table("background", h, y)
            sample = list(sample_grids(h, y))
            for s, name in enumerate(a.SCENARIOS):
                pars = curves(h, y, s, history)
                recent = a.table(("active", "delayed")[s], h, y)
                tape = a.dynamic(h, y, s)
                static = a.fixed(h, y, s)
                for info, mu, refs, last in sample:
                    before, after = [
                        inference(
                            h,
                            y,
                            s,
                            chosen,
                            bg,
                            recent,
                            tape,
                            mu,
                            refs,
                            last,
                            info,
                            static,
                            labels,
                            pars[i],
                            bool(i),
                        )
                        for i in range(2)
                    ]
                    need(before[0] == after[0] and after[1]["events"] == 0, "Leakage")
                    need(before[1]["changed"] > 0, "No nontrivial corrections")
                    cases.append(
                        dict(
                            horizon=h,
                            year=y,
                            date=str(EPOCH + timedelta(days=info["t"])),
                            scenario=name,
                            vectorSHA256=before[0],
                            **before[1],
                        )
                    )
                del tape
            print("verified", h, y, flush=True)
    n = sum(d["cells"] for d in cases)
    out = dict(
        status="exploratory implementation check",
        chosen=chosen,
        lockSHA256=a.digest(a.DECISION),
        codeSHA256=a.digest(Path(__file__)),
        planSHA256=a.digest(HERE / "PLAN.md"),
        scenarioIssues=len(cases),
        issues=len(cases) // 2,
        cellScenarios=n,
        distinctTargetsRemoved=sum(
            c["events"] for c in cases if c["scenario"] == "revised"
        ),
        dynamicRows=sum(c["dynamic"] for c in cases),
        changedVsSoon=sum(c["changed"] for c in cases),
        previousCurveChecks=2 * len(EARLY) * len(a.HORIZONS),
        rejectedCalibrationHistories=4 * len(EARLY) * len(a.HORIZONS),
        trainingTraces=traces,
        cases=cases,
    )
    print({k: v for k, v in out.items() if k not in ("trainingTraces", "cases")})
    file = HERE / "result.json"
    a.save(file, out)
    a.exact(
        HERE / "SHA256SUMS",
        "".join(
            f"{a.digest(HERE / name)}  {name}\n"
            for name in ["probe.py", "PLAN.md", "PLAN.sha256", "result.json"]
        ).encode(),
    )


if __name__ == "__main__":
    main()
