# Ocean and rock, 2026-12-29 UTC

Exploratory diagnostics on the inspected 80 deep 1990–2025 centroids at 2° and
6° N, 127° E. No rate fitting or candidate selection for forecasts. Reproduce
the existing east comparison and its tests before running new comparisons.
Keep the original 500 km circular load, 100 km correction, receivers, plane
conventions, era definitions, friction 0.6 and elastic slab as controls.
Show all attempted variants. Stop after this grid. Never use reserved records.

1. Estimate M2, S2, K1 and O1 jointly in hourly relative sea levels from
   Bitung 033A, Davao 372A/B and the open Pacific comparator Malakal 007B.
   Check offshore pressure independently on DART 52405 in 2007, 2010, 2014,
   2016, 2020 and 2024. Audit gaps including seven named local dates, datum
   and clock breaks. Use UTC, fit monthly intercepts to absorb level jumps,
   Greenwich nodal terms and nuisance frequencies N2, K2, P1, Q1. Require
   ≥50% hourly coverage and ≥180 days spanned per annual fit, report rejected
   years. Estimate complex means over eligible years in 1990–99, 2000–13,
   2014–25 without mixing Davao A and B in early years. Pair coastal with
   offshore-reference years. Compare amplitude and wrapped phase change,
   also after dividing by contemporaneous Malakal. Treat the latter as a
   proxy for regional change, with no known mapping to incident boundary
   waves. Resample whole years 1,999 times, seed 309721. Quote pointwise
   central 95% ranges, 80% resolution scale 2.8 times bootstrap SD and
   clock biases ±12 minutes, leave conclusions open where unsupported.
   Withhold latest eligible year per station from prediction of harmonic
   water level anomalies and compare to its fitted coefficients. Quantify
   altimetry alias periods and seek available uncorrected along-track data.
2. Solve regional shallow water at the two centers and carry the spatial
   complex pressure into the same 3D finite elements as the disk correction.
   Compare spatial vs a single complex disk-mean multiplier inside 100 km
   and extend to 250 km for sensitivity. Vary 3°/5° edge width, drag
   18/72 h, coastline, ETOPO vs flattened water depth, doubled water
   resolution and the fine solid mesh. Use the 3°, 18 h, 1/8° case for
   one-factor sensitivities. Check fixed forcing at ±0.2, ±0.1 and ±0.05
   cycles/day by shoulder averaging. Inspect relative complex RMS and
   wrapped phase at M2 and S2, plus K1 and O1 in the main solution.
   Compare to nearest model wet nodes at the omitted coastal observations
   and separately to withheld static atlas interiors. Test force balance,
   residuals and consistency against the existing 3D output.
3. Include inertia, a deviatoric Maxwell mantle (5e17 and 1e19 Pa s), no
   slab and a doubled stiffness contrast. Compare one-way diffusive
   fault-zone pressure with host B=0.5 and local B=0.8, the normal-traction
   limit and zero pore pressure, under harmonic forcing. Distance to each
   drained wall 1 m, viscosity 0.001 Pa s, storage 3e-10 Pa⁻¹, permeability
   3e−18, 3e−17, 3e−16 m². Check end limits and the separate propagation
   bound from the sea floor. Evaluate ±10 km depth and either plane with
   equal scenario weight. Suppress small-vector rotations below 100 Pa M2
   or 50 Pa otherwise. Use the same observational comparison as east, plus
   all four early-to-late stress phase directions with paired whole-year
   uncertainty. Compare simultaneous phase changes from common forcing,
   gauge-ratio perturbations and material/pressure scenarios against
   observed direction changes under fixed receivers. Report unresolved
   directions and parameter degeneracy. A match requires resolvable
   directions at two or more frequencies and agreement within their 95%
   ranges. No tuning to the observed phases.

Assumptions, inferred fields and measurements remain distinct. Restrict raw
records and intermediate coefficients to the ignored versioned cache, publish
aggregates, tests, inputs and commands. Technical corrections belong in the
journal. No retrospective inputs are released to the operational forecast.
