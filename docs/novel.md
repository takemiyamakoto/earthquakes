# Adaptive field

The [next study](clean.md) isolates the first-event log loss and scores
both new models after additionally excluding reports at exactly 10 km.

Makoto Learn now adjusts the position, tilt and curvature of the
historical 3D fit every two weeks, including in areas without recent
large earthquakes. We trained on **2004–23**. Both new forecasts beat
the earlier daily baselines on hits and mean log score in the
**2024–25** replay, even after removing repeats within a cell and month.

**The original requirement for a strict win over every control was
not met.** Joint training caught the most first events. Holding its
shape fixed gave the best first-event log score. In a separate test
that excluded already occupied cells before ranking, joint training
led on both measures. Differences from its own fixed field were small.
These years have been seen before. All results are exploratory.

## What happened in 2024–25

We scored the same 731 daily maps twice. The right-hand columns
count only the first M4.8+ report in each cell each UTC month. The
forecast covers 3,667 of 73,336 cells each day. Higher log scores
are better. Fixed rows turn off movement after training and retain
all other fitted parameters and inputs.

| Forecast | Hits / 6,382 | Mean log | First hits / 4,175 | First mean log |
|---|---:|---:|---:|---:|
| Joint training | **5,893** | −7.235679 | **3,741** | −8.224456 |
| Joint, field fixed | 5,888 | −7.236136 | 3,737 | **−8.223646** |
| Two stages, primary | 5,891 | **−7.235475** | 3,739 | −8.225625 |
| Two stages, field fixed | 5,891 | −7.235654 | 3,739 | −8.225559 |
| Two stages, M4.8+ inputs only | 5,869 | −7.329415 | 3,715 | −8.239012 |
| Learned response | 5,852 | −7.280970 | 3,704 | −8.346065 |
| Fixed weights | 5,846 | −7.439987 | 3,699 | −8.279349 |
| Combined daily | 5,847 | −7.444043 | 3,700 | −8.284746 |
| Combined, fixed map | 5,713 | −8.196494 | 3,674 | −8.318220 |
| History | 5,585 | −8.299186 | 3,585 | −8.425462 |

The [main replay](../public/data/novel-score.json) compares 11 earlier
daily forecasts, six fixed maps and the new models on identical
outcomes. It also checks 86 archived static comparisons on all reports
and 115 on first reports. Fixed maps had no access to later observations.
The two-stage rule was the primary method. We froze both training
methods before this replay. After seeing the results we ran a
[separate comparison](../public/data/novel-paired.json) that switched
off only the joint model's shape change. It reproduced the joint scores
exactly without refitting.

The primary rule gained 52 first-event hits and lost 17 against
Learned response. Its mean log gain was 0.120440 nats per first event
(95% range 0.100230 to 0.143386). On all reports it gained 56 and lost
17, with a log gain of 0.045495 (0.024512 to 0.069086). Ranges come
from 2,000 paired resamples of the 24 calendar months. They do not
account for repeated use of these years during research.

Much of the improvement survived holding the field fixed. Removing
smaller-event inputs from the two-stage forecast without retraining
cost 24 first-event hits and 0.013387 nats per first event. This
comparison includes a change in available information. It cannot
attribute the improvement over earlier forecasts to deformation.

### What moving the patches contributed

Joint training changed 15,293 selected cell-days. It gained seven hits
and lost two. Six gains and both losses were first events. Its log
change was +0.000457 nats per event (95% range −0.000854 to +0.001802)
and −0.000810 per first event (−0.001592 to +0.000051). The first-event
hit-rate difference ranged from −0.023 to +0.238 percentage points.

The primary two-stage update changed 6,334 selected cell-days. It
gained one hit on Reykjanes Ridge and lost one near Azángaro. Both were
first events. Mean log changed by +0.000179 on all reports (−0.000393
to +0.000736) and −0.000066 on first reports (−0.000436 to +0.000327).

With the 10 km reports excluded from scoring, the joint model and its
fixed control each caught 3,243 of 3,406. The two-stage model caught
3,243 against 3,244. The entire net hit gain from the joint shape
change occurred among events reported at exactly 10 km. No test
depth entered the updates.

### Why the result changes when we rerank

For the [secondary test specified in advance](../public/data/novel-lock.json),
we removed cells occupied earlier in the month and renormalized each
model before ranking. The target count stayed at 4,175.

| Forecast | First hits after reranking | Conditional mean log |
|---|---:|---:|
| Joint training | **3,748** | **−8.075155** |
| Joint, field fixed | 3,746 | −8.075540 |
| Two stages | 3,746 | −8.075469 |
| Two stages, field fixed | 3,747 | −8.075799 |
| Learned response | 3,722 | −8.136346 |

For an eligible cell its log probability equals its conditional log
probability plus the log of the forecast's total mass on eligible
cells. Moving the jointly learned patches improved the first term by
0.000385 nats per first event. The second term fell by 0.001195.
The net was −0.000810. On average, more probability went to places
that had already recorded a quake that month. The conditional log
gain had a 95% range of −0.000428 to +0.001239. The conditional
hit-rate gain ranged from −0.047 to +0.143 percentage points.
This small lead needs confirmation on new observations.

### Inspect the hits and misses

Open **Forecast lab → Daily learning → Explore adaptive field**.
Select **Joint** and **First events only**. The white ring marks an
event that crossed the cutoff. **Hold field fixed** keeps the same
activity, date and training method. **Did 3D help without repeats?**
has the scores and links to both gains and losses. The optional
**Rerank eligible cells** switch applies the secondary test.

![Joint training added a hit off Colombia on 12 May 2024. The white ring marks the earthquake and blue shows the fitted geometry.](novel.png)

| Joint example | Cell | Fixed → moving rank | Result |
|---|---:|---:|---|
| 12 May 2024, M4.9 off Colombia | 43961 | 3,729 → 3,639 | Gained |
| 20 May 2024, M5.1 near Azángaro, Peru | 27319 | 3,613 → 4,178 | Lost |
| 30 Aug 2024, M5.6 Reykjanes Ridge | 65878 | 3,668 → 3,657 | Gained |
| 20 Jan 2025, M4.8 north of Saipan | 46576 | 3,648 → 3,668 | Lost |
| 1 Apr 2025, M5.0 south of Fiji | 21314 | 3,704 → 3,642 | Gained |
| 2 Aug 2025, M5.8 near Xagacía, Mexico | 47188 | 3,669 → 3,620 | Gained |
| 18 Sep 2025, M5.4 Scotia Sea | 4771 | 3,685 → 3,641 | Gained |
| 21 Sep 2025, two M4.9s north of Severnaya Zemlya | 73125 | 3,669 → 3,654 | Gained twice, one first |

Near Peru, movement lowered the cell probability by about 24%.
For the two Arctic events, probability fell by 0.7% but the cutoff
fell by 1.4%. Those hits came from the change elsewhere on the map.

## Why disabling deformation kept all 5,852 hits

[Learned response](response.md) modified only the spatial distribution
around an earlier M4.8+ epicenter. Its deformation could redistribute
the recent contribution within the source's reach. It left the
background and the source's total mass alone. A cell outside every
active source could change rank only because scores elsewhere changed.

The [paired audit](../public/data/deformation-audit.json) compared all
731 daily maps with deformation on and off. It found the following.

- Changing shape moved **1,602 event ranks**. Only 342 slots changed
  across 2,680,577 daily selections, or 0.0128%. All entries and exits
  were empty on their respective days. The two models counted exactly
  the same 5,852 hits.
- Of the 42 events within 100 ranks on either side of the cutoff, 12
  were within reach of a recent source. Only nine received a different
  probability. All nine were already hits. None of the 19 nearby
  misses could receive a local correction. Two tied the cutoff but lost
  on the lower-cell-index rule.
- The step gained 1.2791 total nats on 2,207 repeats and lost 0.8004
  on 4,175 first reports. The pooled gain of 0.000075 nats per event
  concealed a loss of 0.000192 per first report.

Open **Why did deformation tie on hits?** in the daily panel. The
6 August 2024 example south of Fiji stayed at rank 3,669. In Colombia
on 26 December 2024 the step moved an M5.0 event from 3,608 to 3,630.
Both ranks were still inside the top 3,667.

## What counts as a repeat

At UTC midnight, each method issues one probability map for the
location of an M4.8+ event. We score every recorded epicenter once and
repeat the scoring with only the earliest event per equal-area cell
per UTC calendar month. This is the same definition used in the
previous study. The filter keeps the earliest of several events on the
same day. It can still count a sequence that crosses a cell or month
boundary. Earlier reports remain legitimate inputs after their UTC day
ends. The first-event sample is a sensitivity check for clustering.

Both samples use the original, unmodified daily maps. Every map ranks
all 73,336 cells, even those without events. A hit falls in the top
3,667, about 5% of Earth. The log score is the mean natural log of the
probability assigned to each observed cell. Higher scores are better.
We use the same event order and cell-index tie break for every method.

A second comparison asks a different question. Conditional on a first
report, a cell with an earlier report this month is ineligible. We
remove such cells using only completed days, normalize the remaining
probabilities and select 3,667 eligible cells for **every** model.
Events from the issue day never mask one another. The globe's
**First events only** switch shows the primary test with unchanged maps.

## How the field changes

Makoto Learn starts with the 4,048 local quadratic patches fitted on
269,389 historical M4+ reports with nondefault depths through 2023.
The [projection](../src/novel-geometry.ts) uses the same WGS84
quadrature, six normal displacement terms and spatial smoothing as
[Learned response](response.md#a-shape-proposal-per-source). The
difference is where the update acts. Each patch can affect its whole
projected footprint, including quiet cells with no recent large event.

For each cell i we count distinct months with activity in two magnitude
ranges, M4.0 to below M4.8 and M4.8+. We do this for a 12-year prefix
ending at the initial issue and again over the last 365 days at each
14-day update. Only months or partial months within the interval count.
The first window of the replay looks back through 2023. All subsequent
updates use earlier reports only.

For an observed count Cᵢ, background probability Bᵢ from Combined and
total C across all cells, use the clipped residual

    eᵢ = clip((Cᵢ − C Bᵢ) / √(C Bᵢ + a), −3, 3).

Here a is 1 for the larger events and 2 for the smaller. Even an empty
cell supplies a negative residual when the background expects activity.
Let Jᵢⱼ be the derivative of patch j's projected log mass with respect to
the six standard displacement terms. Weight it by its share of all
projected mass at i, with a uniform floor of 1/73,336 in the denominator,
to obtain Gᵢⱼ. Each of the four residual fields gives a proposed movement

    vⱼ = sum over i of Gᵢⱼ eᵢ
    dⱼ = vⱼ / √(0.0025 + ‖vⱼ‖²).

Makoto learns separate multipliers for the offset, the two slope terms
and the three curvature terms of each proposal. Their sum gives the
six coefficients of each patch's change. The magnitude of the change
is bounded in root mean square by 1.5 times the minimum of the patch's
two spreads, its thickness and 25 km. The [map](../src/novel.ts) uses
the first-order log-density change from these coefficients. The blue
3D volume uses the same coefficients to change the actual quadratic
surfaces. A finite-difference test checks their agreement locally.

The fitted rule stays fixed during the replay. Its inputs change daily
and its geometry changes every 14 days. It uses no incoming depths.
Many subsurface fits can explain the same epicenters. A fitted shift
does not establish fault motion, physical causes, hazard or event times.

### Activity and training

The large-event intensity starts from the earlier through-2023
response rule with its recent-source shape step disabled. It retains
that rule's depth and overlap features. The new model adds 90 days
of earlier M4.0 to below M4.8 reports. Each contributes a normalized
distance kernel proportional to (1 + (distance / 29 km)²) raised to
−1.75, with a multiplier of 1.6 for its own cell. At positive age d
days its total starting intensity is

    0.017 × 10^(0.78 (M − 4.8)) / (d + 0.1)^1.15.

The [small-event archive](../public/data/novel-small.json) contains
13,074 reports from 2023 to initialize the forecast and 26,094
from the eight original USGS ComCat quarters for 2024–25. Only time,
latitude, longitude and magnitude enter this archive. Smaller events
have uneven reporting coverage. Earlier daily baselines used M4.8+
triggers, so the comparison with them includes changes in information.

The [first stage](../scripts/train-novel.mjs) learns adjustments to log
intensity from historical activity, depth and support, and the mix of
current fast, slow and smaller-event contributions. It also learns
whether a cell already active earlier this month should receive less
probability. Five passes alternate blocks of 12 coefficients. Positive
labels are retained. Exposure is estimated with 320 systematic samples
per active day from a mixture of background, activity and near-cutoff
probability with inverse sampling weights. The curvature and gradient
of each local weighted regression are compressed into paired rows by
a Cholesky factorization. The same pinned Makoto affine search used in
[the response fitter](../research/response/src/main.rs) estimates the
coefficients. A test checks the second moments before quantization.

### Development decisions

We trained on 40,586 events from 2004–15 and evaluated the choices on
24,665 from 2016–23, including 16,857 first events. Each two-year
period used its own earlier background and 3D fit. The starting
activity coefficients for validation were fitted through 2015 only.

The original validation criterion gave first events twice the weight
of the full sample, with a one-point gain in hit percentage worth 0.05
nats per event. Of five loss weightings the one most focused on first
events won that combined criterion. It hurt full-sample log score.
We therefore required improvements over Learned response in both
scores on both samples before applying the same criterion. The selected
weighting gave a 40% coefficient to the first-event term, scaled by 1.5
to account for fewer examples, and up to sixfold weight near the
background cutoff.

Joint training still lost first-event hits to disabling deformation.
We separated the two stages and retrained the activity and historical
coefficients with movement disabled. The [second stage](../scripts/novel-update.mjs)
uses the actual daily selection cutoff of that refit. For each event we
compute the shape derivative of its log probability, including the
normalizer across all cells. To estimate the derivative of coverage,
replace the hit indicator in training with a logistic function of log
probability relative to the cutoff, at temperature 0.25. Subtract the
mean derivative across all cells weighted by the logistic slope. This
accounts for movement of the cutoff itself. Evaluation always uses
exact ranks.

Makoto fits directions for four objectives, log score and smooth
coverage on all and first events, in a shared regularized empirical
Fisher metric. A convex combination of the normalized directions seeks
an improvement common to all four. The smaller of the two estimated
log-score step lengths limits the move, with 25% shrinkage. This
local estimate cannot guarantee a gain on future days.

| Development replay | All hits | All mean log | First hits | First mean log |
|---|---:|---:|---:|---:|
| Learned response | 22,513 | −7.516836 | 14,926 | −8.358405 |
| Initial choice | 22,592 | −7.550446 | 15,019 | −8.195238 |
| Revised joint training | 22,596 | −7.485286 | 15,016 | −8.248559 |
| Retrained field held fixed | 22,596 | −7.485286 | 15,018 | −8.249819 |
| Adaptive field | 22,601 | −7.484964 | 15,021 | −8.249939 |

This development comparison influenced the design. Afterward we
refitted through 2023 on 65,251 targets, including 42,946 first
reports, with 222,557 smaller events in 2004–23. The [model record](../public/data/novel-model.json)
retains both decisions. We [locked the code and coefficients](../public/data/novel-lock.json)
before running this method on 2024–25. Because earlier methods have
already exposed those years, the test remains exploratory. Revised
origin times cannot tell us when reports first became available.

## Reproduce

The website uses the published artifacts offline. For a score check
from the project root use Node 24 with the archived data files.

```sh
npm run novel:score
node --test tests/novel*.test.mjs tests/deformation-audit.test.mjs
```

The score check reproduces the older audit, the 17 paired controls,
all four new daily maps and the supplemental joint comparison. It
compares the results with the recorded bytes. The [static supplement](../scripts/novel-static.mjs) covers 115
named arms and diagnostics. Some names refer to identical maps. It
replays 67 available map binaries and checks the other 48 against
archived scores. Static maps were issued once before 2024 and cannot
use later activity.

To reproduce training, follow [the earlier input preparation](residual.md#reproduce-the-fit)
through `node scripts/frontier-prepare.mjs`. The refit needs the
pinned Makoto checkout, Rust 1.94 or newer and Git with SHA-256 support.

```sh
npm run novel:fit
```

With the eight 2024–25 quarterly ComCat sources already cached,
`node scripts/novel-small.mjs --check` verifies the smaller-event
binary and input digests. The [source ledger](../data/sources.json)
records the retrieval details. Neither the normal build nor the score
check needs new downloads. This historical replay ends on 31 December
2025. Registered forecasts and reserved observations remain separate.
