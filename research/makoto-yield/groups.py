"""Refits without one group of inputs, with an older record, or with inputs dealt
to the wrong reports. Usage: groups.py YEAR MODE VARIANT"""

import sys

import places as pl
import regional as rg
import run
import tally
from places import GROUPS, TMP, ev  # isort: skip

KINDS = ("ridge", "makoto")
VARIANTS = (*GROUPS, "older", "shuffled")


def path(y, mode, variant):
    return TMP / f"group-{variant}-{mode}-{y}.npz"


def refit(y, mode, variant):
    older = variant == "older"
    m = rg.train(
        y,
        mode,
        rg.choice()[mode],
        KINDS,
        drop=GROUPS.get(variant, ()),
        old=older,
        shuffle=y if variant == "shuffled" else None,
    )
    x, aged = pl.load(y, mode)
    if older:
        x = x.copy()
        x[:, 6:] = aged
    if variant == "shuffled":
        x = x.copy()
        x[:, 1:] = x[rg.np.random.default_rng(-y % 9973).permutation(len(x)), 1:]
    q = tally.base(y, mode)
    got = [tally.score(q, *rg.yields(m, x, k)) for k in KINDS]
    ev.write(path(y, mode, variant), **tally.pack(q["b"], *zip(*got)))
    print("refit", variant, y, mode, flush=True)


if __name__ == "__main__":
    run.verify()
    refit(int(sys.argv[1]), sys.argv[2], sys.argv[3])
