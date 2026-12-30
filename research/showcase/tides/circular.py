"""Complex means, common support and influence at the original cells."""
import json
import numpy as np

from panel import MARGINS, ERA, REGIME, OUTPUT, PREVIOUS, day, dump, load
from common import areas, calendar, components, numeric, ratio, interval, select, waves

RATE = 28.9841042
STEPS = ((0, 1), (1, 2), (0, 2))


def balance(x, mult):
    """Distribute each original cell share across resampled events in its era."""
    freq = np.atleast_2d(mult).astype(float)
    out = np.zeros_like(freq)
    for cell in range(len(x.weight)):
        for era in range(3):
            mask = (x.cell == cell) & (x.era == era)
            votes = freq[:, mask]
            out[:, mask] = x.weight[cell]*votes/votes.sum(1, keepdims=True).clip(min=1.)
    return out


def angles(v):
    return np.where(abs(v) > 1.e-10, np.angle(v, deg=True), np.nan)


def peaks(u, w):
    """A shape diagnostic, not a test that several populations exist."""
    if not len(u):
        return []
    grid = np.arange(-180, 180)
    prob = np.exp(4*(np.exp(-1j*np.deg2rad(grid[:, None]))*u).real) @ w
    top = np.flatnonzero((prob >= .5*prob.max()) & (prob >= np.roll(prob, -1)) & (prob > np.roll(prob, 1)))
    selected = []
    for i in top[np.argsort(-prob[top])]:
        if all(abs((i-j+180) % 360-180) >= 60 for j in selected):
            selected.append(i)
    return grid[selected].tolist()


def direction(u, votes, years):
    count = votes.sum(1)
    v = ratio(votes @ u, count)
    harmonic = ratio(votes @ (u**2), count)
    w = votes[0]
    ess = w.sum()**2 / (w @ w) if w.any() else 0.
    shifts = interval(angles(v[1:]*v[0].conj()))
    n_years = len(np.unique(years[w > 0]))
    supported = bool(ess >= 6.-1.e-10 and n_years >= 3 and shifts["supported"] >= .9*len(v[1:])
                     and max(abs(shifts["central95"])) < 90)
    return dict(n=np.count_nonzero(w), effective=ess, years=n_years,
                mean_cos=numeric(v[0].real), mean_sin=numeric(v[0].imag),
                direction_deg=numeric(angles(v[0])), hours=numeric(angles(v[0])/RATE),
                direction_error_deg=shifts, direction_resolved=supported,
                r=numeric(abs(v[0])), r_range=interval(abs(v[1:])),
                r2=numeric(abs(harmonic[0])), r2_range=interval(abs(harmonic[1:])),
                peaks_deg=peaks(u[w > 0], w[w > 0])), v


def change(a, b, valid):
    rot = b*a.conj()
    shift = interval(angles(rot[1:]*rot[0].conj())/RATE)
    resolved = bool(valid and shift["supported"] >= .9*len(rot[1:])
                    and max(abs(shift["central95"]))*RATE < 90)
    out = {"rotation_hours": numeric(angles(rot[0])/RATE), "error_hours": shift,
           "rotation_resolved": resolved, "delta_r": numeric(abs(b[0])-abs(a[0])),
           "delta_r_range": interval(abs(b[1:])-abs(a[1:])),
           "delta_cos": numeric((b[0]-a[0]).real), "delta_cos_range": interval((b[1:]-a[1:]).real)}
    if abs(rot[0]) > 1.e-10:
        qa, qb = a[0].real/abs(a[0]), b[0].real/abs(b[0])
        out["strength_term"] = (abs(b[0])-abs(a[0]))*(qa+qb)/2
        out["direction_term"] = (qb-qa)*(abs(a[0])+abs(b[0]))/2
    return out


def summarize(x, lunar, votes):
    summaries = {}
    for name, area in areas(x).items():
        summaries[name] = {}
        for side, label in enumerate(REGIME):
            phases, transitions, vectors = {}, {}, []
            for era, key in enumerate(ERA):
                keep = area & (x.era == era) & (x.opp == side)
                phases[key], vec = direction(lunar[keep], votes[:, keep], x.year[keep])
                vectors.append(vec)
            for i, j in STEPS:
                valid = phases[ERA[i]]["direction_resolved"] and phases[ERA[j]]["direction_resolved"]
                transitions[f"{i}-{j}"] = change(vectors[i], vectors[j], valid)
            summaries[name][label] = {"eras": phases, "changes": transitions}
    return summaries


def contrast(x, votes, area, y):
    """Event-weighted pooled contrast of both the projection and Pa."""
    result = np.zeros((len(votes), y.shape[1]))
    for era in (0, 2):
        for side in (0, 1):
            keep = area & (x.era == era) & (x.opp == side)
            w = votes[:, keep]
            result += (era-1)*(1-2*side)*ratio(w @ y[keep], w.sum(1, keepdims=True))
    return result


def pair(cells, share):
    """Common endpoint support. Redistribute among supported cells per draw."""
    supported = np.isfinite(cells[:, :, 0])
    w = supported*share
    summary = ratio((np.nan_to_num(cells)*w[..., None]).sum(1), w.sum(1, keepdims=True))
    return summary, supported


def report(values):
    return {k: {"estimate": numeric(y[0]), "years": interval(y[1:])}
            for k, y in zip(("cos", "pa"), values.T, strict=True)}


def scenarios(x, draws, mask):
    y = np.column_stack([x.cos, x.pa])
    votes = balance(x, draws*mask)
    sub = areas(x)
    cells = np.stack([contrast(x, votes, area, y) for area in list(sub.values())[:11]], axis=1)
    results = {"north": report(cells[:, 10]), "south": report(cells[:, 8]),
               "north_minus_south": report(cells[:, 10]-cells[:, 8])}
    for name, place in (("local", [8, 10]), ("eleven", np.arange(len(x.center)))):
        subset = cells[:, place]
        weighted, ok = pair(subset, x.weight[place])
        equal, _ = pair(subset, np.ones(len(place)))
        active = x.center[place][ok[0]]
        retained = mask & sub[name]
        results[name] = {"n": retained.sum(), "common": active, "supported_per_draw": interval(ok[1:].sum(1)),
                         "all_cells_supported": ok[1:].all(1).sum(), "original": report(contrast(x, votes, sub[name], y)),
                         "fixed": report(weighted), "equal": report(equal)}
        for i, variant in (("fixed", weighted), ("equal", equal)):
            # Distinguish changing support from preserving the original
            # common set exactly throughout each resampling draw.
            fixed = np.where(ok[:, ok[0]].all(1)[:, None], pair(subset[:, ok[0]],
                x.weight[place][ok[0]] if i == "fixed" else np.ones(ok[0].sum()))[0], np.nan)
            results[name][i+"_complete_only"] = report(fixed)
        if name == "local":
            results[name]["by_cell"] = {str(i): [[(retained & (x.cell == i) & (x.era == j)
                & (x.opp == h)).sum() for h in (0, 1)] for j in range(3)] for i in place}
    return results


def influences(x):
    ids, freq = np.unique(x.family, return_counts=True)
    votes = balance(x, ids[:, None] != x.family)
    out = {}
    for name, area in (("south", x.south), ("north", x.north), ("local", x.local), ("eleven", x.original)):
        values = contrast(x, votes, area, np.column_stack([x.cos, x.pa]))
        valid = np.isin(ids, x.family[area])
        out[name] = {"components": valid.sum(), "repeated": ((freq > 1) & valid).sum(),
                     "largest": freq[valid].max(), "unsupported": (~np.isfinite(values[valid, 0])).sum(),
                     "omit_range": [np.nanmin(values[valid], axis=0), np.nanmax(values[valid], axis=0)]}
    return out


def case_table(x, lunar, separation, early):
    table = []
    old = json.loads((PREVIOUS/"seven-results.json").read_text())
    labels = {k["date"]: k["label"] for k in old["cases"]}
    for i in np.flatnonzero(x.cases | early):
        out = {"date": day(x.time[i]), "case": labels.get(day(x.time[i]), "early"),
               "center": x.center[x.cell[i]], "m2_cos": lunar[i].real,
               "m2_sin": lunar[i].imag, "separation_deg": separation[i], "excess_pa": x.pa[i],
               "family_size_in_272": (x.family == x.family[i]).sum()}
        if x.cases[i]:
            record = next(q for q in old["cases"] if q["label"] == out["case"])
            np.testing.assert_allclose([out["m2_cos"], separation[i], x.pa[i]],
                                       [record["cosine"], record["separation_deg"], record["m2_pa"]], atol=1.e-8)
        table.append(out)
    return table


def run(x):
    m, _, a = waves(components(x))
    lunar = m[:, 0]
    np.testing.assert_allclose(lunar.real, x.cos, atol=1.e-9)
    np.testing.assert_array_equal(a.real[:, 0] < 0, x.opp)
    separation = np.rad2deg(np.arccos(a.real[:, 0].clip(-1., 1.)))
    draws = np.vstack([np.ones(len(x.time)), calendar(x)])
    means = summarize(x, lunar, balance(x, draws))
    early = x.north & x.opp & (x.era == 0)
    if [day(t) for t in x.time[early]] != ["1993-10-08", "1995-04-20"]:
        raise ValueError("early case selection changed")
    masks = {f"margin_{v}": abs(separation-90) > v for v in MARGINS}
    masks.update(without_2016=x.year != 2016, without_five=~(x.local & x.cases),
                 without_seven=~x.cases, without_neighbors=~x.small)
    for i in np.flatnonzero(early | x.cases):
        masks["without_"+day(x.time[i])] = x.time != x.time[i]
    trials = {k: scenarios(x, draws, mask) for k, mask in masks.items()}
    replay = json.loads((PREVIOUS/"east-results.json").read_text())["history"]
    for key in ("south", "north", "both", "eleven"):
        name = "local" if key == "both" else key
        table = trials["margin_0"][name]
        if "original" in table:
            table = table["original"]
        for k, q in (("cos", "projection"), ("pa", "pa")):
            np.testing.assert_allclose(table[k]["estimate"], replay[key][q], atol=1.e-8)
            np.testing.assert_allclose(table[k]["years"]["central95"], replay[key][q+"_years"]["central_95"], atol=1.e-8)
    np.testing.assert_allclose(means["local"]["opposing"]["changes"]["0-2"]["rotation_hours"],
                               .2348479065473224, atol=1.e-9)
    np.testing.assert_allclose(trials["margin_10"]["north"]["cos"]["estimate"], .0589, atol=.0001)
    return {"circles": means, "sensitivity": trials, "sequence_omissions": influences(x),
            "cases": case_table(x, lunar, separation, early), "weights": x.weight, "centers": x.center}


if __name__ == "__main__":
    panel = load()
    dump(OUTPUT / "results/circular.json", run(select(panel, panel.original)))
