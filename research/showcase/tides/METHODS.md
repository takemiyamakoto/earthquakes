# Conditional tidal timing and replication

The [dated plan](PLAN.md) and [journal](JOURNAL.md) distinguish previous findings, the new finite comparison and subsequent quality checks. The underlying 1990–2025 catalog has been examined repeatedly. All timing comparisons are exploratory, including the buffered geographic folds. They use the actual receiver, final catalog and event month. None supplies a predictor to the count study.

## Data and scope

[Input hashes and software versions](results/inputs.json) identify the exact exports and manifest snapshots. [panel.py](panel.py) imports the historical scoring code without editing it. The [source manifest](../../../data/sources.json) and the manifests below record the original files, URLs and digests. This study retrieved no new inputs.

| Input | Coverage, units and source | Use and availability |
| --- | --- | --- |
| Global CMT | 1976–2020 NDK retrieved 2026-12-22, [2021–25](../../loading/gcmt.json) retrieved 2026-12-26. UTC centroids, degrees, km, Mw, nodal planes and station counts. | Research use with attribution to Dziewonski et al. (1981) and Ekström et al. (2012). Derived statistics only. Final focal mechanisms and inversions unavailable at issue. |
| USGS ComCat | 1990–2025 prefixes of the verified project tables. Quarters retrieved 2026-12-22/23, reported magnitudes on mixed scales, UTC origin, degrees and km. | US public domain. Final vintages and station use were unavailable at issue. Neighbor counts reflect reporting and occurrence. |
| [GOT5.5](../../loading/ocean.json) | NASA GSFC, R. D. Ray, June 2024 atlas, retrieved 2026-12-26. Complex tidal elevation in metres. | Static modern coefficients throughout the historical period. Derived statistics only. Excludes navigation and applications that could endanger life or property. |
| Slab2, [ETOPO](../../loading/bathy.json), [CRUST1.0](../../loading/crust.json) | USGS grids retrieved 2026-12-22, NOAA ETOPO 2022 and Laske et al. (2013) retrieved 2026-12-26. Grid depths in km, elevations in m and elastic profiles. | US public domain for Slab2, NOAA ERDDAP terms for ETOPO, CRUST1.0 attribution with grids kept local. Modern static comparisons. |
| [Natural Earth](../../loading/coast.json) | Land and minor islands, 1:10 million, retrieved 2026-12-26. Distance to closest short coastal arc in km. | Public domain. Static matching proxy only. |

The three direct earthquake tables are checked through December 2025, including their headers, before use. No raw archive records are published. The [original export](../../loading/src/downdip.rs) covers 3,758 quiet deep targets with 137 lacking a grid, 42 overlapping and 68 more lacking a usable phase. Of 3,511 usable, 1,427 are within 700 km of the eleven historical centers and 454 more lie on their grids. The 1,630 external targets remain. The local comparison separately retains all 272 historical targets with tidal phases, including the one lacking a usable down-dip frame.

The original major-event screen excludes a strictly earlier Mw ≥5.5 centroid up to seven days and 200 km away. A ComCat neighbor must lie within 50 km horizontally and 25 km in depth. Its lag is greater than 10 minutes and at most seven days before the centroid. The historical [4,4.75) convention gives identical seven and 27 case memberships with a literal ≤4.7 ceiling. The project tables omit [4.75,4.8). We do not infer complete recording from this threshold. Family identifiers come from transitive links across the full Mw ≥5 Global CMT catalog, at most 30 days, 100 km and 40 km apart in depth.

## Phase and pooling

Multiply the complex lunar and solar Coulomb coefficients by the M2 and S2 clocks from [elastic.rs](../../loading/src/elastic.rs). The [receiver calculation](../../loading/src/subduction.rs) uses slip-directed shear plus 0.6 times effective unclamping, with a layered host and assumed 10% stiffness increase where the receiver occupies the modeled 50 km slab layer. The observations do not directly measure these fault stresses. Tide coefficients remain fixed across eras. The astronomical clock uses the nodal factor, node and elongation from [the project ephemeris](../../sky/src/ephem.rs). The port's maximum complex discrepancy at 1,902 centroids is 1.11 × 10⁻¹⁶. The earlier study's 127-time clock defines Pa excess. The three-hour comparison times below estimate relative timing.

Let U and V be the unit complex M2 and S2 stresses. The signed difference has phasor U times conjugate V. The negative real half is opposing. For the exclusion variants retain separations strictly farther than the stated margin from 90°. Distribute each historical cell weight among its retained observations in its era before splitting by regime. Renormalize within each regime to obtain the weighted mean complex vector z. The real component is the cosine statistic, the argument in degrees divided by 28.9841042 gives signed hours from a maximum, and magnitude R is the resultant length. The signed rotation is the principal argument of late z times conjugate early z, in hours. The endpoints' cosine change equals the change in R times the average of the unit directions' real components, plus the change in that component times average R.

[circular.py](circular.py) gives all three era transitions, second-harmonic lengths and peaks of a von Mises smoother on a 1° grid. Peaks separated by at least 60° and at least half the largest smoothed density are shape diagnostics only. Kish effective sizes use the squared sum of weights divided by the sum of squared weights. A direction requires six effective events, three years, 90% supported year draws and 95% shortest-arc errors within ±90°. Both endpoints and the change must resolve. Only seven of 78 cell-or-pool by era by regime directions resolve. None of the 26 endpoint rotations does. Undefined quantities are null, and uncertainty on direction and rotation is encoded as **errors around the estimate** to respect wrapping.

The paired estimates in the report use 1,999 shared UTC year draws within era and rebuild the shares each time. For fixed common weights and equal changes, calculate one contrast in each cell with all four endpoint groups. Average these with the original cell weights or equally. The original seven common cells give +0.460 and +0.657 respectively, versus +0.198 pooled across eleven locations. Allowing support to change per draw yields ranges of −0.535 to +1.102 and −0.489 to +1.206. Only 89 draws retain all seven common cells. The much narrower complete-only ranges are selected on survival and should not drive an inference. Original weights, date-specific exclusions and each cell's support appear in [the full table](results/circular.json).

## Eligible exposure

For one receiver-month, shift the actual timestamp in three-hour increments modulo the UTC month. The slot containing the original event is first. Clip the study's first month at January 8. Use each congruent time once, excluding ineligible times and including the empty comparison times. At each clock reapply the Mw ≥5.5 exclusion to the remaining catalog with the target removed and recompute small-neighbor status. Movements are hypothetical. They can change the relationship to sequences and monitoring. Solar-hour controls keep every eighth slot. A separate [self-match sensitivity](quality.py) removes nearby ComCat small origins within 90 seconds of the Global CMT centroid from every trial slot for that receiver. None of the local or original slots change. This check uses the final records and cannot establish the identity of missing small events.

The 272 targets provide 62,163 eligible clock slots, including 18,241 at 127° E. The 1,630 external targets provide 388,491. The expected number of late opposing cases with neighbors sums the within-target fraction of qualifying slots across **all** late targets. The alternative-clock cosine averages each observed case's other qualifying times, omits cases with none and gives each supported case one vote. The case mean uses the same supported subset. This procedure conditions on one event per observed receiver-month. It includes no sample of locations with zero targets in the whole catalog. The absolute M5+ count question belongs to the main forecast experiment.

## Joint likelihood and folds

[intensity.py](intensity.py) minimizes the mean negative conditional log likelihood plus 0.05 times the squared coefficient norm. The probability of clock j at receiver i is proportional to exp(βᵀxᵢⱼ) over eligible clocks in that receiver-month. Subtract each set's own column means. For each fold estimate scales as the square roots of the training receivers' mean within-set second moments. Constant columns receive unit scale. No tuning or post-selection of columns. Score the log probability of the observed slot versus uniform exposure, then difference those scores between models on exactly the same receivers. Margins remove ineligible slots and drop a target when its observed clock fails the margin or fewer than two clocks remain.

* The neighbor-only model uses the time-varying local M4 indicator. Main effects add both quadratures of U, V and the phase difference, local stress quadratures in kPa, twice the real cross-product in kPa², the magnitude of the complex sum in kPa, the nominal harmonic derivative in kPa/hour, and along-slip shear and its regularized sign. The original panel also has transverse tractions for a two-plane direction cosine. The normalizer for each direction adds a (0.01 kPa)² floor. Slow nodal changes are ignored within the derivative.
* The split and continuous variants add lunar interactions with either the reinforcing indicator or both quadratures of the phase difference. Lunar, alignment and product terms interact with the era code −1, 0, +1 and with local M4 status. The solar phase depends algebraically on lunar phase and their difference, and the derivative combines the imaginary stresses. The continuous external model's 36 columns have numerical rank 33 by the standardized Gram eigenvalue threshold 10⁻⁹. Group comparisons and ridge fits account for this dependence. Individual coefficients cannot identify separate mechanisms.
* The two frequency placebos offset the lunar angular speed by ±0.137 cycles/day from midnight UTC on 2000-01-01. Apply the shift to all associated components, including the derivative. These are falsification checks of frequency specificity. No other constituents or lag search enter.
* Hold out one entire calendar year at a time on the historical sites, or one whole Slab2 grid at a time in the external panel. Remove every training member of a test sequence. For the spatial folds additionally purge every receiver within 700 km of **any** location on the held-out grid. This removes up to 43 additional receivers. All learned scales and coefficients use only the remaining training clocks. Fixed physical fields and row-wise exposure are specified independently of fitting. The folds may use later years. They test geographic or interannual stability, without simulating a forecast issued in real time.
* Preserve paired score differences while resampling UTC years, whole sequence families, or years crossed with spatial units. The latter uses products of independent year and grid multiplicities, substituting the original six proximity groups on the eleven-cell panel. Each range uses 1,999 draws. These describe variability of out-of-fold differences without refitting each resample. They do not account for all dependence between training sets.

## Conditional scores

Each value is a gain in nats per target against an equal probability for each eligible clock in that receiver-month. A positive gain helps. Controls, support and exclusions change by row. The two final rows per panel replace the lunar frequency only in the continuous model.

| Evaluation | Exclusion or offset | Targets | Neighbor only | Main effects | Split | Continuous |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Year held out | None | 272 | +0.00212 | −0.02485 | −0.04637 | −0.04307 |
| Year held out | ±5° | 258 | +0.00141 | −0.03149 | −0.04717 | −0.05092 |
| Year held out | ±10° | 243 | +0.00545 | −0.02468 | −0.03882 | −0.04523 |
| Year held out | ±15° | 227 | +0.00911 | −0.01924 | −0.03371 | −0.04307 |
| Year held out | −0.137 cycles/day | 272 | — | — | — | −0.02780 |
| Year held out | +0.137 cycles/day | 272 | — | — | — | −0.04137 |
| Grid held out | None | 1630 | −0.00081 | −0.00530 | −0.01125 | −0.01282 |
| Grid held out | ±5° | 1531 | −0.00088 | −0.00478 | −0.01192 | −0.01378 |
| Grid held out | ±10° | 1432 | −0.00064 | −0.00487 | −0.01007 | −0.01482 |
| Grid held out | ±15° | 1327 | −0.00055 | −0.00556 | −0.01235 | −0.01630 |
| Grid held out | −0.137 cycles/day | 1630 | — | — | — | −0.00947 |
| Grid held out | +0.137 cycles/day | 1630 | — | — | — | −0.00905 |

The continuous model cost 0.0452 nats per target against the neighbor control when holding out years at the original cells. On external slabs, adding the continuous interaction cost another 0.00752 relative to main effects and 0.00157 relative to the hard split. The latter contrast has a paired year range of −0.00523 to +0.00220. Annual and spatial folds evaluate different samples and should not be compared as a learning curve.

Every fit records column names in order, standardized coefficients, optimizer iteration count, training size, test size and number purged. Each comparison includes a mean, total gain in nats, paired year, spatial-by-year and sequence ranges, and point estimates by year, geography, neighbor status and tidal regime. [All year fits](results/original.json) · [All spatial fits](results/external.json)

## Matching and multiplicity

[exposure.py](exposure.py) minimizes distance without replacement by maximum-cardinality assignment. One fault-class difference costs one unit. Squared gaps use scales of 25 km depth, 0.5 Mw, 50 km coast, 30° each T/P axis relative to down-dip, 25 body-wave stations and 50 surface-wave stations. Prior counts use two events each for the small and large screens, taken 7 to 91 days earlier. Network counts are reporting proxies. No phase values enter the costs. The within-external match additionally requires identical slab grids. The case-anchored resampling ranges preserve the resulting pairs and condition on the matching. The stricter support screens were added after seeing class imbalance and appear separately.

[selection.py](selection.py) scans 14 endpoint contrasts (eleven cells, two pooled scopes and the north–south difference) and 14 late opposing neighbor troughs (eleven cells, two pooled scopes and the external sample), each at four margins and three frequencies. Of 336 potential statistics only 177 were observed and variable under the null. Require all four means for each contrast and two or more cases for a trough. Discard a statistic from studentization when it has fewer than two supported null values or negligible null spread. For each null catalog recompute groups, weights and the largest supported absolute standardized statistic. Tail fractions include a one-draw correction. Joint maxima account for overlap and avoid counting each dependent statistic as an independent trial.

1. Rotate the phase clock within each UTC month by a shared integer-day offset, keeping all observed event times and labels fixed. Recompute phase opposition. This retains solar time and the observed selection calendar. It measures a property of a fixed catalog.
2. Draw one eligible slot independently for every observed receiver-month. Recompute its small-neighbor status from the trial-clock history. Relative weights are exp(−β cos M2) during late opposition with a small neighbor and one otherwise. A positive β favors the trough. The design leaves other sequences in the catalog fixed. It is a simulation of known conditional effects, with no generated tectonic process.

| Injected β | Planned rejection rate, 499 evaluations | Independent calibration | Wilson 95% for latter |
| ---: | ---: | ---: | ---: |
| 0 | 7.8% | 4.8% | 3.3–7.1% |
| 0.5 | 12.8% | 11.4% | 8.9–14.5% |
| 1 | 67.3% | 62.1% | 57.8–66.3% |
| 2 | 100% | 100% | 99.2–100% |

The planned null standardized and calibrated on the same 999 catalogs. A [supplement](recalibrate.py) retained those scales and estimated the maximum distribution on 1,999 new catalogs. A second independent null set gave 5.15% (4.27–6.21%) rejections. Calendar shifts use 1,999 draws in each stage. Results differ by design and do not account for earlier undocumented searches. Any genuinely prospective check needs a new reservation and issue-time covariates.
