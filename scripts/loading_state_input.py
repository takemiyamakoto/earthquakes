"""Build local, event-level stress steps for the eleven-location state study.

Redirect stdout into the ignored cache. Times are UTC days since 1970-01-01.
Each step contains [time, shear, two-plane normal tension, isotropic tension].
All stresses are in Pa. The pressure increment is minus the Skempton
coefficient times the last entry. No pressure response has yet been added.
"""
import hashlib
import json

import numpy as np

if __package__:
    from . import loading_cycle as cycle, loading_transfer as tr
else:
    import loading_cycle as cycle, loading_transfer as tr


def reference():
    return json.loads((tr.STUDY / "transfer-results.json").read_text())


def panel():
    """Recover the original target indices, preserving catalog and cell order."""
    if __package__:
        from . import loading_reconstruction as reconstruction
    else:
        import loading_reconstruction as reconstruction
    rows = cycle.read(tr.ROOT / ".cache/loading/cycle.jsonl")
    d = cycle.Data(rows)
    p, share = reconstruction.original(d)
    old = reference()
    cells = old["cells"]
    if (len(p.index) != old["events"] or p.size != 11
            or reconstruction.centers(p.cells) != [tuple(c["center"]) for c in cells]
            or not np.array_equal(p.counts, [c["counts"] for c in cells])
            or not np.allclose(p.weight, [c["weight"] for c in cells], atol=1e-12, rtol=0)
            or abs(share-old["original_weight"]) > 1e-12
            or not np.allclose(reconstruction.spans(p, d.y), [c["gaps_pa"] for c in cells],
                               atol=1e-7, rtol=0)):
        raise ValueError("previous eleven-cell comparison changed")
    return rows, d, p


def components(stress, planes):
    """Slip-directed shear, mean normal tension and mean stress in 3D."""
    traction = planes @ stress @ planes.T
    shear = traction[..., 0, 1]
    normal = np.trace(traction, axis1=-2, axis2=-1)/2
    isotropic = np.trace(stress, axis1=-2, axis2=-1)/3
    return shear, normal, isotropic


def prior_steps(cat, i):
    """Use only complete calendar years preceding the target year."""
    year = int(cat.year[i])
    start, stop = tr.JAN[year-10], tr.JAN[year]
    idx, distance = cat.nearby(cat.pos[i], stop)
    prior = cat.time[idx] >= start
    near = distance < np.maximum(20000., 2*cat.radius[idx])
    use = idx[prior & ~near]
    counts = (len(use), int((prior & near).sum()), int((prior & near & (cat.mw[idx] >= 7)).sum()))
    _, stress = tr.elastic(cat.moment[use], cat.pos[i]-cat.pos[use])
    times = cat.time[use]
    steps = np.column_stack((times, *components(stress, cat.planes[i])))
    if (not np.isfinite(steps).all() or np.any(np.diff(times) < 0)
            or np.any(times < start) or np.any(times >= stop)):
        raise ValueError("invalid pre-year stress history")
    return steps, counts


def check_history(p, counts, static, old):
    """Compare all 66 depth-by-era means, cell link counts and exclusions."""
    groups = np.zeros((p.size, 3), dtype=int)
    np.add.at(groups, p.cell_index, counts)
    expected = [np.ravel(c["receiver_cfs_kpa"]) for c in old["cells"]]
    if (not np.array_equal(counts.sum(axis=0), old["source_links"])
            or not np.array_equal(groups, [c["source_links"] for c in old["cells"]])
            or int((counts[:, 1] > 0).sum()) != old["targets_with_omissions"]
            or not np.allclose(p.means(static)/1000., expected, rtol=0., atol=1e-9)):
        raise ValueError("stress steps differ from the static transfer study")


def prepare():
    digest = hashlib.sha256((tr.STUDY / "state-plan.md").read_bytes()).hexdigest()
    rows, _, p = panel()
    cat = tr.archive()
    old = reference()
    matched = [cat.match(rows[j]) for j in p.index]
    if len(cat.time) != old["sources"] or len(set(matched)) != len(matched):
        raise ValueError("source inventory or receiver uniqueness changed")
    counts = np.empty((len(matched), 3), dtype=int)
    static = np.zeros(len(rows))
    targets = []
    for k, i in enumerate(matched):
        steps, counts[k] = prior_steps(cat, i)
        static[p.index[k]] = (steps[:, 1]+.6*steps[:, 2]).sum()
        targets.append({"time": float(cat.time[i]), "year": int(cat.year[i]),
                        "lat": float(cat.lat[i]), "lon": float(cat.lon[i]),
                        "depth": float(cat.depth[i]), "mw": float(cat.mw[i]),
                        "steps": steps.tolist()})
    check_history(p, counts, static, old)
    return {"plan_sha256": digest, "targets": targets}


if __name__ == "__main__":
    print(json.dumps(prepare(), allow_nan=False, separators=(",", ":")))
