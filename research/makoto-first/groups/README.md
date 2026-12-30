# Why the 30-day probability result reversed

**The earlier losses and the 2026 gains came mostly from different
groups.** With delayed reports, forecasts originally between 0.01%
and 50% accounted for 83% of the 2014–25 Brier loss and 92% of the
log loss. In partial 2026, the 42 original high forecasts accounted
for more than the entire net Brier improvement. The middle group's
Brier change stayed negative with delays but turned positive with
revised reports.

[Post hoc plan](PLAN.md) · [All results](groups.json) ·
[Two-year totals](blocks.json) · [Conventional control](../calibration/README.md)

## Same cell forecasts within each comparison

Group every forecast by its **earlier two-part Makoto probability**.
Keep membership fixed when changing the model. The high group starts
at 50%. The middle group starts at 0.01% and excludes 50%. Each table
row uses one reporting condition and period. Periods have different
members and event mixes.

| High group | Reports | Occupied | Observed | Earlier | New Makoto | Linear | CART |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014–25 | Revised | 130/186 | 69.89% | 70.68% | 58.53% | 48.56% | 52.73% |
| 2014–25 | Delayed | 131/187 | 70.05% | 70.08% | 57.79% | 48.08% | 52.07% |
| Partial 2026 | Revised | 24/42 | 57.14% | 69.80% | 59.23% | 49.63% | 54.32% |
| Partial 2026 | Delayed | 24/42 | 57.14% | 69.46% | 58.72% | 49.23% | 53.76% |

In 2014–25 the earlier high probabilities tracked the observed
frequency closely. All three new conversions assigned too little
probability to that group. Its frequency fell in 2026, when the new
Makoto conversion was closer. The comparison against the earlier
model changes both count means and their conversion to chances.
The linear and CART columns hold the **same new means** as Makoto.

## Contributions to the score changes

Each pair gives Brier reduction per million cell forecasts followed
by Bernoulli log gain in nats per occupied cell. Positive favors new
Makoto. Each group uses the full-grid denominators so the contributions
sum to the total up to rounding. The table uses delayed reports.

| Period | Against | Below 0.01% | Middle | At least 50% | Total |
| --- | --- | ---: | ---: | ---: | ---: |
| 2014–25 | Earlier Makoto | −0.000004 / −0.000077 | −0.548029 / −0.005493 | −0.112891 / −0.000378 | −0.660924 / −0.005949 |
| 2014–25 | Linear | −0.000003 / −0.000019 | +0.099900 / +0.000087 | +0.485213 / +0.001252 | +0.585110 / +0.001320 |
| 2014–25 | CART | +0.000001 / −0.000007 | −0.031444 / −0.000189 | +0.232439 / +0.000614 | +0.200996 / +0.000419 |
| 2026 | Earlier Makoto | −0.000016 / −0.000221 | −0.014221 / +0.000703 | +0.240223 / +0.002242 | +0.225986 / +0.002725 |
| 2026 | Linear | −0.000025 / −0.000285 | −0.009279 / +0.000711 | +0.368958 / +0.000852 | +0.359653 / +0.001279 |
| 2026 | CART | −0.000018 / −0.000163 | +0.439357 / +0.004126 | +0.257986 / +0.000666 | +0.697325 / +0.004629 |

With revised reports the high group also favored Makoto over both
same-mean alternatives in both periods. Against the earlier forecast,
the revised middle and high groups contributed −0.526546 and −0.079548
to Brier change in 2014–25, then +0.111527 and +0.244807 in 2026.
Both reporting conditions used the same historical catalog. There
were only 11 complete issues in the extension after 144 in the main
replay. This descriptive attribution cannot establish stable skill,
the cause of the frequency change or real-time performance.

## Reproduce

The standalone check needs Python 3.12, this folder, the main study's
replay and extension JSON and the conventional control's tails.json.
From the repository root run

```sh
w=research/makoto-first/groups
(cd "$w" && shasum -a 256 -c PLAN.sha256)
python3 -B "$w"/check.py
```

To reconstruct the full census, use the study's environment, archived
inputs, fitted records and score tapes. All existing outputs must
agree. Only the new groups cache receives interim records.

```sh
export OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1
export OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
w=research/makoto-first/groups
.cache/loading/py/bin/python -B "$w"/monthly.py
python3 -B "$w"/check.py create
```

The NumPy calculation uses the main study's input grids and fitted
tables. It checks all four means, probability sums, squared losses
and log scores against the issue records. The portable calculation
checks group membership totals against the earlier calibration census,
equal count means across the three new conversions, and all pooled
scores and differences against the main results. Group count means
and probabilities in the JSON are sums. No model was refitted.
