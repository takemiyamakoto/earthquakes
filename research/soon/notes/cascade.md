# Aftershocks of earthquakes that strike inside the window

**In short: it does not help the finished design.** Counting these aftershocks improves the
physics alone by about 0.001 to 0.003 nats per event at every horizon. The forests already
had that gain, and the full pipeline does not beat docs/next.md. *Do not merge it for score.*

All scores use 2000-2013 only. `final` was never run.

## The gap

The expected count in `engine.rs` holds the background and the direct aftershocks of
earthquakes known at the issue time. It leaves out what in-window earthquakes trigger before
the window closes.

## The math

Decay law S(a) = (1 + a/c)^-(p-1), with F = 1 - S and f = F'. A parent of age a sends
D(a) = S(a) - S(a + h) direct aftershocks to a window of h days, per aftershock it has ever.

1. **Descendants of one in-window event** within s days, over all generations:
   U(s) = n F(s) + n ∫₀ˢ f(u) U(s - u) du. By generation, U = Σ nᵍ F_g with F₁ = F and
   F_{g+1} = f * F_g. For a finite window the sum converges even when n is above 1.
2. **Branching number** n = n₀ exp(x₁₀ lift), where n₀ = Σ_sizes (events of that size / M5+
   events) × own(m) × inside(m). Sizes are counted before the window starts, down to
   `smallest`. Productivity is averaged over recorded magnitudes, so nothing diverges. `lift`
   is the typical depth of the place, as for real parents, rounded to 0.1.
3. **A parent sends** own × (D + E), with E(a) = ∫₀ʰ f(a + v) U(h - v) dv.
   **The background sends** quiet × (h + B), with B = ∫₀ʰ U.
4. **Totals over a span** need Σₖ E(a + kh). Summing f first gives a Hurwitz zeta function,
   so W(a) = ∫₀ʰ [Σₖ f(a + kh + v)] U(h - v) dv is exact, and a parent sends W(first age) -
   W(last age) on top of its direct count.
5. **Slopes are exact**, not alternated. Tables hold E, W and B with slopes in ln c, ln (p-1)
   and ln n, and the chain rule passes ln n on to productivity, magnitude exponent, distance
   scale, q and depth. The tables' slopes in c and p are central differences of the tables.
6. **Spread** (variant `spread` only). The fitted distance kernels are close to Cauchy laws,
   whose scales add. Descendants of an event of scale d fall as from scale d + G d', with G the
   mean generation and d' the mean scale of a triggering event. Simulated steps match in
   cumulative share to 0.015 around M5 and 0.035 around M7. The background's descendants do
   not spread.
7. **Inheritance** (variant `bond` only). A sequence that learned a factor g has g D + g² E
   instead of g (D + E).

What follows from the math: 1 + E/D is the same for every parent of one age and place. So
missing generations *cannot* change the magnitude exponent, and most of the factor is
absorbed by the background rate and productivity, which are refitted for each horizon.

The evaluation cells in `spots` stay valid. They were drawn from the live ETAS plus a broad
map, and `mass` does not depend on this model.

## Does the direct count bend the parameters?

**Partly, but not the magnitude exponent.** `soon-cascade bend 1` simulates 2002-2011 from
known parameters, after the real earlier record, then fits both counts to the simulation.

| Simulated catalog 1 | ln background | ln productivity | magnitude exponent | distance exponent | depth slope |
| --- | ---: | ---: | ---: | ---: | ---: |
| **True** | 0.76 | -0.92 | 1.31 | 1.21 | -0.18 |
| Direct, 1 / 7 / 30 days | 1.07 / 1.20 / 1.28 | -0.50 / -0.25 / 0.05 | 1.31 / 1.32 / 1.32 | 0.97 / 0.82 / 0.68 | -0.30 / -0.38 / -0.48 |
| Cascade, 1 / 7 / 30 days | 0.79 / 0.77 / 0.78 | -0.89 / -0.88 / -0.80 | 1.31 / 1.34 / 1.34 | 1.15 / 1.10 / 0.89 | -0.21 / -0.21 / -0.22 |

A second catalog says the same, except that at 30 days the cascade fit found productivity
-0.40 and distance exponent 0.64. So the direct count does bend the background, productivity,
distance exponent and depth slope, and the cascade recovers most of them. It never moves the
magnitude exponent.

**Real catalogs behave differently.** Fits before the 2012 window:

| Fit | ln background | ln productivity | magnitude exponent | distance exponent | ln (p-1) | depth slope |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Direct, 1 / 7 / 30 days | 1.05 / 1.10 / 1.12 | -0.51 / 0.29 / 1.02 | 1.30 / 1.03 / 0.55 | 1.05 / 1.11 / 0.32 | -2.57 / -2.79 / -3.45 | -0.26 / -0.24 / -0.20 |
| Cascade, 1 / 7 / 30 days | 0.75 / 0.64 / 0.59 | -0.88 / -0.26 / 0.11 | 1.31 / 1.05 / 0.56 | 1.05 / 1.03 / 0.30 | -2.52 / -2.52 / -2.99 | -0.18 / -0.14 / -0.12 |

Averaged over the seven windows the magnitude exponent is 1.19 / 0.89 / 0.57 before and
1.19 / 0.88 / 0.53 after. Productivity and p move toward each other. The magnitude and
distance exponents do not. Six-hour fits give 1.56, so the drift continues below a day. Its
cause is something else in real sequences that this model lacks. We did not find it.

Mean direct M5+ aftershocks per M5+ event within ten years, before the 2012 window, at
lift 0:

| Fit | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Direct | 0.89 | 1.08 | 1.20 |
| Cascade | 0.64 | 0.68 | 0.70 |

This is where the horizons do agree once the cascade is counted. Over infinite time n₀ is
0.97, 1.03 and 1.42, so it passes 1 at 7 and 30 days. It was not constrained, because only
the part inside a window counts (0.34, 0.45 and 0.50), and that sum is finite either way.

## Scores

Gain in nats per event with 95% range. n = 25,635 at 1 day, 25,561 at 7 and 25,312 at 30.
"Physics" is against `lean`. "Pipeline" is four forests and the level against docs/next.md.

| Variant | Physics, 1 day | Physics, 7 days | Physics, 30 days |
| --- | ---: | ---: | ---: |
| `cascade`: in the likelihood, refitted per horizon | +0.0014 [0.0007, 0.0020] | +0.0013 [-0.0008, 0.0029] | +0.0027 [0.0014, 0.0041] |
| `spread`: and descendants fall farther | +0.0012 [0.0005, 0.0019] | +0.0006 [-0.0013, 0.0022] | +0.0025 [0.0009, 0.0043] |
| `bond`: `cascade`, and descendants inherit learning | +0.0008 [-0.0004, 0.0019] | +0.0022 [0.0012, 0.0033] | +0.0027 [0.0013, 0.0041] |
| `cascade from one day`: one physics | same as `cascade` | -0.0003 [-0.0047, 0.0032] | -0.0011 [-0.0059, 0.0035] |
| `spread from one day` | same as `spread` | -0.0002 [-0.0045, 0.0030] | +0.0007 [-0.0031, 0.0047] |
| `cascade from six hours` | -0.0005 [-0.0030, 0.0019] | not run | not run |
| `lean from one day`: control, direct count | same as `lean` | -0.0030 | -0.0042 [-0.0093, 0.0004] |

| Variant | Pipeline, 1 day | Pipeline, 7 days | Pipeline, 30 days |
| --- | ---: | ---: | ---: |
| `cascade` | +0.0000 [-0.0012, 0.0013] | -0.0002 [-0.0021, 0.0017] | -0.0022 [-0.0056, 0.0012] |
| `spread` | -0.0001 [-0.0014, 0.0012] | +0.0002 [-0.0025, 0.0029] | -0.0022 [-0.0059, 0.0012] |
| `bond` | -0.0014 [-0.0032, 0.0003] | +0.0008 [-0.0020, 0.0034] | -0.0030 [-0.0068, 0.0007] |
| `cascade from one day` | as `cascade` | -0.0025 [-0.0062, 0.0010] | -0.0057 [-0.0106, -0.0006] |
| `spread from one day` | as `spread` | -0.0032 [-0.0063, -0.0002] | -0.0070 [-0.0132, -0.0014] |
| `cascade from six hours` | -0.0026 [-0.0044, -0.0006] | not run | not run |
| *`lean` with other forest seeds* | *-0.0003 [-0.0011, 0.0006]* | *+0.0014 [0.0001, 0.0029]* | *+0.0014 [-0.0002, 0.0031]* |

- **With the same parameters, the cascade is the better count.** Held at one-day values, it
  beats the direct count by 0.0027 [0.0017, 0.0038] at 7 days and 0.0031 [0.0014, 0.0048] at
  30. Refitting the direct count per horizon recovers most of that.
- **One physics does not beat refitting.**

### By window

| Against | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `cascade` physics, 1 day | +0.0010 | +0.0007 | +0.0003 | +0.0024 | +0.0027 | +0.0020 | -0.0006 |
| `cascade` physics, 7 days | +0.0012 | -0.0001 | +0.0033 | +0.0028 | +0.0041 | -0.0035 | +0.0021 |
| `cascade` physics, 30 days | +0.0031 | +0.0008 | +0.0010 | +0.0031 | +0.0040 | +0.0057 | -0.0011 |
| `cascade` pipeline, 1 day | -0.0017 | +0.0015 | +0.0011 | +0.0017 | +0.0009 | -0.0023 | -0.0002 |
| `cascade` pipeline, 7 days | -0.0048 | -0.0011 | -0.0011 | +0.0010 | +0.0051 | -0.0024 | +0.0013 |
| `cascade` pipeline, 30 days | -0.0058 | -0.0003 | -0.0102 | -0.0055 | -0.0034 | +0.0043 | +0.0032 |

## Warning for every idea scored this way

**Forest seeds alone move the last line by up to 0.0014, and its range does not show it.**
The same physics with other seeds "beats" docs/next.md at 7 days by +0.0014 [0.0001, 0.0029].
Single windows move by up to 0.005. Treat a pipeline gain below about 0.002 as noise, or add
`trees` to the command, which compares twelve forests with twelve on `lean`:

| Twelve forests against twelve on `lean` | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| `cascade` | -0.0003 [-0.0014, 0.0008] | +0.0001 [-0.0013, 0.0015] | -0.0019 [-0.0047, 0.0010] |
| `bond` | -0.0013 [-0.0030, 0.0002] | +0.0009 [-0.0011, 0.0029] | -0.0026 [-0.0056, 0.0002] |

Twelve forests on `lean` score +0.1302, +0.0972 and +0.0626 over the live ETAS, against
+0.1299, +0.0964 and +0.0619 for the four in docs/next.md.

Averaging the counts of `lean` and `cascade` or `spread` forests gave +0.0005 to +0.0010
before the level correction. That was the best of about 60 averages looked at afterward, so
it is not evidence.

## How much was tried

Six new variants of the forecast and one control, at up to three horizons. `spread` and
`bond` were designed after seeing the scores of `cascade`. No setting inside a variant was
tuned. Averages of cached counts were looked at afterward.

## Merge guide

**Recommendation: leave it out.** If a later design drops the forests, or issues forecasts
from one set of parameters, `cascade` is the variant to take. It needs no new data.

- `cascade.rs` (new): `Sizes` counts past magnitudes, `Cascade` holds the tables.
- `engine.rs`: `count`, `offspring`, `cost`, `fit`, `Kernels::new` and `Block::powers` take an
  optional `Cascade` or `Sizes`. None gives the old direct count. `Block` gained `node`,
  `quiet` and `due`. `Kernels` gained a second kernel for `spread`.
- `learn.rs`: `view` and `features` read the cascade from `Powers::more`. `owed` and `born`
  still count direct aftershocks only. `Source::later` and `Cellview::bond` serve `bond`.
- `trial.rs`: `Variant` gained `cascade`, `spread`, `bond` and `fitted`. Fits are cached
  apart from forecasts as `fit-...`. The `trees` option and `PHYSICS OVER LEAN` are useful
  for any idea.
- `bend.rs` (new): the simulation above. Not part of any forecast.
- The decay law must not depend on magnitude, so parameters 8 and 9 must stay at zero.

## Checks

- U, E and B match a plain grid solution to 0.1% and simulated sequences to 3%.
- W matches a direct sum over 500 issues to one part in a million.
- Slopes match finite differences for the direct count, `cascade` and `spread`.
- Cells add up to the expected total for all three.
- Deleting the future changes no forecast with `spread` on, around the 2011 Tohoku mainshock.
- Over all 130,392 cells for 2012-2013 at 30 days, `bond` expects 4,348.7 events and the drawn
  cells say 4,358.2, a ratio of 1.002. `cascade` was not checked this way.

## Reproduce

```sh
cd research/soon-cascade && cargo build --release --offline --locked && cd ../..
S=research/soon-cascade/target/release/soon-cascade
$S dev 7 lean cascade spread bond chosen
$S dev 7 lean cascade bond chosen trees
$S bend 1                 # needs `dev 1 spread` first
$S whole 30 bond
```
