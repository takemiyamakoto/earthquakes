# Can changing slab conditions explain the timing reversal?

**The primary model missed the reversal.** At the same eleven locations,
the deep minus shallow ocean timing gap fell **993 Pa** between the first
and last eras. The [earlier fault model](state.md) estimated a fall of
2.1516 Pa. Adding mineral dehydration, temperature-dependent flow and
shear heating increased the estimated fall by **0.00015 Pa**. It still
missed all six locations that went from positive to negative.

| Era | Earthquakes | Gap at catalog times | Earlier model | With slab processes |
| --- | ---: | ---: | ---: | ---: |
| 1986–99 | 71 | +641.59 Pa | +2.2515 Pa | +2.2517 Pa |
| 2000–13 | 69 | −437.79 Pa | +5.7740 Pa | +5.7741 Pa |
| 2014–25 | 72 | −351.74 Pa | +0.0999 Pa | +0.0999 Pa |

The first transition matters. The catalog-time gap fell 1,079 Pa and
then recovered 86 Pa. The new model estimated a **rise of 3.52 Pa**
followed by a fall of 5.67 Pa. It reproduced none of the four local
positive-to-negative switches at the first transition.

For each Global CMT earthquake we evaluate modeled ocean-induced Coulomb
stress on its mechanism at the centroid time and subtract the mean at
127 times in the same UTC year, including the centroid time. The gap
subtracts the shallow mean (0–40 km, excluding zero) from the deep mean
(over 70 through 150 km) within each 1° cell. Weights are proportional to
the reciprocal of the sum of reciprocal counts in each cell's six
depth-by-era groups. They stay fixed across the three eras. The catalog supplies
event times and mechanisms. All stresses and temperatures are estimates.

## How much of the comparison is covered?

Seven [regional thermal sections](https://doi.org/10.5281/zenodo.13234021)
cover parts of nine cells. Of 112 deep earthquakes, 63 have a unique
Slab2 frame, a corresponding section and a centroid 7–50 km inward along
the slab normal. We reserve the upper 7 km for slab crust, where the
[hydrous minerals can differ](https://www.usgs.gov/publications/stability-hydrous-phases-subducting-oceanic-crust).
This is an assumed mantle interval. The depth and slab models have
uncertainties, especially near folds and edges.

We kept the original response for 100 shallow controls and 49 deep
events. Of those deep events, two lack a unique frame, 26 are outside
the mantle interval and 21 are in Halmahera, which lacks a corresponding
section in this source. The two Halmahera locations contribute two of
the six reversals. This study cannot test mantle mechanisms there.

![Eleven cells, mantle sample counts and modeled temperatures by era, with catalog and model changes in the timing gap.](petrology.svg)

We repeated the analysis with only qualifying deep events and the
shallow controls in cells represented in every era. **Six cells, 101
earthquakes** and five spatial groups remain. Recomputing the weights,
the catalog-time gaps are +922, −572 and −461 Pa, a fall of **1,383 Pa**.
The model gives +8.63, +9.74 and +7.27 Pa, a fall of **1.35 Pa**.
It misses all three positive-to-negative switches in this subset.

## What changed in the rock?

**Different parts of the slab enter the catalog.** The assigned steady
temperatures span 236–954 °C, with a median of 586 °C. At 6°S, 130°E,
the sampled mean rises from 464 to 543 °C. At 56°S, 27°W it falls from
704 to 605 °C. Both cells have a smaller timing gap in the last era.
The first cell has just one qualifying deep event in that era. Moving
each parcel for 40 years at its section's descent speed changes its
modeled temperature by a median of 0.0014 °C and a maximum of 0.0111 °C.
The differences between era means come from sampling different positions
on a fixed section. No thermometer followed the same fault over time.

**Most available water had already been released where the model was
hot enough.** Of 63 histories, 25 start above the assumed antigorite
breakdown temperature. All 25 retain less than 1% of their starting
mineral inventory after simulated burial. The nearest starting point is
6.26 K from the boundary. None cross it during the roughly eleven-year
stress histories. The largest additional water release is 0.0095 mg
per kg of rock and the largest additional fluid pressure is 21 Pa.
Starting every history with fresh mineral raises that pressure to
15.0 kPa, yet the estimated gap still falls only 2.152 Pa.

**The primary bands cool faster than heating feeds back on flow.**
The largest local feedback ratio is 0.012, far below the threshold of
one. Peak warming is 0.369 °C. The most active band still relaxes
0.339 MPa of shear stress. Some of that relaxation changes the
background earthquake rate. A rate multiplier shared by all 127
comparison times cancels when we condition on the event and year.

**Strong heating is possible in the calculation.** Raising each section
by 100 °C and reducing the grain size from 50 to 5 μm puts 11 histories
above a feedback ratio of one. Ten heat by at least 50 °C, with a
maximum rise of 152 °C. All ten reach that rise during the ten years
before the target year. The same ten do so with the tides removed.
None remain above a ratio of one during the target year. The starting
stress is imposed a decade before each target year, so the timing of
the early heating pulses depends on initialization. We cannot date an
actual instability from them.

That extreme scenario does turn the aggregate gap slightly negative
in the last era (+2.70, +5.60, −0.17 Pa). The switch is one era late
and misses all six individual reversals. Its conditional timing score
is worse than the earlier model by 0.148 natural log units per event.
The largest stress release approaches the entire initial shear stress.
Transmitting it fully to the neighboring fault pushes the friction
model far beyond the stress perturbations in the earlier comparison.
Treat this as a mathematical sensitivity check.

## Comparisons and uncertainty

| Scenario | Last minus first | Matched positive-to-negative switches out of six |
| --- | ---: | ---: |
| Earlier evolving fault | −2.15160 Pa | 0 |
| Slab processes | −2.15175 Pa | 0 |
| No dehydration | −2.15175 Pa | 0 |
| No viscous band flow | −2.15160 Pa | 0 |
| Fixed temperature during stress history | −2.15175 Pa | 0 |
| Final state of transient thermal solution | −2.15171 Pa | 0 |
| 100 °C cooler | −2.15161 Pa | 0 |
| 100 °C warmer | −2.08890 Pa | 0 |
| 10 μm grains | −2.31607 Pa | 1 |
| 100 °C warmer and 5 μm grains | −2.87051 Pa | 0 |
| Fresh mineral and 20 K above equilibrium everywhere eligible | −2.15348 Pa | 0 |

With 10 μm grains the 6°S, 150°E cell switches a period early. Its
modeled change is −6.2 Pa against −670 Pa at catalog times. The
[full results](../research/loading/petrology-results.json) also give
the alternative composition, slower reaction and faster cooling runs.

* The primary estimate separates into −2.281 Pa from adding ocean
  forcing and +0.129 Pa from the background rate evaluated on the same
  ocean tracks. Adding slab processes changes the ocean contribution
  to the first-to-last difference by about **+0.0000033 Pa**.
* The weighted root mean square error of the eleven changes remains
  **1,683 Pa**. The difference from the earlier model is −0.000042 Pa.
  Paired resampling of six spatial groups gives a central 95% range of
  −0.000321 to +0.000061 Pa. The mean timing log score changes by
  −0.000013 natural log units per event.
* Resampling calendar years within eras and recomputing coverage and
  weights gives **−2,332 to +411 Pa** for the catalog-time change and
  **−2,325 to +414 Pa** after subtracting the new model. Only five
  cells remain in the median draw. The apparent reversal itself is
  sensitive to which years happen to be sampled.

The [plan](../research/loading/petrology-plan.md) fixes the comparison
on previously inspected years. The 1,999 resamples describe sensitivity.
The separate 9,999 phase draws in the results assume independent times
conditional on the receivers. Clustering, sparse groups and selection
of these locations limit interpretation. No model was fitted to these
timing outcomes. This analysis cannot establish a physical cause,
identify a specific rupture surface or forecast an earthquake.

## How the calculation works

### Temperature and burial

We match the cell center and Slab2 identifier to the nearest appropriate
named margin in the [section ledger](../research/loading/slab-temperature.json).
The [reader](../scripts/loading_slab_temperature.py) maps the reported
centroid depth and normal distance below the slab top to the section's
curved slab. It interpolates inside a native triangular element and
adds 0.3 °C per km below the model top to approximate in situ temperature,
following [van Keken and Wilson, Part II](https://doi.org/10.1186/s40645-023-00588-6).
We use their [D80new meshes](https://doi.org/10.5281/zenodo.13234021)
under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
The lower-resolution transient solutions at the seven arc reference
depths agree with the published slab-top values within 16 °C.
This checks interpolation and units. The two-dimensional sections
cannot resolve local three-dimensional structure. The final state
of the transient solution is a second geological scenario, with
no annual temperature record.

The [band model](../research/loading/src/band.rs) follows a parcel at
constant normal offset through 200,000 years of burial at the regional
vertical speed. Ten midpoint samples determine depletion prior to the
stress calculation. A second calculation uses 100. No reaction is
assigned at unsupported pressures. Mineral stock carries forward.
Initial excess temperature and excess pressure are zero. The background
temperature stays fixed during the short stress history.

### Mineral reaction and fluid pressure

For the phase calculation use lithostatic pressure ρgz with ρ = 3,300
kg/m³ and g = 9.81 m/s², minus cumulative modeled mean solid tension
from earlier earthquakes and the ocean. This differs from the 10 MPa
effective normal stress assumed on the neighboring fault. We interpolate
the midpoints of the water-saturated [Bromiley and Pawley laboratory
brackets](https://doi.org/10.2138/am-2003-0113) in pressure and temperature.
The Al-bearing curve uses (2 GPa, 680 °C), (2.9, 670) and (5.25, 600).
The pure-system check uses (1.6, 640), (2.5, 640), (3.9, 640) and
(4.75, 520) for the 60 eligible receivers in its range, retaining the
Al-bearing curve at the other three. The brackets span tens of degrees.
A distance of several kelvin from this idealized line cannot locate a
real reaction front.

Let h denote the remaining mass fraction of antigorite, initially 0.05.
In each interval of duration dt we update it as follows.

```text
a      = clamp((T − T_eq(P)) / 20 K, 0, 1)
h_next = h exp(−a dt / t_rx)
water  = 0.12312 (h − h_next)                  kg/kg rock
p_dot  = (ρ / ρ_water) water_rate / S − p / t_drain
```

The 10,000 and 100,000 year reaction times are assumed e-folding
times. [Eggler and Ehmann](https://doi.org/10.2138/am.2010.3227)
describe geological depletion and the pure reaction stoichiometry.
These scenarios do not resolve [rapid experimental
dehydration](https://doi.org/10.1029/2010JB007739). We use the ideal
water yield even for Al-bearing material, which can retain water in
chlorite. We assume ρ_water = 1,000 kg/m³, storage S = 10⁻¹⁰ Pa⁻¹,
drainage over 270 days and a 400 kJ/kg mineral heat sink. These choices
give the entire released mass a positive pressure response. Reaction
volume changes and [stress transfer in partly hydrated rock](https://doi.org/10.1038/ncomms15247)
can produce a different response. The pressures are scenario outputs.

### Flow, heating and stress relaxation

The [olivine calculation](../research/loading/src/olivine.rs) uses
the first three [supplementary flow laws](https://www.ldeo.columbia.edu/sites/default/files/uploaded/file/2007%20Kelemen%20%26%20Hirth%20Nature%2Bsupp.pdf#page=5)
of [Kelemen and Hirth](https://doi.org/10.1038/nature05717) as a
scalar shear law. With s = |τ| in MPa, d in micrometers, absolute
T in kelvin and R = 8.314 J/(mol K), we use

```text
|f| = 10⁵ s^3.5 exp(−530000/RT)
    + 10⁹ s d⁻³ exp(−375000/RT)
    + 6500 s^3.5 d⁻² exp(−400000/RT)          per second
```

The signed rate f follows τ. We omit grain evolution, low-temperature
plasticity and pressure dependence of activation energies. Starting
from 80 MPa shear on a separate ductile band, drive it at 50 kPa/year
plus tidal and historical shear changes. Let k = (5 MPa/m) × w, where
w = 1 m is band width, and β = κ/(w L) with conductive length L = 100 m
or 10 m. We assume [mantle heat capacity and diffusivity](https://doi.org/10.1029/2008GL036059)
C = 3,300 × 1,250 J/(m³ K) and κ = 10⁻⁶ m²/s.

```text
τ_dot = loading + external_shear_rate − k f
T_dot = τ f / C − β (T − T_background) + (400000 / 1250) h_dot
gain  = (τ ∂f/∂T / C) / (β + k ∂f/∂τ)
```

A gain above one means positive local Jacobian trace for shear and
temperature with reaction held fixed. We separately record actual
temperature rises, duration above one and the timing relative to
January. We use a 50 K rise to describe large heating episodes. Rupture
is outside the model. A synthetic 950 °C, 5 μm band accelerates,
heats by over 100 K, unloads and cools during a four-year test.

### Paired histories and numerical checks

The [integrator](../research/loading/src/petrology.rs) passes the
cumulative viscous shear loss and current reaction pressure to the
[previous friction calculation](state.md#what-the-model-simulates)
with unit transfer. This one-way coupling is an assumption. The earlier
slider still heals, creeps and drains earthquake-induced pressure.
Every previous shock enters each component once. We use only sources
from the preceding ten calendar years, beginning in 1976 for the
earliest targets. The comparison at 127 candidate times in the target
year is conditional on the event occurring on that receiver in that
year. It cannot test whether these processes change total earthquake
counts or create new faults.

Run once with ocean stresses and once without them, using identical
source and candidate times. Integrate hourly, subdividing rapid band
changes above 0.05 K of generated heat or 5 kPa of viscous stress loss.
The linear cooling and drainage updates are exact for constant sources.
Use a logarithmic inverse rate for extreme unloading. The first numerical
pass stopped eight extreme histories before inverse rates overflowed.
The logarithmic update completed all pairs and left the other scores
unchanged. Cases with incomplete histories receive no panel score.

The half-hour check changes the primary aggregate change by about
0.000001 Pa. It retains all ten large heating episodes in the extreme
scenario and changes its aggregate estimate by 0.0000012 Pa. Using
2,000-year burial intervals instead of 20,000-year intervals changes
peak primary reaction pressure from 21.08 to 20.84 Pa and the aggregate
timing change by less than 0.00000001 Pa. Those resolution checks do
not constrain uncertain mineral inventory, hydration, stress, drainage,
grain size or shear-zone geometry.

The [receiver comparison](receivers.md) checks whether sampling
different parts of a slab accounts for the timing reversal.

## Reproduction

Follow [the previous replay](state.md#reproduction) through the
creation of the local state input and simulation. Run from the
repository root. The first mesh command fetches two pinned files
when absent. Use `--verify` for a strictly offline check after that.

```sh
export PYTHONPATH="$PWD/.cache/loading/transfer/lib" CUTDE_USE_BACKEND=cpp
py=.cache/loading/py/bin/python
cache=.cache/loading/thermal-slab
mkdir -p "$cache"
"$py" scripts/loading_slab_temperature.py
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- slab-sites > "$cache/sites.json"
"$py" scripts/loading_petrology.py --prepare > "$cache/input.json"
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- slab-thermal > "$cache/simulation.json"
"$py" scripts/loading_petrology.py > "$cache/replay.json"
diff -u research/loading/petrology-results.json "$cache/replay.json"
python3 scripts/loading_petrology_plot.py > "$cache/replay.svg"
diff -u docs/petrology.svg "$cache/replay.svg"
"$py" -m unittest scripts.test_loading_petrology scripts.test_loading_slab_temperature
(cd research/loading && cargo fmt --check)
cargo test --release --locked --manifest-path research/loading/Cargo.toml
cargo clippy --release --locked --manifest-path research/loading/Cargo.toml --all-targets -- -D warnings
```

The [scorer](../scripts/loading_petrology.py) checks the plan, input
digests, original cell membership and earlier timing results. Individual
histories and third-party meshes remain in the ignored cache. Small
floating-point differences between machines are possible. The site
and frozen forecasts do not use this study.
