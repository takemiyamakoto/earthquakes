# Does depth account for the ocean timing contrast?

Exploratory follow-up to reversal.json. Both periods have been inspected.
These choices precede the new comparisons. They do not create a fresh
holdout, confirm a cause, or enter a forecast or geometry fit.

1. Keep the quiet Global CMT Mw ≥5.5 sample, 127 times per event, four
   harmonics, 500 km footprint, layers, elevation, friction 0.6, B = 0.5
   and D = 1 m²/s. Use 0–40 and >70–150 km below sea level. Run 1977–99
   plus 2014–25 and 2000–13 separately. Replay both bands in both samples.
   Report event time minus the mean over all 127 times in Pa.
2. Use only horizontal position to find a unique complete Slab2 cell.
   Estimate the local tangent, then assign receivers 0 to <50 km beneath
   that plane (normal distance) a 10% higher shear modulus at constant ν.
   Conserve traction and in-plane strain locally. Recompute undrained
   pressure, retaining the host diffusion correction. Compare a horizontal
   normal with identical membership, 30 and 90 km thickness, 10% softer
   and 20% stiffer rock, and the original column. No extrapolation.
3. Use nearby double couples in the same depth band and sample outside
   the event year with a 30-day margin. Require ≥8 neighbors within
   200 km over ≥5 years and coherence ≥0.35 in a year-balanced stack.
   Estimate change in shear magnitude along the resulting shear traction
   on each candidate plane, averaging the two. Also try choosing the
   more favored plane while retaining catalog slip. Retain the original
   resolution where unsupported. Report support and paired changes,
   including the interaction of stiffness and stress direction.
4. Compare the original column and the combined model. Move every
   receiver to 15 km in rock, retaining location, time, mechanism and
   background orientation, recomputing host properties and membership.
   Compare actual minus fixed depth within each band, then the difference
   between bands. Check temporal correlations including all phases.
5. In each sample compare deep minus shallow globally, on sites in
   shared 1° cells and with the same weights for both groups within the
   shared area. Center cells at integer degrees. Weight each cell by
   d s / (d + s) for deep and shallow counts d and s. Split the weighted
   gap into its fixed-depth value and the paired depth increment. Also
   check 0.5°, 2°, shifted bins, matching fault class, common unambiguous
   slab ID or five-year bin within 1°. Check sensitivity to fixed catalog
   depths. Report overlap and uncertainty even where support is small.
6. Use paired whole-year resampling (9,999 draws for band means and
   changes, 1,999 for geographic estimates with overlap recomputed).
   Check spatial uncertainty with 5° blocks for the main comparison.
   Hold estimated stress proxies fixed. Treat all ranges as descriptive.
   Require a consistent sign across periods and a material modeled
   depth increment to argue for a systematic depth response. Separately
   distinguish loss of coverage, changing the geographic weights, and
   differences that persist when both groups are put at 15 km.

Additional mechanical control specified before scoring. Insert the
vertical intersections of the same 50 km slab into the one-dimensional
column as horizontal boundaries. Solve elasticity and hydraulic diffusion
again at actual and 15 km depths with the original background proxy.
This tests load transmission outside the slab, separately from the local
dipping-plane and flat-normal approximations.
