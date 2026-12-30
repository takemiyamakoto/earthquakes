# Replay a 150 km circle at your coordinates

This offline tool compares the expected **reported M5+ count** in a historical circle under Soon, the study six sequence forecast and three spatial adjustments to that forecast. It uses the locked 2026 fit, trained through 2025. All results are exploratory. The placement model [missed the criteria for promotion](../results/verdict.json) at every horizon. There is no inference here about local shaking, safety, future event times or specific faults.

## Run

From the repository root with the study's local Python environment and completed replay caches, try Tokyo on the opening weekly issue.

```sh
export PYTHONDONTWRITEBYTECODE=1 VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
python_bin=.cache/loading/py/bin/python
query=research/makoto-placement/query
"$python_bin" "$query/place.py" --lat 35.6762 --lon 139.6503 --days 7 --issue 2026-01-01
```

Use decimal degrees north and east, with negative values for south and west. Latitude must be in [−90, 90] and longitude in [−180, 180]. To inspect every contributing center, get a machine-readable result with `--json`. To reveal the actual number of M5+ epicenters in the circle, add `--observed`. Outcomes are hidden by default.

```sh
"$python_bin" "$query/place.py" --lat -19 --lon 180 --days 30 --issue 2026-10-31 --previous --observed --json
```

Issues start at midnight UTC every 1, 7 or 30 days from 1 January 2026. The start is included, the end excluded. Only intervals ending by midnight on 22 December are available. The final starts are 21 December, 10 December and 28 October respectively. By default the date must be an exact start. With `--previous` the tool takes the most recent completed entry in the archive starting on or before the requested date. It always prints the start and end it used. The request itself must be from 1 January through 21 December.

No downloads or refitting occur. This tool needs the repository and the same local inputs and caches as the [study](../PLAN.md). It reconstructs upstream full grids through the requested issue, which can take tens of seconds for late daily queries. Calling `place.query(lat, lon, days, "YYYY-MM-DD")` for multiple coordinates in one Python process reuses the most recent issue in memory. The upstream replay reads stored labels to validate old scores. Neither those labels nor later origins enter the placement forecast. The additional observed count uses the archived historical epicenters only after the forecasts have been computed.

## Read the results

- Each forecast sums expected counts over cells centered within 150 km on a 6,371 km sphere. The observed count uses exact reported epicenters. Near the boundary, an epicenter and its cell center can lie on opposite sides of the circle.
- The chance of at least one report is an **exploratory approximation**. For the sequence and placement variants the tool uses the study's [cell conversion](../SETTINGS.md). For Soon it uses the [earlier circle comparison](../../makoto-local/neighborhood/circles.py). It multiplies cell no-event probabilities as if independent, which can fail for clustered events. This conversion for placement has no independent circle calibration. JSON reports chances as fractions.
- Both modes inherit the revised upstream Soon forecast. The delayed scenario simulates delays and provisional revisions using origin time. Actual message arrival times are unavailable. It cannot establish live behavior.
- A supported center belongs to one eligible M4+ report from the prior seven days. Neighboring reports compete by magnitude, age and distance. Group numbers are local to an issue and reporting scenario. A group represents the model's allocation of centers, without identifying a physical cause.
- Each adjustment preserves the group's expected count. A fully included group can redistribute rates among centers but cannot change the sum in the circle. Only partially included groups can change that sum. Unsupported centers keep their sequence estimates.
- In JSON, `change` is placement Makoto minus sequence in expected events. Each group's `linearChange` compares placement ridge with sequence. `nonlinearChange` compares placement Makoto with placement ridge, including normalization. These contrasts describe forecast differences. They cannot establish better accuracy for a single selected example.

## Why can placement Makoto match ridge?

The opening Tokyo example above covers 20 centers. In the revised case, nine belong to a single M4.0 group that has another nine outside the circle. Its adjustment increases the circle mean from 0.145719 to 0.145794 expected reports. Soon gives 0.151471. The increment over sequence matches the linear adjustment to numerical precision.

Across those 18 centers the raw nonlinear correction ranges from −1.046 to −0.821. It clips to −0.5 everywhere, giving the same log adjustment of −0.275 after the 0.55 factor. Multiplying every center by the same factor and then restoring the group's original total cancels the adjustment. A later combined limit can break this cancellation, so `matchesRidge` checks that every actual absolute log ratio to ridge is below 10⁻¹².

After noticing the agreement in this example, we added a descriptive clipping check to the six verification issues. In that opening week, 2,488 of 2,558 supported centers reached a nonlinear limit under revised reporting. Of 204 groups with two or more centers, 182 reached the lower limit throughout and 181 matched ridge. The delayed counts were 2,247 of 2,297 centers, 164 of 181 groups at the lower limit throughout and 162 matching ridge. These are examples from inspected data. No model setting was changed.

## Check

```sh
"$python_bin" -m unittest discover -s "$query"
"$python_bin" "$query/verify_query.py" | diff - "$query/checks.json"
(cd "$query" && shasum -a 256 -c SHA256SUMS)
```

The unit tests use synthetic data. The historical check uses the first and last issues for all three durations and both reporting modes. It compares support, count scores, first and repeat terms, binary scores and ranked captures from the reconstructed grids with the saved study ledger. It checks observed circle counts and Soon chances for all 24 archived cities, plus the weekly Soon and sequence means against study six. These are reproducibility checks on inspected data.
