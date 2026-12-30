# Replay sources and credits

The code is part of Seismic Atlas. See the [Apache 2.0 license](LICENSE).
The [Sora typeface and contributors](replay/OFL.txt) are distributed with
the unmodified local webfont under the SIL Open Font License 1.1.

* Recorded origins, locations and magnitudes come from the
  [USGS ANSS Comprehensive Earthquake Catalog](https://earthquake.usgs.gov/data/comcat/).
  Counts reflect its historical coverage and revisions. See the
  [forecast input record](inputs.json) and [retrieval instructions](PREPARE.md).
* Historical receiver summaries use the [Global CMT Project](https://www.globalcmt.org/).
  Cite [Dziewonski, Chou and Woodhouse (1981)](https://doi.org/10.1029/JB086iB04p02825)
  and [Ekström, Nettles and Dziewonski (2012)](https://doi.org/10.1016/j.pepi.2012.04.002).
  The [monthly ledger](gcmt-months.json) describes the 2021–25 continuation.
  No individual receiver is assumed to be the mechanism of a future earthquake.
* Display relief is a reduced version of NOAA National Centers for Environmental
  Information (2022), [ETOPO 2022 15 Arc-Second Global Relief Model](https://doi.org/10.25921/fd45-gt74),
  accessed 2026-12-22 through the [NOAA OceanWatch 60 arc-second ice surface grid](https://oceanwatch.pifsc.noaa.gov/erddap/info/ETOPO_2022_v1_60s/index.html).
  The source permits redistribution. The 4,096 × 2,048 grayscale grid
  represents elevations in 80 m increments. Coastlines are approximate.
  Data may contain errors, carry no warranty and are unsuitable for legal use.
  This relief only supplies context on the map. The approximate water mask
  used in the physical forecast comes from the earlier [ETOPO5](relief.json).
* [Makoto Learn](https://github.com/soramitsu/makoto/tree/34c6addbe54fd512d2ae5daaf1976ceb3d33be471ddd9072ca2253d37d636da5/crates/makoto-learn)
  supplies affine and rectified directions. The [likelihood and scoring code](src)
  is specific to this study. The study distributes derived fits and scores.
  The independent [tidal](tides/README.md), [waveform](detection/README.md)
  and [ocean](ocean/README.md) studies describe additional data and terms.
