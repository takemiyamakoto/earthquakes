# What changed in the forecast

[Plan](PLAN.md) · [Older correction](../showcase/METHODS.md) ·
[Active features](TRIGGERS.md) · [Learned rules](SEARCH.md) · [Code](src)

## The forecast and the denominator

Each midnight UTC issue covers [T, T+h) with h = 1, 7 or 30 days.
Restart each even January, advance by h days and discard the incomplete
tail. Score origins of reported magnitude at least 5.0 through 21 December
2026, without depth filtering. The previous 130,392-cell equal-area grid,
Soon expected counts and past-only rolling levels are retained. ComCat's
revised reports are used in the replay. This is an idealized retrospective
study. For the catalog history, gaps in magnitude coverage, upstream
sources, archive checks and reconstruction limits see the
[original methods](../showcase/METHODS.md).

Use expected count μ and integer observed count y. The count score is
Σ(y log μ − μ), including every unoccupied cell and leaving out the
common factorial term. Given a log correction δ, the change is
Σ(y δ − μ expm1(δ)). Divide by all observed events in the period at
that horizon for a paired gain. An improvement in this score can arise
from better total counts, better placement, or both. A fixed total for
one part of the forecast is a constraint on the optimization problem,
not an assumption that an earthquake happens.

## Two complementary corrections

The earlier correction only operated within 100 km of an M4+ report
during the previous seven days. Here **every** cell belongs to one
of two mutually exclusive groups at issue. Each receives a separately
trained model with 16 inputs. No new parameters have been fitted to
reserved events. Development initializes on 2000–03. Each subsequent
two-year block uses all preceding out-of-fold Soon forecasts as training
data. No validation or tuning takes place within 2014–25 or 2026. The
fixed refit schedule still allows completed labels to enter subsequent
training sets. The periods have all informed earlier research.

**Recent activity.** For each eligible cell, inputs 0–5 are log Soon
daily rate, log Soon/Next, log one plus hours since the last report,
maximum magnitude, log one plus weekly count, and minimum epicentral
distance in 100 km. [Inputs 6 through 15](TRIGGERS.md) integrate a
magnitude-dependent kernel over the actual cell rectangle, characterize
sequence evolution and estimate the spatial concentration of reports.
The depth feature only uses earlier accepted measurements. The procedure
separately perturbs the reporting gate, locations and magnitudes using
the previous study's delays. This holds Soon and Next fixed. It tests
the dependence of the extra correction on recent reports.

**Outside recent activity.** Freeze these inputs before the first issue
of each two-year block. A cell can enter or leave this population as
events occur. For a cell i, Σ y and Σ μ over its eligible issues suffice
for an exact correction fit because its log multiplier is constant.
The current block's totals enter scoring and later training only. They
are absent from the current feature vector. The censuses of past errors
below count just this outside population. Empty cells with no outside
issues have zero exposure and no weight.

Let t denote elapsed years since 1990, B the prior M5+ count since 1990,
S the smaller M4+ count, N = B+S, Q the number of distinct 91.3125-day
bins containing such reports, and b the pre-block steady daily rate
in the original showcase. Let L(x,y,k) = log((x+k)/(y+k)).
Neighbor means and totals use centers within 130 km except the cell itself.

| Index | Outside inputs |
| ---: | --- |
| 0–1 | log b and L(b, neighbor mean b, 0.000001) |
| 2 | log(1 + count of 1973–89 M4.8+ / 17) |
| 3–5 | log(1 + N/t), log(1 + B/t), log(1 + Q/t) |
| 6 | L(Q, N, 3) |
| 7–8 | L(S, 6B, 6) and L(neighbor total S, 6 × neighbor total B, 20) |
| 9 | L(last three years' N, 3N/t, 5) |
| 10 | (count at 70 km or deeper + 1) / (count with usable depths + 4), both excluding pinned depths |
| 11 | L(count at M6+, B/10, 2) |
| 12–13 | L(N, neighbor mean N, 1) and L(Q, 4 × 365.25 × b × t, 2) |
| 14–15 | L(recorded, expected, 3) from earlier outside issues and L(regional recorded, regional expected, 15) |

Regional totals for input 15 include the center and use a Gaussian
weight with scale 175 km, truncated at 320 km. Smoothed comparisons
and scales are modeling choices. Catalog density and magnitude mix can
reflect reporting coverage as well as seismic activity.

## Separating what the search learned

1. Use Soon-weighted training means and standard deviations with a floor
   of 0.000001. Clip z scores at ±4 and add an intercept. Fit all slopes
   by capped Poisson count likelihood with penalty 120 times half the
   sum of squared coefficients. Use the unmodified Hessian at zero as
   a fixed preconditioner for up to 18 steps, halving a rejected step.
   Save the objective trace. The linear predictor a is capped at ±0.8.
2. Use w = μ exp(a) and recursively halve total w by nine successive
   predictor axes. Resolve equal values by input row index. Split the
   mass and corresponding count fraction of the crossing row exactly.
   Each of the 512 groups supplies its weighted mean z and the clipped
   log ratio L(Σy, Σw, 2) within ±2. Two predetermined axis orders create
   alternative partitions. All 16 means are supplied each time.

   | Population | First axis order | Second axis order |
   | --- | --- | --- |
   | Outside | 0 13 12 14 7 10 3 11 9 | 2 5 15 4 8 1 6 0 12 |
   | Recent | 0 6 1 7 10 8 3 15 14 | 2 4 5 9 11 12 13 6 0 |

3. Use [Makoto Learn](SEARCH.md) to find oblique partitions, ordinary
   axis partitions or chains of rectified features. An independent
   squared-error CART control uses unquantized group means, minimum
   eight groups per leaf, at most three levels and ignores gaps at or
   below 10⁻¹². Makoto uses its own integer thresholds and admissibility
   rules. The methods share examples, depth budget and rate-fitting
   code. Their candidate spaces differ.
4. For each proposed feature matrix U, use the original training rows
   and rates. X holds the complete linear basis including the intercept.
   Let W = diag(w), A = XᵀWX + 10⁻⁷I and P = A⁻¹XᵀWU. The new basis
   U − XP removes its projection onto the old linear space up to the
   numerical regularizer. Set C = UᵀWU − UᵀWXP. Fit the new coefficient
   vector by solving (C + Λ)α = (U − XP)ᵀ(y − w), a single regularized
   second-order update. Λ is diagonal with entries 12 + 400 Cⱼⱼ / A₀₀,
   flooring Cⱼⱼ at zero. Keep α and Pα separately. The regional
   partitions and network units belong to Makoto. These count
   coefficients and shrinkage choices belong to this study.
5. Clip each added log correction to ±0.35, average the two partitions,
   add to a, clip to ±0.8, then multiply by 0.75. The matched ridge uses
   just 0.75a. We also report each partition on its own. Local variants normalize after fitting and
   subtract log(Σ μ exp(δ) / Σ μ) from each recent cell's correction
   **within its issue and Grid(18) region**. This uses no observations
   from the target window. It preserves that region's recent total
   exactly. After normalization those log changes can reach ±1.2.
   Outside rates stay as in the corresponding unrestricted model.

## Checks on the result

The [decision program](decision.py) applies the dated gates to one
choice. A secondary model with a larger gain cannot replace it. The main
intervals are paired empirical 95% ranges over 2,000 draws with
replacement. The primary units are Grid(18) cells by 91.3125-day time
bins, including empty regions. A second calculation resamples whole
issue years. A single 2026 year has no between-year uncertainty estimate.
Omissions remove one or ten busiest region-quarters from the score,
without retraining. Longitude sectors begin at −180°, −90°, 0° and 90°.
The deep subset is the existing Slab2 footprint with depth ≥70 km,
used for evaluation only. First and repeat terms are the log rates
for the first and additional events in each occupied cell-issue.
They share the same exposure penalty.

Occurrence chance is 1 − exp(−qμ), with q equal to (100 + occupied
cells) / (100 + events) in the previous complete prediction block,
summing over issues. Compare the same conversion for both methods.
We retain the ten original bands, mean Brier loss over all cell-issues,
absolute band error per occupied cell, and counts inside the top
ceil(130392 / 20) cells at each issue. Ties prefer lower cell index.
The [Rust census](src/score.rs) checks Soon against the previous release
and the [independent Python scorer](independent.py) checks the component
and combined gains of all 18 models. Both rely on the same input tables.

## Secondary checks after selection

The [daily score decomposition](allocation.py) reconstructs the global
expected total for each issue from the full grid. For two forecasts
with daily worldwide totals A and B and N recorded events, the change
in count score is N log(A/B) − (A − B). The remainder of the original
cell score difference is Σ yᵢ log[(μᵢ/A)/(νᵢ/B)]. This measures relative
location given the daily event count. Zero-event days still contribute
to the count term. Only the combined score tests the complete forecast.

[Allocation results](results/allocation.json) include a second paired
resampling of whole years with 20,000 NumPy draws and seed 3. It uses
the same resamples against ridge, CART and Soon. [Stability](results/stability.json)
also reports the range after dropping each year in turn. The
[delayed-report audit](DELAYS.md) adds an exhaustive paired resampling
of two-year fitting periods. These post hoc diagnostics change neither
the primary resampling nor the scoring rules. Rolling fits share training
histories. No resampling scheme supplies independent prospective data.

The linear fits use a fixed optimization budget. Three early recent
models used the full budget with last objective improvements above
10⁻⁶, at seven and 30 days in 2004 and seven days in 2006. The daily
models and all fits from 2014 onward had smaller final increments.
No claim of global optimality is required for the matched comparisons.
