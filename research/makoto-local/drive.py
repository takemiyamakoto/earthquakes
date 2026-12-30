"""Run one stage at a time. Refits require the sealed earlier block summaries."""

import sys
from localdata import o, PHASES, exposure, prepare, OUT
import kernel
import compare

if __name__ == "__main__":
    phase = sys.argv[1]
    days = PHASES[phase]
    if phase != "dev":
        from decide import check

        check()
        if phase == "extension" and not (OUT / "replay.json").exists():
            raise ValueError("Replay before extension")
        o.pool(prepare, days)
    # This stage uses only preceding training tapes and the current prefix.
    if phase == "replay":
        o.pool(exposure, [(h, y) for h in o.DAYS for y in days])
    o.pool(kernel.fit, days)
    o.pool(compare.run, [(h, y) for h in o.DAYS for y in days])
