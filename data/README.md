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

### What to watch for

- **Missing errors.** Many older ComCat records have no depth error. A blank
  means unreported, never zero.
- **Magnitude types.** Magnitudes mix several scales and change with
  instruments. We found a completeness magnitude near 4.6 worldwide for
  2015–2025, with higher values in a few regions.
- **Station lists.** EarthScope omits networks that do not share metadata
  there. A station on record may still have been silent.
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
