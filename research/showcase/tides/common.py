"""Shared summaries for the timing comparison and selection checks."""
import numpy as np

from panel import DRAWS, load


def numeric(z):
    return float(z) if np.isfinite(z) else None


def ratio(x, y):
    return np.divide(x, y, where=y > 0,
                     out=np.full(np.broadcast_shapes(np.shape(x), np.shape(y)), np.nan,
                                 dtype=np.result_type(x, float)))


def interval(v):
    v = np.array(v)
    z = v[np.isfinite(v)]
    return {"supported": len(z), "unsupported": v.size-len(z),
            "central95": np.quantile(z, [.025, .975]) if len(z) else None}


def calendar(x, seed=29183):
    rng = np.random.default_rng(seed)
    mult = np.empty((DRAWS, len(x.time)), dtype=int)
    for k in range(3):
        take = x.era == k
        years, inv = np.unique(x.year[take], return_inverse=True)
        n = len(years)
        mult[:, take] = rng.multinomial(n, np.full(n, 1/n), DRAWS)[:, inv]
    return mult


def joint_draws(x, spatial):
    rng = np.random.default_rng(420733)

    def draw(groups):
        g, inv = np.unique(groups, return_inverse=True)
        return rng.multinomial(len(g), np.full(len(g), 1/len(g)), DRAWS)[:, inv]

    years = draw(x.year)
    return dict(year=years, space_time=years*draw(spatial), sequence=draw(x.family))


def select(x, take):
    from types import SimpleNamespace
    return SimpleNamespace(**{k: v[take] if len(v) == len(take) else v for k, v in vars(x).items()})


def components(x, offset=0.):
    """Stored complex tractions are in Pa. The offset is in cycles per day."""
    z = x.response[:, None, :]*x.clock
    if offset:
        z[:, :, 0] *= np.exp(2j*np.pi*offset*(x.trial-10957.))
    return z


def waves(z):
    if (np.abs(z) == 0).any():
        raise ValueError("zero amplitude")
    m, s = (z/abs(z)).transpose(2, 0, 1)
    return m, s, m*s.conj()


def areas(x):
    return {**{f"{a},{b}": x.cell == i for i, (a, b) in enumerate(x.center)},
            "local": x.local, "eleven": x.original}


def observed(x, delta, width):
    sep = np.rad2deg(np.arccos(delta.real.clip(-1., 1.)))
    return x.ok & ((abs(sep-90) > width) | (width == 0))
