# Can an evolving fault response explain the reversal?

**The model missed both the sign of the first transition and the size
of the change.** With rate-and-state friction, contact healing,
evolving pore pressure and aseismic creep, the deep minus shallow
ocean timing gap fell **2.15 Pa** from the first era to the last.
At the catalog earthquake times it fell **993 Pa**. Six of the eleven
locations went from positive to negative. The full model reproduced
none of those six switches.

We retained all 212 earthquakes and the weights from the
[historical deformation study](transfer.md). The fault parameters are
assumptions. No parameter was fitted to these events. This is an
exploratory comparison of an already inspected pattern, with substantial
uncertainty from the small number of earthquakes in some groups.
The earlier GPS campaigns and seafloor gauges do not resolve local slip
speed, contact age or pore pressure at these depths. We therefore use a
common reference creep speed and vary the historical stress inputs by
location. We did not turn the measured surface rates into fault speeds.

## When the sign changed

For each earthquake we calculate ocean-induced Coulomb stress on its
reported mechanism and subtract the average over 127 comparison times
in the same UTC year, including the actual time. Positive values favor
slip relative to those times. The **gap** subtracts the shallow group's
mean excess (over 0 to 40 km) from the deep group's mean excess (over
70 to 150 km). Each cell receives the same weight in every column.

| Era | Events | Shallow at catalog times | Deep at catalog times | Gap at catalog times | Full model gap |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1986–99 | 71 | −134 Pa | +508 Pa | **+642 Pa** | +2.25 Pa |
| 2000–13 | 69 | +274 Pa | −164 Pa | **−438 Pa** | +5.77 Pa |
| 2014–25 | 72 | −102 Pa | −454 Pa | **−352 Pa** | +0.10 Pa |

The historical gap fell 1,079 Pa and then recovered 86 Pa. The model
estimated a rise of 3.52 Pa followed by a fall of 5.67 Pa. The values
at catalog times are computed from tides and earthquake mechanisms.
Direct measurements of stress at these depths are unavailable here.

![Changes in the ocean timing gap for all eleven cells. The model stays near zero while the catalog-time changes vary by thousands of pascals.](state.svg)

## Why changing the fault state had so little effect

The distinction is between **changing the overall rate of earthquakes**
and **changing which part of a tide they favor**. We condition on an
earthquake occurring at a particular receiver in a particular year.
Multiplying all its candidate rates by the same number has no effect
on the relative weights. A fault can be recovering from a nearby
earthquake and still respond almost identically to each daily tide.

Three results help explain the mismatch.

1. **The daily load is small relative to the friction scale.** The root
   mean square ocean stress in the six groups was 1.16–1.39 kPa. The
   central friction scale was 100 kPa. For a rapid, small oscillation
   with centered stress C and instantaneous rate proportional to
   exp(C/S), the expected excess is approximately Var(C)/S. The
   approximation gives a change of −2.30 Pa. The exact instantaneous
   response gives −2.31 Pa. The full simulation gives −2.15 Pa.
2. **The simulated background changed much more slowly than a tide.**
   The reference contact renewal time is 36.5 days and the reference
   seismicity relaxation time is two years. At the start of the target
   year, the middle 90% of the modeled no-ocean creep stress anomalies
   ranged from −33.9 to +46.3 kPa. Residual pressure pulses ranged from
   −0.97 to +0.75 kPa. A large stress anomaly can persist throughout
   multiple tidal cycles.
3. **Both depth bands favored positive tidal stress in the model.**
   The expected shallow and deep excesses were only 14–19 Pa. The
   added ocean contribution was nonnegative at all 212 receivers.
   A difference between two positive means can still change sign.
   But the observed deep mean moved from +508 to −454 Pa. A larger
   positive sensitivity by itself has difficulty explaining that pattern.
   Individual observed outcomes can be negative even under a positive
   expected response.

We reran the full calculation without ocean forcing, retaining the same
earthquake steps, healing, pressure and creep. Slow changes alone gave
+0.13 Pa of apparent change on the timing statistic. Subtracting this
leaves **−2.28 Pa** attributable to the tide in the model. Its gap was
+2.23, +5.79 and −0.05 Pa. The tiny final sign change occurs one era
late and does not reproduce the observed magnitude.

## Removing or changing a process

All rows keep the same events and ocean stress calculation. The first
column of numbers is the first-to-last change in the estimated gap.
The final column subtracts each scenario's matched no-ocean run.
Turning off earthquake-induced pressure pulses leaves the existing
ocean-induced pore response in place.

| Scenario | Full timing change | Added ocean contribution |
| --- | ---: | ---: |
| All processes | −2.152 Pa | −2.281 Pa |
| Omit earlier earthquake steps | −2.307 Pa | −2.307 Pa |
| Disconnect creep feedback | −2.207 Pa | −2.281 Pa |
| Remove contact aging from friction | −2.168 Pa | −2.281 Pa |
| Remove earthquake pressure pulses | −2.146 Pa | −2.281 Pa |
| Drain pressure in 30 days | −2.150 Pa | −2.281 Pa |
| Renew contacts over 10 micrometers | −2.155 Pa | −2.281 Pa |
| Creep loads a neighbor instead of unloading locally | −2.257 Pa | −2.282 Pa |
| Initial effective compression of 2 MPa | −10.457 Pa | −10.852 Pa |
| Initial effective compression of 50 MPa | −0.447 Pa | −0.460 Pa |

Changing effective compression only in one depth band changes the
**sign of the gap** more readily than its evolution. Assigning 50 MPa
to the deep group and 10 MPa to the shallow group gives negative gaps
in all three eras. Swapping those assumptions gives positive gaps in
all three. Neither reproduces the reversal.

As an extreme check, we applied an instantaneous friction scale of
2 kPa, motivated by [observations at a shallow volcanic ridge](https://doi.org/10.1038/s41467-019-10605-2).
It gives gaps of +116, +270 and +18 Pa and lowers the mean log score
by 0.151 nats per event relative to uniform weights. Conditions at
that ridge cannot establish an appropriate scale for these cells.

## How well did the timing weights work?

The full model's weighted root mean square error for changes across
cells was **1,683 Pa**. Uniform timing gave 1,684 Pa. The difference
was −1.41 Pa with a 95% paired spatial range of −4.43 to +3.61 Pa.
The full model was 0.09 Pa worse than the instantaneous response
(−0.13 to +0.33 Pa). We resampled the six geographic groups of the
[previous comparison](transfer.md) together, 1,999 times.

We also scored the probability assigned to the actual time among the
127 choices. A positive log score difference favors the full model.
The event average was −0.00038 nats against uniform timing and +0.00056
against the no-ocean simulation. Balancing cells and depth-by-era
groups gave −0.00019 against no ocean, with a spatial range of
−0.00079 to +0.00099. There is no clear timing gain.

Drawing a time independently for each receiver under the full model
9,999 times produced a central 95% range from −909 to +881 Pa for the
overall change. The fraction at least as far from the model expectation
as observed was 0.0292. The uniform model gave 0.0281. These calculations
condition on the chosen cells, years, event counts and mechanisms.
They omit dependence between events and earlier selection. Resampling
whole years within each era gives a much wider range for the unexplained
change, **−2,325 to +414 Pa**, with a median of only five cells retaining
all six groups. The historical pattern itself remains uncertain.

## What the model simulates

We use two distinct systems. A stable creeping element releases elastic
stress as it slips. A population of nearby earthquake sources responds
to that stress. The model keeps the contact age of the creeping element
separate from the state of the earthquake population.

**Inputs.** We replayed 25,853 source–receiver links from the
[prior static stress calculation](transfer.md#how-the-estimates-were-constructed).
Each target has its own ten full calendar years of prior Global CMT
earthquakes, using the same distance rules and omissions. We checked all
66 depth-by-era cell means. No earthquake steps from the target year
enter any of its candidate histories. That keeps the target and any
later aftershocks out of their own comparison. It also omits genuine
loading by earthquakes earlier in that year.

**Ocean and pressure.** The [original elastic model](slab-loading.md)
supplies four complex waves (M2, S2, K1 and O1) for shear and effective
unclamping in Pa. We include the ocean pore response once, with the same
layered solution, bathymetry, slab correction and diffusivity as before.
For earlier earthquake stress steps, compression raises excess pore
pressure. With tension positive the additional pressure jumps by
−B tr(Δσ)/3 and then decays exponentially. We use B = 0.5 and 270 days
as one scenario. [Postseismic measurements at Landers](https://doi.org/10.1126/science.273.5279.1202)
motivate checking this timescale. They do not measure drainage here.

Let T be the summed shear perturbation, U the normal tension perturbation
plus excess pressure, N = N₀ − U the effective compression and
C = T + 0.6 U the Coulomb perturbation. The normal component is averaged
over the two catalog planes. All simulated compressions remained positive.

**Creep and contact healing.** The [implementation](../research/loading/src/friction.rs)
uses the [rate-and-state aging law](https://doi.org/10.1029/2024JB029393).
At reference speed V₀ = 10 mm/yr and contact renewal distance D = 1 mm,
define normalized age h = θV₀/D and the spring stress anomaly
z = K(slip − V₀t). A larger age increases friction, and slip renews
the contacts. Healing enters once through h.

```text
V / V₀ = exp((C − z)/(a N) − (b/a) log h)
dh/dt  = (V₀ − V h)/D
dz/dt  = K (V − V₀)
```

The central choices are N₀ = 10 MPa, a = 0.01, b = 0.003 and
K = 5 MPa/m. Thus a exceeds b and steady sliding is velocity
strengthening. Contact age grows during a hold. The state coefficient
corresponds to about 0.0069 change in friction per decade of hold
time in the long-hold limit. [Laboratory gouge experiments](https://doi.org/10.1029/2023GL104984)
show that healing varies with composition. These parameters do not
identify a unique fault or a measured point in its cycle.

**Earthquake production.** We use a small-normal-change approximation
to the [Dieterich seismicity law](https://epsci.ucr.edu/sites/default/files/2019-04/dieterich1994.pdf#page=4).
Let L = KV₀ = 50 kPa/yr and x = γL. Relative rate is 1/x. For local
unloading the population experiences cumulative stress Lt + C − z.

```text
dx/dt = (L − x (L + dC/dt − dz/dt)) / (a N)
```

We hold the normal-stress sensitivity at 0.6 and use mean compression
over each increment. An instantaneous jump multiplies x by
exp(−ΔC/(a N)). This approximates the more general
[variable-normal-stress response](https://doi.org/10.1029/2018JB015656).
We set the feedback term to zero for disconnected creep or reverse
its sign for loading a neighbor. Geometry and stress connectivity
between creeping and earthquake-producing patches are unknown.

**Time integration.** The [driver](../research/loading/src/state.rs)
starts from h = x = 1 with zero excess pressure and stress anomaly
at the beginning of the prior decade. The 50 MPa case has a reference
relaxation time of ten years, so initialization may still matter.
We apply the starting tide, step chronologically at hourly resolution
and insert exact source times and all 127 comparison times into the
grid. We use the analytic constant-age spring response with a midpoint
correction, the aging solution at mean speed and the linear-ramp
solution for x. Intervals with rapid creep are subdivided. The
comparison times are too far apart to integrate a semidiurnal tide
on their own.

The reconstructed ocean stress agreed with all 26,924 previously
centered values within 2 × 10⁻¹² Pa. A half-hour rerun changed the
estimated overall change by about 0.000001 Pa. This checks integration
accuracy for the stated model. It does not validate the physics.

**Timing weights.** Normalize the relative rates at the 127 times for
each receiver to sum to one. Multiply the original centered ocean
stresses by these probabilities and sum. Compare with rates simulated
with no tide, evaluated against the same centered ocean stresses.
Use the original within-cell counts and weights for every comparison.
We use natural logarithms for scoring.

A stable creeping element and a population response cannot capture
all stages of individual rupture nucleation. [Experiments on periodic forcing](https://pubs.usgs.gov/publication/70025174)
also suggest limits to inferring triggering from small, rapid loads.
Applying the same shallow friction model to 70–150 km depth is especially
uncertain. [Experiments on dehydration-driven stress transfer](https://doi.org/10.1038/ncomms15247)
illustrate a different possible mechanism at intermediate depths.
The results provide no forecast or measurement of fault readiness.

The [slab follow-up](petrology.md) tests mineral dehydration, thermal
runaway and temperature-dependent creep on these same receivers.

## Reproduction

The [analysis plan](../research/loading/state-plan.md) records the
scenarios and the [results](../research/loading/state-results.json)
include every cell, process comparison, log score and numerical check.
The new code uses the isolated loading workspace. It changes no live
model, catalog, fitted geometry or frozen experiment.

Prepare the [transfer study environment](transfer.md#reproduction)
and the [cycle input](loading-cycle.md#reproduction) first. The scripts
reuse the earlier comparison panel, which imports the finite-source
library. The new pressure histories themselves use the primary
point-source calculation. From the repository root, run the following
with the cached inputs.

```sh
export PYTHONPATH="$PWD/.cache/loading/transfer/lib" CUTDE_USE_BACKEND=cpp
.cache/loading/py/bin/python scripts/loading_state_input.py > .cache/loading/state-input.json
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- fault-state > .cache/loading/state-simulation.json
.cache/loading/py/bin/python scripts/loading_state.py > .cache/loading/state-replay.json
diff -u research/loading/state-results.json .cache/loading/state-replay.json
python3 scripts/loading_state_plot.py > .cache/loading/state-plot.svg
diff -u docs/state.svg .cache/loading/state-plot.svg
.cache/loading/py/bin/python -m unittest scripts.test_loading_state_input scripts.test_loading_state
(cd research/loading && cargo fmt --check)
cargo test --release --locked --manifest-path research/loading/Cargo.toml
cargo clippy --release --locked --manifest-path research/loading/Cargo.toml --all-targets -- -D warnings
```

The [input script](../scripts/loading_state_input.py) and
[scoring script](../scripts/loading_state.py) verify the target sample
and replay. Raw stress and rate histories remain in the ignored cache.
Small numerical differences are possible across platforms.
