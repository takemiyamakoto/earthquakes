# Do earthquake sequences explain the stronger M2 reversal during opposition?

**Clustering may account for part of the difference. The evidence for a
stronger reversal during opposing tides remains weak.** Downweighting
likely aftershocks reduced the extra decline in modeled lunar M2 stress
from **432 to 384 Pa** and the difference in phase projection from
**0.156 to 0.126**. The adjusted mean phase still turned 6.09 hours
during opposition and 1.74 hours during reinforcement.

When we shifted entire sequences in time, preserving the delays between
events, **57%** of the comparisons produced a phase contrast at least as
large in absolute value as the adjusted one. These previously examined
locations and years give no clear evidence that tides triggered earthquakes.

![Stress and phase contrasts with uncertainty under different sequence controls, plus estimated aftershock fractions for four groups of earthquakes.](clusters.svg)

## The same eleven locations

We went back to all 310 Global CMT earthquakes of Mw ≥5.0 at depths over
70 through 150 km in the [same eleven cells](opposition.md#can-we-compare-the-same-places-in-both-halves).
The [previous analysis](magnitude.md) used 290 of them, removing those
preceded within seven days and 200 km by an Mw ≥5.5 earthquake. Changing
that threshold to Mw 5.0 left 258. We kept the same 1986–99, 2000–13 and
2014–25 eras, centroids, fault mechanisms, tidal stresses and cell weights.

Opposition means that the modeled lunar M2 and solar S2 stress phases at
a fault are more than a quarter cycle apart on the shorter arc. The
**extra decline** is the early-to-late change during reinforcement minus
the change during opposition. Positive values mean a larger decline in
opposition. We compare two quantities.

* **M2 excess** is the modeled ocean-induced M2 Coulomb stress at the
  centroid time relative to the mean at 127 times in the same year.
  Larger tidal amplitudes have more influence on this measure.
* **Phase projection** gives each event unit amplitude. The cosine of
  phase is +1 at the local stress maximum and −1 at the trough. We
  also report the shortest rotation of the mean phase. Half an M2 cycle
  takes 6.21 hours. Short mean vectors can give unstable rotations.

| Treatment | Deep events | Extra decline | Phase projection difference | Turn in opposition | Turn in reinforcement |
| --- | ---: | ---: | ---: | ---: | ---: |
| No exclusions | 310 | +372 Pa | +0.155 | 5.99 h | 1.80 h |
| Downweight likely aftershocks in all events | 310 | +388 Pa | +0.162 | 6.04 h | 1.38 h |
| Original screen | 290 | +432 Pa | +0.156 | 6.14 h | 1.38 h |
| Downweight likely aftershocks after original screen | 290 | +384 Pa | +0.126 | 6.09 h | 1.74 h |
| Share a vote within each seven-day sequence | 290 | +430 Pa | +0.152 | 6.18 h | 1.37 h |
| First retained event per seven-day sequence | 286 | +428 Pa | +0.149 | 6.14 h | 1.37 h |
| Stricter screen | 258 | +341 Pa | −0.009 | 5.93 h | 4.57 h |

For the main 290-event comparison, the estimated change from aftershock
weighting was −48 Pa with a paired 95% year range of −102 to +5 Pa. The
phase change was −0.030 with a range of −0.060 to +0.001. The adjusted
contrasts themselves had ranges of **−117 to +988 Pa** and **−0.220 to
+0.552**. On all 310 earthquakes, weighting moved both estimates slightly
upward. The estimated attenuation depends on the starting sample.

## Why did the stricter screen almost erase the phase difference?

The large change is in the **reinforcing** half. The mean phase during
opposition still turns almost half a cycle. In reinforcement, the late
mean turns farther away from the peak under the stricter screen. That
late mean has length only 0.063 on the unit circle, compared with 0.039
under the original screen. These small lengths reflect substantial
cancellation across earthquakes.

Of the 32 additional exclusions, just three had a preceding Mw ≥5 event
within **both** 50 km horizontally and 25 km in depth in the previous
week. The other 29 had neighbors outside at least one of these limits.
All depths and locations in the archive were eligible as sources.

| Group | Events | Mean fitted aftershock probability | Probability attributable to the previous week |
| --- | ---: | ---: | ---: |
| Kept by both screens | 258 | 2.5% | <0.1% |
| Additional exclusions with a close predecessor | 3 | 36.5% | 35.9% |
| Additional exclusions with only more distant predecessors | 29 | 3.0% | 1.6% |
| Excluded by the original screen | 20 | 20.8% | 17.7% |

Removing just the three close cases changed the phase contrast to
+0.131. Removing just the other 29 changed it to +0.018. Averaging each
group's contribution over the two possible removal orders assigned
**−0.138 of the −0.165 change (84%)** to the more distant group. This
describes which exclusions moved the estimate. The hard distance screen
can remove earthquakes the fitted model regards as unlikely aftershocks.

In a follow-up we shuffled the exclusions within the same cell, era and
observed tidal half. This keeps the number of exclusions and the
distribution of locations fixed. The mean change in phase projection
was −0.049, and 4.15% of the shuffles gave as large a decrease as the
actual exclusions. Shuffling the continuous aftershock weights instead
gave 4.7%. These one-sided checks followed inspection of the changes and
do not account for the many screens examined. Neither checks whether
the overall phase contrast differs from zero.

## How much sequence activity did the model find?

We fitted an epidemic-type aftershock sequence model without any tide
variables. Each January we used only the preceding nine complete years
to estimate a background rate for each cell and a shared productivity
coefficient. During the following year we updated the contribution of
earlier earthquakes at each centroid time. A higher estimated fraction
from preceding events gives an earthquake less weight.

Across the 310 deep events, the fitted fractions summed to 12.7 expected
aftershocks. Only five events had fractions above 50%. The historical
space-time score gained 0.0217 nats per event over the matching
background-only fit, including the expected counts for unoccupied
intervals. The gain was uneven. It was positive in 15 of 40 years and
four of eleven cells. Leaving 6° N, 127° E out of the score reduced
the gain to 0.0018 nats per event.

| Region by cell centers (latitude, longitude) | Events | Gain in nats per event |
| --- | ---: | ---: |
| (−56, −27) | 80 | +0.0318 |
| (−30, −178), (−24, −176) | 21 | −0.0409 |
| (−16, 167), (−12, 166) | 31 | +0.0032 |
| (−7, 129), (−6, 130) | 47 | +0.0099 |
| (−6, 150) | 19 | −0.0010 |
| (2, 127), (3, 128), (6, 127) | 112 | +0.0401 |

The gain concerns earthquake clustering. No tidal term entered either
rate model. Halving or doubling the spatial widths, using a 30-day
history, slowing the decay, averaging over the entire target cell or
raising the parent threshold to Mw 5.5 gave adjusted stress contrasts
of +350 to +415 Pa and phase contrasts of +0.104 to +0.142. Catalog
completeness, smoothing assumptions and the uniform background within
a cell limit the interpretation of any one fitted probability.

## Tests that keep sequences together

We linked Mw ≥5 earthquakes within seven days and 200 km, allowing
chains through events outside the target cells and depth band. These
links define groups retrospectively. They make no claim about which
earthquake caused another. The original screen already removed many
possible repeats. The 290 remaining events occupy 286 groups, only
four of which contain two selected earthquakes. We divided a single
vote among each group's selected events before restoring the original
cell weights. Keeping only the first selected event per group gave
a similar result.

Using 30 days, 100 km and a 40 km depth bound gave 270 groups. Giving
each group a vote yielded +386 Pa and +0.160. Taking only its first
selected event gave +268 Pa and +0.088. Dropping every target with such
a predecessor, including predecessors outside the selected sample,
left 242 events and gave +260 Pa and +0.060.

We also checked the influence of particular places and sequences.

* Removing one seven-day group at a time left the adjusted contrast
  between +266 and +445 Pa, with phase contrasts from +0.068 to +0.168.
* Removing one of six regions at a time left +112 to +793 Pa and
  −0.067 to +0.372. The regional mix can change the phase result's sign.
* Seven locations have deep events in both halves at both endpoints.
  Repeating the [adjustment for position, depth, fault orientation and
  magnitude](magnitude.md#holding-the-earthquake-distribution-fixed)
  with aftershock weights changed the seven-cell estimate from +636
  to +548 Pa and its phase contrast from +0.245 to +0.199.

**Moving sequences through the tidal cycle.** We shifted all members
of each group together by a common time offset, retaining exact
within-group delays even across year boundaries. For 1,999 such
calendars we recomputed the M2 and S2 phases, alignment and both
contrasts. We kept event properties, original eras, aftershock
weights and M2 reference means fixed. The comparison asks how often
an equally large absolute contrast occurs when the sequence has no
preferred position in the tidal cycle.

| Objects shifted together | Stress contrast at least as large | Phase contrast at least as large |
| --- | ---: | ---: |
| Each earthquake separately | 22.0% | 56.7% |
| Seven-day groups | 22.7% | 56.8% |
| Thirty-day groups | 21.3% | 56.3% |

The table uses aftershock weights in the original 290. With equal event
votes within each cell and era, the seven-day values were 17.0% and
47.5%. The phase statistic here is the difference in mean cosines,
which remains defined even when the mean direction is poorly determined.

## Smaller neighbors in USGS ComCat

Global CMT misses many smaller shocks. We kept the original Global CMT
targets and applied an additional screen using 435,248 ComCat entries
from 1990–2025. Targets start January 8, 1990 to provide a full preceding
week. All rows therefore share a shorter first era. ComCat origin times
can precede Global CMT centroid times for the same event. We omitted
the closest ten minutes before the centroid to reduce self-matches.
A one-hour margin gave identical results.

| Extra seven-day exclusion | Events left | Extra M2 decline | Phase difference |
| --- | ---: | ---: | ---: |
| None on the common interval | 272 | +542 Pa | +0.198 |
| M ≥4, within 50 km and 25 km in depth | 234 | +439 Pa | +0.080 |
| M ≥4.8, same distances | 256 | +547 Pa | +0.187 |
| M ≥5, within 200 km at any depth | 219 | +405 Pa | +0.065 |

The M ≥4 screen removed four events from the early era, twelve from
the middle and twenty-two from the late era. Its phase contrast changed
by −0.119 with a paired year range from −0.319 to −0.00065. This
near-zero upper endpoint comes from one of several exploratory screens.
The remaining phase contrast itself has a range of −0.408 to +0.527.
The two catalogs overlap. ComCat magnitudes use mixed scales, its
coverage has changed, and our tables omit 4.75 ≤ M < 4.8. The overlap
limits this comparison to a check on the choice of neighbors.

The [M4.0–4.7 follow-up](m4.md) separates the smaller neighbors from
larger events, compares earlier weeks at the same locations and tests
how changing catalog coverage affects the result.

## Calculation and limits

The [plan](../research/loading/clusters-plan.md) and
[follow-up checks](../research/loading/clusters-checks.md) document
the choices. The archive holds 70,044 Global CMT earthquakes from
1976–2025. Of these, 52,494 have Mw ≥5. The first year supplies history
before the first nine-year fit. Targets from 1977–85 contribute only to
training. A source contributes only after its centroid time.

For cell j of volume V, the rate density is μⱼ/V + K H. H sums
contributions from earlier sources. For magnitude m and delay t in
days each contribution is the product of

* productivity 10 raised to 0.7(m − 5),
* a density proportional to (t + 0.02) raised to −1.1, normalized over
  0 < t ≤ 365 days, and
* a three-dimensional Gaussian centered on the earlier event. The
  standard deviation is 15 km vertically and 15 × 10 raised to
  0.25(m − 5) km on each horizontal axis.

We used local rectangular coordinates with a cosine correction at the
cell center and wrapped longitude differences. Sources more than eight
standard deviations beyond a cell face were omitted. The likelihood
integral uses the same source support, analytic Gaussian box masses
and cumulative Omori probabilities. Each year we alternated computing
the triggered fraction K H divided by total rate density and updating
the parameters. The background is the sum of background fractions in
the cell plus 0.5, divided by training days plus 365.25. K is the
sum of triggered fractions plus 0.5 divided by integrated H plus 10.
The background-only comparator uses the same smoothing. The score is
the sum of log rate ratios minus the difference in integrated rates,
divided by the number of deep targets.

In each cell and era we split the original weight among the selected
events in proportion to their background fractions or sequence votes.
We then renormalized within each tidal half. The 95% ranges use 1,999
resamples of whole UTC years within eras, retaining the paired screens
together, redistributing the cell weights and omitting unsupported
cells. They hold the fitted rates and original group membership fixed.
Their random draws differ from those used in the previous reports.
Calendar shifts use 127 equally spaced offsets centered on zero with
spacing 365.2425/127 days. Tail fractions include a one-draw correction.

This analysis cannot identify physical parentage. No score accounts for
the full history of selecting these locations, contrasts and variants.
Neither the aftershock estimates nor the M2 phases establish a physical
trigger or a forecast.

## Reproduction

Prepare the [magnitude inputs](magnitude.md#reproduction) through
`.cache/loading/magnitude.json`. The supplementary ComCat screen also
requires `.cache/soon/small.csv` from the [historical smaller-event
inputs](soon.md#reproduce-it). If the archived source files are already
cached, `python3 scripts/small.py --derive` builds the smaller-event table.
The screen checks the digests of the three tables through December 2025.

The [exporter](../research/loading/src/clusters.rs) writes only to
the ignored cache with the commands below. The [analysis](../scripts/loading_clusters.py)
uses the [rate model](../scripts/loading_cluster_rate.py), [linked
sequences](../scripts/loading_cluster_links.py) and [ComCat screens](../scripts/loading_cluster_comcat.py).
The [figure](../scripts/loading_clusters_plot.py) uses only the
[aggregate results](../research/loading/clusters-results.json).
Numerical roundoff may differ by platform.

```sh
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- clusters > .cache/loading/clusters.json
.cache/loading/py/bin/python scripts/loading_clusters.py > .cache/loading/clusters-replay.json
diff -u research/loading/clusters-results.json .cache/loading/clusters-replay.json
python3 scripts/loading_clusters_plot.py > .cache/loading/clusters-replay.svg
diff -u docs/clusters.svg .cache/loading/clusters-replay.svg
.cache/loading/py/bin/python -m unittest scripts.test_loading_clusters scripts.test_loading_cluster_comcat
(cd research/loading && cargo fmt --check)
cargo test --release --locked --manifest-path research/loading/Cargo.toml
cargo clippy --release --locked --manifest-path research/loading/Cargo.toml --all-targets -- -D warnings
```
