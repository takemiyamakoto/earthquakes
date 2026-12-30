# One event or twelve?

[Interactive replay](index.html) · [Complete score tables](results/summary.md) ·
[Decision](results/verdict.json) · [Run and verify](RUN.md) · [Journal](JOURNAL.md)

**The new activity model beat Soon and all six ridge and CART controls
on 30-day counts in partial 2026. Its lead over the newly matched ridge
disappears if one issue is set aside.** A separate regional model
delivered the strongest evidence of an incremental Makoto gain over
ridge at 30 days in 2014–25. Its lead over CART remained uncertain.
No model passed the full reliability test at any horizon. Keep the
current forecast unchanged.

These are exploratory replays of already examined periods. Our target
is the number of reported M5+ earthquakes and the chance of at least
one in a forecast cell. Neither the observations nor the fitted
relationships identify a physical cause or establish when a future
earthquake will occur.

## How ridge won the previous monthly comparison

Two different forecasts are called ridge. The earlier one applied
a full correction to Soon. The previous two-part study first shrank
that correction and then learned occurrence and extra counts. Its
matched ridge used the same starting point and inputs as Makoto.

- **Earlier ridge** led the previous Makoto model by 6.181 total nats
  in revised 2026. Keeping only a quarter of ridge’s log correction
  in cells with a high enough Soon rate or a recent local report
  cost 4.498 nats. That same step had gained 15.533 in 2014–25.
- **Two-part ridge** led by 1.889 total nats. The previous Makoto
  model won seven of eleven issues. Eleven cell forecasts containing
  at least ten events cost 5.284 nats, outweighing 3.395 gained
  elsewhere. Changing the first-event component cost 2.790 nats of
  count score while changing the extra-event component gained 0.901.
  Yet the binary log score improved by 1.311 nats. A count score
  charges the log rate ratio for every recorded event. A binary
  score counts one occupied cell only once.

On September 28 the cell at 14.343° S, 165.774° E near Vanuatu
received means of 0.002287 from two-part ridge and 0.001892 from
two-part Makoto. Twelve events followed. This one cell cost 2.273
nats, more than the total deficit. Both 2026 comparisons have
issue-resampling ranges spanning zero. The [loss investigation](why/README.md)
uses every cell and preserves the original forecasts.

## What changed

**Activity model.** Start with the geometric blend of previous Makoto
(60%) and earlier ridge (40%). Learn how to adjust it using prior
occupancy, repeat counts, spatial deviations and persistence at
several magnitudes. Separate cells where Soon exceeds three times
the local steady rate from ordinary activity. Learn the expected
count first. Compute the probability separately so that changing
it cannot move the count.

**Regional model.** Use disagreements between four pairs of forecasts
to learn when to move expected counts between cells, conserving
each region’s total. This [second experiment](adaptive/README.md)
had its own plan, development choice and controls.

Both starting forecasts already contain Makoto information. To
measure the additional contribution, keep the inputs and training
dates fixed and compare against a refitted linear ridge and an
axis-split CART model. In the activity model, [Makoto Learn](search/src/main.rs)
searches for rectified directions, chained units and folded partitions.
The likelihood fit removes linear effects and estimates coefficients
on the remaining terms. The [equations](settings.md) and [saved fits](results/fits/)
separate the search outputs from the estimated coefficients.

## Count forecasts

Gains over Soon in nats per reported event. Higher is better. Each
row scores all 130,392 cells on every issue, including empty ones.
The two matched columns use the new activity model’s starting mean
and information. Regional Makoto has separate matched controls.
The [ledger](results/summary.md) includes earlier and two-part ridge
and CART, both strengths, the starting blend and a refit without
the activity distinction.

| Period | Reports | Days | Earlier ridge | Earlier CART | Two-part Makoto | Matched ridge | Matched CART | Activity Makoto | Regional Makoto |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 2014–25 | Revised | 1 | .007354 | .007072 | .009368 | .009393 | .008882 | .009755 | .008695 |
| 2014–25 | Delayed | 1 | .007128 | .006771 | .009459 | .009216 | .008630 | .009608 | .008742 |
| 2014–25 | Revised | 7 | .001972 | .000945 | .006742 | .006344 | .005692 | .006628 | .007031 |
| 2014–25 | Delayed | 7 | .003876 | .003589 | .007343 | .007397 | .006705 | .007702 | .007495 |
| 2014–25 | Revised | 30 | .000461 | .000666 | .007707 | .006716 | .006033 | .007052 | .008398 |
| 2014–25 | Delayed | 30 | −.001165 | −.002551 | .007423 | .005980 | .005275 | .006322 | .008330 |
| 2026 | Revised | 1 | .016577 | .016397 | .012375 | .014435 | .013970 | .014089 | .013622 |
| 2026 | Delayed | 1 | .019148 | .018471 | .015243 | .016924 | .016344 | .016605 | .016526 |
| 2026 | Revised | 7 | −.000268 | −.000831 | .004919 | .003812 | .003600 | .004617 | .006513 |
| 2026 | Delayed | 7 | −.000559 | −.001308 | .004813 | .003617 | .003328 | .004421 | .006150 |
| 2026 | Revised | 30 | .004368 | .003802 | .001007 | .004009 | .003600 | .004941 | .003117 |
| 2026 | Delayed | 30 | .002667 | −.000077 | .000743 | .003227 | .002797 | .004130 | .002935 |

**Daily.** Activity Makoto gained 0.009755 over Soon on revised
reports in 2014–25. Its paired 95% region-quarter range was
[0.006736, 0.013035]. The additional 0.000362 over matched ridge
had a range of [−0.000385, 0.001082]. Earlier ridge and CART both
led in partial 2026.

**Weekly.** Both new models beat Soon in all twelve main replay
years under both reporting assumptions. Matched regional CART
narrowly led regional Makoto. An unrestricted regional variant
earned 0.008001 revised and 0.008330 delayed over Soon, clearing
both main ranges over its own ridge and CART controls and winning
again on points in partial 2026. Development had rejected this
variant. It remains secondary. A duplicate label affected the initial
comparison for this branch. [Corrected results](adaptive/results/corrected/)
and the original outputs are both retained. The choice and verdict
were unchanged.

**Monthly.** With regional totals fixed, Makoto added 0.000506 over
matched ridge on revised reports, with a region-quarter range of
[0.000066, 0.001083] and a two-year block range of [0.000138, 0.000921].
The delayed gain was 0.000493 with both lower endpoints again positive.
The revised gain over matched CART was 0.000127 [−0.000364, 0.000538].
Of the 14.20 extra nats over two-part Makoto, 13.82 came from first
events. The [attribution](adaptive/ATTRIBUTION.md) links much of this
gain to disagreement between direct counts and two-part forecasts.

In the activity model, separating elevated activity helped daily
scores but slightly hurt weekly and monthly scores in 2014–25. At
30 days it added 0.001305 in revised 2026 over a refit without that
distinction. Of the 7.234 total nats gained over previous Makoto,
5.168 came from blending, 0.353 from the new linear step and 1.713
from the nonlinear search. May 31 alone contributed 2.629 to this
last step. Removing that issue changes the gain over new ridge from
+0.000931 to −0.000552 per event. September’s focal cell still lost to
all three ridges. [All omissions](reversal/README.md) are descriptive.

At fixed coverage of 6,520 cells the activity model missed 1,489,
1,637 and 1,740 events on revised reports in 2014–25, compared with
1,494, 1,645 and 1,727 for previous Makoto. Its better daily and weekly
coverage did not carry over to 30 days.

## Did first-event probabilities improve?

Every occupied cell contributes one first event and its remaining
events contribute repeats. Among events, the first-event fraction
estimates the probability of occupancy divided by the expected count.
The model learns this ratio from earlier issues. At issuance it
multiplies the Poisson occupancy probability by a learned factor
between zero and one. This assumption can underestimate occupancy
where events are unusually regular. Only past features and the issued
mean enter this calculation.

**On identical new means**, Makoto’s conversion beat both the linear
and CART conversions on Brier loss and binary log score in all six
2014–25 comparisons. At 30 days on revised reports it saved 0.60816
Brier points per million forecasts against the linear conversion
[0.34040, 0.91607] and 0.23489 against CART [0.06688, 0.39887].
Its log gain over CART of 0.00049 nats per occupied cell remained
uncertain [−0.00049, 0.00144]. In partial 2026 the monthly advantages
continued. Daily and weekly Brier scores fell behind both conversions.

**Against the previous complete forecast**, both counts and their
conversion can change. Positive values favor the new model. Each pair
is Brier reduction per million cell forecasts and binary log gain in
nats per occupied cell.

| Days | Reports | 2014–25 | Partial 2026 |
|---:|---|---:|---:|
| 1 | Revised | +.00196 / +.00152 | −.00959 / −.00036 |
| 1 | Delayed | +.00348 / +.00153 | −.00135 / +.00029 |
| 7 | Revised | −.02631 / −.00177 | +.05272 / +.00058 |
| 7 | Delayed | −.01153 / −.00083 | +.05231 / +.00076 |
| 30 | Revised | −.60610 / −.00585 | +.35632 / +.00313 |
| 30 | Delayed | −.66092 / −.00595 | +.22599 / +.00272 |

Daily ten-band absolute error per occupied cell fell from 6.94% to
5.99% with revised reports in 2014–25. The paired interval on Brier
reduction crossed zero [−0.00640, 0.01072]. At 30 days the same
band error worsened in both periods. With simulated delays, the new
model gave too little probability to the 187 high-chance cases in
2014–25. It expected 108 occupied against 131 recorded. In 2026
it expected 24.66 against 24 of 42. This group accounts for more
than the net 2026 Brier gain. Most of the earlier loss came from
the much larger group between 0.01% and 50%. See the [fixed-group
comparison](groups/README.md) and [independent smooth recalibration](calibration/README.md).
The smooth control improved daily and weekly Soon probabilities
but hurt both proper scores for previous Makoto throughout 2014–25.

## Inspect the rule and the evidence

The [2026 mark fit](results/fits/2026-mark.json) includes a Deep
chain on standardized forecast level L, activation A and local steady
activity S. Each line takes the positive part.

```text
u = max(0, S + 1.11328125)
v = max(0, L − S + u − 2.498046875)
w = max(0, −A − S + v − 2.65625)
```

All three units were zero for September’s example. The complete
nonlinear adjustment, including the other units and the linear
projection, moved the logit by −0.5234. At the issued mean of 0.002016,
the Poisson chance was 0.2014%, linear gave 0.1572%, CART 0.1515%
and Makoto 0.1366%. The [worked calculation](results/trace.json)
checks the chain against every one of 26,460 monthly lookup rows.
This is a concrete failure to anticipate the cluster.

## How to read the evidence

| Period | Days | Complete issues | Events | Occupied cell forecasts |
|---|---:|---:|---:|---:|
| 2014–25 | 1 | 4,383 | 20,821 | 17,664 |
| 2014–25 | 7 | 624 | 20,761 | 16,357 |
| 2014–25 | 30 | 144 | 20,550 | 15,195 |
| Partial 2026 | 1 | 355 | 1,971 | 1,649 |
| Partial 2026 | 7 | 50 | 1,949 | 1,494 |
| Partial 2026 | 30 | 11 | 1,839 | 1,305 |

- Use complete, disjoint windows from midnight UTC every even January.
  The extension cuts off on December 21. The last 30-day window ends
  November 26. Evaluate Σ(y log m − m) on all cells and divide paired
  differences by observed events. Scenarios share outcomes. Simulated
  delays perturb recent inputs to the added correction only. Historical
  grids and revised catalog records do not reproduce actual arrivals.
- The [plan](PLAN.md) preceded the new scores. Refits use earlier
  rolling forecasts starting in 2008. In [2010–13](results/dev.json)
  both count strengths lost at one and seven days. The [locked choice](results/choice.json)
  maximized the minimum gain across six conditions, −0.013288 at half
  strength versus −0.021175 at full. No subsequent selection used
  [2014–25](results/replay.json) or [partial 2026](results/extension.json).
- Paired ranges use 2,000 region-quarter draws or exhaustive resampling
  of six two-year blocks for counts and 2,000 whole-quarter draws
  for probabilities. These are descriptive intervals. The [decision](results/verdict.json)
  requires broad geographic and annual gains, count accuracy and
  comparison with all specified controls in both scenarios. No choice
  among horizons or variants after replay can meet that requirement.
- [Independent verification](audit/README.md) covered 14,568 issue and
  reporting combinations. All 54 complete reconstructions of 25 models
  agreed on discrete quantities. A [future-row deletion](results/deletion.json)
  left 4,694,112 earlier outputs unchanged. A clean partial refit
  reproduced 13 files in 204 seconds. The selected 2026 state and
  mark files total 27,930 bytes including controls. Search is
  deterministic. See [reproduction and limitations](RUN.md).
- The [draft prospective test](PROSPECTIVE.md) needs genuinely unseen
  data and owner registration. Further reversals under actual reporting
  delays or repeated failure against matched CART would contradict
  a general advantage. No dates were reserved and no frozen experiment
  or live forecast was changed.
