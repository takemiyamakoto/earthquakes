"""Rebuild all M3 inputs, fits and ledgers in a new temporary folder."""

import tempfile
from concurrent.futures import ProcessPoolExecutor
import os
from pathlib import Path
import localdata as d
import compare
import kernel
import decide

CACHE = d.TMP
RESULT = d.OUT


def configure(work):
    d.TMP = compare.TMP = kernel.TMP = decide.TMP = work
    output = RESULT if work == CACHE else work / "results"
    d.OUT = kernel.OUT = compare.OUT = decide.OUT = output


def identical(p, q):
    if d.a.digest(p) != d.a.digest(q):
        raise ValueError(f"Changed {p.name}")


def task(args):
    kind, y = args
    if kind == "prepare":
        d.prepare(y)
        name = f"near-{y}.npz"
    elif kind == "exposure":
        d.exposure(y)
        name = f"fit-{y[0]}-{y[1]}.npz"
    elif kind == "fit":
        kernel.fit(y)
        identical(d.OUT / f"fits/{y}.json", RESULT / f"fits/{y}.json")
        return
    else:
        compare.run(y)
        name = compare.path(*y).name
    identical(d.TMP / name, CACHE / name)


def run(work):
    decide.check()
    configure(work)
    configure(CACHE)
    decide.check()
    (work / "results/fits").mkdir(parents=True)
    configure(work)
    d.catalog()
    identical(d.TMP / "catalog.npz", CACHE / "catalog.npz")
    identical(d.OUT / "coverage.json", RESULT / "coverage.json")
    years = tuple(range(2008, 2027, 2))
    with ProcessPoolExecutor(
        max_workers=int(os.environ.get("JOBS", "5")),
        initializer=configure,
        initargs=(work,),
    ) as pool:

        def stage(kind, tasks):
            list(pool.map(task, [(kind, y) for y in tasks]))

        stage("prepare", years)
        stage("exposure", [(h, b) for h in d.DAYS for b in years[:-1]])
        stage("fit", years[1:])
        for phase in ("dev", "replay", "extension"):
            stage("score", [(h, b) for h in d.DAYS for b in d.PHASES[phase]])
            if phase != "dev":
                # The original lock indexes the original paths. Inputs were
                # verified on entry and every new file is checked individually.
                configure(CACHE)
                decide.check()
                configure(work)
            tables = {}
            for h in d.DAYS:
                folds = [decide.load(h, b) for b in d.PHASES[phase]]
                tables[str(h)] = {
                    s: decide.summary(folds, i, "half") for i, s in enumerate(d.MODES)
                }
            path = f"{phase}.json"
            d.SAVE(d.OUT / path, tables)
            identical(d.OUT / path, RESULT / path)
    configure(CACHE)
    decide.check()
    print(
        "Byte-identical historical replay including 9 fits, 27 exposures, 27 dual-scenario tapes and all 3 score ledgers."
    )


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=CACHE, prefix="replica-") as dst:
        run(Path(dst))
