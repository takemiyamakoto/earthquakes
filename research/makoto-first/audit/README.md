# Independent checks of state, mark and score calculations

The [audit plan](PLAN.md) was hashed after reading the scoring source
and before running new numerical checks. The study's [choice](../results/choice.json)
was sealed separately. This audit cannot select a different candidate.

## Findings

The calculations reproduced the half-strength choice and every
decision in the [verdict](../results/verdict.json). Some individual
comparisons passed. No horizon met the complete count or probability
criteria under both reporting assumptions.

The audit covered **14,568 issue and scenario combinations**. The 54
block starts received a separate full-grid reconstruction in addition
to the checks on all tapes. Discrete counts matched exactly. The
table gives conservative upper bounds on maximum absolute differences.

| Period | Issues × scenarios | Full reconstructions | Lookup values | Rebuilt issue metrics | All-issue accounting | Published aggregates |
|---|---:|---:|---:|---:|---:|---:|
| [2010–13](dev-aggregate.json) | 3,434 | [12](dev-issues.json) | 1.35e−15 | 4.80e−10 | 7.86e−10 | 7.28e−12 |
| [2014–25](replay-aggregate.json) | 10,302 | [36](replay-issues.json) | 6.94e−16 | 2.60e−10 | 2.63e−10 | 5.83e−11 |
| [Partial 2026](extension-aggregate.json) | 832 | [6](extension-issues.json) | 9.29e−16 | 1.54e−10 | 8.73e−11 | 1.82e−12 |

The eight retained control arrays matched exactly. Common-period
published control summaries agreed within 3.47e−18. Development
revealed a quarter-indexing error in the audit's initial array
comparison. The corrected code filters issues after selecting the
score field, preserving the scenario axis. A regression test checks
that result against an explicit sum. No forecast or scoring code
required a change.

## What was checked

- [First issues](issues.py) recomputes the first complete issue for
  every even-year block from 2010 through 2026, each reporting condition
  and all three horizons. It reconstructs the 25 forecast variants on
  all 130,392 cells for those issues. A separate decoder evaluates
  the exported directions, chained activations, tree leaves, projection
  and clipping. It checks the complete 26,460-row mark lookup for each
  horizon, both count states and the shared fit. It rebuilds the recent
  report categories from archived integer codes, elevation relative to
  steady rates, the blended anchor and the prior probability curves.
- For each reconstructed forecast NumPy computes all 38 quantities
  independently of the C++ census. It sorts every cell, including
  cutoff ties in ascending cell order. The eight earlier forecasts
  are compared with their retained scores. The 17 new forecasts and
  conversions are compared with the new scores. Discrete coverage and
  band counts must agree exactly. The field `capped` counts cells
  where the old probability exceeds the new mean, across two strengths
  and two scenarios on the first issue of a horizon and block.
- [Aggregate calculations](aggregate.py) check the time grid, labels,
  coverage, count identities, probability band totals, control copies
  and geographic accounting over **every** issue. They rebuild the
  published annual and pooled scores, omission results and paired
  intervals, repeat the development choice and evaluate the final
  gates. The regional draws sum directly sampled rows. The six-block
  draws use all ordered base-six index sequences. Calibration draws
  resample differences on whole worldwide quarters. The two scenarios
  use the same events and never contribute independent observations.
- Original control arrays, including region and sector totals, must
  match the previous release exactly. Common-period summaries are
  compared directly for 2014–25 and partial 2026. The previous study's
  development interval also included 2008–09, so the development
  archive receives the array check only. The zero prior-summary
  discrepancy in the development record is a placeholder.
- [Nine synthetic tests](test_audit.py) include numerical derivatives
  of the mark likelihood, clipping and threshold behavior, equal-rate
  cutoff ties, time and geographic array orientation, denominator
  checks and resampling sign conventions.

The screens use a maximum absolute difference below 10⁻⁷ for additive
totals, 10⁻⁹ for normalized scores and ranges, and 10⁻¹¹ for lookup
tables. The audit uses the same stored input data, earlier fitted
coefficients and original labels. It does not refit or independently
collect the data. Reproducing a historical score cannot establish
prospective performance.

## Reproduction

The portable check uses only Python 3.12 and the study summaries.

```sh
w=research/makoto-first/audit
python3 -B "$w"/checks.py
(cd "$w" && shasum -a 256 -c SHA256SUMS)
```

For full reproduction, use the main study's local numerical environment,
original archives, saved fits, choice lock and completed score tapes.
From the repository root with assertions enabled, run

```sh
unset PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1 VECLIB_MAXIMUM_THREADS=1
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
w=research/makoto-first/audit
p=.cache/loading/py/bin/python
"$p" -m unittest discover -s "$w"
for phase in dev replay extension
do
  "$p" "$w"/issues.py "$phase"
  "$p" "$w"/aggregate.py "$phase"
done
"$p" "$w"/checks.py
```

The scripts read the upstream archives and compare rebuilt audit
records with their existing bytes. Numerical dependencies and
processor arithmetic can affect the last decimal places.
