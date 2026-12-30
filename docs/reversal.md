# Does ocean loading reverse at depth?

**The negative timing signal did not repeat.** The [earlier ocean study](ocean-loading.md)
found that earthquakes deeper than 70 km and down to 150 km occurred at
times when the modeled tide tended to oppose slip. It left that depth
range out of 2000–2013. In those 14 years, the same calculation gave
**+18.5 Pa** in 443 earthquakes, with a 95% interval from −76.7 to +118.0 Pa
and a two-sided shift p of 0.6815. This wide interval still permits
a negative effect.

We also found no systematic reversal of the modeled stress as it
propagated downward. The strongest clue came from changing only depth.
In the years with a negative signal, most of the negative mean remained
when we moved the same faults to a depth of 15 km in the model.

This is a retrospective comparison of **modeled** stresses. It uses
[Global CMT](https://www.globalcmt.org/CMTfiles.html) locations, times
and mechanisms estimated after rupture. We have no direct observations
of the stress or pore pressure on these faults. The analysis cannot
establish triggering, identify the active fault plane or forecast events.

## The depth experiment

Take each deep earthquake's horizontal position, mechanism, local rock
column and actual time plus 126 comparison times. Compute its ocean
stress twice. First use the estimated distance below the local surface,
then hold everything else fixed and put the same receiver 15 km below
that surface. Both calculations include layers and fluid diffusion.
The quantity compared is the signed Coulomb stress at the event time
minus its mean across all 127 times. Positive favors the observed slip
direction. The mean uses equal weights for earthquakes.

| Deep events | Count | At actual depth | At 15 km | Actual minus 15 km | 95% paired interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1977–1999 and 2014–2025 | 1,126 | −60.4 Pa | −51.3 Pa | −9.1 Pa | −32.9 to +15.0 Pa |
| 2000–2013 | 443 | +21.7 Pa | +18.2 Pa | +3.5 Pa | −54.5 to +58.8 Pa |

A second check uses **all matched times**, independently of which one
is the event. If tides systematically switched from favoring slip to
opposing it at depth, we would expect a negative correlation between
the two stresses at most sites and overall. Instead, in the first row
the pooled correlation was **+0.887** and 229 of 1,100 loaded sites
(20.8%) had negative correlations. In the second it was **+0.900** and
78 of 432 (18.1%) were negative. The correlations subtract each site's
time average first. Flat sites stay in the means but have no defined
correlation.

A local change in sign is physically possible. In a homogeneous half-space
under one sinusoidal pressure wave, the horizontal stress along the wave
changes sign at depth 1/k, where k is the horizontal wavenumber. The
vertical stress retains its sign. The stress resolved on a fault depends
on orientation and on how the different wavelengths combine. Even with
uniform rock, 213 of 1,100 and 74 of 432 sites had negative correlations.
The added physics did little to change the overall pattern.

## Which part of the model matters?

The table compares the same deep receivers at each step. The original
model already had an instantaneous pressure response to local compression.
The final step adds the movement of fluid in response to pressure gradients.

| Calculation | 1977–1999 and 2014–2025 | 2000–2013 |
| --- | ---: | ---: |
| Original, depth relative to sea level | −60.72 Pa | +18.47 Pa |
| Local surface elevation, original elastic kernel | −60.60 Pa | +18.53 Pa |
| Same rock and depth, spectral calculation | −60.58 Pa | +18.51 Pa |
| Local sediment, crust and mantle layers | −60.37 Pa | +21.66 Pa |
| Layers and diffusion, D = 1 m²/s | −60.37 Pa | +21.66 Pa |
| **Change from original** | **+0.36 Pa** | **+3.20 Pa** |

The corresponding paired 95% intervals for the changes were −1.09 to
+1.76 Pa and −0.37 to +6.43 Pa. Changing layers altered individual
deep stress estimates by about 27 Pa RMS in each sample. Its effect
on the mean was much smaller.

**The largest contribution was normal stress on the two possible
fault planes.** For the same 1,126 events that produced the original
negative signal, the mean shear contribution was −15.9 Pa and the
friction-weighted normal contribution was −87.4 Pa. Induced pore pressure
offset +42.9 Pa. In 2000–2013 the corresponding values were −4.1,
+59.3 and −33.5 Pa. The normal contribution changed sign between
periods. We cannot distinguish differences in the sampled faults and
tidal phases from chance using these results.

All 1,569 deep receivers lay below the modeled base of the crust, at
mean distances of 108.8 and 109.4 km below the surface in the two
samples. CRUST1.0 treats this region as a homogeneous upper mantle.
A dipping slab, a fluid conduit, lateral changes across a trench and
local stresses from mineral reactions are all outside this model.

The [next comparison](slab-loading.md) adds Slab2 geometry, stiffness
contrasts and a background stress direction. It also asks whether the
contrast persists where shallow and deep earthquakes share the same
geographic distribution.

## Depth groups and timing

The full model uses 12,985 earthquakes in three bands assigned by catalog
centroid depth. All retained positive thickness below the local surface.
The 95% intervals below resample years. Only the original model's
2000–2013 deep comparison was the planned repeat test.

| Depth | 1977–1999 and 2014–2025 | Mean and 95% interval (Pa) | 2000–2013 | Mean and 95% interval (Pa) |
| --- | ---: | ---: | ---: | ---: |
| ≤40 km | 6,696 | +16.1 (−11.7 to +44.1) | 2,964 | +44.8 (+3.1 to +83.5) |
| >40 to 70 km | 1,256 | +33.8 (−38.0 to +107.7) | 500 | −39.3 (−116.0 to +49.4) |
| >70 to 150 km | 1,126 | −60.4 (−110.0 to −12.1) | 443 | +21.7 (−72.5 to +118.7) |
| Deep minus shallow | | −76.5 (−132.7 to −23.8) | | −23.2 (−136.4 to +87.2) |

The deep-minus-shallow contrast compares different earthquake populations.
The 15 km experiment instead pairs each deep earthquake with itself.
These questions can have different answers even in a perfectly elastic
Earth.

## How the calculation works

The [plan](../research/loading/reversal-plan.md) was recorded before
computing the depth comparison. We reused the [matched ocean timing
test](ocean-loading.md#measurement-and-inference), including Mw ≥ 5.5,
the seven-day, 200 km exclusion for nearby sequences, a 500 km loading
disk, friction μ = 0.6 and an equally weighted average over the two
nodal planes. The [NASA GOT5.5 atlas](https://earth.gsfc.nasa.gov/geo/data/ocean-tide-models)
(Ray, 2024) supplies M2, S2, K1 and O1. For each matched time in a UTC
year, all sites shift by the same fraction of that year. The test uses
9,999 year shifts and 9,999 separate whole-year bootstrap draws. For
differences use the same years with identical multiplicities in both
terms. The repeat required a negative mean, p < 0.05 and an interval
entirely below zero. All other comparisons are descriptive.

### Seafloor depth

Interpolate signed [NOAA ETOPO 2022 elevation](https://doi.org/10.25921/fd45-gt74)
from the [OceanWatch 60 arc-second grid](https://oceanwatch.pifsc.noaa.gov/erddap/info/ETOPO_2022_v1_60s/index.html)
sampled every five arcminutes. A centroid at 20 km below sea level
beneath 5 km of water is 15 km below the seafloor. On land, positive
elevation adds to depth. Use this local surface as a horizontal datum
for both the load and the rock column. The calculation ignores slopes
and relief elsewhere in the disk. The grid may miss narrow trenches
and includes ice surface elevation. No display raster is read.

### Layered elasticity

[CRUST1.0](https://igppweb.ucsd.edu/~gabi/crust1.html) (Laske, Masters,
Ma and Pasyanos, 2013) gives a local one-degree column, with up to three
sediment and three crystalline layers over a mantle half-space. Use
solid thicknesses only and reference the top of the stack to ETOPO.
For density ρ, compressional speed Vp and shear speed Vs use
G = ρ Vs² and ν = (Vp² − 2Vs²) / [2(Vp² − Vs²)]. These isotropic
elastic parameters from seismic velocities approximate the response at
tidal periods. Each column is horizontally uniform across the local disk.

For a unit pressure proportional to exp(i k x), take x along the wave
and z down. Write the [Airy stress function](https://solidmechanics.org/Text/Chapter5_2/Chapter5_2.htm)
as φ(kz)/k². In each layer, φ is the sum of linear polynomials times
exp(±kz). Refer each exponential to the boundary from which it decays.
With tension positive, the stresses are

- σzz = −φ and σxz = −iφ′
- σxx = φ″ and σyy = ν(φ″ − φ).

Set φ = 1 and φ′ = 0 at the surface. Match both tractions and both
displacements across every bonded interface. Keep only decaying terms
in the mantle. The [solver](../research/loading/src/layers.rs) works
up from the mantle to obtain surface compliance and then propagates
the known tractions down. For uniform rock the solution reduces to
φ = (1 + kz) exp(−kz).

The [load integration](../research/loading/src/hankel.rs) uses the
angular mean, first and second angular harmonics of pressure on rings.
Bessel functions J₀, J₁ and J₂ integrate these contributions over wave
directions. Rotate the tensor to up, south and east, then resolve shear
and normal stress on the catalog mechanism. Preserve the phase of each
constituent through all calculations.

### Fluid diffusion

Use the same instantaneous undrained estimate pᵤ = −B tr(σ)/3 with
Skempton coefficient B = 0.5. Under exp(iωt), solve the one-way
pressure equation (iω − D∇²)p = iω pᵤ. The stress trace is harmonic
inside each homogeneous elastic layer, so pᵤ is a particular solution.
Add decaying terms with q = √(k² + iω/D), taking the positive real
part. Impose the water pressure at the surface, zero on dry ground,
and continuity of pressure and flux at the interfaces. The
[implementation](../research/loading/src/diffusion.rs) uses image terms
to keep the surface value fixed. Pressure enters once through
τ + μ(σₙ + p). It does not feed back into the elastic calculation.

We assumed constant hydraulic conductivity and used D = 0.1, 1 and
10 m²/s as illustrative scenarios. See [Crone and Wilcock (2005)](https://doi.org/10.1029/2004GC000905)
for tidal pressure diffusion and [a field study of fault hydraulics](https://doi.org/10.1029/2021GL093986)
for how local properties can be estimated. No measurements constrain
D for these earthquakes.

For horizontal wavenumber zero the e-folding depth is √(DT/π) at period
T. Nonzero wavenumbers shorten it. For the four constituents and three
diffusivities these depths span 37 to 544 m. Direct propagation over
70 km therefore attenuates the boundary amplitude by at least a factor
of 10⁵⁵. The code omits exponentials smaller than exp(−80).
Diffusion can still matter close to a rock interface. At ≤40 km,
D = 1 changed stress by 3.16 Pa RMS in the first sample. In the deep
band all three scenarios agreed with the undrained calculation at
machine precision. Local deformation still changed pore pressure there.

### Numerical checks

- The Rust tests compare a layered column with an independent dense
  solution at 2, 15 and 100 km. They check traction continuity, the
  identical-layer limit and pressure and flux continuity. Disk, dipole
  and quadrupole loads compare the spectral tensor with the real-space
  Boussinesq kernel.
- Use 64 azimuths and composite four-point Gaussian quadrature with
  320 radial and 640 wavenumber nodes. The maximum k is 1.28 rad/km.
  Omit modes with kz > 25. On every fortieth site in each band, starting
  with the first, double all three counts and extend k to 1.6 rad/km.
  Across 242 shallow, 44 intermediate and 40 deep sites the centered
  RMS difference was 0.087%, 0.038% and 0.083% respectively. These are
  sample averages. The smallest solid depth was 1.31 km, where short
  wavelengths and local topography are particularly uncertain.
- The uniform spectral calculation and the original real-space
  calculation at the same corrected depths differed by 0.96 Pa RMS in
  the first deep sample, compared with 919 Pa RMS of modeled stress.
  Agreement checks the numerics. It cannot validate the rock model.

## Reproduction

From the repository root with the [ocean study inputs](ocean-loading.md#reproduce)
prepared. Only the catalog and ocean atlas are needed from that setup.
The additional [bathymetry](../research/loading/bathy.json) and
[crust](../research/loading/crust.json) preparation uses standard Python.
The runner checks all grid and catalog digests and replays the previously
reported means and amplitudes before printing [aggregate results](../research/loading/reversal.json).

```sh
python3 scripts/loading_bathy.py
python3 scripts/loading_crust.py
python3 scripts/loading_bathy.py --verify
python3 scripts/loading_crust.py --verify
cargo test --release --locked --manifest-path research/loading/Cargo.toml
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- reversal > .cache/loading/reversal.json
diff -u research/loading/reversal.json .cache/loading/reversal.json
python3 -m unittest discover -s scripts
```

The output uses `pooled` for 1977–1999 plus 2014–2025 and `repeat` for
2000–2013. `D1` denotes the layered model with D = 1 m²/s. Suffix
`_15` holds the same receiver at 15 km within rock. Small floating-point
differences are possible across platforms.
