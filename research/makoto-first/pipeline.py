"""Run the sealed calculations in dependency order. No worker chooses a forecast."""

from concurrent.futures import FIRST_COMPLETED, ProcessPoolExecutor, wait
from datetime import datetime, timezone
import os
import sys

import observations as o
import history
import fit
import evaluate
import evidence
import seal


def tasks(blocks):
    # Each fit depends on *all* earlier blocks of historical exposures.
    # 2008 to 2012 are verified in the seal. Completed replay files are
    # reused when the separate partial extension starts.
    jobs = {}
    earlier = set()
    for y in blocks:
        fields = (history.prepare, y)
        jobs[fields] = set()
        fits = {(fit.run, (y, t)) for t in fit.TASKS}
        for j in sorted(fits, key=lambda k: k[1][1]):
            jobs[j] = earlier.copy()
        for h in o.DAYS:
            jobs[evaluate.run, (h, y)] = fits | {fields}
        earlier.add(fields)
        if y < 2026:
            for h in o.DAYS:
                prep = (o.prepare, (h, y))
                jobs[prep] = set()
                earlier.add(prep)
    return jobs


def run(phase, workers):
    if phase == "extension" and not (o.OUT / "replay.json").exists():
        raise ValueError("Replay must precede extension")
    blocks = o.years(phase)
    evaluate.build()
    pending = tasks(blocks)
    complete = set()
    active = {}
    with ProcessPoolExecutor(workers) as pool:
        while pending or active:
            ready = [k for k, deps in pending.items() if deps <= complete]
            for f, args in ready[: workers - len(active)]:
                active[pool.submit(f, args)] = (f, args)
                del pending[f, args]
            if not active:
                raise ValueError("Unresolved dependencies")
            done, _ = wait(active, return_when=FIRST_COMPLETED)
            for key in done:
                key.result()
                f, args = active.pop(key)
                complete.add((f, args))
                print(
                    datetime.now(timezone.utc).isoformat(),
                    f.__module__,
                    args,
                    "done",
                    flush=True,
                )
    seal.check()
    evidence.main(phase)


if __name__ == "__main__":
    stage = sys.argv[1]
    if stage not in ("replay", "extension"):
        raise ValueError(stage)
    run(stage, int(os.getenv("JOBS", 4)))
