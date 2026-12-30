# From a probability grid to a learned correction

These are exploratory, retrospective forecasts. [PLAN.md](PLAN.md) specifies
the decisions. [JOURNAL.md](JOURNAL.md) records execution, including the
failed first synthetic test. Source files under [src](src) are the executable
specification. The independent studies have their own designs and caveats
for [tidal timing](tides/METHODS.md), [detection](detection/README.md) and
[stress transfer](ocean/README.md).

## Forecast population

The observation in a cell is the integer number of catalog origins of
reported magnitude ≥5.0, irrespective of depth. Follow
[Block::new](../soon/src/engine.rs) and [Span](../outlook/src/reference.rs).
The equal-area grid has 320 variable-width latitude rings and 130,392 cells,
about 3,912 km² each. For each even year from 2000 onward start at midnight
UTC January 1 and step by h = 1, 7 or 30 whole days. Score [T,T+h) and
discard the incomplete tail of each two-year block. The data stop before
2026-12-22 UTC. No label crosses a fit boundary. An event in a discarded
tail can enter the next issue's history once known. No test-area exclusions.

The [input inventory](inputs.json) pins the three historical ComCat
tables, the smaller and older events prepared by [small.py](../../scripts/small.py),
historical forecasts, reference fields and other cached computations.
The smaller-event table uses M ≥4.0 and <4.75 and the larger tables start
at 4.8. The label M4+ in this study means their available union. No
interpolation fills the narrow gap. A missing report is not evidence that
no physical event occurred. Dates and magnitudes refer to the revised
historical catalog. There is no complete set of issue-time vintages.

Only origins strictly before the issue can contribute to predictor rows.
The label table is a separate array. At T an event can enter the target
and cannot enter that issue's predictors. The constructor reads the
available archive once, then takes sorted prefixes. The future deletion
and insertion tests include an event exactly at issue, later members of
the same sequence and wraparound at the date line. Historical sequence
and tree routines also have future-deletion tests. The [pack audit](src/compare.rs)
checks every label and cell by issue against the old sample, including
issues with no events. The [post-lock future-deletion check](results/future-check.json) uses
1 January 2014. Remove the catalog from that instant on and drop 25,238
receiver solutions unavailable by the block start. The labels in the
next 1, 7 and 30 days fall from 2, 31 and 112 to zero. With baseline,
ledger and fitted rules fixed, all 160,326 count and probability pairs
match bit for bit across 18 fits, both report-delay settings and all
horizons. The gate matches over the full grid. This test checks predictions,
not the historical availability of catalog revisions.
The prospective protocol requires proper as-of feeds.

## Which benchmark answers the question?

* Steady uses the pre-window isolated-event map from Outlook. Its daily
  rate is the observed M5+ rate since 1990, frozen before the window.
* ETAS uses the historical Outlook time and distance kernels integrated
  over the horizon. Outlook adds its previously fitted linear tilt and
  rectified Makoto directions. The daily flat surface is independently
  fitted using the same historical rows and inputs without bends. **Outlook
  over flat** isolates the contribution of the bends more closely than
  Outlook over ETAS. Both refit coefficients on all prior rows. The folded
  model standardizes features before its validation block, whereas the flat
  model standardizes on the full prior set. These choices can affect which
  values hit the clipping limits. There is no corresponding archived flat
  file at the two longer horizons.
* Next combines fitted productivity and a pace adjustment with four
  forests on twenty features. Soon adds the small and older record,
  two sequence variants and sixteen forests per variant on 26 features.
  At 30 days Soon combines within-horizon and joint forests in log space.
  The variant counts are then averaged. These two tree corrections are
  not Makoto models. They share historical maps and the original proposal
  distribution for exposure with other studies. Their retrospective
  rebuild does not replace the frozen forecast files.
* [Next](../../docs/next.md), [Soon](../../docs/soon.md),
  [Latent](../../docs/latent.md) and [Sky](../../docs/sky.md) provide
  evidence for using Soon as the common offset. The small improvement in
  Latent was relative to an earlier unlevelled forest. No stronger
  compatible count benchmark was established. Conditional location in
  [Learning](../../docs/learning.md) and [Reliability](../../docs/reliability.md)
  assumes an event or a selected follow-up. A within-window process that
  updates immediately after every earthquake also answers a different
  question. None is interchangeable with the fixed-issue count score.

[archive.rs](src/archive.rs) first reproduces the previously reported
Monte Carlo estimates. Event rows supply the log term, synthetic rows
supply weighted exposure, and both draws use the archived six-draw rolling
level. The sixty-control comparison changes the evaluation sample, leaving
the historical fit and level intact. It is an integration check on the
same earthquakes. The word *draw* refers to six or sixty controls per
event and never to six or sixty independent earthquake catalogs.

[census.rs](src/census.rs) rebuilds the forests from earlier rows, with the
immediately previous block used for their original validation. Each block
uses its historical physics parameters. The signed-distance side of every
tree split determines its leaf. Only identical split signatures reuse a
multiplier, and no outcome enters this operation. Within each two-year
window a cell with no contributing parents retains its static Outlook
values until a parent appears. Raw expected counts are saved as positive
binary32 values in 24-issue batches, differenced by bitwise XOR over time
and losslessly compressed. Calculations and score sums use binary64.
The census is exhaustive over cells, subject to the inherited spatial,
kernel and numerical approximations.

Three differences from the sampled study need care.

1. Some historical parents have M in [4.95,5.0). The original sampler
   includes them in its reference rate. Outlook's own catalog for ETAS
   requires 5.0 and its kernel integration also differs slightly. The
   census uses Outlook's ETAS for both the plain and folded predictions.
   The *targets* are identical. See the [California check](JOURNAL.md).
2. Next is evaluated through Soon's version of the history engine. Its
   pulse interpolation, regional attribution and adaptive grouping of
   weak sources can flip individual tree splits. The original sampled
   figures are preserved separately. Per-window files under
   [checks](results/checks) separate discrepancies on the stored features
   from those on rebuilt features. For each model, `gain_per_event` there
   compares rebuilt raw rates with archived raw rates on the six-control
   sample, before the rolling adjustment.
3. Count calibration uses the actual sum of rate over **every** cell.
   Both Next and Soon multiply the issue by
   (300 + recorded) / (300 + expected) using completed issues ending in
   (T−365,T]. Use the unlevelled counts in this ledger. This eliminates
   dependence on the original draw size, which tracked the eventual event
   count of an entire block. The new correction is trained against the
   levelled Soon offset, with no further adjustment based on the test year.

## A forecastable receiver

Only cells with an available M4+ within 100 km during the preceding seven
days can change. All other cells keep the offset including its full
expected-count penalty. The active subset is stored densely by issue,
including all zero outcomes. This gate is determined before the issue.
It gives up any opportunity for improvement at completely isolated starts.

[inputs.rs](src/inputs.rs) builds twelve historical features. They include
log daily Soon, log Soon/Next, log age in hours plus one, largest magnitude,
log activity plus one, a smoothed one-day share, normalized closest distance,
a smoothed inner 40 km share, older local activity, mean magnitude above
four, a smoothed small-to-large log ratio and a masking proxy. The two
detection proxies use a 1,095-to-7-day history and the maximum positive
value of 0.5 M − 1.05 − 1.19 log10(age in days) − 4 for M ≥6 during the prior
week. They can contain ordinary sequence information too. They are not
probabilities learned from the seven waveform cases.

The stress test keeps Soon, Next, their calibration and all outcomes
fixed. It delays reports below M5 by one day and larger ones by one hour,
moves the provisional latitude by ±10 km and changes magnitude by ±0.2
for the most recent two days. Signs are deterministic functions of origin
time, not row index. Use provisional magnitude for the delay. This test
can lose an M4 at the cutoff but cannot create a report from below the
source floor. It tests the extra features and gate only. The earlier
[Soon study](../../docs/soon.md) separately tested delayed small reports
inside the base model. Neither procedure recovers actual historical vintages.

[forcing.rs](src/forcing.rs) adds four integrated summaries. To avoid using
the eventual receiver, take free, unpinned Global CMT centroids within
220 km known at the **start of the two-year block**. Wait through the
calendar year after each origin and, where present, the end of the dated
release day. Undated historic records rely on the lag assumption and may
include later revisions. Weight by exp(−distance² / (2 × 100²)) with
distance in km. Split at 40 and 150 km, use mean depth per band and both
first and second projection moments. Four zero-weighted-response
pseudo-observations shrink areas with weak coverage.

Under vertical tensile stress the shear projection is (Tz²−Pz²)/2 and
the average normal projection across the two planes is (Tz²+Pz²)/2.
Use friction 0.4 with positive tension. The sum of shear and 0.4 times
this mean normal is the response factor. This averages the nodal-plane
ambiguity before squaring. It cannot recover an unknown fault orientation.
For pressure, sample six equal Boussinesq radial masses and twelve azimuths
at each band depth. The enclosed mass is 1 − [1+(r/z)²]^(−3/2). Use negative
[ETOPO5](relief.json) elevation as the water mask. A metre of sea level
contributes −10.05525 kPa if the entire footprint is wet. Depressed inland
basins can be misclassified. No subsequent measured level or dynamic ocean
atlas enters a forecast. [NOAA's historical grid](https://www.ncei.noaa.gov/access/metadata/landing-page/bin/iso?id=gov.noaa.ngdc.mgg.dem%3A3141)
predates the first issue.

Use the [equilibrium M2 and S2 amplitudes](https://github.com/pwcazenave/fvcom-toolbox/blob/master/examples/create_files_tutorial.m)
0.242334 and 0.112841 m. Each carries cos²(latitude) and phase 2 × longitude
plus the astronomical argument. Approximate terrestrial time by UTC + 64 s
throughout. At the horizon midpoint let D be mean lunar elongation and N
the ascending node longitude. Use 720° times UTC day fraction for S2,
subtract 2D + 2.1° sin(N) for M2 and multiply lunar amplitude by
1 − 0.037 cos(N). Periods are 44,714.16 s and 43,200 s. Average each cosine
over the horizon with sinc(ωh/2). For products use the sum and difference
frequencies, preserving interference and averaging across all eligible
times. A delayed scenario multiplies each phasor by
exp[−(1+i)L√(ω/(2Dₕ))] with L = 100 m and Dₕ = 1 m²/s.

The four features are a projected equilibrium mean square, mean water
load, mean squared load and mean delayed load. They approximate modulation
of a window count, with the nonlinear learner applied **after** integration.
The rate model is λ(t) = λSoon(t) × exp(e), with the same horizon-specific
multiplier e applied throughout that issue. Its integral is the integrated
Soon count times exp(e). No within-day triggering law can be inferred from
this treatment. Without historical receiver support
the four raw inputs are zero. Standardization and interactions can still
change the count in a cell that passes the activity gate. The forecastable
proxy omits hydrodynamic amplification, horizontal stress and detailed
geology. See [ocean loading background](https://github.com/pyTMD/pyTMD/blob/main/doc/source/background/Ocean-Load-Tides.rst)
and the separate [spatial simulations](ocean/README.md).

## What Makoto Learn contributes

[fit.rs](src/fit.rs) calls the pinned public
[Makoto Learn](https://github.com/soramitsu/makoto/tree/34c6addbe54fd512d2ae5daaf1976ceb3d33be471ddd9072ca2253d37d636da5/crates/makoto-learn)
search. Two 4,096-row training-only draws alternate observed events and
cells drawn proportional to the forecast count, with replacement.
Standardize every feature against the full earlier active offset, clip to
±4 and round after multiplication by 512. Targets ±65,536 preserve slope
precision under integer rounding. The first seed is 731 and the second
adds 10,007. The stability checks start with 1731 and 2731.

From the ranked solutions retain the leading affine direction in each
draw. For rectified fits also retain up to six hidden units in the first
nonempty rectified solution per draw. Remove duplicate or zero directions.
Each rule stores the raw integer weights, bias, divisor, proposed output
weight, draw and Euclidean norm. The likelihood refits output coefficients.
The affine intercept is absorbed by a common intercept. The rectified
feature uses max(0, w·z + bias/512) / ‖w‖ on continuous standardized z.
The integer output and divisor do not set the final rate.

Let u be the number of prior reports within 100 km in 1,095 days.
Set support s = √(u/(u+8)). With basis b comprising the intercept, affine
and rectified features, let

    e = strength × clip(s β·b, −0.8, 0.8)
    μ = Soon × exp(e)

The coefficient fit uses full strength, the entire earlier out-of-fold
exposure and penalty 120 ‖β‖²/2. A fixed Newton preconditioner at the offset,
up to 15 steps and halving on a worse penalized objective control the fit.
The matched ridge uses the original standardized columns. The other control
uses up to 36 depth-two Poisson boosting steps, 32 bins, learning rate 0.16,
leaf regularization 35 and minimum Hessian mass 12. Boosting uses the clipped
mean in a working gradient, including observations beyond the cap. The same
support, cap, outer training windows and two-strength tuning budget apply.

For a forecast block starting in year Y, a model trained through Y−3
chooses strength 0.5 or 1 on the block Y−2 through Y−1. The Y fit then
relearns all directions, centers and coefficients from all prior rolling
predictions through Y−1. The first two blocks are warmup. Retain the 2002
fit solely to tune strength for 2004. The [selection script](lock.py)
uses 2004–13 daily performance alone. Its decision file includes the plan,
inputs, code and predetermined development rules. Forward refits use
previously completed blocks, including earlier replay years. No further
selection follows.

The eighteen fits per horizon and block include two rectified candidates,
two each of ridge, affine and boosting, physical fits omitting detection,
water (including the delay) or only delay, a +5.25-day clock shift, two
within-issue vector permutations, and four seed repeats. History omits all
tides. Shuffling preserves eligibility, the original cell’s support weight and
the underlying count offset.
Removing detection drops the two added proxies from the physical fit. Soon
retains its own record features. Comparing physical variants with history
tests extra inputs alongside changes in the directions found. Comparing
methods on identical columns tests learner value. A stored model's
`objective` is a training diagnostic, never a future score.

## Verification and uncertainty

Use Σ(y log μ − μ) across every cell, omitting the common factorial. The
paired gain divides the difference by the number of events. The
[standard count likelihood](https://docs.cseptesting.org/getting_started/theory.html)
is a score for conditional means here. Dependence matters to its uncertainty.
First and repeat event terms split log μ into one copy per occupied
cell-issue and one for each additional event. Neither has a separately
allocated empty-cell penalty. A first arrival here can follow activity
in a neighboring cell or on an earlier issue. The quiet versus active split
uses **pre-issue** M5+ activity in 100 km over 30 days and assigns all
exposure. Deep cells contain a Slab2 sample at least 70 km deep, regardless
of the eventual hypocenter. This footprint is for assessment alone.

Count μ is converted to chance 1 − exp(−qμ) with q = (100 + occupied cell-
issues) / (100 + events) from the previous complete two-year block, or
one at startup. This is a simple global clustering adjustment. Validate
against q = 1 with Brier loss averaged over the census and reliability by
the ten fixed bands in [metrics.rs](src/metrics.rs). Report calibration as
Σ over bands of |expected occupancies − observed occupancies| divided by
observed occupancies. Different cluster behavior across regions or rates
can defeat the global adjustment. See also the [binary forecast evaluation
study](https://academic.oup.com/gji/article/244/2/ggaf521/8384181).
The top 6,520 cells at each issue cover 5.0003% of area. Break ties by cell
index. Count all hits and misses, plus occupied cells hit and missed.

Use paired resampling of Grid(18) cells crossed with floor(UTC day since
1970 / 91.3125), including empty blocks. Draw as many blocks as observed
with replacement 2,000 times, seed 3, and recompute the ratio of sums.
Report the central 95% range. The most populous block and the ten single
omissions expose sensitivity to clusters. These blocks can split long
sequences or join unrelated ones. The ranges condition on the fitted
forecasts and cannot correct earlier searches or establish independence.
Year means use the issue year. Sectors begin at −180°, −90°, 0° and 90°.
[decision.py](decision.py) separately verifies the population, score
identities, paired daily sums, reliability and predeclared gates.
