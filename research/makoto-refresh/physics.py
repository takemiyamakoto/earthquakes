"""Midnight counts, hourly decay, and direct aftershocks of reports since.

The rate in cell c and hour k is

    level * m_c * share_ck + sum_i P(M_i) * Omori_i(k) * F_i(c)

m is Soon's midnight count. share moves from a flat hour to the past week's
Omori decay as that activity explains more of m. i runs over the reports that
could be used when hour k began. All parameters come from earlier blocks.
"""

import json
import sys
from functools import cache

import numpy as np
from scipy.optimize import minimize, minimize_scalar

import events as ev
from events import HOURS, MODES, NR, OUT, REGION, N

NAMES = ("ln productivity", "exponent", "ln c days", "p", "ln core km", "ln stretch", "ln small", "ln level")
START = np.array([-3.5, 1.5, -5.0, 1.1, 2.3, 0.0, 0.0, 0.0])
CENTER = np.array([-3.5, 1.7, -4.6, 1.1, 2.3, 0.0, 0.0, 0.0])
WIDTH = np.array([3.0, 1.0, 1.5, 0.3, 1.0, 1.0, 1.0, 0.3])
FIRST_FIT = 2004


def omori(x, c, p):
    """Integral of (u + c)^-p from 0 to x."""
    x = np.maximum(x, 0)
    if abs(p - 1) < 1e-6:
        return np.log1p(x / c)
    return ((x + c) ** (1 - p) - c ** (1 - p)) / (1 - p)


def scale2(mag, v):
    return np.exp(2 * v[4]) + np.exp(2 * v[5]) * 10 ** (mag - 3.6)


def yields(mag, v):
    return np.exp(v[0] + v[1] * (mag - 5) + v[6] * (mag < 5 - 1e-9))


def shares(base, total, hours, eta):
    """Hourly shares of a midnight count. They sum to one."""
    recent = total / (total + eta * base)
    part = hours / np.where(total > 0, total, 1)[:, None]
    return (1 - recent)[:, None] / HOURS + recent[:, None] * part


def causes(b, mode, every=1):
    """Pairs of (event, report) in which the forecast knew the report."""
    trig, i, s = b[f"{mode}_trig"], b[f"{mode}_i"], b[f"{mode}_spot"]
    order = np.argsort(s, kind="stable")
    i, s = i[order], s[order]
    lo, hi = np.searchsorted(s, b["event"]), np.searchsorted(s, b["event"], side="right")
    size = hi - lo
    e = np.repeat(np.arange(len(size)), size)
    at = np.arange(size.sum()) - np.repeat(np.cumsum(size) - size, size) + np.repeat(lo, size)
    i = i[at]
    day = np.floor(trig[i, 0]).astype(int)
    keep = ev.first_hour(trig[i, 5], day, every) <= b["e_hour"][e]
    e, i = e[keep], i[keep]
    box = ev.offsets(trig[i, 1], trig[i, 2], b["spots"][b["event"][e]] % N)
    bin0 = day[keep] + b["e_hour"][e] / HOURS - trig[i, 0]
    return e, i, box, bin0


def left(trig, every=1):
    """Ages in days at the first bin that may read each report and at midnight."""
    day = np.floor(trig[:, 0])
    k = ev.first_hour(trig[:, 5], day, every)
    return day + np.minimum(k, HOURS) / HOURS - trig[:, 0], day + 1 - trig[:, 0]


def gather(years, mode):
    """The likelihood needs only events, their causes and total exposure."""
    out = dict(e=[], i=[], box=[], bin0=[], mag=[], a0=[], a1=[], q=[], base=[], total=[], hour=[])
    ne = nt = 0
    due = 0.0
    for y in years:
        b = ev.block(y)
        e, i, box, bin0 = causes(b, mode)
        t = b[f"{mode}_trig"]
        a0, a1 = left(t)
        s = b["event"]
        for k, v in dict(
            e=e + ne, i=i + nt, box=box, bin0=bin0, mag=t[:, 4], a0=a0, a1=a1,
            base=b["base"][s], total=b["total"][s], hour=b["hours"][s, b["e_hour"]],
        ).items():
            out[k].append(v)
        ne, nt, due = ne + len(s), nt + len(t), due + b["region"].sum()
    out = {k: np.concatenate(v) for k, v in out.items() if v}
    return out | dict(ne=ne, due=due)


def quiet(g, eta):
    recent = g["total"] / (g["total"] + eta * g["base"])
    part = g["hour"] / np.where(g["total"] > 0, g["total"], 1)
    return g["base"] * ((1 - recent) / HOURS + recent * part)


def fit(years, mode):
    g = gather(years, mode)
    # The midnight forecast first. Its total does not depend on eta.
    seek = minimize_scalar(lambda x: -np.log(quiet(g, np.exp(x))).sum(), bounds=(-12, 12), method="bounded")
    eta = float(np.exp(seek.x))
    still = quiet(g, eta)
    far2 = ev.reach(g["mag"]) ** 2
    free = np.ones(len(START), bool)
    free[6] = mode == "ideal"

    def loss(z):
        v = START.copy()
        v[free] = z
        c = np.exp(v[2])
        s2 = scale2(g["mag"], v)
        rate = yields(g["mag"][g["i"]], v) * ev.mass(g["box"], s2[g["i"]])
        rate *= omori(g["bin0"] + 1 / HOURS, c, v[3]) - omori(g["bin0"], c, v[3])
        full = np.exp(v[7]) * still + np.bincount(g["e"], rate, minlength=g["ne"])
        inside = 1 - np.sqrt(s2 / (s2 + far2))
        time = omori(g["a1"], c, v[3]) - omori(g["a0"], c, v[3])
        due = np.exp(v[7]) * g["due"] + yields(g["mag"], v) @ (inside * time)
        prior = 0.5 * (((v - CENTER) / WIDTH) ** 2)[free].sum()
        return -np.log(full).sum() + due + prior

    best = minimize(loss, START[free], method="L-BFGS-B", options=dict(maxiter=200))
    v = START.copy()
    v[free] = best.x
    return dict(mode=mode, through=int(years[-1]) + 1, eta=eta, v=v.tolist(), names=NAMES, steps=int(best.nit), loss=float(best.fun), events=g["ne"])


@cache
def model(y, mode):
    return json.loads((OUT / f"physics/{mode}-{y}.json").read_text())


if __name__ == "__main__":
    y = int(sys.argv[1])
    for mode in MODES:
        m = fit(range(2000, y, 2), mode)
        path = OUT / f"physics/{mode}-{y}.json"
        path.parent.mkdir(exist_ok=True)
        path.write_text(json.dumps(m, indent=1) + "\n")
        print(y, mode, m["events"], round(m["eta"], 4), np.round(m["v"], 3), m["steps"], flush=True)
