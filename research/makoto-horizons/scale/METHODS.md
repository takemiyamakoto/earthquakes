# Cross-horizon allocation method

The [plan](PLAN.md) was hashed before starting new forecasts. The
[choice](results/choice.json) seals that plan, the code, the development
results and the earlier inputs. Development used 2000–03 for initial
history. Every two-year model from 2004 on used only completed earlier
issues. Training is pooled over both horizons and reporting scenarios.
Each receives weight one quarter. Neither pair of replays supplies
independent earthquake observations. No series is added to the
historical catalogs.

## Construct five paired fields

Use Soon's calibrated horizon count μ and its one-day count m, both
issued at the **same midnight** for each cell. Use every 7-day and
30-day issue of the previous study, restarting in even January and
truncating incomplete tails. The 2026 input series ends before
22 December. Daily grids are joined by exact origin day. Forecasts
issued on later mornings are never integrated over the target horizon.

Let h be the horizon in days and b the steady daily rate used in the
archived background model. Regions R are the 412 cells of Grid(18)
assigned to the centers of the 130,392 scored cells. Logs are natural.
The five pairs follow this order.

| Pair | First coordinate | Second coordinate |
| --- | --- | --- |
| Decay | log(h m / μ) | log(h Σ_R m / Σ_R μ) |
| Level | (log(μ / h) + 8) / 2 | log(μ / (h b)) / 2 |
| History | Quarter occupancy relative to steady exposure | Neighbor magnitude mixture |
| Reports | log(1 + count of M4+ reports in previous seven days within 100 km) | Log fraction of persistent local quarters |
| Errors | Twice earlier cell log ratio of observed to expected | Twice earlier smoothed regional log ratio |

The previous [outside features](../../residual/METHODS.md) supply
log b, historical fields and earlier errors, indices 0, 13, 8, 14 and
15. Archived [active features](../../residual/TRIGGERS.md) 4 and 15
supply the report pair. Use (0, −2) on cells without a qualifying
report. The delayed branch perturbs recent positions and magnitudes,
with one-hour or one-day reporting lags as in that source. The upstream
forecasts and earlier histories remain fixed. Round all ten coordinates
to multiples of 1/16 with ties to even and clip to [−4,4]. These scales
were set without estimating means or standard deviations from future
blocks.

## Learn an allocation from earlier errors

Let x be the ten quantized features with an intercept. The first
update solves

    (Σ w x xᵀ + Λ) β = Σ (y − w) x

where w and y are expected and recorded counts weighted by one
quarter. Λ has diagonal 10 on the intercept and 250 on all slopes.
This is one penalized Fisher step for log-rate corrections around
Soon, before imposing conservation. The ridge control stops here.
There is no claim of an optimum for the normalized forecast.

For each pair, a 129 × 129 table sums w, y and w x over all rows.
These suffice for the first update as well as the remaining score
y − w − w xᵀ β on the pair grid. The code merges the identical
part of both reporting scenarios by using twice the weight on a
single row. A separate test sums the duplicated rows and checks the
result against the aggregated normal equations. Descriptive scores
always retain each scenario separately.

Supply the previous [group construction](../../reliability-next/model.py)
with nonnegative discovery exposure w (1 + xᵀ β), clipped to
[0.05w, 3w] **after** aggregating within each pair location. Form
16 by 16 equal-exposure groups, apportioning tied coordinates
proportionally. Each receives mean coordinates and log observed to
expected ratio with three pseudo-events and clipping to ±2.

The real [pinned Makoto Learn search](../../reliability-next/directions/README.md)
uses those groups to supply Deep, ReLU and Geometry bases. Matched
CART sees the same groups. For each basis project off the constant
and both slopes using w, with numerical diagonal 10⁻⁷. If B denotes
the resulting columns, let G = Bᵀ diag(w) B. Fit the nonlinear
readout to the original score residual, without the discovery
exposure clip, by solving

    (G + diag(16 + 1200 diag(G) / Σ w)) α = Bᵀ (y − w − w xᵀ β).

When evaluating the full lattice, truncate each pair response
to ±0.3. For the Makoto model take 40% Deep, 30% ReLU and 30%
Geometry. For CART use its own response. For each model take
0.8 times the linear predictor without intercept plus 0.4 times the
sum of responses. Clip to ±0.5 and exponentiate to obtain a positive
weight. The no-daily ablation discards both decay coordinates, removes
their pair, and re-estimates the entire ridge and nonlinear fit on
the remaining four pairs.

## Conserve forecast totals

For each group of cells S, give cell i count

    λᵢ = μᵢ rᵢ Σ_S μ / Σ_S μ r

where r is its fitted positive weight. The local policy defines S
as the cell's region, the global policy uses the entire issue. This
enforces the corresponding total on every issue for every model,
irrespective of the outcome. The unnormalized weights are bounded.
The final ratio λ / μ is between exp(−1) and exp(1). There is no
fitted gain from changing the number of expected global events.

Rank policies on the worse of all four development gains over Soon.
Freeze the single better policy including control normalization.
Use Σ[y log(λ/μ) + μ − λ] divided by all M5+ events for each period,
including every empty cell in both the normalization and penalty.
Individual region-quarters can have nonzero expected-count differences
under global normalization. The code retains those penalties in the
paired comparisons. The full supplementary result is for count
forecasts only.

Use 2,000 paired draws of geographic region by 91.3125-day quarter,
including empty blocks, with NumPy default generator seed 3. Pool
counts within identical region-quarter indices spanning a refit.
Also enumerate all ordered resamples of whole fitting periods
(5⁵ development, 6⁶ replay). Divide each sampled sum by the sampled
event count and take central 95% ranges. A single partial year cannot
support the latter interval. Year summaries use issue year.

## Numerical checks

The [NumPy development replay](run.py) checks every issue's total,
the first issue's direct count-log difference and regional
conservation per block. The [compiled path](allocation.cc) uses
a separate C++ evaluator and explicit accumulation of region masses,
all gains and linear score moments. It reads exactly the same inputs
through a second [decoder](native.py), using libzstd in memory. The
comparison covers the complete first development block at each
horizon, both reporting assumptions, both normalization policies and
all four methods. It shares the fitted basis lookup and feature code.
[Verification results](results/verification.json) give the largest
single-issue and region-quarter differences in total nats. The later
runs use the compiled path, with conservation and agreement checks
against the archived counts and the matched control scores.

## Reproduce

Use the main project's archived studies and [previous environment](../../reliability-next/RUN.md).
Build the earlier directions executable from its pinned package before
running the code below. No frozen forecasts are re-created. From the
repository root use Python 3.12, NumPy 2.2.6, zstd 1.6.0 with the
libzstd shared library, and clang++ with C++17 support. The development
commands recreate the local historical sufficient statistics that the
choice checker needs. The read-only [input manifest](inputs.json)
covers 668 files, including day-specific upstream forecast grids, both
past model releases, reference scores and source. `study.py inputs`
checks this manifest byte for byte.

```sh
set -e
w=research/makoto-horizons/scale
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
export MKL_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
(cd "$w" && shasum -a 256 -c PLAN.sha256)
python3 "$w"/study.py inputs
python3 "$w"/fields.py
python3 "$w"/run.py dev
python3 "$w"/native.py verify
python3 -m unittest discover -s "$w"
python3 "$w"/study.py dev
python3 "$w"/study.py check
for phase in replay extension
do
    python3 "$w"/native.py "$phase"
    python3 "$w"/study.py "$phase"
done
python3 "$w"/tables.py
```

The initial one-time lock used `study.py seal` after development.
The published record uses `check` instead. Existing results must match
byte for byte when recomputed. Numerical library and compiler choices
can affect floating-point results. For a compact check without grid
archives or NumPy, run only `tables.py` using Python 3.12. This checks
all weighted year and window aggregates, both policies, the development
winner and the exact time-based intervals from the locked forecasts.
It cannot reconstruct forecasts from the compact tables alone.

The [first-issue illustration](EXAMPLE.md) and [matched reduction
check](CONTROL.md) are descriptive additions. The latter evaluates
the same reduced linear and tree models the original ablation already
fitted. It reads only weekly grids, constructs the remaining eight
features and requires the reduced Makoto score to match the original
replay calculated with the two unused daily fields still present.
Use the same environment after the numerical runs above.

```sh
python3 "$w"/example.py
python3 "$w"/control.py
```
