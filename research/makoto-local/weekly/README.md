# A week around 24 cities

[Forecasts and labels](results.json) · [Paired maps](maps.json) ·
[Example rule](RULES.md) · [Sequence study](../sequence/README.md)

This is a supplementary historical illustration. It covers all 50
complete weekly issues of 2026 through the study cutoff, from
January 1 to the issue beginning December 10. The forecasts are
expected numbers of reported M5+ events. A number such as 0.2 is
a mean count and is not a calibrated 20% probability. No model
was selected or refitted for these cities. These results cannot
establish the time or location of a future earthquake.

## Two meanings of inside a circle

* Forecasts sum the equal-area cells with centers at most 150 km
  from the earlier city coordinates. All maps use the same cells.
* The exact city outcome uses catalog epicenters within 150 km.
  There are 38 city and event incidences across 1,200 city-weeks.
  Map labels use the forecast grid instead. They sum to 34.
  Twelve city-weeks differ because some cells straddle the edge.

The issue date is the start of a seven-day interval, inclusive at
00:00 UTC and exclusive at the next issue. The global replay has
1,949 M5+ events. City circles can overlap. No score on this small
illustrative panel should substitute for the global score.

## Reading the data

In results.json, the revised and delayed arrays use the index order
issue, city, method. Dates, cities and methods define their order.
The two scenarios share outcomes and Soon forecasts. They differ
in the simulated availability of recent reports to the corrections.
The nine forecasts are Soon, activity and two-part Makoto, sequence
ridge, CART, Makoto and its no-history refit, followed by the regional
and unselected unrestricted Makoto adjustments from the earlier study.

The terms arrays use the order issue, city, group. The eight signed
contributions sum to the expected count difference between sequence
and activity Makoto. Use the [previous helper](../sequence/example.py)
to allocate clipping proportionally across log terms. For each cell,
multiply each log term by (m − b) / log(m / b), its logarithmic mean,
equal to b on ties. Here m is the sequence count and b the activity
count. Sum each column over the chosen cells. The first term is
the ridge step. The remaining seven correspond to the ordered
[Makoto search groups](../sequence/trail.py). These contributions
describe a fixed fit with correlated predictors. They cannot identify
physical causes or the unique value of an input.

In maps.json, cells are sorted by global id within each city.
The revised and delayed arrays use the order issue, city, cell,
method. The last dimension contains Soon and sequence Makoto.
The counts array uses issue, city, cell. In results.json, counts
instead uses issue, city and records the exact epicentral count.
All output rates and terms are rounded to 12 significant digits.

## Chosen examples

Order all 1,200 city-weeks by **total count log score gain of
sequence Makoto over Soon** across their selected grid cells.
With observed cell count y, sequence mean m and Soon mean b, sum
y log(m / b) + b − m including empty cells. Resolve ties by earlier
issue and then original city order. The worst, typical and best
examples use zero-based ranks 0, 599 and 1,199. Each entry of cases
contains the issue index, city index and gain in nats. Selection
is identical before and after export rounding.

| Scenario | Best | Typical | Worst |
| --- | --- | --- | --- |
| Revised | Tokyo, Oct 1 (+0.237220) | San Francisco, May 14 (+0.000242) | Port Vila, May 14 (−0.639571) |
| Delayed | Los Angeles, Nov 26 (+0.161815) | Quito, Jun 25 (+0.000205) | Port Vila, May 14 (−0.643466) |

These examples were chosen after inspecting the global study.
The exact and grid counts agree in these six examples. The two
typical examples have zero events. Both get a small positive gain
from reducing the expected count.

## Reproduce and verify

From the project root, run the following without extra dependencies.

```sh
w=research/makoto-local/weekly
python3 -B "$w"/verify_weekly.py
python3 -B -m unittest discover -s "$w"
```

These checks work from a standalone copy of the weekly directory.
If the earlier neighborhood results and local catalog are present,
the verifier additionally compares the panel and independently
recounts exact epicenters and gridded events. Regeneration requires
the [sequence replay caches](../sequence/METHODS.md), including
the optional 2026 rows. The export checks all nine global issue
scores against the locked replay, checks city membership using the
earlier neighborhood code and compares earlier Poisson transforms.

```sh
export PYTHONDONTWRITEBYTECODE=1
export OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1
p=.cache/loading/py/bin/python
"$p" research/makoto-local/sequence/trail.py extension
"$p" "$w"/export_weekly.py
```
