# Do earthquakes line up with changes in stress?

**We found no clear alignment in the five comparisons below.** Earth
[rings after large earthquakes](https://www.seismology.harvard.edu/research/normal_modes_source.html).
Changes in the [weight of air](https://massloading.sciencecloud.nasa.gov/massloading/atm/)
also deform the crust. We asked whether earthquakes tend to occur at times
when the modeled stress would help a fault slip.

This exploratory study uses the direction of slip estimated **after** each
earthquake. It cannot issue forecasts. It leaves the website, the registered
tests and the [previous sky study](sky.md) alone.

A [second experiment](coupled.md) combines the tides with the weight of
the ocean and atmosphere, thermal expansion of rock and a modeled change
in pore pressure. It also tests whether ringing aligns with the combined
stress. The five comparisons here retain their original definitions.

## Warming and pressure

A rise of 10 hPa adds 1 kPa of downward pressure, the weight of roughly
102 kg per square meter. A temperature rise alone does not specify the
weight of the air column. Across the land grid in 2000–2013 we counted
**9,005,204** instances of a warmer day than the day before at the same
point. Surface pressure rose **38.1%** of the time, fell **59.4%** and
stayed the same to the recorded precision **2.4%**. We weighted these
percentages by cell area and used all land, independently of earthquakes.
They describe how the two fields moved together, without assigning a cause.

These are daily [NCEP/NCAR Reanalysis 1](https://psl.noaa.gov/data/gridded/data.ncep.reanalysis.html)
estimates from NOAA PSL, Boulder, Colorado, USA (Kalnay et al., 1996).
The temperature is near the ground at the 0.995 sigma level. Pressure is at
terrain height. We read both from the same 2.5° grid, with bilinear
interpolation at the centroid and longitude wrapped around the globe.

## What we found

The [results](../research/loading/results.json) compare the value at the
event with its average over matched times or phases. Positive shear favors
the observed direction of slip. A positive temperature result means more
warming than usual. The ranges resample whole months or groups of large
earthquakes. Every 95% range includes zero.

| Comparison | Events | Mean difference | 95% range | Two-sided shift p |
| --- | ---: | ---: | ---: | ---: |
| Moon and Sun, shear | 2,964 | −8.28 Pa | −19.52 to +3.22 Pa | 0.1568 |
| Air pressure, change in shear | 298 | −1.65 Pa | −9.25 to +5.29 Pa | 0.6916 |
| Temperature change after pressure adjustment | 298 | +0.015 °C | −0.173 to +0.215 °C | 0.8705 |
| Breathing, 20.46 minutes | 197 | +0.0455 | −0.0195 to +0.1309 | 0.4607 |
| Quadrupole, about 54 minutes | 197 | −0.0126 | −0.0393 to +0.0061 | 0.7051 |

The last two rows use separate relative scales. Their amplitudes cannot be
compared to each other or to the stresses in pascals. We modeled ringing
from 56 large earthquakes. The 197 distant events that followed fell
in 46 groups of source windows. The weather comparison
has only 298 events across 141 months. Small effects or effects confined
to particular places could easily escape these tests.

**How much do the planets pull on a fault?** The modeled shear varied
by 283 Pa from the Moon, 129 Pa from the Sun and 0.00356 Pa from the
seven other planets together, measured as root mean square deviations
from each site's daily mean across the matched hours. On that measure
the combined planetary tide was about 1/79,000 of the lunar tide.
The planetary timing check gave p = 0.143. For air pressure the corresponding
spread of the day-to-day shear change over land was 72 Pa.

**Sensitivity.** Including nearby sequences raised the counts to 4,009,
355 and 240. Keeping only freely estimated receiver depths reduced them
to 1,463, 154 and 121. Neither change yielded a clear alignment. No
eligible receiver had a centroid at exactly 10 km, so removing those
depths changed nothing. Omitting the largest source, the 2011 Tohoku
earthquake, reduced the two ringing differences to +0.0202 and −0.0024.
Other sources still covered the same 197 receivers.

## Comparisons chosen before scoring

Use the 2000–2013 development years only, with 1999 for earlier activity and
weather. Take Global CMT centroids of Mw ≥ 5.5 down to 40 km. For the main
comparison skip events preceded within seven days and 200 km by another
Mw ≥ 5.5, at any depth. Repeat with those events back in and separately
without centroids at exactly 10 km. Global CMT also flags fixed depths at
other values, so repeat with freely estimated receiver depths only. Use the
same mechanism at the actual time and all comparison times.

Five questions, with a two-sided check for each. Regard a comparison as
worth following up only if the shift p is below 0.01 (5% divided by five),
its 95% block bootstrap interval excludes zero and the sign holds in the
sensitivity checks.

1. Does the solid Earth tide from the Moon and Sun favor slip at the
   recorded time compared with other hours of the same UTC day?
2. Over land, does the change in air pressure favor slip?
3. Over land, is there a preference for warming or cooling after removing
   the local linear association with pressure changes? For both weather
   tests, compare the last two complete UTC days and shift the event day
   within its calendar month. Use a land mask value of at least 0.75.
4. Do distant earthquakes line up with the modeled peaks or troughs of
   shear in the radial breathing mode ₀S₀?
5. Do they do so for the quadrupole mode ₀S₂? For both, sum the
   damped contributions of earlier Mw ≥ 7.5 sources down to 70 km,
   2 hours to 7 days earlier and over 2,000 km away. Compare with rotations
   of the oscillation phase, preserving the decay and interference. Repeat
   after omitting the largest source.

Shift times together within each month worldwide. For ringing shift phases
together for all sources with overlapping seven-day windows and resample
those groups. Keep the Moon, Sun, other planets, raw pressure and raw
temperature as diagnostics. No search over frequencies, delays or regions.

## From forces to slip

The [Global CMT catalog](https://www.globalcmt.org/) supplies centroid
times, locations, moments and principal axes (Dziewonski et al., 1981,
[Ekström et al., 2012](https://doi.org/10.1016/j.pepi.2012.04.002)).
We use the [NDK conventions](https://www.ldeo.columbia.edu/~gcmt/projects/CMT/catalog/allorder.ndk_explained)
and compute Mw as (log₁₀ M₀ − 9.1) × 2/3 for scalar moment in N m.
The centroid describes the center of moment release. Its time can differ
from rupture onset.

Write T and P for the tension and compression axes. The projection
D = (TTᵀ − PPᵀ)/2 gives the signed shear D · σ, summing over both
indices of the stress tensor. It is the same for the two candidate fault
planes in the double-couple approximation. We retain the catalog's
rounded angles. Normal stress on a particular plane, friction and pore
pressure need further assumptions. No plane is chosen by its score.

- **Gravity.** The part of a body's gravity that stretches Earth varies
  as mass divided by distance cubed. We reuse the [sky ephemeris](../research/sky/src/ephem.rs)
  and [degree-two deformation](../research/sky/src/tide.rs) with h₂ = 0.6078
  and l₂ = 0.0847. We rotate the direction to each planet into Earth
  coordinates before summation. For horizontal strain ε, use plane stress
  σ = 2G [ε + I ν tr(ε)/(1 − ν)] with assumed shear modulus G = 30 GPa
  and Poisson ratio ν = 0.25. Radial traction vanishes.
- **Air.** Take yesterday's mean surface pressure less the previous day's.
  A pressure rise Δp gives the vertical stress change −Δp, with tension
  positive. We use only this local surface traction. The load can help
  one slip direction and hinder another. This simple projection omits
  bending from nearby loads, horizontal stresses and depth attenuation.
  The land cutoff reduces the influence of the ocean's pressure response.
- **Temperature.** Calculate the same daily difference for air temperature.
  Across all possible days in that site and month, regress that difference
  on the pressure difference with an intercept. Test the residual, giving
  every candidate day equal weight. The adjustment can use later days of
  the month. Air temperature tells us little directly about rock temperature
  at depth. Modeling [thermal expansion](https://doi.org/10.1002/2017JB014778)
  would also require information about ground heating, its spatial extent
  and material properties.

A major omission is ocean loading. It can change both the size and timing
of stress near subduction zones. [Cochran et al.](https://earthweb.ess.washington.edu/vidale/John_Vidale/Pubs_00-07_files/2004_cochran_science.pdf)
used ocean loads and both normal and shear stresses on shallow thrust faults.
Our global average cannot settle that narrower question.

## A ringing Earth

A large earthquake excites many standing waves. We approximate two in
[ringing.rs](../research/loading/src/ringing.rs). The frequencies and
damping come from published measurements. The phase and relative amplitude
at each receiver are modeled. We did not measure the motion there.

| Mode | Frequency in μHz | Quality factor Q | Time to decay to 1/e |
| --- | --- | ---: | ---: |
| [₀S₀, Rosat et al., Table 1](https://doi.org/10.1186/BF03353109) | 814.6566 | 5,506 | 24.9 days |
| [₀S₂, Deuss et al., Tables 1 and 3](https://doi.org/10.1029/2010GL046115) | 299.93, 304.63, 309.28, 313.86, 318.40 | 580 for all five | 6.9 days at 309.28 μHz |

The breathing mode expands and contracts the globe. The quadrupole
alternately lengthens and shortens it along different axes. Rotation and
other departures from a spherical Earth split that pattern into five
slightly different frequencies. Their interference changes over the week.

For a surface harmonic Y, use horizontal strain proportional to
Y I + b Hess(Y) on the unit sphere. The breathing mode has Y = 1 and
b = 0. For degree two, b = 0.030 / (1.329 √6) from the surface
eigenfunctions and normalization in [Majstorović, Tables 4.2–4.3](https://publication-theses.unistra.fr/public/theses_doctorat/2019/Majstorovic_Josipa_2019_ED413.pdf#page=104).
Set the radial strain to −1/3 of the horizontal trace and radial shear
to zero. Contract this strain with D at each end, giving a source factor
A and receiver factor B. For trace-free D this strain projection is
proportional to the shear stress projection in isotropic elasticity.

Treat the source as an instantaneous step in moment. The oscillating
part relative to the static offset is approximated by the real part of

```
−10^[1.5(Mw−8)] × conjugate(A) × B × (f₀/f)² × exp(−πft/Q) × exp(i2πft)
```

Here f is in Hz, f₀ is the central component and t is elapsed seconds
since the source centroid. Use exp(im longitude) and sum components
m = −2 through +2 with the real sine and cosine pairs split equally.
Sum all eligible sources before testing the phase. Each receiver counts
once. The two-hour delay allows waves to cross Earth. The seven-day
cut is a study window, well short of the breathing mode's decay time.

This approximation omits finite rupture duration, detailed structure at
depth, coupling between modes and other wave arrivals. It is sensitive to
phase errors. A response a quarter cycle away from the modeled maximum
could average to zero. The study does not test an overall rate increase
after large earthquakes.

## How we check alignment

- For the tides, keep the minute and second and cycle through 24 hours
  within the same UTC day. For weather, cycle through the days of the
  calendar month. For each mode, rotate the summed complex amplitude in
  24 equal phase steps. The observed value always occupies step zero.
- Subtract each event's mean across steps from its observed value, then
  average across events. The comparison baseline is uniform over the
  matched steps. It conditions on where the earthquake happened and
  which way the fault slipped. It gives no comparison to the live forecast.
- Draw 9,999 sets of random offsets with a fixed seed. All events in one
  month share an offset for weather or tides. For each mode the offset is
  common to a group of overlapping source windows. This keeps bursts
  together within blocks. The shift p is (1 + number of absolute shifted
  means at least as large as observed) / 10,000.
- Separately draw blocks with replacement 9,999 times. The 2.5th and
  97.5th percentiles of the event-weighted means give the reported ranges.
  Dependence across block boundaries, uneven catalog coverage and the
  masking of small earthquakes after large ones can still affect results.

## Reproduce it

From the repository root, with the same Rust toolchain and pinned Makoto
as the other studies. Only the weather preparation needs NetCDF and NumPy.
The [weather manifest](../research/loading/weather.json) and [source
ledger](../data/sources.json) fix the inputs. Only aggregate statistics
from Global CMT are redistributed.

```sh
sh scripts/setup-makoto.sh
python3 scripts/sources.py gcmt
python3.12 -m venv .cache/loading/py
.cache/loading/py/bin/python -m pip install numpy==2.2.6 netCDF4==1.7.2 cftime==1.6.4.post1
.cache/loading/py/bin/python scripts/loading_weather.py
python3 scripts/loading_weather.py --verify
cargo test --release --locked --manifest-path research/loading/Cargo.toml
cargo run --release --locked --manifest-path research/loading/Cargo.toml > .cache/loading/result.json
diff -u research/loading/results.json .cache/loading/result.json
```

The Rust runner verifies the derived weather grids and the catalog before
scoring. Small floating-point differences are possible across platforms.
