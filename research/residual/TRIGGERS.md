# Activity and spatial allocation near recent earthquakes

[trigger.rs](src/trigger.rs) describes the prior reports around each cell
using ten features in addition to the six archived predictors named in
the [plan](PLAN.md). The hypotheses concern the concentration, location
and timing of activity. Similar recent event counts can come from a
single large origin or many small ones. A cell on the extension of a
recent cluster may differ from one at the same distance across it.
All scales and kernels below are fixed modeling choices. They describe
neither a measured rupture nor a proven triggering relationship.

## Which information is available

Read the same [historical tables](../showcase/PREPARE.md) as the earlier
study. The union of `data/history.csv`, `data/catalog.csv`,
`data/confirm-2026.csv` and `.cache/soon/small.csv` leaves a narrow gap
at 4.75 ≤ M < 4.8. All origins precede 22 December 2026 UTC.
For midnight issue T, use recorded M ≥ 4 origins in [T − 7, T), in days,
whose epicenters are within 100 km of the forecast cell center along the
sphere. A cell with no such reports gets no active correction. The
archived gate selects the cells and the builder also returns ten zeroes
if the gate is empty. Only the persistence feature looks back further.

Like [the earlier replay](../showcase/src/inputs.rs), the sensitivity
test uses provisional reports for ages through two days. Latitude moves
10 km north or south, capped at the poles. Magnitudes move by ±0.2.
Even and odd rounded origin times since 1970 give positive and negative
shifts respectively, in seconds for latitude and tenths of seconds for
magnitude. Reapply the spatial and magnitude cuts. Require age strictly
greater than one hour for provisional M ≥ 5 and one day for smaller
reports. Reports unavailable in the source cannot enter from below M4.
Depth is the reported historical value, with no reconstruction of early
depth estimates. Both scenarios rely on revised catalogs.

## Integrated activity

Write M for reported magnitude, a for age in days and h for the
1-, 7- or 30-day horizon. Use a relative productivity P = 10^(0.75(M−5))
and a spatial scale s in km with s² = 8² + (0.5 × 10^(M/2−1.8))².
The second term grows like a squared rupture length. The 8 km floor
keeps even small sources spread out. The integral of a reference Omori
decay over a duration d in days starting at age a is

    I(a,d) = ln(1 + d / (a + 0.02)).

Model offsets from a cell centered at latitude φ₀ and longitude λ₀ as
x = R cos(φ₀) wrap(λ−λ₀) and y = R (sin φ−sin φ₀) / cos(φ₀), in km.
Here R = 6,371 km, angles use radians and longitude differences wrap to
[−π, π). A cell in a ring with w cells is a rectangle with half-width
π R cos(φ₀)/w. Its half-height is the equal cell area divided by four
times the half-width. This coordinate system preserves area. Distances
within it are local approximations that distort more near the poles.

For each origin integrate an isotropic Cauchy density on this plane,
s / (2π (s² + x² + y²)^(3/2)), over the cell relative to that origin.
The mass K(s) is the signed sum over corners of

    atan(x y / (s sqrt(s² + x² + y²))) / (2π).

Give the upper right and lower left corners positive signs and the
other corners negative signs. Compute a weight W = K(s) P I(a,h)
and a broader alternative using K(2s). These are features under the
100 km and seven-day cuts. They are not globally normalized predictions.
Use binary64 origin times and arithmetic, with cached binary32 projected
coordinates, K times P, P and s², and binary32 output.

## Ten features in storage order

1. **Log daily loading.** Let D = 10⁻⁶ + ΣW / (h I(0,7)). Return ln D.
   The offset is in the same relative units per day.
2. **Spatial concentration.** Return ln(D / D₂), where D₂ uses K(2s).
3. **Dominant share.** Use max W / ΣW. The highest-weight report is
   called the parent for features 6 and 7. Ties use the first report
   in time order. This designation can differ by cell and horizon.
4. **Six-hour share.** Sum W at ages under a quarter-day and divide by ΣW.
5. **Deep share.** Divide the sum of W for free reported depths ≥70 km
   by the free-depth sum plus 0.1 ΣW. The [pinned rule](../atlas/src/data.rs)
   excludes default values from both free-depth sums. Unsupported cells
   have zero deep share.
6. **Post-parent acceleration.** Use only reports strictly later than
   the parent and still before T. Weight each by
   exp(−r² / (2 (25² + s²))), with projected distance r to the parent
   in km and its scale s. Write N for this weighted sum and L for
   the portion in the last b = min(1, a/2) days, with a now the
   parent's age. Return ln[(0.5 + L) / (0.5 + N I(a−b,b) / I(0,a))].
   A positive value means more weight late than under reference decay.
7. **Post-parent productivity.** Return
   ln[(1 + N) / (1 + P I(0,a) / I(0,7))] with the parent's P.
   This compares a local weighted count with a relative reference
   that gives a magnitude-five source one unit over seven days.
8. **Local fraction.** Return ln[(1 + n₀) / (8 + n)], with n the number
   of reports in the aperture and n₀ those inside the exact cell.
   The smoothing ratio approximates one cell per 100 km radius disk.
9. **Axis alignment.** Write (u,v) for the unweighted mean in local
   coordinates and C for their population covariance. Return zero for
   a single report. Otherwise return

        ((Cxx−Cyy)(u²−v²) + 4 Cxy u v) / ((Cxx+Cyy+200)(u²+v²+100)).

   The stabilizers have units of km². The value is positive along the
   long axis and negative across it. A circular cloud or an exactly
   centered cell has no directional effect.
10. **Persistent local fraction.** As in feature 8, but replace report
    counts with numbers of distinct active quarters, both inside the
    cell and over the aperture. Use the latest 39 whole 91.3125-day
    intervals ending on or before T − 7, counted from 1970-01-01 UTC.
    This separates repeated activity over years from bursts in one quarter.

The [tests](src/trigger.rs) check cell area, a known rectangle integral,
time integrals, alignment signs, the antimeridian, exact seven-day and
same-instant cuts, deletion of later reports, provisional observations,
depth defaults and repeated observations in a single quarter.
