# Globe relief data

The globe uses land elevation and seafloor depth for geographic context. These
measurements do not enter the earthquake model.

NOAA National Centers for Environmental Information (2022).
[ETOPO 2022 15 Arc-Second Global Relief Model](https://doi.org/10.25921/fd45-gt74).
NOAA National Centers for Environmental Information. Accessed 2026-12-22
via [NOAA OceanWatch ERDDAP, 60 arc-second ice surface grid](https://oceanwatch.pifsc.noaa.gov/erddap/info/ETOPO_2022_v1_60s/index.html).
The ERDDAP license permits free use and redistribution. Data may contain
inaccuracies, are provided without warranty and are unsuitable for legal use.

To regenerate the checked-in grid, run `node scripts/terrain.mjs` from the
repository root with Node 22.2 or newer. This downloads about 37 MB and checks
the source hash. For offline conversion, pass the saved binary ERDDAP response
as the first argument. The site needs only the processed grid.

`elevation.png` is an equirectangular 4,096 × 2,048 grid. The left edge is
180° W and the top is 90° N. Values represent cell centers. The script takes
the center sample in each 5 × 5 block of the one-arcminute grid, then uses
bilinear interpolation. Decode each grayscale byte as
`(byte - 128) × 80` meters relative to the EGM2008 geoid. Values saturate at
−10,240 and 10,160 m. Shallow negative elevations round to at most code 127.
The coarsened zero contour only approximates coastlines. Inland depressions can
also fall below sea level.
