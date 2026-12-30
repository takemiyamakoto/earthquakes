"""Scores of the hourly forecast with given yields, over every cell and hour."""

import numpy as np

from places import OUT, ev  # isort: skip
import assess  # noqa: E402
import hourly  # noqa: E402
import physics as ph  # noqa: E402

REPLAY = tuple(range(2014, 2026, 2))
NR = ev.NR


def base(y, mode):
    """What every set of yields shares: rates and expected counts per report."""
    b, fit = ev.block(y), ph.model(y, mode)
    v = np.array(fit["v"])
    c, p = np.exp(v[2]), v[3]
    t = b[f"{mode}_trig"]
    size, s2 = ph.yields(t[:, 4], v), ph.scale2(t[:, 4], v)
    e, i, box, bin0 = ph.causes(b, mode)
    r = size[i] * ev.mass(box, s2[i]) * (ph.omori(bin0 + 1 / ev.HOURS, c, p) - ph.omori(bin0, c, p))
    a0, a1 = ph.left(t)
    time = ph.omori(a1, c, p) - ph.omori(a0, c, p)
    k, cell = b[f"{mode}_i"], b["spots"][b[f"{mode}_spot"]] % ev.N
    due = size[k] * time[k] * ev.mass(ev.offsets(t[k, 1], t[k, 2], cell), s2[k])
    place = (np.floor(t[k, 0]).astype(int) - b["days"][0]) * NR + ev.REGION[cell]
    return dict(b=b, still=hourly.midnight(b, fit["eta"]), v7=v[7], e=e, i=i, r=r, k=k, due=due, place=place)


def score(q, level, g):
    """Log gain over midnight at events, and extra expected count by day and region."""
    b, up = q["b"], np.exp(g)
    new = np.bincount(q["e"], q["r"] * up[q["i"]], minlength=len(q["still"]))
    rate = np.exp(q["v7"] + level) * q["still"] + new
    more = np.bincount(q["place"], q["due"] * up[q["k"]], minlength=b["region"].size)
    extra = (np.exp(q["v7"] + level) - 1) * b["region"] + more.reshape(b["region"].shape)
    return np.log(rate / q["still"]), extra


def blocks(parts):
    """Gains of each forecast and events, by quarter and region."""
    gains, events = [], []
    for q in parts:
        quarter, row = np.unique((q["days"] / assess.QUARTER).astype(int), return_inverse=True)
        size = (len(quarter), NR)
        at = row[q["e_day"] - q["days"][0]] * NR + q["e_region"]
        g = np.zeros((len(q["gain"]), *size))
        for j in range(len(g)):
            g[j] = np.bincount(at, q["gain"][j], minlength=size[0] * NR).reshape(size)
            np.subtract.at(g[j], row, q["extra"][j])
        gains.append(g)
        events.append(np.bincount(at, minlength=size[0] * NR).reshape(size))
    return gains, events


def pair(parts, names, a, b):
    """Gain per event of a over b with both kinds of resampling, years and tail p."""
    gains, events = blocks(parts)
    j, i = names.index(a), names.index(b)
    d = [g[j] - g[i] for g in gains]
    n = sum(e.sum() for e in events)
    flat, count = np.concatenate([x.ravel() for x in d]), np.concatenate([x.ravel() for x in events])
    rng = np.random.default_rng(3)
    draws = np.array([w @ flat for w in (np.bincount(rng.integers(len(flat), size=len(flat)), minlength=len(flat)) for _ in range(2000))])
    top = int(np.argmax(np.abs(flat)))
    years = {}
    for q in parts:
        year = np.asarray(q["days"], "datetime64[D]").astype("datetime64[Y]").astype(int) + 1970
        mine = year[q["e_day"] - q["days"][0]]
        for y in np.unique(year):
            total = (q["gain"][j] - q["gain"][i])[mine == y].sum()
            total -= (q["extra"][j] - q["extra"][i])[year == y].sum()
            years[str(y)] = float(total / np.count_nonzero(mine == y))
    return dict(
        gain=float(flat.sum() / n),
        **assess.ranges(d, events),
        p=float((np.count_nonzero(draws <= 0) + 1) / 2001),
        years=years,
        without_largest=float((flat.sum() - flat[top]) / (n - count[top])),
    )


def pack(b, gains, extras):
    e = b["spots"][b["event"]]
    return dict(gain=np.array(gains), extra=np.array(extras), days=b["days"], e_day=e // ev.N, e_region=ev.REGION[e % ev.N])
