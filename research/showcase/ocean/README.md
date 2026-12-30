# What can we learn from the ocean at 127° E?

**The two coastal records show little change in M2 timing.** The complex
pressure field shifted modeled M2 stress by 0.33% RMS relative to a disk
correction. A different choice of how fluid pressure responds at the fault
could reverse the pooled earthquake contrast. These events resolve too few
tidal directions to identify a mechanism across frequencies.

![Coastal timing changes with paired annual ranges, and sensitivity of earthquake contrasts to hypothetical local permeability](results/ocean.svg)

These are exploratory diagnostics on [80 previously inspected centroids](../../../docs/east.md).
The measured series describe coastal water level and offshore pressure.
Stress is modeled using mechanisms inferred after rupture. The comparisons
cannot establish triggering or validate a forecast. They supplied no
predictors or selection criteria to the forecasting study.

## Which observations survive?

The [JASL/UHSLC archive](https://uhslc.soest.hawaii.edu/datainfo/) gives
hourly relative water levels. Accepted years had at least 50% of their hours
and spanned at least 180 days. The years below pair the coast with Malakal,
Palau, during 1990–99 and 2014–25. Positive lag means later.

| Gauge | Early / late years | M2 amplitude early → late | Change in lag | Change relative to Malakal, 95% year range |
|---|---:|---:|---:|---:|
| Bitung | 5 / 4 | 344 → 349 mm | +0.6 min | +1.0 min (−4.5 to +4.9) |
| Davao A → B | 7 / 10 | 589 → 572 mm | −0.2 min | +0.9 min (−0.8 to +2.7) |

The M2 amplitude changes were +4.8 mm (−6.6 to +20.3) and −16.8 mm
(−24.2 to −8.8). Sampling alone gives approximate 80% resolution of
20 and 11 mm, or 7.0 and 2.5 minutes for relative M2 timing. These scales
use 2.8 times the bootstrap standard deviation for a two-sided 5% normal
approximation. Clock errors, instrument changes and autocorrelation between
years could overwhelm them. Davao's [A record](https://uhslc.soest.hawaii.edu/rqds/metadata_yaml/372Ameta.yaml)
flags about 12 minutes of possible clock difference and a level break.
Its [B record](https://uhslc.soest.hawaii.edu/rqds/metadata_yaml/372Bmeta.yaml)
changes site and primary instruments. [Bitung](https://uhslc.soest.hawaii.edu/rqds/metadata_yaml/033Ameta.yaml)
has lower pre-2008 timing quality and later short interpolations. A
±12-minute clock error expands the two M2 ranges to −16.5…+16.9 and
−12.8…+14.7 minutes. The reference is a regional proxy about 850 km
east of 127° E with its own response. Dividing coastal by simultaneous
reference phasors cancels common multiplicative changes. Different incoming
wave fields and local amplification remain confounded.

Relative S2 changes were −1.4 and −2.6 minutes, both ranges crossing zero.
At Davao K1 and O1 moved earlier by 125 and 49 minutes, with respective
ranges of 105–143 and 24–72 minutes earlier. The four changes do not
describe one common clock shift. The A/B break precludes attributing the
diurnal differences to the ocean.

[Annual fits, missing hours and era estimates](results/gauge-results.json)
use GMT hours, JASL quality 4 and four joint complex harmonics in the order
M2, S2, K1, O1. Project out monthly intercepts from both observations and
design to absorb datum offsets, plus separate segments at jumps over 3 m.
Use the project's [nodal factors](../../../research/loading/src/elastic.rs)
and absorb N2, K2, P1 and Q1 with nuisance sine and cosine pairs. Average
annual coefficients equally. Resample whole years 1,999 times within
epoch, pairing station and reference on the same draws. All ranges are
pointwise. The sparse years and the chosen nuisance set limit precision.

In a separate validation, coefficients averaged over prior eligible years
predicted the final eligible year's water-level anomalies after projecting
out its monthly means. Bitung in 2018 and Davao B in 2024 had residual
RMS of 44 and 58 mm, down from 351 and 462 mm. The comparable Malakal
residual was 62 mm. The [NDBC DART 52405 pressure record](https://www.ndbc.noaa.gov/station_history.php?station=52405)
gave a 2024 residual of 40 mm in water-height units. We used on-hour
routine readings, rejected missing values and 2020 (3,037 of 8,784 hours),
and trained on 2007, 2010, 2014 and 2016. The buoy lies about 970 km from
the northern cell, has changed deployments and begins in 2006. This
checks recoverability at a separate offshore instrument. There is no early
local bottom-pressure series in this analysis.

### The two northern dates

* **1993-10-08** has zero hours at Bitung or Davao. Malakal has all 24.
  A separate [WOCE archive](https://doi.org/10.1594/PANGAEA.434366)
  adds no Davao hours. A TOPEX pass crossed that day. The nearest usable
  point was 239 km from 6° N. Pass 177 came within 61 km three days later.
* **1995-04-20** has 24 hours at each of the three gauges. Davao falls
  short of the annual coverage rule. The [WOCE copy](https://doi.org/10.1594/PANGAEA.434368)
  matches within 1 mm. TOPEX pass 177 had 19 usable observations within
  100 km of the northern center that day.
* The [14-pass inventory](results/inventory.json) covers both TOPEX tracks
  and Jason-3 repeats around all five later local dates. After the original
  [NASA GDR request](https://podaac.jpl.nasa.gov/dataset/TOPEX_POSEIDON_GDR_F)
  required authentication, [NOAA RADS](https://www.star.nesdis.noaa.gov/socd/lsa/RADS.php)
  supplied actual track data. Corrected anomalies remove model tides.
  Adjacent points sample one pass, with little change in clock phase.
  A [9.9156-day repeat](https://www.aviso.altimetry.fr/en/missions/past-missions/jason-2/orbit.html)
  aliases M2 and S2 to 62.1 and 58.7 days, with a beat near 1,084 days.
  The available snapshots cannot support independent constituent fits.
  [Archive selection](ARCHIVES.md) was a subsequent inventory only.

## How large is the spatial effect?

We repeated the original east analysis byte for byte, then solved four
forced linear shallow-water constituents per site and variant. Use the
[original C-grid](../../../scripts/loading_east_resonance.py) and a
centered 500 km radius rock load. Apply each solution pointwise in the
inner 100 km, or multiply the atlas there by a single model-to-atlas
complex wet-mean ratio. The two calculations share a mesh, geographic
footprint and receivers. The 250 km and full-domain comparisons use the
same rule. Where the square is narrower than the 500 km disk its exterior
retains GOT5.5. Dry nodes carry zero load. Each metre adds 10,055.25 Pa.

| Calculation | South | North | Pooled | M2 RMS change vs primary |
|---|---:|---:|---:|---:|
| Published receiver calculation | −0.278 | +0.714 | +0.0684 | — |
| 3D slab, atlas only | −0.274 | +0.707 | +0.0680 | 1.39% |
| 100 km disk mean | −0.276 | +0.710 | +0.0684 | 0.33% |
| **100 km spatial, 3°, 18 h drag** | **−0.287** | **+0.711** | **+0.0630** | — |
| 100 km spatial, 5°, 72 h | −0.286 | +0.712 | +0.0643 | 1.05% |
| 250 km spatial, 3°, 18 h | −0.263 | +0.714 | +0.0771 | 0.95% |
| 500 km spatial, 5°, 18 h | −0.248 | +0.712 | +0.0855 | 1.76% |
| 1/16° water grid | −0.287 | +0.712 | +0.0630 | 0.23% |
| Finer rock mesh | −0.287 | +0.710 | +0.0627 | 0.85% |

The contrast is the late minus early change in mean M2 stress cosine during
reinforcement minus that during opposition, split at 90° from S2.
The columns retain the original weighting and recompute the split.
Replacing the entire 500 km disk at 5°, 18 h changes M2 stress by 2.35%
RMS versus its matching disk multiplier. Flattening wet depth changes
the primary stress by 0.63%, switching to the atlas coastline by 0.20%.
Averaging solutions forced at ±0.2, ±0.1 and ±0.05 cycles/day changes
M2 stress by 0.0184%, 0.0046% and 0.00115%. The boundaries come from
the static atlas. Missing local astronomical forcing, internal tides,
self-attraction and open-edge feedback limit any resonance inference.

The primary modeled M2 complex elevation missed the final-year Bitung
and Davao B estimates by 46 and 9 mm at wet nodes 9.5 and 17.6 km away.
The atlas missed by 40 and 7 mm. These gauges were withheld from the
regional solve. The upstream atlas may share observational information.
Interior atlas discrepancies of 3.3% and 1.6% are consistency checks.
Applying just the observed coastal-to-Malakal changes inside 100 km
after 2013 moves the pooled contrast to +0.0607, or +0.0299 to +0.0899
with ±12-minute offsets. That extrapolation is hypothetical.

## Which stress responses can be distinguished?

[Ninety-four variants](results/stress-results.json) include the full
water sweep, both nodal planes, ±10 km depth, 0%, 10% or 20% slab stiffness
jumps and dynamic rock. The finite elements recover the published atlas
M2 and S2 coefficients within 0.000018 Pa. We used one elastic factor per
mesh and iterated to a full complex relative equilibrium residual below
10⁻¹⁰. Below 45 km the Maxwell scenarios replace shear modulus G by
G iωτ/(1+iωτ), τ = viscosity/G, with unchanged bulk modulus and inertia.
The [subduction relaxation scales](https://doi.org/10.1002/2014JB011707)
of 5 × 10¹⁷ and 10¹⁹ Pa s are scenarios extrapolated to tidal periods.
Even the faster one changes M2 stress by 0.0104% RMS including inertia.
Plane and depth combinations give pooled contrasts of +0.068 to +0.119.
Equal weighting of the six complex solutions gives +0.063.

For tension-positive σ use host pressure −0.5 tr(σ)/3. Between drained walls
at ±1 m, the exact harmonic response adds a fraction
1 − sech((1+i)L√(ω/(2D))) of the difference between undrained local and
host pressure. D = permeability/(viscosity × storage). Local pressure is
−0.8 tr(σ)/3 or, as a limiting case, minus normal tension. Add 0.6 times
effective unclamping (normal tension plus pressure) to shear along slip.
Storage 3 × 10⁻¹⁰ Pa⁻¹ and the tested permeabilities fall within
[Chelungpu laboratory ranges](https://doi.org/10.1029/2008GC002269).
The viscosity of 0.001 Pa s, width and extension to deep slabs are
assumptions. This is one-way coupling. The wall model constrains L²/D.
Different permeability, storage and width can give identical responses.
Even at D = 10 m²/s direct M2 pressure diffusion through 50 km transmits
less than 10⁻⁵⁷ of a boundary amplitude. Local compression remains possible.

At 3 × 10⁻¹⁷ m² the local mean-stress law moves the estimated M2 peak by
about 29 minutes under fixed receivers. The pooled contrast goes from
+0.0630 to **−0.0485**. Keeping the old labels gives **+0.0674**.
Applying the amplitude floors in each case leaves 77 supported receivers.
The two contrasts then become +0.1403 and −0.00325 respectively.
A single November 9, 2017 event switches half. The two early northern
stress phases shift by −11.8° and −7.5°. Such sensitivity demonstrates
the limits of inferring fault hydraulics from this comparison.

For rotation tests require amplitude ≥100 Pa for M2 and ≥50 Pa otherwise.
A mean direction must retain positive projection on its point estimate in
at least 97.5% of 1,999 paired calendar resamples at each endpoint, and
the rotation interval must span less than 180°. Among all events only O1
passes, with an imprecise near-half-cycle displacement. During opposition
none passes. The required joint test needs at least two resolved frequencies.
All joint verdicts therefore remain undefined. Even a mechanism producing
a comparable M2 delay would lack independent phase support. Distinguishing
these explanations would require long, synchronized bottom-pressure
measurements near both centers and independent constraints on rock and
fluid response.

## Reproduce

Use the cached inputs and Python 3.12 environment from
[the east reproduction](../../../docs/east.md#reproduction) through the old FEM
step. The [main manifest](sources.json) and [archive manifest](archive-sources.json)
pin all new files, sources, terms, units and dates. Raw records stay local.
Run from the repository root.

```sh
d=research/showcase/ocean
py=.cache/loading/py/bin/python
"$py" -m pip install --no-deps --target .cache/showcase/v1/ocean/packages cvxopt==1.3.2
"$py" "$d/shared.py" --fetch
OCEAN_VERIFY=1 "$py" "$d/inventory.py" --fetch
OCEAN_SERIAL=1 sh "$d/replay.sh"
```

The two fetch commands download missing inputs and verify all pinned files.
The second also writes a fresh inventory in the replay cache. Changed
upstream data fail verification. Retain the pinned copies.
The replay itself runs offline, refits all water levels, rebuilds eight
three-dimensional meshes and runs the tests. By default it compares temporary
outputs with the archived ones byte for byte. Floating-point differences
are possible across platforms. Omit the serial variable to use four workers.
Use `--write` on replay only to regenerate these exploratory results.
See the [dated plan](PLAN.md) and [journal](JOURNAL.md).
