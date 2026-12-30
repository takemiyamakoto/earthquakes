# What happens when the loads act together?

**Ocean tides supplied the largest change in modeled fault stress.**
Across 2,964 earthquakes the combined stress averaged **41 Pa higher**
at the recorded time than at matched times. Without the ocean it averaged
4 Pa lower. The 95% range for the combined difference was **−4 to +82 Pa**.
None of the four planned timing tests met the study's criteria.

The [results](../research/loading/coupled.json) describe a model of
stress changes on planes inferred after rupture. The timing comparisons
cannot establish triggering, measure underground pressure or forecast
the next earthquake.

## Where the 41 Pa came from

Each row shows the **mean difference at earthquake times** in pascals.
A positive number favors the observed slip direction in this model.
The first three columns add to the net contribution, apart from rounding.
The last column shows how much the contribution typically varied across
all 376,428 site and time combinations, measured as root mean square
(RMS) deviation from the site's mean.

| Load | Shear | Unclamping × μ | Pore pressure × μ | Net | RMS |
| --- | ---: | ---: | ---: | ---: | ---: |
| Ocean tides | +12.51 | +59.58 | −26.82 | +45.27 | 950 |
| Solid Earth tides | −8.54 | +9.84 | −5.76 | −4.46 | 393 |
| Air pressure | −0.14 | +0.57 | −0.24 | +0.19 | 37 |
| Thermal expansion | +0.08 | −0.11 | +0.06 | +0.02 | 7 |
| **Combined** | **+3.90** | **+69.88** | **−32.76** | **+41.03** | **1,020** |

The ocean's main contribution came from reduced clamping. The modeled
fall in pore pressure counteracted part of that effect. Across all matched
times, adding the ocean reversed the sign of the centered stress in 33.2%
of cases. Including the fluid response reversed it in 7.3%. These are
changes of sign relative to the site's average, with no information about
how close a fault was to failure.

The two tides partly canceled on average. Their covariance reduced the
variance by 0.0184 kPa². All six pair terms together brought the variance
from 1.0588 to 1.0403 kPa². At the 298 sites with land fraction at least
0.75, air and thermal contributions were larger at 107 and 11 Pa RMS.
The combined timing difference there was +15 Pa (−68 to +93 Pa).

## Timing tests

| Question | Events | Mean difference | 95% block range | Two-sided shift p |
| --- | ---: | ---: | ---: | ---: |
| Combined Coulomb stress | 2,964 | +41.0 Pa | −3.6 to +82.1 Pa | 0.0231 |
| Tides × air and rock | 2,964 | −0.000231 kPa² | −0.000722 to +0.000303 | 0.5946 |
| Breathing mode × combined stress | 197 | +0.0173 | −0.0521 to +0.0673 | 0.6934 |
| Quadrupole mode × combined stress | 197 | +0.0189 | −0.0018 to +0.0562 | 0.2654 |

The last two rows use different relative amplitudes multiplied by kPa.
Omitting the largest source, the 2011 Tohoku earthquake, gave +0.0107
and +0.0185. Both ranges still included zero.

One diagnostic merits a separate test on fresh data. **Ocean loading
alone** gave +45.3 Pa (+3.1 to +84.3 Pa, unadjusted p = 0.0083). We
inspected many individual loads, omissions and assumptions. The ocean
comparison was outside the four planned tests and its p value does
not account for that search.

The [follow-up using 35 other years](ocean-loading.md) found a smaller
difference of +16.6 Pa. The result missed the replication criteria.

## Sensitivity

| Assumption | Events | Combined difference | 95% block range | Shift p |
| --- | ---: | ---: | ---: | ---: |
| Include nearby sequences | 4,009 | +42.5 Pa | +6.7 to +78.0 Pa | 0.0161 |
| Freely estimated depths only | 1,463 | +32.3 Pa | −17.1 to +74.6 Pa | 0.1598 |
| Shallower dip only | 2,964 | +50.3 Pa | +5.5 to +92.8 Pa | 0.0108 |
| Steeper dip only | 2,964 | +31.7 Pa | −12.7 to +72.1 Pa | 0.0679 |
| No induced pore pressure, B = 0 | 2,964 | +73.8 Pa | −6.6 to +149.2 Pa | 0.0214 |
| Strongest response, B = 1 | 2,964 | +8.3 Pa | −8.2 to +25.8 Pa | 0.3721 |

No eligible receiver had a depth of exactly 10 km. The fast × slow
product remained negative with nearby sequences included and with
freely estimated depths only. Both intervals still included zero.

**Additional checks after seeing the results.** Allowing the slower
air and thermal loads to drain completely while retaining B = 0.5 for
the tides gave +41.2 Pa. Leaving out each year in turn gave +32.6 to
+54.3 Pa combined and +36.5 to +56.9 Pa for ocean loading alone.
The latter fell to +31.5 Pa with freely estimated depths only.

We checked numerical resolution on every twentieth eligible event in
chronological order, starting with the first (149 sites). Doubling both
ring and azimuth counts changed centered stresses by 0.13% of their RMS.
Also doubling the radius to 1,000 km changed them by 7.82%. Repeating
the full comparison at 1,000 km with the original resolution gave
+39.0 Pa (−5.1 to +79.7 Pa). These checks leave uncertainties in the
elastic structure, ocean model, fault plane and fluid response.

## Design chosen before computing the new scores

This is an exploratory extension of the [timing study](loading.md) on the
same 2000–2013 Global CMT records. Use the same Mw ≥ 5.5 centroids at
depths up to 40 km, excluding events with a previous Mw ≥ 5.5 within
200 km in the previous week. Use their fitted mechanisms retrospectively.
No forecast or held-back years enter.

At each site calculate stress at the recorded time and 126 other times
evenly spaced around the same UTC year. Shift **every** field by the
same elapsed time, wrapping within the year. This preserves the physical
relationships among the loads. Center each exposure over all 127 times.
Use the same 9,999 shifts and block resampling as before, now moving
whole years together worldwide. Use both possible fault planes with equal
weight and assume friction 0.6 and Skempton coefficient B = 0.5.

Four two-sided questions use a threshold of 0.05/4, a 95% block interval
excluding zero and stable signs in the sensitivity checks.

1. Is the combined Coulomb stress higher or lower at earthquake times?
2. Is the product of fast (body and ocean tides) and slow (air and
   thermal) contributions unusual after removing the two main effects?
3. Does the signed breathing mode tend to align with higher combined load?
4. Does the quadrupole mode do so? For both modes keep the original
   phase rotations and source groups, holding the load fixed. Use the
   centered load to weight each mode and remove the plain mode contribution.
   Repeat without the largest source.

For the first two questions, repeat with nearby sequences included and
with freely estimated depths only. Report the land subset separately,
the two planes, the B = 0 and B = 1 limits and the individual contributions
as diagnostics. Compare with and without each load at the same times.
Do not search over regions, lags, friction or frequencies.

## From surface loads to fault stress

Work in kPa with tension positive. At each earthquake we hold the location,
centroid depth and mechanism fixed across times. The normalized sum and
difference of the Global CMT tension and compression axes give the two
plane normals a and b. Each is also the slip direction on the other plane.
For a stress change σ we calculate

- shear τ = aᵀσb, positive in the observed slip direction
- normal stress σₙ = (aᵀσa + bᵀσb)/2, positive for unclamping
- induced pore pressure p = −B tr(σ)/3, positive in compression
- Coulomb stress change C = τ + μ(σₙ + p), where μ = 0.6.

For example, compressing all three axes equally by 1 kPa gives zero shear.
With B = 0, C falls by 0.60 kPa. With B = 0.5, the fluid pressure rises by
0.50 kPa and C falls by just 0.30 kPa. For B = 1, the pressure offsets
this isotropic compression completely. A spatially varying load can also
drive shear, which this simple pressure response leaves unchanged.

This uses the isotropic mean-stress approximation discussed by
[Cocco and Rice (2002)](https://doi.org/10.1029/2000JB000138).
The constant B represents an instantaneous response to loading. We have
no measurements of pressure at these faults. We do not model groundwater
recharge, flow, diffusion, anisotropy, thermal pressurization or background
stress. The same B at hourly and annual periods is a strong assumption.
Since the model is linear, removing one load also removes its contribution
to p. Adding p again to the four reported contributions would count it twice.

### Gravity, ocean and air

Use the [original surface approximation](loading.md#from-forces-to-slip)
for the degree-two solid Earth tide from the Moon, Sun and seven other
planets. The following two loads instead use the spatial distribution of
surface pressure to estimate the stress tensor at depth.

- For the ocean we use four tidal height components (M2, S2, K1, O1)
  on the ⅛° [NASA GOT5.5 grid](https://earth.gsfc.nasa.gov/geo/data/ocean-tide-models)
  (R. D. Ray, June 2024). We apply the Greenwich lags, astronomical
  arguments and approximate lunar nodal corrections in
  [elastic.rs](../research/loading/src/elastic.rs). We multiply the height
  by seawater density 1,025 kg/m³ and gravity 9.81 m/s². A one-meter rise
  adds 10.055 kPa. Dry grid points receive zero water pressure. We omit
  other constituents, storm surges and non-tidal changes in ocean mass.
- For air we take the previous complete UTC day's mean surface pressure
  at terrain height from [NCEP/NCAR Reanalysis 1](https://psl.noaa.gov/data/gridded/data.ncep.reanalysis.html).
  We assume ideal compensation by sea level at sea and apply atmospheric
  pressure only at land nodes. We center the modeled stresses over each
  site's matched times, so constant loads drop out. This differs from the
  first study's local day-to-day change in surface pressure.

For each receiver integrate both grids over a 500 km disk using
[Boussinesq's elastic half-space solution](https://fme.hcmuaf.edu.vn/data/SOIL_MECHANICS_by_Arnold_Verruijt.pdf#page=160)
(Verruijt, chapter 28). Use 32 rings equally spaced in asinh(distance/depth)
and 64 azimuths. Integrate the stress kernel analytically in radius, then
sample the load by bilinear interpolation at sector midpoints. This
includes loads across coastlines. Sample locations follow great circles.
Stress transfer assumes a flat, uniform solid with Poisson ratio 0.25.
We approximate rock depth by centroid depth, ignoring bathymetry,
topography and layering. This approximation can matter offshore.

### Expansion of rock

Use monthly 0–10 cm soil temperatures from NOAA PSL, Boulder, Colorado,
USA (NCEP/NCAR Reanalysis 1, Kalnay et al., 1996). Fit the annual harmonic
across all 168 months, averaging each basis function over each calendar
month and weighting by its length. This seasonal cycle uses the whole
period retrospectively. It cannot represent a heat wave or an individual
year's anomaly. Interpolate over land onto the 2.5° mask and set the sea
amplitude to zero. Constant high-latitude series leave 577 of 3,483 land
nodes with zero amplitude. This is a limitation of the input.

Near-surface rock expands and contracts as temperatures change. With
diffusivity κ = 10⁻⁶ m²/s the annual temperature wave has skin depth
δ = √(2κ/ω) ≈ 3.17 m. The elastic stress from *spatial differences* in
expansion reaches farther. We retain the deep elastic part of Berger's
solution as given by [Richter et al. (2014)](https://doi.org/10.1002/2013JB010695).
See also [Johnson et al. (2018)](https://doi.org/10.1002/2017JB014778).

At each site sample a periodic 9 × 9 patch at 275 km spacing and take
the two-dimensional Fourier series. For a component T exp(i kx + i ωt)
with x along the horizontal wave and z down, write K = kz. Multiply
(2 − K, 2ν, K, i(1 − K)) by Eαkδ exp(−K) T / [(1 − ν)(1 + i)] to get
the xx, yy, zz and xz stress amplitudes. Rotate to local up, south and
east and sum over nonzero waves. Assume E = 75 GPa, ν = 0.25 and
linear expansion α = 10⁻⁵/K. This coarse approximation misses local
temperature gradients, rock properties, snow and soil insulation.

## What the interaction tests mean

At each site the fast and slow contributions are centered over all times.
Center their product and remove its least-squares projection on both
contributions. The contrast tests whether earthquake times have an unusual
combination under uniform matched timing. It does not fit a nonlinear
rupture law. Physical reinforcement or cancellation is a separate quantity.
Each pair adds twice its covariance to the variance of the sum, using
all matched times at all sites with equal weight.

Ringing has a relative amplitude with no calibration in pascals. Keep it
separate from C. For each [mode](loading.md#from-forces-to-slip) let z be
the complex oscillation at the event from all eligible distant sources.
Use Re(z) times C minus its weighted center, equivalently
Re(z) × (C − Σ|z|²C / Σ|z|²). This projects out a plain mode effect across
phase rotations. Hold the stress fixed and rotate z in 24 equal steps,
together within overlapping source windows. Refit the weighted center
when resampling the 46 groups. The 197 receivers were over 2,000 km
from an eligible Mw ≥ 7.5 source that occurred 2 hours to 7 days earlier.

For the two year-based tests, offset every event in a year by the same
fraction of that year. Draw offsets independently across years. The shift
p is (1 + number of absolute shifted means at least as large as observed)
divided by 10,000. Separately draw blocks with replacement and take the
2.5th and 97.5th percentiles of the event-weighted means. Only 14 annual
blocks enter. Timing shifts assume exchangeability within those blocks.
Seasonal changes in seismicity or completeness, dependence across year
boundaries and missed events after large earthquakes can affect the tests.

## Reproduce the comparison

Follow the [setup through weather preparation](loading.md#reproduce-it).
The [ocean](../research/loading/ocean.json) and [ground](../research/loading/ground.json)
manifests pin both the downloads and derived grids. The NASA archive
is about 724 MB. The NOAA monthly file is updated over time. Keep the
pinned copy for reproduction because the scripts reject changed bytes.
Run these commands from the repository root.

```sh
.cache/loading/py/bin/python scripts/loading_ground.py
.cache/loading/py/bin/python scripts/loading_ocean.py
python3 scripts/loading_ground.py --verify
python3 scripts/loading_ocean.py --verify
.cache/loading/py/bin/python -m unittest discover -s scripts
cargo test --release --locked --manifest-path research/loading/Cargo.toml
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- coupled > .cache/loading/coupled.json
diff -u research/loading/coupled.json .cache/loading/coupled.json
```

Small floating-point differences are possible across platforms. Only
aggregate results are published. The website and registered forecasts
do not use these estimates.
