"""Why can many pair corrections lose to the common ridge baseline?"""

from basis import np, SCENARIOS, PARTS, columns, require


def inspect(records):
    """Held gradients, quadratic costs, cross-terms and actual capped gains."""
    result = {}
    for part in PARTS:
        out = {}
        for family, procedure in (("mixed", "transfer"), ("cart", "tree")):
            rows = []
            for r in records:
                u = r["training"][part]
                ix = columns(len(u["b"]))[procedure][2:]
                gram = np.asarray(u["H"])[np.ix_(ix, ix)] * 0.55**2
                slope = 0.55 * np.asarray(u["b"])[ix]
                layer = np.array(r["weights"][part][procedure])[ix]
                summary = np.mean(
                    [r[m]["parts"][part]["noise"][family] for m in SCENARIOS], axis=0
                )
                require(
                    abs(np.trace(gram) - summary[0]) < 1e-7
                    and abs(gram.sum() - summary[0] - summary[1]) < 1e-7,
                    "Curvature mismatch",
                )

                def actual(name):
                    return float(
                        np.mean([r[m]["parts"][part]["gains"][name] for m in SCENARIOS])
                    )

                full = actual(family) - actual("ridge")
                require(abs(full - summary[2] - summary[3]) < 1e-7, "Growth mismatch")
                rows.append(
                    dict(
                        year=r["year"],
                        axes=u["axes"],
                        priorFitWeights=layer.tolist(),
                        marginalScore=slope.tolist(),
                        secondOrderPerPair=(slope - 0.5 * gram.diagonal()).tolist(),
                        gradient=float(slope.sum()),
                        separateCost=float(0.5 * np.trace(gram)),
                        overlapCost=float(0.5 * (gram.sum() - np.trace(gram))),
                        quadratic=float(slope.sum() - 0.5 * gram.sum()),
                        exact=full,
                        selected=int((layer > 0).sum()),
                        total=len(ix),
                    )
                )
            totals = {
                key: sum(row[key] for row in rows)
                for key in (
                    "gradient",
                    "separateCost",
                    "overlapCost",
                    "quadratic",
                    "exact",
                    "selected",
                    "total",
                )
            }
            out[family] = dict(totals=totals, blocks=rows)
        result[part] = out
    return result
