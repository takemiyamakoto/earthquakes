# Replaying the historical detection tests

Run from the repository root after preparing the [original east inputs](../../../docs/east.md#reproduction). Use the same Python 3.12 environment with NumPy 2.2.6 and SciPy 1.15.3. The optional fetch command installs the pinned [extra packages](requirements.txt), including ObsPy 1.5.0, into the ignored detection cache. It requests only the specified historical records. A normal replay uses no network access.

```sh
sh research/showcase/detection/replay.sh --fetch
sh research/showcase/detection/replay.sh
```

The first command also runs the tests. Skip it with an existing cache. Each run checks the original east JSON against its exact published bytes before running new comparisons. The final comparison requires identical keys, integers and decisions. For floating summaries, absolute tolerance is 10⁻⁸ and relative tolerance 10⁻⁷. Earlier scripts may require the original platform to match every last digit. A temporary HTTP 503 is a failed download. Rerun the fetch command after the service recovers. Neither missing returns nor changed records are recoded as misses.

The [58 primary records](sources.json) cover seven historical targets, additional picks, 24 windows and metadata. [Twelve coverage records](availability.json) cover the eight UTC dates touched by each preceding week. Raw waveforms stay local. The [five later records](lag-sources.json) add three windows 72 hours after the larger anchors. All lists give each URL, size, retrieval date, raw SHA-256 and a second digest for equivalent regenerations. A new creation stamp in StationXML, different record packing in MiniSEED and reordered metadata rows can change the raw bytes. The second digest removes only the root creation timestamp, checks sorted station and channel identities with start, rate, sample count and exact integer samples after merging identical adjacent coverage, or sorts complete metadata lines respectively. Other differences fail verification. Derived signal windows are cached by input hashes, preprocessing code, library versions and sample grid under `.cache/showcase/v1/detection/`. Set `DETECTION_REFRESH=1` to force response removal again. Results are recomputed from the checked inputs under the same ignored path. No source in the production forecast is touched.

To regenerate the static figure from published summaries, use

```sh
python3 research/showcase/detection/plot.py > .cache/showcase/v1/detection/detection.svg
cmp research/showcase/detection/detection.svg .cache/showcase/v1/detection/detection.svg
```

## Provenance and availability

Retrieval date for the additional data was 29 December 2026 UTC. These are archived data with retrospective revisions and possible backfills. Issue-time availability is unknown. No observations or error estimates from these files enter a forecast.

- [USGS ANSS ComCat](https://doi.org/10.5066/F7MS3QZH), U.S. public domain. The [raw quarters](../../../data/sources.json) span January 1990 through December 2025. [Eight earlier phase products](../../loading/east-picks.json) and seven additional versioned USGS QuakeML products give preferred origins, positive arrival weights and body-wave magnitude contributions. Geographic positions are in degrees. Distances in arrival products are angular, depths and horizontal errors in the CSV are in kilometres, times are UTC and magnitudes are dimensionless. [ComCat field definitions](https://earthquake.usgs.gov/data/comcat/data-eventterms.php/) explain why reported magnitude errors omit changes of magnitude scale.
- [EarthScope Data Services](https://www.earthscope.org/how-to-cite/) provided open station metadata, [MUSTANG](https://service.earthscope.org/mustang/metrics/docs/1/desc/percent_availability/) daily percentages and [waveforms](https://service.earthscope.org/fdsnws/dataselect/1/) from [GSN IU, ASL/USGS](https://doi.org/10.7914/SN/IU) and [GSN II, EarthScope and formerly Project IDA](https://doi.org/10.7914/SN/II). These are [open access GSN records](https://www.earthscope.org/gsn/). We found no further uniform redistribution license and redistribute no raw data. The other networks in the metadata inventory supply no samples. UTC waveform segments span 1993, 1995, 2016, 2020 and 2021. StationXML response epochs span the requested interval from September 1993 to July 2021 and may include later end dates.
- [GEOFON Data Centre (1993)](https://doi.org/10.14470/TR560404) supplied GE.TNTI data for the five recent sequences, [licensed CC BY 4.0](https://geofon.gfz.de/waveform/archive/network.php?ncode=GE). We transformed raw waveform counts to filtered vertical ground velocity and archived sample spans to daily fractions.
- Raw sampling rates are in hertz, response sensitivity is in counts per stated input unit and recovered band velocity is in nm/s. The travel-time calculation uses the iasp91 model bundled with [ObsPy](https://docs.obspy.org/packages/obspy.taup.html). The phase analysis reuses the original 272-target [Global CMT and ocean study](../../../docs/m4.md), including its provenance, weights and quiet screen. No target mechanisms are inferred from these new records.
