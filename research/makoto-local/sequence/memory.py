"""Low-disk execution. Store later row arrays in RAM during each phase."""

from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import sys
import trail as t
import learner as l
import score_path as s
import seal_sequence
import sequence_report as sr

original_inputs = t.inputs
original_write = t.write


def working(rows):
    def read(h, y, i):
        name = t.path(h, y, i)
        return rows[name] if name in rows else original_inputs(h, y, i)

    def write(path, **z):
        if path.name.startswith("rows-"):
            rows[path] = z["rows"]
        else:
            original_write(path, **z)

    t.inputs = read
    t.write = write


def prepare(y):
    rows = {}
    working(rows)
    t.prepare(y)
    if y < 2026:
        l.moments(y)
    return rows


def score(item):
    y, rows = item
    working(rows)
    s.step(y)
    from coverage_path import census

    census(y)


def publish(phase):
    choice = sr.selection()["choice"]
    data = {
        name: {str(h): sr.collect(phase, h, i, choice) for h in t.DAYS}
        for i, name in enumerate(t.SCENARIOS)
    }
    t.c.save(t.OUT / f"{phase}.json", data)
    if phase == "extension":
        t.c.save(
            t.OUT / "verdict.json",
            sr.verdict(choice, t.c.read(t.OUT / "replay.json"), data),
        )


if __name__ == "__main__":
    assert Path(t.__file__).resolve() == t.HERE / "trail.py"
    seal_sequence.check()
    for phase in sys.argv[1:] or ("replay", "extension"):
        years = t.PHASES[phase]
        assert phase in ("replay", "extension")
        if not l.path(years[0] - 2).exists():
            l.moments(years[0] - 2)
        with ProcessPoolExecutor(4) as pool:
            batches = list(pool.map(prepare, years))
            l.train(phase)
            list(pool.map(score, zip(years, batches, strict=True)))
        publish(phase)
        del batches
