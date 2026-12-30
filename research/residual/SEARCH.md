# How Makoto Learn supplies the new terms

The [search wrapper](src/search.rs) calls the public
[Makoto Learn search](https://github.com/soramitsu/makoto/tree/34c6addbe54fd512d2ae5daaf1976ceb3d33be471ddd9072ca2253d37d636da5/crates/makoto-learn/src)
on training groups. Each group supplies 16 coordinates and a continuous
residual. Clip standardized coordinates to ±4 and multiply by 512. Multiply
the residual, bounded at ±2, by 65,536. Round both to the nearest integer
with half steps away from zero. Each group carries equal weight in search.
The rate fit returns to individual cell-issues.

The pin internally shuffles, fits and refits. At most 512 groups go into a
search, so every group participates in the refit and the deep search's
direction screening. From the distinct feasible models returned by each
search, take the largest capacity up to depth three. The searcher's
integer error ranking does not choose that depth. The saved trials retain
capacity, rejection and refit errors, including depths outside our cap.

| Family | What Makoto searches | What the rate fit uses |
| --- | --- | --- |
| Tree | Thresholds on individual coordinates | One indicator per terminal leaf |
| Geometry | Thresholds on axes, signed pairs, absolute values and maxima of two forms | One indicator per terminal leaf |
| Deep | Chains of two or three rectified units with input skips and feedback from the preceding activation | Each hidden activation divided by 512 |

Both tree searches maximize the reduction in squared error at each split,
then use integer midranges in the leaves. Opposite binary labels in every
leaf would yield identical midranges and could collapse useful splits.
Continuous targets permit different leaf values. An empty search or
unsplit tree supplies no extra coefficient.

## Read a stored proposal

A form contains an integer bias and sparse pairs of zero-based index and
weight. Add the weighted integer inputs to the bias. For a split, take
the maximum if two forms are present. Follow the left branch on equality
or smaller values. Slots run left to right, starting at zero. For a chain,
rectify each form at zero and append its **integer** result to the inputs
at index 16, then 17 and so on. Scale only the copy supplied to the
rate fit. The stored leaf midpoints, final readout and divisor describe
Makoto's original integer model. They never set a rate directly.

Synthetic checks compare the exported proposals against the crate's own
integer predictions, reverse the ranking, exercise folded boundaries
and verify the fallback for a constant target.

## Independent inference check

[The NumPy implementation](independent.py) reads the shipped rules and
cached exposure tables. It recomputes the forecast grid's region IDs,
the training population and its exposure-weighted moments using earlier
blocks, the activations and linear projections for both partitions, and
the resulting log-rate adjustments. For locally constrained variants it
checks that each issue retains Soon's active total within every region.
It checks both components of the count gain and their sum against Rust
for all 18 methods, with absolute tolerance 10⁻⁷ nats per two-year block.
The inputs and trained parameters are shared. The calculation uses no
Rust prediction or scoring functions.

During development an independent check on the initial 30-day CART
control found that deserializing the standard deviation 0.41621793230647364
as 0.4162179323064736 moved a zero input across a split. In that initial
fit this changed 117,856 background-cell routes and 0.677 total nats.
The workspace requires binary64 round trips. Separate Rust and Python
tests retain this example.

Run the Python tests from the project root with Python 3.11+ and NumPy
1.26 or later. After the corresponding original runs, use these commands
to compare against the saved check reports. Omitting `--check` permits
creating a missing report once.

```sh
python3.11 -B -m unittest research.residual.test_independent
python3.11 research/residual/independent.py dev --check
python3.11 research/residual/independent.py replay --check
python3.11 research/residual/independent.py extension --check
```
