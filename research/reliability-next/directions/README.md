# Search over pairs of predictors

This small, offline Rust executable reads one JSON batch on standard input
and writes one JSON batch on standard output. It has no catalog or time
input. The calling study is responsible for constructing the groups from
past data, estimating the count coefficients and scoring later issues.

From the project root with the pinned Makoto checkout from the earlier
[showcase](../../showcase/PREPARE.md) and a populated Cargo cache, run

```sh
cd research/reliability-next/directions
cargo fmt --check
cargo build --release --locked --offline
cargo test --release --locked --offline
cargo clippy --release --locked --offline --all-targets -- -D warnings
```

## Batch contract

Each element of the outer array contains 16–256 triples
`[first, second, residual]`. The two inputs are in [−4, 4] and the
continuous target in [−2, 2]. Each group has the same weight. Multiply
the inputs by 512 and the target by 65,536. Round to the nearest
integer, taking exact half steps away from zero. Input limits apply
before rounding. Any invalid group rejects the whole batch.

In each batch element the pinned
[Makoto Learn](https://github.com/soramitsu/makoto/tree/34c6addbe54fd512d2ae5daaf1976ceb3d33be471ddd9072ca2253d37d636da5/crates/makoto-learn)
search runs separately with the ReLU, Deep and Geometry architectures
and the accuracy objective. The crate deterministically shuffles the
groups and uses all supplied groups for its refit. Each search selects
the largest available capacity at most three among the distinct models
accepted by the crate. ReLU offers widths 1, 2, 4 and 8, so the largest
eligible width is two. Deep uses two or three sequential hidden units
and Geometry uses trees up to depth three. The search results only
supply basis functions. Neither the integer readout nor midrange leaf
values set the forecast rate.

For comparison, CART uses the same quantized triples and a depth cap of
three. The code uses exact rational comparisons of squared-error gains,
requires at least six input groups per leaf, keeps ties in the predictor
together and takes the first maximum in axis and ascending threshold order.
A split has to improve the fit. Each cut is halfway between adjacent
distinct values.

## Output and evaluation

Output preserves the batch order. Each object has four keys, `relu`,
`deep`, `geometry` and `cart`. Quantize the two inputs as above and
divide by 512 to evaluate any returned basis. All weights are unscaled.
Biases and cut values have already been divided by 512.

* ReLU and Deep each return `{"units":[...]}`. Iterate through the
  units in order and append max(0, b + w·x) to x after every unit.
  Earlier activations have zero weight for ReLU, whereas Deep can
  use them. The appended values are the basis columns.
* Geometry and CART each return `{"tree":...}`. A branch has keys
  `a`, `b`, `cut`, `left` and `right`. Compute the affine form `a`
  on the two inputs. When `b` is present and non-null use the larger
  of the two affine forms. Go left on equality or smaller values.
  An integer terminal gives the zero-based column of a one-hot
  indicator. Leaves are numbered consecutively from left to right.
* An empty unit list or null tree supplies zero columns. This also
  drops an unsplit tree, which would duplicate an intercept.

## Checks and timing

Tests exercise bounded input and rounding, tied cuts, minimum leaf
size, deterministic repeated fitting, constant targets and reconstruction
of the crate's predictions with the exported bases and original readouts.
The synthetic throughput run used Python's `random.Random(4)` to generate
100 independent tables of 256 rows each on a shared ARM Mac. One batch
took 12.03 seconds elapsed, 1.49 seconds user CPU and 7,815,168 bytes
peak resident memory. That measures only the executable, including JSON
I/O. The following reproduces the workload from this directory.

```sh
python3 -B - <<'PY' | /usr/bin/time -l target/release/directions >/dev/null
from random import Random
import json
r = Random(4)
print(json.dumps([[[r.uniform(-4, 4), r.uniform(-4, 4), r.uniform(-2, 2)]
                   for _ in range(256)] for _ in range(100)]))
PY
```
