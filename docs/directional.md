# Directional and regional earthquake location forecasts

This study asks whether historical depths paired with their actual epicenters improve two location distributions. The 2024–2025 catalog has been inspected in earlier studies. This comparison is exploratory, even though we froze the new forecasts before replay. Neither the observations nor the fitted sheets establish physical causes, future event times or a unique fault geometry.

## 2024–2025 results

**Neither task passed.** The static forecast passed the two pooled permutation thresholds and beat the new history and fixed arms at 5% and on mean log probability. That pattern broke across years, geographic omissions and area budgets. The active forecast achieved a higher mean log score than both new baselines, but fewer hits than fixed depth and the typical shuffle.

| Forecast | Static hits / 6,382 | Static mean log | Active hits / 854 | Active mean log |
| --- | ---: | ---: | ---: | ---: |
| Real geometry | 5,701 | −8.198680 | 281 | −3.859995 |
| Improved history | 5,698 | −8.212026 | 279 | −3.867916 |
| Fixed 30 km | 5,694 | −8.213426 | 284 | −3.870985 |
| Median of 999 shuffles | 5,700 | −8.200632 | 283 | −3.860298 |
| Depth summary | 5,700 | −8.200632 | 282 | −3.860298 |
| Previous history | 5,703 | −8.212269 | 278 | −3.872960 |
| Previous fixed | 5,702 | −8.215042 | 278 | −3.875377 |

The median is taken separately for each metric. The top 5% captured 89.33% of static outcomes and 32.90% of assigned follow-ups. Of 2,765 eligible starts, 854 had a unique match. The two sample spaces have different denominators and log-score scales.

| Sample | Real hits | History | Fixed | Shuffle median | Shuffles beaten on hits | On log | On both |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Static 2024 | 2,429 | 2,433 | 2,429 | 2,427 | 991 | 972 | 965 |
| Static 2025 | 3,272 | 3,265 | 3,265 | 3,273 | 210 | 911 | 183 |
| Static pooled | 5,701 | 5,698 | 5,694 | 5,700 | 965 | 950 | 920 |
| Active 2024 | 139 | 141 | 142 | 140 | 16 | 725 | 10 |
| Active 2025 | 142 | 138 | 142 | 142 | 51 | 876 | 46 |
| Active pooled | 281 | 279 | 284 | 283 | 14 | 875 | 12 |

### Where the changes came from

**Static.** Earlier calibration gave the regional geometry adjustment zero weight and the local adjustment a multiplier of 0.983. Relative to the depth-summary stage, the geometry added three hits and lost two. It improved the within-region mean log score by 0.001952 while leaving regional allocation unchanged to rounding precision. Against the shuffle median, hit differences at 2%, 4%, 5%, 6% and 10% were −13, +2, +1, −12 and −2. Real won only two budgets against each comparison. After excluding exact-10 km outcomes, it recorded 3,225 hits out of 3,406, behind history at 3,233 and fixed at 3,229. The previous history and fixed maps also retained a small pooled hit advantage over the new real model.

**Active.** Validation through 2023 assigned a multiplier of 0.0759 to the additional ring correction and zero to the additional direction correction. The fitted angular distribution therefore comes entirely from the preceding stages, including history and depth summaries. Real geometry increased the mean ring log score by 0.000303 relative to summary, losing one hit and gaining none. Real tied the shuffle median at four budgets and lost at 5%. Against the earlier real model, the mean log score improved from −3.862875 to −3.859995 while hits fell from 286 to 281. Applying the prespecified quarter step to both geometry components produced 282 active hits and 5,697 static hits. This diagnostic leaves the primary decision unchanged.

**Uncertainty.** The paired block ranges below use percentage points for hit-rate differences and natural log units per event. Positive values favor real. The active comparison with the average shuffle shows how probabilities can improve while coverage declines.

| Task and comparator | Hit-rate difference and 95% range | Mean log difference and 95% range |
| --- | ---: | ---: |
| Static vs history | +0.047 [−0.200, +0.312] | +0.01335 [+0.00285, +0.02588] |
| Static vs fixed | +0.110 [−0.090, +0.323] | +0.01475 [+0.00418, +0.02691] |
| Static vs average shuffle | +0.031 [−0.028, +0.098] | +0.00216 [−0.00004, +0.00427] |
| Active vs history | +0.234 [−1.153, +1.600] | +0.00792 [−0.00246, +0.01780] |
| Active vs fixed | −0.351 [−1.479, +0.719] | +0.01099 [+0.00386, +0.01784] |
| Active vs average shuffle | −0.216 [−0.422, −0.056] | +0.00038 [+0.00016, +0.00059] |

The fit used 65,251 static outcomes and 8,416 assigned follow-ups from 2004–2023. At the final issue 269,389 earlier reports supplied eligible depths. Real geometry supported at least one branch at 7,016 cell centers and two branches at 783 of them. The median permutation changed 227,312 individual depths (range 226,818–227,765). The full model and all reshuffles replayed identically in two runs at different thread counts.

## What counts as a win

The [design](../research/directional/design.json) retains the [earlier consistency rule](conditional.md), with 999 retrained permutations. Higher mean natural log probability and more hits in the highest-probability 5% of area must **both** beat history, fixed depth and the shuffle median. This has to hold overall, by year, after each of six 60° longitude sectors is dropped, and without follow-ups or static outcomes reported at exactly 10 km. The static forecast also has to win for quiet events and for first events per cell per UTC month. Each comparator must lose on hits at four or more of the five budgets (2%, 4%, 5%, 6%, 10%).

At least 950 permutations must lose on each pooled primary metric separately. We also count strict wins on both metrics for the same shuffle, and report a literal sweep of all 999. Ties never count as wins. Both tasks have to pass. A rank among shuffled assignments tests sensitivity to shuffling on this catalog. It cannot establish how results would vary on a new catalog. Paired 95% ranges use 2,000 shared resamples of 5° by 5° blocks by UTC quarter, including empty blocks. The shuffle comparison in those ranges averages each event's scores across assignments, while the primary rule uses the median of whole-model scores.

## Two sample spaces

**Static maps** assign probabilities to 73,336 equal-area cells for all M4.8+ epicenters over two years. The top 5% selects 3,667 cells. The map stays fixed throughout the pair. A parent is a 5° latitude by 5° longitude box assigned by cell center.

**Active sequences** use a starting M4.8+ epicenter and magnitude. The start must have no strictly earlier M4.8+ within 100 km in the previous 30 days. The first available later M4.8+ within those distances in space and time is assigned to the most recent eligible unmatched start. Each start receives at most one follow-up. There must be a full 30-day horizon before the end of the two-year window. Scores are conditional on an assigned follow-up. A start without one does not receive a location score. The arrangement of the 100 equal-area tiles is unchanged, with 4, 12, 20, 28 and 36 tiles in five concentric rings. The primary area selects five tiles. Year, sector and resampling block refer to the start. The exact-10 km sensitivity refers to the follow-up. Depth from neither event enters prediction.

## Nine changes

1. **Distance and direction.** One Makoto fit redistributes the probability of each ring. A second redistributes probability among directions within a ring. A within-ring adjustment preserves the ring total. We report log scores for both components.
2. **Differences from matched shuffles.** At each issue, compute the full spatial feature vector for 12 separate reference permutations and subtract its mean from real geometry and from each of the 999 competitors. The reference seeds 700001–700012 are disjoint from the scored seeds 800001–800999. Cell distributions and horizontal inputs are shared across these arms.
3. **Pairwise ranking.** Per two-year window and component, sample 1,536 comparisons of observed locations with alternatives drawn from the earlier forecast. For the local component the comparison is within the observed parent. Add 512 pairs straddling the five area cutoffs. Candidate ranks come from the common prior before using the depth arrangement. Match positions equally far to either side of each cutoff. Weight by training counts, and use the logistic residual of the observed share relative to the prior odds in the pair. Every assignment uses the same comparison indices and signs.
4. **Spatial integration.** Evaluate each original cell or tile at the centers of four equal-area subdivisions. Use longitude and sine of latitude on the globe, and azimuth and spherical cap area around a start. Average geometry features before applying the nonlinear terms. The evaluation area and scoring grid stay unchanged.
5. **Region and local placement.** On the globe the same two-component approach first allocates regional mass and then redistributes it across cells within each box. In both tasks, the coarse features are prior-weighted averages. The fine features for cutoff pairs subtract the parent means. Each component exponentiates its bounded log adjustment and normalizes at its own level.
6. **Two curved branches.** Use historical M4+ reports from 1973 up to the issue, retaining depths from 0 to 700 km after excluding default reports under the atlas rule. Each occupied center uses a 75 km Gaussian kernel to 150 km. To bound the work per fit we use up to 48 reports at systematic positions in geographic order, fixed across assignments. Each branch fits positive-down depth as an intercept, east and north slopes, and half a bend coefficient times squared distance. A second branch can start from residual sign or a split that reverses across the center. Reassign historical reports once and keep two branches only if supported after entropy and complexity penalties. Noise, sparse support and one-sided coverage reduce influence.
7. **Path length and connectivity.** Integrate distance along the fitted quadratic above a straight projected path by two-point Gauss–Legendre quadrature. This is a path-length feature, not a recovered rupture path. Include crossing proximity and the agreement of neighboring continuations in depth and slope at the same site. Contributions from available branches are weighted by support and reliability.
8. **Nonlinear interactions.** The pinned Makoto affine search operates on eight geometry features and eight nonlinear transformations. The latter include absolute depth change, hinges on excess path length and crossing proximity, and interactions involving direction, magnitude, depth mix, activity and distance or density. The nonlinear expansion precedes subtraction of the reference mean.
9. **Feature-specific regularization.** Scale each training contrast by its own root mean square with a floor of 0.025. Clip to five standardized units. The ridge pseudo-observation mass equals 12% of row count for the first eight coordinates and 32% for the remaining eight. Transform the fitted slopes back to original units.

## What the controls measure

The stages are cumulative. History begins with the rolling pre-issue activity model from the previous study and adds activity-only pairwise fits. Fixed adds horizontal fabric and support for connected patches with eligible reports assigned 30 km. Summary adds the cell depth mean, spread, regime shares and interactions. Real and shuffled arms add an identically trained two-component correction to this same summary forecast. These last arms have matched capacity. A win over a simpler stage can come from extra terms as well as depth information.

Permute assigned depths within cell, decade and magnitude class (below 4.8 or at least 4.8). All eligible reports participate before selecting the fixed spatial samples. The full cell depth distributions remain exact. The smaller geometric samples can have different distributions after permutation. A fresh deterministic assignment is made at each issue. This experiment tests the value of pairing depths with individual historical locations at this resolution. It preserves regional depth patterns.

The previous study's history and fixed forecasts remain separate benchmarks. Three further diagnostics apply the regional or radial correction alone, the local or directional correction alone and a common quarter step instead of calibrated strength. None may replace the primary model after scoring.

## Training chronology

The common priors use the archived rolling static history coefficients and the earlier sequence history coefficients, each built only from earlier windows starting in 2000. Fit new corrections in ten two-year windows from 2004 through 2023. Each stage first issues predictions using only earlier fits, then updates its estimates. Training gives half weight to dependent static events. Validation and scoring use all events at unit weight. Average estimates across completed windows. Four forward validation windows from 2016 through 2023 supply a separate calibration for each component. Use the log-likelihood gradient divided by information with four units of information centered at a quarter step, clipped to [0, 1]. A zero factor retains the previous stage for that component.

The training workspace had no evaluation catalog. The frozen artifact stores the two sets of weights and hashes of the final field and static map for each assignment. It stores four primary maps explicitly. Replay reconstructs all 999 shuffled maps and checks their hashes and the four saved maps before accepting the scores. Historical geometry stays fixed through both years. Only the known start determines the local sequence features and tile coordinates.

## Reproduction

Use Node 24, Python 3, Rust 1.94 or newer and the pinned Makoto checkout from `sh scripts/setup-makoto.sh` in a clean project.

- `npm run directional` prepares and verifies historical inputs, fits the model, checks the results against the existing freeze and scores them. The full fit is compute-intensive.
- `npm run directional:score` uses the saved coefficients and verified historical inputs. It does not estimate new weights.
- `cargo test --release --locked --manifest-path research/directional/Cargo.toml` checks geometry, integration, probability conservation, time boundaries and scoring.
- `node --test tests/directional.test.mjs` checks the freeze and decisions and independently scores the stored maps.

The [model](../research/directional/results/model.json), [freeze](../research/directional/results/freeze.json), [scores](../research/directional/results/score.json) and [Rust sources](../research/directional/src) are research artifacts. The website and registered forecasts do not use them.
