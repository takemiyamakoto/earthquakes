# Can changing fault pressure explain the M2 reversal?

**The hydraulic model misses the deep reversal.** From 1986–99 to
2014–25 the mean phase of deep earthquakes moved **5.40 hours**
around the local M2 stress cycle. Simulating permeability, pressure
diffusion and changing effective normal stress moved the expected
phase **0.20 hours**. Even letting hydraulic properties change between
eras and fitting them on M2 in other regions gave only **1.25 hours**.

The flexible fit reproduced one striking feature. The deep M2 stress
excess fell in all eleven cells. But only **one of the six** places
that went from positive to negative did so in that fit. In the other
five the modeled preference weakened while staying positive. Adding
the other three tides made timing scores worse in every omitted region.

These are exploratory comparisons on the [same inspected events](m2.md).
The catalog gives times, locations, depths and mechanisms. The stresses
are calculated. We have no measured histories of permeability or fluid
pressure at the receivers.

## What reversed?

We kept the 212 Global CMT earthquakes of Mw 5.5 or larger, with no
previous event of that size within seven days and 200 km. The shallow
band is over 0 through 40 km and the deep band over 70 through 150 km.
For each event we calculate excess stress at the centroid time relative
to the average of 127 times in its UTC year, including that time.
The **gap** is the deep minus shallow excess within each one-degree
cell, combined with the [original weights](receivers.md). All models
change the probability of each time while retaining the original stress
calculation as the outcome.

| Era | Shallow / deep events | Deep M2 at event times | Deep M2 in simulation | M2 gap at event times | Simulated gap | Gap fitted on other regions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1986–99 | 42 / 29 | +612 | +10.26 | +593 | +1.53 | +41 |
| 2000–13 | 32 / 37 | −91 | +12.19 | −298 | +4.12 | −52 |
| 2014–25 | 26 / 46 | −302 | +9.42 | −268 | +0.42 | −41 |

All stresses are in Pa. The simulation puts the first change in the
wrong direction. The fitted gap changes sign on time, but the fitted
deep mean goes from +75 to +15 to +12 Pa. The fitted shallow mean
goes from +34 to +67 to +53 Pa. **The shallow mean overtakes the deep
mean.** That can flip the gap without a preference for the deep trough.

![The four changes at earthquake times, year resampling ranges and simulated changes, followed by pressure transmission and phase lag across the fault zone.](hydraulics.svg)

## Do the other tides show the same delay?

Zero phase is the maximum of the original local ocean-induced Coulomb
stress for that constituent on each earthquake mechanism. Positive
hours follow the maximum. Average the phase arrows, each of unit
length, using the same weights as the stresses. Their mean length R
ranges from zero for cancellation to one for complete agreement. We
compare the shortest rotation of the deep mean from first era to last.

| Tide | Period | Deep R in the three eras | Rotation at event times | Year sensitivity | Rotation fitted on M2 | Gap change at event times | Simulated change |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| M2 | 12.42 h | .432 / .059 / .235 | +5.40 h | 3.63 h | +1.25 h | −860 Pa | −1.11 Pa |
| S2 | 12.00 h | .052 / .019 / .083 | −1.65 h | 5.68 h | +1.25 h | −208 Pa | −0.41 Pa |
| K1 | 23.93 h | .090 / .286 / .201 | −1.44 h | 10.82 h | +2.00 h | +26 Pa | −0.25 Pa |
| O1 | 25.82 h | .259 / .270 / .242 | +5.74 h | 11.32 h | −0.71 h | +49 Pa | −0.27 Pa |

Year sensitivity is the 95th percentile of the absolute angular
difference between a resampled rotation and the original, in hours.
Only the first deep M2 mean excludes zero in the [year-resampling
disk check](m2.md). The deep phases nearly cancel by the middle era,
when the M2 gap has already changed sign. A smooth increase in delay
is hard to infer from those angles.

**S2 is the closest frequency check.** The two semidiurnal periods
differ by only 25 minutes, so a common diffusion path has very similar
effects on their pressure waves. The S2 direction is too weak to
resolve a matching rotation. O1's similar change in hours represents a
different fraction of a cycle and is also poorly constrained. Each tide
has its own spatial loading and balance of shear and normal traction.

For scale, suppose the whole 5.40 hours came from **extra propagation
through a homogeneous half-space**. For a boundary oscillation the
phase lag in radians is distance divided by skin depth, and amplitude
decays exponentially with that ratio. The same extra path would give
delays of 5.31, 7.50 and 7.79 hours for S2, K1 and O1. Only 6.5%,
6.2%, 14.0% and 15.0% of the boundary oscillations would survive in
M2, S2, K1 and O1 respectively. This illustration concerns one pressure
term. Local compression and shear also change stress.

## How much did the fault conditions change?

The history calculation uses the [earlier friction, healing and creep
model](state.md), with the same 25,853 earthquake–receiver links over
the ten calendar years preceding each target year. All four tides act
together. No stress steps from the target year enter its history. A
paired run removes ocean forcing while keeping the earlier earthquakes.
Each receiver has its own history. These are repeated calculations
within the same locations, without tracking a single fault for 40 years.

Across these simulated histories the reference effective compression of
10 MPa varied between 9.83 and 10.15 MPa. Permeability varied between
2.58 and 3.55 × 10⁻¹⁷ m². Those changes were too small to move the
preferred phase far. Even with the reference compression reduced to
2 MPa, the simulated change was small.

| Scenario | Change in M2 gap | Change in four-tide gap |
| --- | ---: | ---: |
| At earthquake times | −860.30 Pa | −993.33 Pa |
| Previous model with host pressure | −1.19 Pa | −2.15 Pa |
| Fixed local permeability | −1.14 Pa | −2.07 Pa |
| Stress-dependent permeability | −1.11 Pa | −2.04 Pa |
| Ten times the stress sensitivity | −0.95 Pa | −1.81 Pa |
| Reference compression of 2 MPa | −4.98 Pa | −10.02 Pa |
| Undrained response to normal traction | −1.04 Pa | −1.90 Pa |
| Separate M2 fit by era and depth in other regions | −82.35 Pa | −122.08 Pa |

The paired no-ocean run gave +0.13 Pa for the four-tide change. The
ocean contribution in the simulation was therefore −2.17 Pa. The
balanced log score relative to the previous model changed by −0.00021
natural log units per event. The paired spatial range was −0.00067 to
+0.00029. Halving the time step changed the four-tide result by
0.00064 Pa. Doubling the number of diffusion modes changed it by
less than 0.000005 Pa.

## What happened at the eleven locations?

Deep M2 mean excess stress in Pa, first era → last era. The event
count includes both depths and all three eras. The [aggregate
results](../research/loading/hydraulics-results.json) include the
six counts, weights and three gaps for each cell and constituent.

| Center, latitude and longitude | Events | At event times | Simulation | Fit on other regions |
| --- | ---: | ---: | ---: | ---: |
| −56, −27 | 39 | +509 → +190 | +2.1 → +2.4 | +16.6 → +0.2 |
| −30, −178 | 12 | +21 → −931 | +2.2 → +4.0 | +25.8 → −0.3 |
| −24, −176 | 12 | +979 → +553 | +8.9 → +4.7 | +75.2 → −0.1 |
| −16, 167 | 15 | +812 → +203 | +5.3 → +8.9 | +39.8 → +0.9 |
| −12, 166 | 15 | −337 → −1144 | +4.0 → +10.2 | +33.4 → +1.0 |
| −7, 129 | 11 | +2400 → +717 | +29.9 → +29.7 | +215.6 → +3.2 |
| −6, 130 | 12 | +1261 → −877 | +22.8 → +18.9 | +163.3 → +1.5 |
| −6, 150 | 16 | +49 → −45 | +0.22 → +0.18 | +1.20 → +0.03 |
| 2, 127 | 36 | +16 → −1045 | +12.5 → +8.1 | +88.1 → +18.8 |
| 3, 128 | 24 | +568 → −58 | +3.15 → +3.20 | +25.9 → +5.6 |
| 6, 127 | 20 | +1601 → −24 | +24.9 → +22.6 | +176.2 → +56.4 |

At 30° S, 178° W the fit reproduced a deep sign change but placed the
late mean only 0.3 Pa below zero. It added a similarly small switch at
24° S, 176° W. The continuous simulation reproduced six of the eleven
deep declines and none of the six deep positive-to-negative switches.

The **M2 gap** crossed from positive to negative at four locations.
The simulation matched none and added one. The regional fit matched
one and added six. For the **four-tide gap** the counts were six actual
switches, none in the simulation, and four matches plus three extra in
the regional fit. These counts use unrounded values.

## How the pressure model works

**Host rock.** The [exporter](../research/loading/src/hydraulic_input.rs)
separates shear, two-plane normal tension, mean tension and pore pressure.
It keeps the previous bathymetry, layered elastic response and slab
correction. Recombining all 848 complex coefficients reproduces the prior
calculation to within 10⁻⁷ Pa. Host pressure is −0.5 times mean tension
plus the [surface and layer corrections](../research/loading/src/diffusion.rs).
Earlier earthquake pressure steps relax over 270 days.

For hydraulic diffusivity D in m²/s and period T in seconds, the
one-dimensional skin depth is δ = √(DT/π). The M2 value is 119 m in
the reference host at D = 1 and 377 m even at D = 10. Across D = 0.001,
0.01, 0.1, 1 and 10, deep boundary and interface corrections all vanished
at the solver's exp(−80) cutoff. The largest shallow correction reached
17.9 Pa at D = 10. Elastic stress still reaches depth and can change
pressure **locally**. See the [tidal poroelastic calculation of Crone
and Wilcock](https://doi.org/10.1029/2004GC000905) for the uniform column.

**Fault zone.** The [simulation](../research/loading/src/hydraulics.rs)
places the receiver midway between two walls at distance L = 1 m on
either side, both at the host pressure pₕ. The undrained local pressure
pᵤ is −0.8 times mean tension. We also test −1 times normal tension,
a limiting case motivated by [Beeler and colleagues, Appendix A](https://doi.org/10.1002/2017JB015052).
With v = p − pₕ, solve

    ∂v/∂t = D(t) ∂²v/∂x² + ∂(pᵤ − pₕ)/∂t     v(±L) = 0
    D = k/(η S)                                  p = pₕ + v(0)
    U = normal tension + p                       N = N₀ − U
    k = k₀ exp(U / σ*)                           C = shear + 0.6 U

Pressure is positive in compression and positive U unclamps the fault.
The changing effective compression N enters friction and creep. The
reference permeability k₀ = 3 × 10⁻¹⁷ m², viscosity η = 0.001 Pa s and
storage S = 3 × 10⁻¹⁰ Pa⁻¹ give D = 10⁻⁴ m²/s. The M2 skin depth is
then 1.19 m, close to the wall distance. We use σ* = 1 MPa. Permeability
and storage fall within ranges measured in [Chelungpu fault samples](https://doi.org/10.1029/2008GC002269).
The width, stress sensitivity, hydraulic constants and their application
to 70–150 km are assumptions. Even perfect phase measurements in this
model constrain the combination L²ηS/k rather than permeability alone.

Six cosine modes advance the pressure difference over each linear
forcing segment, using the permeability at the start. Their center
weights sum to one so the local pressure jumps by precisely the
undrained increment at each earthquake. The next steps relax it
toward the evolving host. The default hourly grid also includes every
earthquake step and comparison time. Pressure affects the existing
fault response without changing the elastic Green functions.

**Frequency response.** With fixed permeability and exp(iωt) convention,
the exact steady solution at the center is

    p = pᵤ + (pₕ − pᵤ) H         H = sech((1 + i)L/δ)

At k₀, H delays the M2 pressure difference by 1.29 hours and transmits
86.7% of its amplitude. For S2 the corresponding values are 1.28 hours
and 85.9%. At a half-cycle lag the fraction is 1/cosh(π), about 8.6%.
The total Coulomb stress also contains shear and direct normal traction.
Its median absolute deep M2 peak shift relative to the host model was
0.43 hours at k₀. This is a change of stress model at a fixed receiver,
distinct from a change in earthquake timing between eras.

Individual stress reversals remain possible. For 6 of 112 deep
receivers, some pair of sampled permeabilities put the M2 stress peaks
more than a quarter cycle apart under the 0.8 law. Under the normal
traction law the count rose to 21. Requiring both amplitudes to reach
100 Pa as a sensitivity check reduced the counts to 5 and 15. Near
cancellation, a small change can strongly affect the phase.

## Can M2 predict the other frequencies?

For the flexible check, we allowed seven permeabilities from 10⁻²⁰ to
10⁻¹⁴ m² by decades, three loading laws (0.2 and 0.8 times compression,
or the normal limit), and three effective compressions (2, 10, 50 MPa).
For each of six regions linked within 700 km we omitted the whole
region. Using 8–10 other cells, we selected one of 63 combinations for
each depth band and era by the M2 timing score alone. The short-period
rate approximation assigns probabilities proportional to exp(C/(0.01 N₀))
within each receiver's 127 times. We applied each choice unchanged to
the other constituents and scored the omitted region.

For early deep events all six fits chose 2 MPa and the weaker mean
compression law. For late deep events all chose the normal limit and
five chose 50 MPa. This largely suppresses the response. These endpoint
choices give little basis for estimating real stress histories. Even
choosing separately for every event to maximize the M2 gap decline
gives only −149 Pa in expectation on this grid. With one common choice
per depth and era the largest expected deep M2 rotation is 2.19 hours.
These bounds apply only to the specified grid and rate approximation.

| Held-region timing comparison | Balanced gain in nats | Regions improved | Central 95% after shifting years and refitting |
| --- | ---: | ---: | ---: |
| M2 vs uniform | +0.00402 | 5/6 | −0.00874 to +0.00642 |
| All four vs M2 alone | −0.00223 | 0/6 | −0.00477 to +0.00384 |
| All four vs host at the same compression | +0.00300 | 4/6 | −0.00564 to +0.00418 |
| All four vs host choosing its own compression on M2 | −0.00110 | 3/6 | −0.00500 to +0.00353 |

The score averages log probability differences equally across the six
depth and era groups within each cell before weighting cells. Higher
is better. Each of 1,999 shifted calendars moves all events in a UTC
year by the same fraction of that year across all four waves and refits
every fold. Every gain falls inside its shifted range. The four
constituents share the same events and this comparison can use later
years to explain earlier ones.

The fitted M2 gap change had a cell-level root mean square error of
1,283 Pa. Its improvement over the matched host was 37 Pa, with a
paired 95% range from an 83 Pa improvement to a 10 Pa loss. For the
four-tide gap the error was 1,618 Pa, with a 56 Pa improvement and a
range from a 122 Pa improvement to a 4 Pa loss. These ranges resample
the six regions 1,999 times with the fitted scores fixed.

## How much could sampling explain?

* **Varying the years.** Resampling whole calendar years within eras
  1,999 times rebuilds cell weights and leaves a median of only five
  complete cells. The central 95% range for the M2 gap change spans
  −1,566 to +420 Pa. All four individual gap ranges include zero. The
  [deep M2 change alone](m2.md) has a range of −1,520 to −258 Pa.
* **Keeping the receivers and years fixed.** We simulated 9,999 catalogs
  with one independent timing draw per receiver, using the same time for
  all four constituents. With tides, a deep M2 rotation at least as
  large as 5.40 hours had a simulated upper tail of 12.85%. For the
  distance between the early and late mean phase vectors (0.654, which
  reflects direction and concentration together) the tail was 0.18%.
  Removing tides gave 12.76% and 0.15%. These conditional draws omit
  clustering and changes in which years are represented. A large angle
  alone is easy to obtain when the expected vectors are short.

The [plan](../research/loading/hydraulics-plan.md) and
[checks added after inspection](../research/loading/hydraulics-checks.md)
distinguish the initial comparisons from the later diagnostics. These
results establish neither a cause nor a forecast. A stronger test
would constrain drainage independently, then predict phase **and**
amplitude at several frequencies in a fresh sample of repeating
earthquakes on matched mechanisms.

The [spring–neap follow-up](beats.md) reruns all sixteen combinations
of the four tides and separates changes in M2–S2 alignment from
changes in the deep M2 preference.

## Reproduction

Prepare the [state histories](state.md#reproduction) through
`state-simulation.json` and the [receiver coefficients](receivers.md#reproduction)
through `receivers.json`. Individual histories and harmonic coefficients
stay in the ignored cache. From the repository root run the following.

```sh
export PYTHONPATH="$PWD/.cache/loading/transfer/lib" CUTDE_USE_BACKEND=cpp
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- hydraulic-input > .cache/loading/hydraulic-input.json
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- hydraulics > .cache/loading/hydraulics-simulation.json
.cache/loading/py/bin/python scripts/loading_hydraulics.py > .cache/loading/hydraulics-replay.json
diff -u research/loading/hydraulics-results.json .cache/loading/hydraulics-replay.json
python3 scripts/loading_hydraulics_plot.py > .cache/loading/hydraulics-replay.svg
diff -u docs/hydraulics.svg .cache/loading/hydraulics-replay.svg
.cache/loading/py/bin/python -m unittest scripts.test_loading_hydraulics
(cd research/loading && cargo fmt --check)
cargo test --release --locked --manifest-path research/loading/Cargo.toml
cargo clippy --release --locked --manifest-path research/loading/Cargo.toml --all-targets -- -D warnings
```

The [scorer](../scripts/loading_hydraulics.py) checks the input hashes,
ordering, previous friction result, constituent tracks and cell means.
The [figure generator](../scripts/loading_hydraulics_plot.py) uses only
the published aggregates. Small numerical differences can occur across
platforms.
