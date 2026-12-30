# Which Makoto rules helped the daily forecast?

The locked mixture gained +0.000285 nats per M5+ event over its matched
ridge fit in 2014–25 and +0.000277 with simulated reporting delays.
**Three dynamic pairs contributed positively by both measures in both
reporting scenarios and both periods.** The contribution of each pair
is conditional on the original rules. This post hoc analysis did not
change the design or select features.

[Plan](PLAN.md) · [Numbers and block breakdown](effects.json) ·
[Feature definitions](../settings.md) · [Code](effects.py)

* **D6, Soon rate and steady rate.** The pair contributed +0.000193
  with revised reports, positive in six of six earlier two-year blocks.
  With delays it contributed +0.000172, positive in five. In the
  partial 2026 extension these contributions were +0.000186 and
  +0.000192. Makoto's oblique Geometry terms supplied the largest
  share for this pair in all four comparisons.
* **D8, post-parent acceleration and sequence alignment.** Contributions
  in the earlier replay were +0.000202 and +0.000126 respectively.
  **D9, nearest distance and persistent local activity**, contributed
  +0.000214 and +0.000119. Each contributed positively in four of six
  two-year blocks under each scenario. Both pairs still helped in 2026.
* Other effects reversed. D7 describes change since the previous issue
  and disagreement with folded Outlook. Its revised contribution changed
  from −0.000005 in the earlier replay to +0.000850 in 2026. Under delays
  its 2026 contribution was only +0.000009. These two predictors stay
  fixed where the same cells retain dynamic routing. The set of dynamic
  cells and the score responses of the other rules can change.
* D5, recent report count and post-parent productivity, hurt the pooled
  score in every comparison. F5, steady contrast and neighboring magnitude
  mix, helped in the earlier replay and lost ground in 2026.

## Components of the daily gain

The tables below use **millionths of a nat per recorded event** for
legibility. +285 means +0.000285 nats per event. The denominators are
20,821 events in 2014–25 and 1,971 through 21 December 2026, including
all cells. Dynamic and fixed contributions sum to the total. Deep,
ReLU and Geometry give a second decomposition of that same total.

| Component | 2014–25 revised | 2014–25 delayed | 2026 revised | 2026 delayed |
| --- | ---: | ---: | ---: | ---: |
| All nonlinear terms | +284.99 | +276.60 | +1615.08 | +1299.70 |
| Dynamic | +270.67 | +277.64 | +1833.33 | +1517.80 |
| Fixed | +14.32 | −1.04 | −218.24 | −218.10 |
| Deep | +76.53 | +112.41 | +581.05 | +431.94 |
| ReLU | +106.54 | +138.81 | +491.01 | +349.25 |
| Geometry | +101.93 | +25.38 | +543.02 | +518.51 |

## All individual pairs

Each entry gives **additive contribution / change on including this pair
last**. The second value compares the full model with that same fitted
model after setting only this pair's three nonlinear terms to zero.
A positive value favors keeping the pair. These omission effects need
not add. The pair numbers follow the order of [PAIRS](../model.py).

| Pair | 2014–25 revised | 2014–25 delayed | 2026 revised | 2026 delayed |
| --- | ---: | ---: | ---: | ---: |
| D1 · Soon rate, age | +82.29 / +80.00 | −40.96 / −39.37 | +16.59 / +10.40 | +101.03 / +80.74 |
| D2 · kernel loading, concentration | −209.29 / −221.77 | −30.38 / −40.09 | +193.41 / +206.05 | +323.65 / +325.79 |
| D3 · Soon/Next, Soon/steady | +15.61 / −12.51 | +52.18 / +24.72 | +446.30 / +372.91 | +511.91 / +476.56 |
| D4 · local share, regional rate share | −230.22 / −255.43 | −206.92 / −240.07 | +326.22 / +299.48 | +174.93 / +196.99 |
| D5 · recent count, productivity | −109.83 / −130.55 | −47.33 / −71.93 | −358.20 / −373.50 | −45.71 / −58.48 |
| D6 · Soon rate, steady rate | +193.27 / +182.19 | +171.62 / +156.39 | +186.39 / +120.88 | +192.50 / +166.25 |
| D7 · rate change, Soon/Outlook | −4.75 / −24.54 | +14.00 / −20.23 | +850.42 / +807.98 | +9.05 / +11.01 |
| D8 · acceleration, alignment | +201.73 / +184.58 | +125.93 / +101.72 | +171.68 / +159.37 | +90.94 / +93.55 |
| D9 · distance, persistence | +214.04 / +200.15 | +118.96 / +107.11 | +149.82 / +114.80 | +189.38 / +148.07 |
| D10 · largest magnitude, deep share | +117.84 / +112.20 | +120.54 / +110.77 | −149.29 / −170.83 | −29.88 / −43.30 |
| F1 · steady rate, active quarters vs steady | +91.49 / +73.03 | +82.86 / +64.14 | −130.78 / −138.22 | −121.41 / −128.87 |
| F2 · report rate, magnitude mix | −3.55 / −18.97 | −0.01 / −15.81 | +80.15 / +78.45 | +76.51 / +74.80 |
| F3 · quarter recurrence, local concentration | +11.60 / −10.32 | +9.24 / −13.02 | −90.34 / −103.11 | −105.97 / −118.81 |
| F4 · cell and regional forecast errors | −143.46 / −151.35 | −147.83 / −155.82 | +162.80 / +159.23 | +189.00 / +185.38 |
| F5 · steady contrast, neighboring mix | +159.30 / +147.62 | +164.58 / +152.83 | −206.37 / −214.46 | −210.28 / −218.33 |
| F6 · deep fraction, M6+ fraction proxy | −14.65 / −19.42 | −8.14 / −13.00 | −132.65 / −133.49 | −142.95 / −143.83 |
| F7 · old count rate, three-year share | −70.43 / −69.85 | −77.94 / −77.28 | +17.96 / +19.31 | +6.70 / +8.08 |
| F8 · M5+ rate, active quarters per report | −15.98 / −24.61 | −23.81 / −32.58 | +80.98 / +79.64 | +90.29 / +88.94 |

## How the additive calculation works

Let b be the linear log correction already clipped to ±0.8. Let rⱼ be
each fitted nonlinear pair's bounded response times its family weight
(0.4 Deep, 0.3 ReLU, 0.3 Geometry). Let R = Σ rⱼ. Starting at zero,
increase every nonlinear weight together by multiplying it by t, from
0 to 1. This preserves the exact two caps and final shrinkage.

    η(t) = 0.8 clip(b + 0.55 clip(tR, ±0.55), ±0.8)
    Δ = y [η(1) − η(0)] − μ [exp(η(1)) − exp(η(0))]

Here μ is Soon's expected count and y is the recorded count. Because
each term affects the same scalar R, integrating the score derivative
for term j yields rⱼ Δ / R. When R is zero, use the limiting multiplier
0.44 [y − μ exp(0.8b)] in the interior and assign zero at an exact cap.
Terms then cancel exactly in principle. For numerical stability the
implementation clips the increment directly and uses expm1. Summing
over the cached fixed-cell exposures and individual dynamic rows gives
the full count-score change, including the penalty in empty cells.

This is one choice of path. Partners share predictors and can partially
cancel each other. D3 demonstrates the sensitivity in 2014–25 with
revised reports, where its additive contribution is positive and the
inclusion-last effect is negative. Neither estimate is the benefit of
retraining without a feature. The pairs were examined after scoring,
six two-year blocks share training histories, and 2026 is a short
previously inspected sample. No interval, independent statistical
claim, physical interpretation or feature selection follows from the
signs alone.

## Reproduction

From the project root after the locked daily run, use the same NumPy
environment and zstd. The script uses two workers, one numerical
library thread each. It checks the plan and the original model and
archive code hashes, recovers both ridge and mixed gains by part and
scenario, and verifies the exact additive identity. No fitting or
access to future event records is required.

```sh
python3 -B -m unittest discover -s research/reliability-next/pairs
python3 -B research/reliability-next/pairs/effects.py
(cd research/reliability-next/pairs && shasum -a 256 -c SHA256SUMS)
```

The largest mismatch across the 28 combinations of time block,
scenario and population was below 9.24 × 10⁻¹⁴ total nats. A second
run reproduced the output exactly. In the JSON, block contributions
use total nats with rows in pair order and columns Deep, ReLU, Geometry.
The pooled contributions and omission effects use nats per event.
