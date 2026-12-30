# Data

## Main catalog

The global [CSV snapshot](catalog.csv) contains 33,889 earthquakes of reported
magnitude 4.8 or greater from January 1, 2015 through December 31, 2025 UTC.
Credit goes to the U.S. Geological Survey and the seismic networks contributing
to the [ANSS Comprehensive Earthquake Catalog (ComCat)](https://doi.org/10.5066/F7MS3QZH).
See [USGS credits and reuse guidance](https://www.usgs.gov/information-policies-and-instructions/copyrights-and-credits).

The [manifest](catalog.meta.json) records the download date, queries, yearly
counts and SHA-256 digest. We request one year at a time from the
[FDSN event service](https://earthquake.usgs.gov/fdsnws/event/1/) to stay below
its 20,000-event limit. The service includes both endpoints, so we keep an
event at midnight on January 1 only in the year that begins then. We retain
aftershocks and both automatic and reviewed events. No locations are inferred
from place names.

The website's Forecast page asks the same service for earthquakes of M5 and above
since these tables end. It keeps time, place and magnitude in the browser and
discards depth. Nothing is stored or sent anywhere else.

The optional [daily learning experiment](../docs/learning.md) makes
separate USGS M4.8+ requests for completed days from 20 December 2026.
It checks the event count, discards depth and caches the small extension
in the browser under `seismic-atlas.learning.2026.v1`. Only event IDs,
origin times, epicenters, magnitudes and refresh metadata are retained.
The requests end before 2027. This cache never enters the live forecast.

## Reading the data

The UTF-8 CSV preserves seven [ComCat fields](https://earthquake.usgs.gov/data/comcat/data-eventterms.php),
sorted by origin time and then ID.

| Field | Meaning |
| --- | --- |
| `id` | ComCat event identifier at the time of retrieval |
| `time` | Origin time in UTC, to milliseconds |
| `latitude`, `longitude` | Decimal degrees, positive north and east |
| `depth` | Reported focal depth in kilometers, positive down |
| `mag` | Preferred magnitude, with several magnitude scales represented |
| `place` | Source label, sometimes containing commas or question marks |

For display only, [place-names.json](place-names.json) restores letters lost
in 172 distinct names. We matched 118 to intact names in other ComCat records
and 54 to the [GeoNames](https://www.geonames.org/export/) cities500 gazetteer
(CC BY, December 26, 2026), checking the country, distance and direction from
the named place to the epicenter. The CSV retains the original labels.

**Depth needs special care.** In this snapshot, 15,348 events have a depth of
exactly 10 km. USGS describes [fixed depths](https://earthquake.usgs.gov/data/comcat/data-eventterms.php#depth)
used when observations poorly constrain the source. A narrow band in a depth
plot can therefore reflect a location convention. Depth reference levels also
vary by network. The table omits uncertainty fields. Regional coverage,
magnitude scales and aftershock sequences can all influence a geometric fit.

## Verify or refresh

Run from the repository root with Python 3 and its standard library.

```sh
python3 scripts/catalog.py
python3 -m unittest discover -s scripts -p 'test_catalog.py'
```

Both commands work offline. To collect a new snapshot, run
`python3 scripts/catalog.py --refresh`. ComCat can revise past events. Review
the CSV and manifest changes, update snapshot counts here and rebuild the fit
before sharing. The importer rejects duplicate IDs, missing fields, malformed
timestamps and values outside the model's input bounds, including negative
depths. Investigate such failures before changing the selection.

## Everything else

[sources.json](sources.json) lists every other input with its URL, license,
citation, retrieval date and SHA-256. The raw files are large, so we commit
only the derived tables below. To rebuild them, run

```sh
python3 scripts/sources.py
python3 scripts/derive.py
python3 scripts/observability.py
python3 scripts/web.py
```

The first command downloads into the ignored `.cache/sources` folder and stops
if a file no longer matches its recorded digest. `--verify` checks cached files
offline.

| File | Contents | Source and terms |
| --- | --- | --- |
| [history.csv](history.csv) | 70,403 earthquakes of M4.8+, 1990–2014, same depth limits as the main catalog | USGS ComCat, public domain |
| [confirm-2026.csv](confirm-2026.csv) | 3,367 earthquakes of M4.8+, January 1 to December 21, 2026. Downloaded once, after the protocol was frozen. Never refresh it | USGS ComCat, public domain |
| [quality.csv](quality.csv) | Location errors, station counts and depth type for the main catalog | USGS ComCat, public domain |
| [stations.csv](stations.csv) | Broadband stations and years of operation | [EarthScope](https://service.iris.edu/fdsnws/station/1/), open metadata |
| [reference/slab2.csv](reference/slab2.csv) | Slab depth on a 0.2° grid | [Slab2](https://doi.org/10.5066/F7PV6JNV), public domain |
| [antarctica/catalog.csv](antarctica/catalog.csv) | 60,006 events south of 60° S, 2000–2020 | [Peña Castro et al.](https://doi.org/10.5281/zenodo.10710522), CC BY 4.0 |
| [antarctica/stations.csv](antarctica/stations.csv) | Antarctic stations and dates | EarthScope, open metadata |
| [antarctica/fields.json](antarctica/fields.json) | Bedrock elevation and mantle temperature on a polar grid | [ETOPO 2022](https://doi.org/10.25921/fd45-gt74), public domain, and [Li et al. (2025)](https://doi.org/10.5281/zenodo.11516434), CC BY 4.0 |

We also compared sheets with [Global CMT](https://www.globalcmt.org)
mechanisms. Its catalog is free for research with citation, so we publish the
derived statistics and leave the catalog out.

### Surface loads and Earth's free oscillations

The [timing study](../docs/loading.md) uses Global CMT centroid times,
locations, moments and principal axes from 1999–2013. Daily surface pressure,
air temperature at the 0.995 sigma level and a land mask come from
[NCEP/NCAR Reanalysis 1](https://psl.noaa.gov/data/gridded/data.ncep.reanalysis.html),
provided by NOAA PSL, Boulder, Colorado, USA. The [weather manifest](../research/loading/weather.json)
lists the grids, units, sources and digests. `scripts/loading_weather.py`
checks and converts those files in the ignored `.cache/loading/` directory.

The [combined stress study](../docs/coupled.md) also uses monthly mean
temperature in the upper 10 cm of soil and a second land mask from the
same reanalysis. [Ground data](../research/loading/ground.json) record
the annual cycle fitted by `scripts/loading_ground.py`. The
[ocean data](../research/loading/ocean.json) describe four ocean height
harmonics extracted by `scripts/loading_ocean.py` from
[GOT5.5](https://earth.gsfc.nasa.gov/geo/data/ocean-tide-models)
(R. D. Ray, NASA Goddard Space Flight Center, June 2024).
The archive excludes use for navigation and applications that risk life
or property. We publish only retrospective aggregate statistics. The
website uses none of these grids.

The [ocean timing follow-up](../docs/ocean-loading.md) reads the original
1976–2020 Global CMT archive and [60 standard monthly files](../research/loading/gcmt.json)
for 2021–2025, retrieved by `scripts/loading_gcmt.py`. No Quick CMTs
enter. Distance to the ocean uses Natural Earth’s public-domain 1:10m
[land](https://www.naturalearthdata.com/downloads/10m-physical-vectors/10m-land/)
and [minor island](https://www.naturalearthdata.com/downloads/10m-physical-vectors/10m-minor-islands/)
polygons. `scripts/loading_coast.py` fills inland waters and removes map
seams. The [coast manifest](../research/loading/coast.json) records
versions, limitations and file digests. All four source datasets and
derived grids remain in the ignored cache.

The [depth comparison](../docs/reversal.md) uses two more grids.
`scripts/loading_bathy.py` reads the original [NOAA ETOPO 2022](https://doi.org/10.25921/fd45-gt74)
heights sampled every five arcminutes. It verifies the same NOAA response
as the globe and retains its floating-point heights separately. See
[bathymetry provenance](../research/loading/bathy.json).
`scripts/loading_crust.py` derives solid thicknesses and elastic
properties from [CRUST1.0](https://igppweb.ucsd.edu/~gabi/crust1.html)
(Laske, Masters, Ma and Pasyanos, 2013). The [crust manifest](../research/loading/crust.json)
records the one-degree column format and checksums. Neither grid is
redistributed here. The tests use illustrative hydraulic diffusivities.
We have no measured pore pressures at the earthquake centroids.

The [slab and location comparison](../docs/slab-loading.md) reuses these
inputs and the [Slab2 table](reference/slab2.csv) above. Its local slab
normals come from the grid and its background orientations from Global
CMT mechanisms in other years. Slab thickness and stiffness contrast are
assumptions. This comparison does not enter any fitted catalog geometry.

The [tectonic history comparison](../docs/loading-cycle.md) uses the same
Global CMT sources. It derives a local regime and time since a similar
earthquake from the previous decade. The catalog does not identify repeat
ruptures of individual fault patches. Event records stay in the ignored
cache, with only [aggregate results](../research/loading/cycle-results.json)
in the repository.

The [geodetic comparison](../docs/geodesy.md) reuses those events. The
[station inventory](../research/loading/gps.json) records Nevada Geodetic
Laboratory sources, station credits and historical checksums. We save
[annual baseline rates](../research/loading/gps-baselines.json) and
[published coupling estimates](../research/loading/coupling.json).
Daily positions and the [slow-slip source tables](../scripts/loading_slow.py)
stay in the ignored cache. Missing slip histories remain unknown.

The [eleven-location follow-up](../docs/transfer.md) uses the pinned
Global CMT sources, [GPS campaigns](../research/loading/campaigns.json),
[offshore and earthquake displacement observations](../research/loading/seafloor.json)
and the [observed velocities compiled for GSRM 2.1](https://geodesy.unr.edu/GSRM/README).
The velocity file stays in the ignored cache. The
[derived results](../research/loading/transfer-results.json) separate
measured intervals from the constant-rate scenario and modeled stress.

The [fault-state experiment](../docs/state.md) reuses those eleven
locations, catalog sources and ocean harmonics. It simulates friction,
healing, creep and pressure with assumed parameters. Stress histories
and individual rates stay in the ignored cache. The
[comparison](../research/loading/state-results.json) contains only
summaries. The site and forecasts do not read these results.

The [slab temperature study](../docs/petrology.md) interpolates seven
regional sections from [P. E. van Keken and C. R. Wilson](https://doi.org/10.5281/zenodo.13234021)
under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The
[ledger](../research/loading/slab-temperature.json) gives the files,
checksums, section assignments and temperature correction. The
[results](../research/loading/petrology-results.json) and figure
summarize modeled conditions. Meshes stay in the ignored cache.

The [four-frequency pressure comparison](../docs/hydraulics.md) reuses
the same catalog, ocean harmonics and prior earthquake steps. Fault-zone
permeability and storage are assumed. The
[results](../research/loading/hydraulics-results.json) include cell means
and model checks. The individual stresses and rates stay in the ignored cache.

The [spring–neap analysis](../docs/beats.md) reruns the same fault
histories for all sixteen subsets of the four ocean constituents.
Only the [aggregate results](../research/loading/beats-results.json)
are published. The local stress phases come from the modeled loading
on each catalog mechanism.

The [larger comparison of opposing tides](../docs/opposition.md) uses
the same Global CMT archives through 2025 and the same eleven cells.
It lowers the target threshold to Mw 5.0, keeping the earlier Mw 5.5
screen for recent nearby events. Raw event and comparison times stay
in the ignored cache. The [aggregates](../research/loading/opposition-results.json)
report the smaller earthquakes separately.

The [stress rate and direction study](../docs/stress-rate.md) reuses
these 1986–2025 earthquakes. Rates come from changes in modeled ocean
loading, and shear directions use both possible fault planes from each
Global CMT mechanism. The [results](../research/loading/stress-rate-results.json)
contain group summaries and timing comparisons. The stress components
and their derivatives for individual events remain in the ignored cache.

The [magnitude study](../docs/magnitude.md) joins the same archived
Global CMT mechanisms to these stresses by centroid time, position,
depth and magnitude. The [results](../research/loading/magnitude-results.json)
give aggregate comparisons. The two candidate fault planes, individual
stress histories and pair identities stay out of the published output.

The [sequence study](../docs/clusters.md) uses the pinned 1976–2025
Global CMT archive for potential parents at all depths. A separate
comparison uses the 1990–2025 portion of USGS ComCat in `history.csv`,
`catalog.csv` and the cached smaller events from `scripts/small.py`.
The [results](../research/loading/clusters-results.json) contain
aggregate scores, contrasts and resampling ranges. Individual event
histories and links stay in the ignored cache.

The [M4.0–4.7 study](../docs/m4.md) reuses those tables and the
1990–2025 quarterly ComCat archives in `comcat_small` and `comcat_full`.
It checks reported station counts, magnitude types and depth errors
against 3,311 local events, and uses [stations.csv](stations.csv) as
a separate measure of station coverage. Only [aggregate results](../research/loading/m4-results.json)
are published.

The [seven-case comparison](../docs/seven.md) joins that panel to the
same Global CMT sources through 2025, the [Slab2 grid](reference/slab2.csv)
and the existing ocean loading model. The [results](../research/loading/seven-results.json)
identify the seven targets by UTC date and one-degree cell and give
rounded magnitudes, centroid depths and derived diagnostics. The
catalog files, plane vectors, tide series, source links and individual
prior stress steps stay in the ignored cache. The earlier [finite
rupture calculation](../docs/transfer.md#reproduction) supplies the
half-space sensitivity. No new catalog or live data enters the study.

The [down-dip comparison](../docs/downdip.md) uses the same sources
through 2025. Outside the original grids and a 700 km buffer it retains
1,630 deep targets across 14 Slab2 grids. The [results](../research/loading/downdip-results.json)
include aggregate counts, resampling ranges and comparisons to the
original seven. Catalog rows and the identities of matched earthquakes
remain in the ignored cache.

The [127° E comparison](../docs/east.md) retains 80 Global CMT targets
and uses the same historical oceans, rock columns, Slab2 geometry and
ComCat archives. Two new manifests pin [eight USGS phase products](../research/loading/east-picks.json)
and [2014–18 station and availability metadata](../research/loading/east-uptime.json)
from GEOFON and EarthScope. The original files, individual receiver
solutions and gridded inputs stay in the ignored cache. The published
[results](../research/loading/east-results.json) include station counts,
arrival geometry, availability summaries and model comparisons. No
waveforms, live feeds or forecast inputs are needed.

### Sun, solar wind and Earth rotation

[sky.csv](sky.csv) has one row per UTC day from January 1, 1932 to December 22,
2026. `python3 scripts/sky.py` fetches the sources, checks their digests and
writes it. The providers extend and revise their files daily, so a new download
stops with an error until `--refresh` records it.

| Column | Meaning and unit | From | Source |
| --- | --- | --- | --- |
| `date` | UTC day | 1932 | |
| `f107` | Radio flux of the Sun at 10.7 cm, adjusted to the mean distance from the Sun, solar flux units | 1947 | GFZ |
| `ap` | Daily Ap index, the mean of eight 3-hour values | 1932 | GFZ |
| `kp_max`, `kp_sum` | Largest and sum of the eight Kp values, as decimals (5+ is 5.333) | 1932 | GFZ |
| `wind_speed` | Solar wind speed, km/s, daily mean | 1963 | OMNI2 |
| `proton_density` | Protons per cm³, daily mean | 1963 | OMNI2 |
| `pressure` | Flow pressure, nPa, daily mean | 1963 | OMNI2 |
| `imf` | Average magnitude of the interplanetary magnetic field, nT. This is the mean of the magnitudes, not the magnitude of the mean vector | 1963 | OMNI2 |
| `lod` | Length of day beyond 86,400 seconds, in milliseconds, at 0h UTC. Tides are included | 1973 | IERS |
| `pole_x`, `pole_y` | Position of the pole at 0h UTC, arcseconds, toward Greenwich and 90° W | 1973 | IERS |
| `wind_hours`, `imf_hours` | Hours of the day with solar wind and magnetic field data | 1963 | OMNI2 |

An empty field means that the source has no value.

- **GFZ** is the [Kp index file](https://kp.gfz.de/en/) of the GFZ Helmholtz Centre
  for Geosciences, CC BY 4.0. Cite [Matzka et al. (2021)](https://doi.org/10.1029/2020SW002641).
  We took daily maxima and sums and changed nothing else. Radio flux comes from the
  Dominion Radio Astrophysical Observatory and Natural Resources Canada.
- **OMNI2** is [NASA's OMNI daily data](https://doi.org/10.48322/5fmx-hv56), released under
  CC0 by the [Space Physics Data Facility](https://spdf.gsfc.nasa.gov/data_use_policy.html).
  We acknowledge use of its OMNIWeb service and OMNI data.
- **IERS** is `finals.all` from the
  [IERS Rapid Service/Prediction Center](https://maia.usno.navy.mil/products/bulletin-a)
  at the U.S. Naval Observatory, approved for public release with unlimited
  distribution. We drop its predictions.

**Two columns are left out.** The international sunspot number from
[SILSO](https://www.sidc.be/SILSO/infosndtot) is CC BY-NC 4.0, and
[WDC Kyoto](https://wdc.kugi.kyoto-u.ac.jp/wdc/Sec3.html) does not allow commercial
use of Dst. The script writes a second table that includes both, as `sunspots`
and `dst`, to `.cache/sources/sky/sky.csv`, which Git ignores.

### Smaller and older earthquakes

`python3 scripts/small.py` fetches two more sets from USGS ComCat, public domain, for the
study in [docs/soon.md](../docs/soon.md). It records every file's digest in
[sources.json](sources.json) and requests nothing after December 21, 2026. The tables are
derived, and Git ignores `.cache/soon/`. The forecast saved for the 2027 test in
[research/soon/2027](../research/soon/2027) carries a copy of both, byte for byte, because
USGS revises its records and a later download would differ.

| Table | Rows | Contents |
| --- | ---: | --- |
| `.cache/soon/small.csv` | 343,414 | M4.0 to M4.7, January 1, 1990 to December 21, 2026, that the tables above do not hold |
| `.cache/soon/old.csv` | 41,202 | M4.8 and above, 1973 to 1989 |

Both keep depths from 0 to 700 km only. Below M4.5 the record is far from complete and
changes from year to year. `python3 scripts/small.py --verify` checks the downloaded
files offline.

The [adaptive field replay](../docs/novel.md) uses a separate
[smaller-event archive](../public/data/novel-small.json). It contains
13,074 events from the 2023 training history and 26,094 from the
eight previously downloaded ComCat quarters in 2024–25. It keeps
4.0 ≤ M < 4.8 and stores time, latitude, longitude and magnitude.
It removes duplicate IDs and events matching the ID or timestamp
of a target in the M4.8+ catalog. The replay applies no depth filter
to the eight quarters. With those sources and the training history
cached, run `node scripts/novel-small.mjs --check` to verify the binary.

The [first-event study](../docs/clean.md) derives the
[reporting table](../public/data/clean-prior.bin) from 2012–23 only. For
each of 73,336 cells it stores ten consecutive little-endian Float32
values. The first eight describe frequencies of reports at depths other
than 10 km. The last two count months with a non-pinned depth for M4.8+
and M4.0 to below M4.8 events. The [fitted model](../public/data/clean-model.json)
includes digests of the input catalog and training targets. The test
filter uses the main catalog's depth column after issuing each forecast.

### What to watch for

- **Missing errors.** Many older ComCat records have no depth error. A blank
  means unreported, never zero.
- **Magnitude types.** Magnitudes mix several scales and change with
  instruments. We found a completeness magnitude near 4.6 worldwide for
  2015–2025, with higher values in a few regions.
- **Station lists.** EarthScope omits networks that do not share metadata
  there. A station on record may still have been silent.
- **Solar wind gaps.** From 1982 through 1994 about a third of days have no data,
  and many others have only a few hours. The wind speed is missing on October 29 and 30, 2003,
  during one of the largest magnetic storms.
- **Radio flux spikes.** One noon reading a day can catch a solar flare. March 7,
  2011 reads 924, between days of 140 and 164.
- **Recent days.** The last weeks of every column in `sky.csv` are provisional. The
  older values were often revised after first release, so they are not exactly
  what a forecaster saw at the time.
- **Antarctic events.** Locations use one velocity model on a depth grid from 0
  to about 100 km. Events sit exactly on the surface or the lower limit when
  the search hit its edge. The catalog does not label tectonic, volcanic and
  glacial events.

### What we could not get

- The catalog behind the 2026 study of
  [upper-mantle earthquakes beneath East Antarctica](https://doi.org/10.1126/science.aea9895)
  was not openly available to us, so we could not test its events directly.
- We could not retrieve the event table of
  [Lough et al. (2018)](https://doi.org/10.1038/s41561-018-0140-6), which covers
  the Gamburtsev region.
- The ANT-20 tomography files were offline. We used the temperature model that
  Li et al. derived from it.
