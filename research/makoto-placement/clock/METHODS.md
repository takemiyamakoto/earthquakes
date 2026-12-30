# Checking the delayed scenario

The [plan](PLAN.md) and [precalculation checksums](PRECALC.sha256)
identify the design, implementation, tests and dates affected.
The input list came from the catalog and UTC calendar independently
of any forecast or outcome. The [audit](../verification/clock_check.py)
supplied the date schedule, signs, visibility rules and the reference
totals for all source and issue combinations.

Elapsed epoch seconds divided by 86,400 and integer epoch days plus
the fraction of a day can differ in the least significant bits of a
floating point value. When the origin time is exactly halfway between
two tenths of a second, multiplying by 864,000 and rounding may give
a different parity. The delayed simulation uses this parity to add or
subtract 0.2 from the catalog magnitude. This can move a report across
the M4 inclusion threshold or across the M5 threshold where latency
changes from one day to one hour.

We changed the sign alone to the value from the day-plus-fraction
arithmetic used by the [Rust code](../../atlas/src/data.rs).
For each affected block we copied the provisional source links into
memory, matched by original time and magnitude, and replaced their
provisional magnitude. Multiple links to the same source all change.
An origin may affect two successive daily forecasts. The alternate
table leaves the stored time, age, geometry, earlier model inputs and
reporting delay rules unchanged.

At each affected date the [script](sensitivity.py) reconstructs the
issue's input fields, recomputes the original delayed placement scores
and checks the archived record. It then evaluates the same model
parameters on the alternate input using identical allocation rules.
Group means must sum to their sequence totals within 10⁻¹⁰, worldwide
means within 10⁻⁹. The original full score row must match within 10⁻⁹
and both capture totals must match exactly at each budget. Only the
affected dates get new placement scores. Every unchanged date stays in
the totals. Counts of forecast cells, recorded events and occupied
cells are taken from the unchanged main archive.

## Saved data

[changes.json](changes.json) groups the changed origin and issue pairs
by period, horizon and UTC day number since 1970. Each row gives the
placement time in days, catalog magnitude, original sign, alternate
sign and whether availability changed. The [effects](effects.json)
store a hash of each input score tape, one original total and the
issue-level changes per block. Matrix rows are ridge, CART, Makoto,
isotropic, noSmall and rotated. Each row contains summed count gain,
Brier reduction, binary log gain, then the three pairs of events and
occupied cells captured at 130, 1,304 and 6,520. The original totals
are relative to the sequence model. Changes compare alternate with
original. The summary normalizes the first three quantities across the
full period. The final six quantities remain raw differences in hits.

## Reproduce

From the repository root the portable checks below use standard
Python 3.11 or later and the included parent experiment records.
They validate files, issue membership and changed pair counts, then
regenerate the summaries from the per-issue deltas and check all six
models against the original main comparisons.

```sh
(cd research/makoto-placement/clock && shasum -a 256 -c SHA256SUMS)
python3 -B research/makoto-placement/clock/sensitivity.py review
```

The numerical replay needs the complete main results, caches and the
same environment as the parent study. Commands compare any existing
outputs byte for byte and refuse to replace changed results.

```sh
set -e
unset PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1 VECLIB_MAXIMUM_THREADS=1 JOBS=3
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
p=.cache/loading/py/bin/python
w=research/makoto-placement/clock
"$p" "$w/sensitivity.py" scan
"$p" -m unittest discover -s "$w"
"$p" "$w/sensitivity.py" run
```
