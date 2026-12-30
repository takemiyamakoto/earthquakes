"""Rates of the midnight and updated forecasts at events, and their totals.

`expected` keeps exact totals by day and region, so every empty cell counts.
"""

import numpy as np

import events as ev
import physics as ph
from events import HOURS, NR, REGION, N


def exposure(b, mode, v, every=1):
    """Expected direct aftershocks by day and region from known reports."""
    trig = b[f"{mode}_trig"]
    i, cell = b[f"{mode}_i"], b["spots"][b[f"{mode}_spot"]] % N
    a0, a1 = ph.left(trig, every)
    c = np.exp(v[2])
    time = ph.omori(a1, c, v[3]) - ph.omori(a0, c, v[3])
    box = ev.offsets(trig[i, 1], trig[i, 2], cell)
    share = ev.mass(box, ph.scale2(trig[i, 4], v))
    day = np.floor(trig[i, 0]).astype(int) - b["days"][0]
    due = (ph.yields(trig[:, 4], v) * time)[i] * share
    size = len(b["days"]) * NR
    return np.bincount(day * NR + REGION[cell], due, minlength=size).reshape(-1, NR)


def midnight(b, eta):
    s = b["event"]
    share = ph.shares(b["base"][s], b["total"][s], b["hours"][s], eta)
    return b["base"][s] * share[np.arange(len(s)), b["e_hour"]]


def updated(b, mode, fit, every=1):
    """Rate at each event and the part that came from reports since midnight."""
    v = np.array(fit["v"])
    e, i, box, bin0 = ph.causes(b, mode, every)
    trig = b[f"{mode}_trig"]
    c = np.exp(v[2])
    rate = ph.yields(trig[i, 4], v) * ev.mass(box, ph.scale2(trig[i, 4], v))
    rate *= ph.omori(bin0 + 1 / HOURS, c, v[3]) - ph.omori(bin0, c, v[3])
    new = np.bincount(e, rate, minlength=len(b["event"]))
    return np.exp(v[7]) * midnight(b, fit["eta"]) + new, new


def compare(y, mode, every=1):
    """Log gain at events and extra expected count by day and region."""
    b, fit = ev.block(y), ph.model(y, mode)
    still = midnight(b, fit["eta"])
    rate, new = updated(b, mode, fit, every)
    level = np.exp(fit["v"][7])
    extra = (level - 1) * b["region"] + exposure(b, mode, np.array(fit["v"]), every)
    return dict(gain=np.log(rate / still), extra=extra, still=still, rate=rate, new=new)
