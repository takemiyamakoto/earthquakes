"""Conditional timing at a fixed target receiver and UTC month."""
from time import monotonic
from types import SimpleNamespace

import numpy as np
from scipy.optimize import minimize

from panel import OUTPUT, MARGINS, FREQUENCIES, DRAWS, dump, load
from common import components, waves, observed, select, ratio, interval, joint_draws


def columns(x, original, offset=0.):
    z = components(x, offset)
    m, s, a = waves(z)
    # Same phase change for shear, cross-plane and Coulomb traction.
    basis = z/x.response[:, None, :]
    shear = (basis*x.shear[:, None, :]).sum(-1).real/1000.
    u, v = z.transpose(2, 0, 1)/1000.
    # Harmonic derivative with the nominal constituent speeds. Changes
    # in the slow nodal modulation over the hour are ignored.
    rate = -(u.imag*(28.9841042+15*offset) + v.imag*30)*np.pi/180.
    fields = {"neighbor": x.neighbor.astype(float), "m_cos": m.real, "m_sin": m.imag,
              "s_cos": s.real, "s_sin": s.imag, "diff_cos": a.real, "diff_sin": a.imag,
              "m_kpa_real": u.real, "m_kpa_imag": u.imag, "s_kpa_real": v.real, "s_kpa_imag": v.imag,
              "interference_kpa2": 2*(u*v.conj()).real, "envelope_kpa": abs(u+v),
              "rate_kpa_per_hour": rate, "slip_shear_kpa": shear,
              "shear_direction": shear/np.hypot(shear, .01)}
    if original:
        transverse = (basis[:, None, :, :]*x.cross[:, :, None, :]).sum(-1).real/1000.
        fields["both_plane_direction"] = (shear[:, None]/np.sqrt(
            shear[:, None]**2 + transverse**2 + .01**2)).mean(1)
    return fields, a


def design(x, fields, a, kind):
    if kind == "neighbor":
        return {"neighbor": fields["neighbor"]}
    if kind == "main":
        return fields
    if kind not in ("split", "continuous"):
        raise ValueError("unknown interaction")
    # M2 × cos(diff) and M2 × sin(diff) contain the S2 basis already.
    # Keep the joint basis, regularize it and report numerical rank.
    lunar = {k: fields[k] for k in ("m_cos", "m_sin")}
    align = ({"reinforce": (a.real >= 0).astype(float)} if kind == "split" else
             {k: fields[k] for k in ("diff_cos", "diff_sin")})
    interaction = {f"{k}*{j}": v*w for k, v in lunar.items() for j, w in align.items()}
    factors = {**lunar, **align, **interaction}
    chrono = (x.era-1)[:, None]
    return {**fields, **factors, **{f"{tag}*{k}": f*v for k, v in factors.items()
                                   for tag, f in (("era", chrono), ("neighbor", x.neighbor))}}


def prepare(fields, ok):
    """The first eligible column must be the actual time for every included row."""
    idx, slot = np.where(ok)
    n = ok.sum(1)
    if (n < 2).any() or not ok[:, 0].all():
        raise ValueError("unsupported clock group")
    start = np.cumsum(n) - n
    mat = np.column_stack([field[idx, slot] for field in fields.values()])
    mat -= (np.add.reduceat(mat, start, axis=0)/n[:, None])[idx]
    return SimpleNamespace(mat=mat, n=n, idx=idx, start=start,
                           second=np.add.reduceat(mat**2, start, axis=0)/n[:, None])


def partitions(x, original):
    group = x.year if original else x.slab
    for key in np.unique(group):
        test = group == key
        train = ~test & ~np.isin(x.family, x.family[test])
        if not original:
            train &= (x.up @ x.up[test].T).max(1) < np.cos(700/6371)
        yield str(key), train, test


def fit(data, train):
    if not np.any(train):
        raise ValueError("no train receivers")
    count = train.sum()
    scale = np.sqrt(data.second[train].mean(0))
    scale[scale < 1.e-8] = 1.
    # Condition out row intercepts, weighting each target equally even
    # with differing numbers of supported control clocks.
    idx = np.repeat(np.arange(count), data.n[train])
    start = np.cumsum(data.n[train]) - data.n[train]
    mat = data.mat[train[data.idx]] / scale
    actual = mat[start].mean(0)

    def objective(beta):
        eta = mat @ beta
        high = np.maximum.reduceat(eta, start)
        prob = np.exp(eta - high[idx])
        denom = np.add.reduceat(prob, start)
        loss = (high + np.log(denom)).mean() - actual @ beta + .05*(beta @ beta)
        grad = (prob/denom[idx]) @ mat/count - actual + .1*beta
        return loss, grad

    sol = minimize(objective, np.zeros(len(scale)), method="L-BFGS-B", jac=True,
                   options={"ftol": 1.e-10, "gtol": 1.e-6, "maxiter": 120})
    iterations = int(sol.nit)
    if not sol.success or np.max(abs(sol.jac)) > 5.e-5:
        # A nearly flat likelihood can meet the initial relative tolerance
        # with an excessive gradient. Refine without changing the penalty.
        sol = minimize(objective, sol.x, method="L-BFGS-B", jac=True,
                       options={"ftol": 1.e-14, "gtol": 1.e-7, "maxiter": 240})
        iterations += int(sol.nit)
    if not sol.success or np.max(abs(sol.jac)) > 5.e-5:
        raise ValueError(f"optimizer failed {sol.message}, gradient {np.max(abs(sol.jac))}")
    return sol.x/scale, scale, iterations


def score(data, test, beta):
    n = data.n[test]
    start = np.cumsum(n) - n
    eta = data.mat[test[data.idx]] @ beta
    high = np.maximum.reduceat(eta, start)
    norm = np.add.reduceat(np.exp(eta-np.repeat(high, n)), start)
    return eta[start] - high - np.log(norm/n)


def metrics(x, original, delta):
    draws = joint_draws(x, x.region if original else x.slab)
    def subgroup(label):
        return {str(key): {"n": int((label == key).sum()),
                           "gain": delta[label == key].mean()} for key in np.unique(label)}
    return {"n": len(delta), "gain": delta.mean(), "nats": delta.sum(),
            "ranges": {key: interval(ratio(w @ delta, w.sum(1))) for key, w in draws.items()},
            "years": subgroup(x.year), "regions": subgroup(x.region if original else x.slab),
            "neighbor": subgroup(x.small), "opposing": subgroup(x.opp)}


def run_fit(x, original, fields, ok, name):
    good = ok[:, 0] & (ok.sum(1) > 1)
    part = select(x, good)
    compact = {key: v[good] for key, v in fields.items()}
    data = prepare(compact, ok[good])
    scores = np.full(good.sum(), np.nan)
    fits = {}
    # The exclusion screen also applies to training. Geographic buffers
    # include every test location even when its clock would be omitted.
    for key, train, test in partitions(x, original):
        tr, te = train[good], test[good]
        if not te.any():
            continue
        beta, scale, iterations = fit(data, tr)
        scores[te] = score(data, te, beta)
        fits[key] = {"train": tr.sum(), "test": te.sum(), "purged": (~(train|test)&good).sum(),
                     "iterations": iterations, "standardized_coefficients": beta*scale}
    if not np.isfinite(scores).all():
        raise ValueError("unscored receiver")
    # Post-fit diagnostic, never used by fitting or preprocessing.
    gram = data.mat.T @ data.mat
    scale = np.sqrt(np.diag(gram))
    gram /= np.outer(scale, scale).clip(min=1.e-12)
    spectrum = np.linalg.eigvalsh(gram)
    rank = (spectrum > 1.e-9).sum()
    record = {"unsupported": (~good).sum(), "eligible_slots": data.n.sum(),
              "columns": list(fields), "spectrum": spectrum, "rank": rank, "folds": fits,
              "vs_uniform": metrics(part, original, scores)}
    print(name, len(scores), round(scores.mean(), 7), flush=True)
    expanded = np.full(len(good), np.nan)
    expanded[good] = scores
    return expanded, record


def compare(x, original):
    fits = {}
    primary = {}
    for offset in FREQUENCIES:
        fields, align = columns(x, original, offset)
        for width in (MARGINS if not offset else (0,)):
            ok = observed(x, align, width)
            label = f"{offset}_{width}"
            fits[label] = {}
            scores = {}
            kinds = ("neighbor", "main", "split", "continuous") if not offset else ("continuous",)
            for kind in kinds:
                scores[kind], fits[label][kind] = run_fit(
                    x, original, design(x, fields, align, kind), ok, f"{label}_{kind}")
            if not width:
                primary.update({(offset, k): v for k, v in scores.items()})
            for k, v in scores.items():
                for base in ("neighbor", "split", "main"):
                    if k == base or (k != "continuous" and base != "neighbor"):
                        continue
                    control = scores[base] if not offset else primary[0, base]
                    good = np.isfinite(v) & np.isfinite(control)
                    fits[label][k]["vs_" + base] = metrics(select(x, good), original, (v-control)[good])
    key = "0_0"
    report = fits[key]["continuous"]
    for offset in FREQUENCIES[1:]:
        report[f"vs_placebo_{offset}"] = metrics(x, original, primary[0, "continuous"]-primary[offset, "continuous"])
    return fits


def verdict(external):
    a = external["0_0"]["continuous"]
    b = a["vs_neighbor"]
    groups = b["regions"].values()
    positive = sum(v["gain"] > 0. for v in groups)
    tests = {"worthwhile": b["gain"] >= .005,
             "all_lower_bounds_positive": all(v["central95"][0] > 0 for v in b["ranges"].values()),
             "majority": 2*positive > len(groups),
             "beats_placebos": all(a[f"vs_placebo_{f}"]["gain"] > 0 for f in FREQUENCIES[1:])}
    return {"tests": tests, "positive_slabs": positive, "supported_slabs": len(groups), "passes": all(tests.values())}


if __name__ == "__main__":
    start = monotonic()
    panel = load()
    output = {}
    for k, mask in (("external", panel.external), ("original", panel.original)):
        print(k, flush=True)
        output[k] = compare(select(panel, mask), k == "original")
        dump(OUTPUT / f"results/{k}.json", output[k])
    dump(OUTPUT / "results/verdict.json", verdict(output["external"]))
    print("elapsed seconds", round(monotonic()-start, 1))
