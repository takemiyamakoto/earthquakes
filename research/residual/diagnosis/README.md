# Why ridge won the earlier daily comparison

Ridge kept all twelve standardized history inputs. The earlier Makoto
correction compressed them into two affine directions and two or three
hinges. **Most of ridge's 14.28-nat daily advantage came from where it
placed the expected events.** Both fits used the same exposure, same
support weights and same regularized count objective. The evidence points
to lost linear information, uncertainty in the sampled directions and
limited transfer of the bends. It does not identify a single cause.

This [post hoc audit](PLAN.md) reconstructs the [original study](../../showcase/README.md)
from its archived fits. It changes no coefficients. The [separate nested
test](CONTROL.md) asks what happens if the hinges supplement all twelve
slopes.

## Follow the score

Across 20,821 M5+ events in 2014–25, daily ridge gained +0.001516
nats/event over Soon. Affine Makoto gained +0.001009 and rectified
Makoto +0.000830. Ridge minus rectified was +0.000686
[+0.000090, +0.001268] using the original paired space–time block range.
Each uses the exact same recent-activity gate. The event log terms alone
favored ridge by 17.17 nats on first arrivals and favored Makoto by 10.16
on repeats. Ridge saved another 7.27 nats in expected-count penalty.

An alternative, additive breakdown separates how many events each model
expects from how it distributes them. All entries below are **total nats**
in favor of ridge over the original rectified fit.

| Horizon | Worldwide count | Share in eligible cells | Placement within eligible cells | Total |
| --- | ---: | ---: | ---: | ---: |
| Day | +1.35 | +3.36 | +9.57 | +14.28 |
| Week | −1.78 | +5.06 | +29.64 | +32.91 |
| 30 days | +3.65 | −1.03 | +14.21 | +16.82 |

For each issue let M be global expected count and A the eligible part.
Write Δ for ridge minus Makoto, N for actual count and n for eligible
count. The three columns are N Δlog M − ΔM, n Δlog A − N Δlog M and
Σ yᵢ Δlog μᵢ − n Δlog A. Ineligible rates are unchanged. This identity
accounts for all cells. The conditional terms reveal which part of the
joint score moved. Each alone cannot measure occurrence skill.

## Which part of the learner changed?

* **Compression.** The affine control shares exactly the two affine
  proposals in each rectified fit. Refitting only those two slopes and
  the intercept cost 10.56 nats relative to daily ridge. Adding hinges
  and jointly refitting cost another 3.71. The two Makoto fits used
  identical strength schedules here. Forcing all three to half strength
  gives losses of 11.03 and 1.73. At full strength they are 7.41 and 5.25.
  The original strength choices explain little of the daily difference.
* **Representation.** On each forward block, measure the Soon-weighted
  squared length of ridge's *uncapped* log adjustment after removing the
  shared support column. The affine span could represent 71.0% on average
  and the full proposed basis 75.3%. This projection uses no outcomes.
  It describes geometry, without estimating the fraction of predictive
  skill lost. The two leading negative daily ridge coefficients were
  stable. The slope of log Soon ranged from −0.120 to −0.102. That of
  log Soon/Next ranged from −0.119 to −0.092. Seven-day activity had a
  positive slope from +0.066 to +0.090. These are coefficients for one
  standardized unit before support, clipping and strength.
* **Resampling.** The original [search](../../showcase/src/fit.rs)
  used two 4,096-row draws of events versus offset exposure for proposals.
  Only the subsequent coefficient fit saw all rows. Across adjacent
  daily refits the mean cosine of ridge slopes was 0.983. For Makoto's
  two affine vectors it was 0.206, comparing the same draw and orienting
  each by its fitted coefficient in standardized coordinates. A different
  proposal can serve the same role. The actual capped daily corrections
  before strength had mean Soon-weighted cosine 0.669 between seed 731
  and the two alternate seeds. Their gains were +0.001547 and +0.000637
  over Soon. The first narrowly exceeded ridge. Three draws cannot
  estimate how often that would happen.

| Daily block | Ridge training gain | Rectified training gain | Ridge forward gain | Rectified forward gain |
| --- | ---: | ---: | ---: | ---: |
| 2014–15 | 72.2 | 38.2 | +0.34 | −0.44 |
| 2016–17 | 71.2 | 41.7 | +0.28 | +2.32 |
| 2018–19 | 71.5 | 57.8 | +2.72 | +1.46 |
| 2020–21 | 76.0 | 60.6 | +9.00 | +5.87 |
| 2022–23 | 91.5 | 96.2 | −1.91 | −4.98 |
| 2024–25 | 91.4 | 68.9 | +21.13 | +13.06 |

Training values are unpenalized nats over Soon at full strength on
**expanding, overlapping** earlier windows. We restored 60 ‖β‖² to the
stored objective. Forward entries are nats at the issued strengths over
the named two years. Compare columns within each pair. Training and
forward populations differ. Ridge led on both metrics in five of six
blocks. Over half the forward gap came in 2024–25 alone.

At seven days ridge's advantage reverses to −6.11 and −7.87 total nats
at common half and full strength. The prior-block strength choice mattered.
At 30 days the rectified fit beat ridge in training all six times, yet
lost 16.82 nats forward. The 2024–25 block alone cost 18.24. Paired
ranges for both longer horizons include zero. Neither learner improved
on Soon at those horizons. In the separate 2026 daily extension through
21 December, ridge led by another 6.03 nats, including 4.85 from within
the eligible cells. The longer horizons favored Makoto slightly there.

## Reproduce the audit

Run at the repository root with Python 3.11+, NumPy 2.2.6, the previous
showcase release and its verified feature and exposure cache. The script
checks the digests of every archived input it reads and reconstructs all
five learners' original gains at each horizon. The [machine report](diagnosis.json)
contains every block, strength, alternate seed, ratio group and projection.

```sh
export VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1
python3 -B -m unittest discover -s research/residual/diagnosis
python3 -B research/residual/diagnosis/decompose.py
```

The original run used Python 3.12 on ARM macOS. Last-digit differences
in matrix products on other machines can break byte equality. The
script checks published gains within 10⁻¹⁰ nats/event before comparing
the report bytes. It cannot overwrite an existing report.
