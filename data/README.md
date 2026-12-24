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
