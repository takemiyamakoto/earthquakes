# Does the spring–neap cycle explain the M2 reversal?

**The deep M2 preference shifted by 5.40 hours. Giving reinforcing and
opposing parts of the cycle equal weight left a shift of 5.35 hours.**
The deep stress average went from positive to negative in both halves.
The changing proportion of events in each half actually reduced the
overall decline slightly.

We also reran the [hydraulic model](hydraulics.md) with all 16
combinations of the four tides. Removing the nonlinear response
involving both M2 and S2 changed the simulated M2 gap by less than
0.001 Pa. A more flexible timing model could reproduce a reversal when
allowed to change between eras. The four main tides did this on their
own. Adding interactions made earthquake timing scores worse in all
six omitted regions for that model.

This is an exploratory comparison using the same 212 earthquakes.
Catalog times and mechanisms are observed. Local pressure, tidal
stress and the timing preferences we fit are model quantities.

![Deep M2 stress changes sign in both halves of the cycle. A model with a steady response misses the reversal, even with the interactions.](beats.svg)

## Separating the two halves of the cycle

M2 and S2 drift in and out of alignment over about **14.77 days**.
We use the phases of their modeled ocean-loading stresses on each
catalog mechanism. These can differ from the phases of local sea
level and from the astronomical alignment. We call the half when
the stress waves are within a quarter cycle of one another
*reinforcing*. In the other half they oppose one another.

An event's M2 excess is the modeled Coulomb stress from M2 at its
centroid time minus the mean of 127 times across its UTC year,
including the centroid time. Positive values favor slip relative
to those times. The **gap** subtracts the shallow mean (over 0 through
40 km) from the deep mean (over 70 through 150 km) in each cell.
We keep the [earlier event selection and cell weights](m2.md#calculation-and-checks).
For the two halves separately, we renormalize these event weights
within each depth band and era. Some cells have no events in a half.

| Deep M2 excess | 1986–99 | 2000–13 | 2014–25 | Last minus first |
| --- | ---: | ---: | ---: | ---: |
| Reinforcing | +679 Pa | −98 Pa | −143 Pa | −822 Pa |
| Opposing | +566 Pa | −83 Pa | −537 Pa | −1,103 Pa |
| Original mix | +612 Pa | −91 Pa | −302 Pa | −914 Pa |
| Equal mix | +623 Pa | −91 Pa | −340 Pa | −963 Pa |

The weighted share of deep events in the reinforcing half rose from
41% to 49% to 60%. Its share of comparison times stayed close to 50%.
Although opposing periods show a larger pooled decline, the difference
between declines is uncertain. The reinforcing decline minus the
opposing decline was +280 Pa, with a whole-year resampling range
of −1,710 to +1,161 Pa.

The [larger sample follow-up](opposition.md) repeats this comparison
with 341 additional earthquakes and examines how the solar and lunar
stress contributions combine.

To separate a change in mix from a change within each half, let p
be the reinforcing share, A the reinforcing mean and B the opposing
mean. The combined mean is pA + (1 − p)B. Average the two orders in
which we can change the shares and the means between endpoint eras.
The contribution from the mix is Δp times the average of the two
endpoint values of A − B. The rest is change within halves.

| First to last | Changing shares | Changing means within halves | Combined |
| --- | ---: | ---: | ---: |
| Deep | +47 Pa | −962 Pa | −914 Pa |
| Shallow | +10 Pa | −64 Pa | −54 Pa |
| Deep minus shallow | **+38 Pa** | **−898 Pa** | **−860 Pa** |

Numbers are rounded independently. Fixing the shares at exactly 50%
in every era is a different calculation. It gives a gap change of
−907 Pa, with a central 95% range from −1,606 to +462 Pa. Using
astronomical alignment before local stress resolution gives −891 Pa
at equal shares.

## Phase versus strength of the preference

Zero hours is the local M2 stress maximum for each mechanism. For
phase we average unit arrows and take the angle of the mean. Its
length R measures concentration, from zero when phases cancel to one
when they agree. For the equal mix we average the two complex means
before reading the angle. This avoids averaging clock times across
the wrap at half a cycle.

| Deep events | Early phase | Middle phase | Late phase | R, early / middle / late |
| --- | ---: | ---: | ---: | ---: |
| All | +0.78 h | +1.51 h | +6.19 h | .432 / .059 / .235 |
| Reinforcing | +0.23 h | −1.82 h | −5.44 h | .412 / .061 / .183 |
| Opposing | +1.12 h | +2.38 h | +5.58 h | .464 / .137 / .349 |
| Equal mix | +0.70 h | +1.47 h | +6.06 h | .427 / .058 / .251 |

The late values of −5.44 and +5.58 hours both lie near the trough,
half a 12.42-hour cycle from the peak. By the middle era the mean
arrows were already short. The equal-mix rotation has a 95th
percentile absolute deviation of 3.66 hours under year resampling.
These angles do not establish a change in a physical time delay.

## The same eleven locations

The separate halves have limited coverage. For each half only five
cells have deep events in both endpoint eras. All five show declines
in each comparison, but the two sets overlap at just one cell, centered
on 2° N, 127° E. To keep **all eleven**, we instead compare each event
to the 61–66 times on its own receiver and year grid that have the same
M2–S2 alignment half. This preserves every location, mechanism and era
weight. It changes only the reference mean.

| Cell center, latitude and longitude | Deep events, early / middle / late | Of these, reinforcing | Deep change, original | Deep change, same half |
| --- | ---: | ---: | ---: | ---: |
| −56, −27 | 3 / 10 / 16 | 0 / 3 / 10 | −319 | −324 |
| −30, −178 | 2 / 1 / 1 | 1 / 0 / 1 | −952 | −949 |
| −24, −176 | 1 / 1 / 4 | 0 / 1 / 0 | −427 | −442 |
| −16, 167 | 1 / 2 / 2 | 0 / 1 / 2 | −609 | −595 |
| −12, 166 | 2 / 1 / 3 | 1 / 1 / 0 | −807 | −832 |
| −7, 129 | 1 / 2 / 4 | 0 / 1 / 3 | −1,683 | −1,688 |
| −6, 130 | 2 / 4 / 1 | 0 / 2 / 1 | −2,137 | −2,093 |
| −6, 150 | 3 / 3 / 1 | 3 / 1 / 1 | −94 | −92 |
| 2, 127 | 8 / 5 / 4 | 3 / 2 / 1 | −1,061 | −1,055 |
| 3, 128 | 2 / 5 / 6 | 2 / 4 / 3 | −626 | −631 |
| 6, 127 | 4 / 3 / 4 | 3 / 1 / 4 | −1,625 | −1,631 |

Changes are in Pa. With this comparison the deep mean still fell at
all 11 locations and switched from positive to negative at six.
The M2 gap switched at four and its weighted change was −854 Pa.
The common sites are one-degree cells. The catalog does not identify
a single repeating fault at each site.

## Turning interactions on and off

**Interference.** For uncentered complex stresses M and S, the squared
envelope is |M|² + |S|² + 2 Re(S conj(M)). The last term gives the
sign used to split the cycle. This variation in amplitude exists even
when the two stresses add linearly.

**Fault response.** The [Rust runs](../research/loading/src/hydraulics.rs)
switch each of M2, S2, K1 and O1 on or off in shear, normal tension
and pressure forcing before integrating the history. Each of 212
receivers keeps the same preceding decade of earthquake steps and
the same pressure diffusion, variable permeability, effective normal
stress, healing, friction and creep. All 53,848 comparison values in
the all-tide and no-tide runs exactly replayed the previous histories.

Let L(A) be the time series of log rate with only the tides in set A
active. The pure M2–S2 interaction is

    L(M2,S2) − L(M2) − L(S2) + L(empty).

Subtract all lower-order terms from each larger subset in the same
way. To suppress everything involving both M2 and S2, remove the
pure pair and its terms with K1, O1 or both. Then normalize over the
127 times per receiver. All cases evaluate the same original stress
track, including for waves omitted from the forcing.

The full simulation gives a **−1.115 Pa** M2 gap change and **+0.196 h**
deep phase rotation. Removing all terms involving both M2 and S2, or
all interactions across all four waves, leaves those values unchanged
at this precision. The M2–S2 difference is smaller than the previous
[time-step sensitivity](hydraulics.md). Its fine-scale sign has little
meaning.

**Probability weighting.** Exponentiating log rates and normalizing
can create interactions even for a sum of separate log rates. We
therefore also decompose the expected stress after normalization for
each of the 16 runs. The pure M2–S2 term then contributes −0.00046 Pa
to the M2 gap change. The largest absolute pair contribution was
0.0026 Pa for M2 with K1. These are conditional expectations under
assumed fault parameters. A finite sample can depart substantially
from them.

## Can a flexible interaction model explain the change?

We tested a broader timing model that allows any phase of the
spring–neap response. Hold out each of six regions in turn, formed
by linking cells within 700 km. Estimate coefficients on the other
regions. In the steady model, give each era equal weight within
depth. In the second model, estimate a separate response in each
depth band and era. The latter can borrow the late-era change from
other regions.

| Response fitted in other regions | Deep M2 rotation | M2 gap change | Four-tide gap change | M2 cell error |
| --- | ---: | ---: | ---: | ---: |
| Steady, four main tides | −0.07 h | +5 Pa | +12 Pa | 1,351 Pa |
| Steady, with interactions | −0.04 h | +3 Pa | +11 Pa | 1,348 Pa |
| By era, four main tides | +5.33 h | −892 Pa | −1,060 Pa | 1,009 Pa |
| By era, with interactions | +4.95 h | −1,055 Pa | −1,095 Pa | 1,123 Pa |
| At catalog times | +5.40 h | −860 Pa | −993 Pa | — |

Cell error is the weighted root mean square error in the first-to-last
M2 gap change. **Both models that vary by era put a deep sign change
in every cell**, adding five extra deep switches and seven extra gap
switches. Neither steady model gives any. With separate eras, adding
interactions increased cell error by 114 Pa, with a paired spatial
range from a 43 Pa improvement to a 275 Pa loss.

| Added timing terms | Regions improved | Balanced gain in omitted regions | Gain omitting years | Range after shifting years and refitting |
| --- | ---: | ---: | ---: | ---: |
| Steady, beat alone | 4/6 | −0.0086 | −0.0104 | −0.0494 to +0.0096 |
| Steady, all interactions | 1/6 | −0.0992 | −0.0469 | −0.1254 to −0.0137 |
| By era, beat alone | 2/6 | −0.0575 | −0.0262 | −0.1066 to −0.0098 |
| By era, all interactions | 0/6 | −0.2996 | −0.1806 | −0.3136 to −0.1302 |

Gains are differences in natural log probability at the actual time
relative to the corresponding four main tides. Higher is better.
The balanced mean weights the six depth and era groups equally in
each cell, then applies the original cell weights. The full interaction
model also lost when scaled by the potential strength of interference
or when the added coefficients were reduced to one quarter. All four
models in the first table scored below uniform timing in omitted
regions. Greater flexibility can fit random phase variation.

**Time transfer.** Using only the first two eras to estimate the
response, the full interaction model put the late deep M2 mean at
+263 Pa, against −302 Pa at event times. The main tides alone gave
+267 Pa. The interaction model lost 0.051 natural log units per event
on the balanced late-era score. This uses the existing panel and its
weights, including known late receivers. The years have already been
examined. This is a retrospective check.

### Which frequencies count as interactions?

For unit local phase arrows m and s, let b = s conj(m). The difference
frequency b follows the spring–neap cycle. Its period comes from the
difference in the [NOAA constituent speeds](https://tidesandcurrents.noaa.gov/ofs/publications/CS_Techrpt_024_SkillAss_WLsCUs_2006.pdf#page=63),
30 − 28.9841042 degrees per hour. The expanded model adds b, the sum
m s and the two sidebands m² conj(s) and s² conj(m). These capture
quadratic cross-products and the new frequencies from modulating
either main wave by the beat. For example,

    m Re(b) = (s + m² conj(s)) / 2.

The four main terms already include s. Repeating it would give the
interaction fit a second copy of S2. Also, the nominal sideband speeds
coincide with other constituents in NOAA's table. Even a strong fit
there could have more than one physical origin.

The [timing code](../scripts/loading_beats_models.py) uses both
quadratures and the same weak-response approximation as the
[M2 study](m2.md#calculation-and-checks). For each term subtract its
mean over the 127 times and double the weighted training mean of the
centered event-time values to estimate its complex coefficient.
Sum the real inner products with the candidate phase arrows, then
exponentiate and normalize. Main coefficients stay identical when
adding interactions. The amplitude sensitivity multiplies each added
term by 2|M||S|/(|M|² + |S|²) before fitting and evaluation.

### Uncertainty and reproducibility

The [plan](../research/loading/beats-plan.md) records what was already
known. For the timing check we shared a random shift between all
events in each UTC year across all four frequencies and refitted the
regional comparisons 1,999 times. These shifts break main timing
preferences too. Their central 95% ranges describe a timing control.
They cannot isolate a causal effect. The separate spatial resampling
uses 1,999 draws of six regions with fitted scores fixed.

To assess coverage, resample whole years within eras 1,999 times and
rebuild the cell weights. A median of five cells remain complete. We
omit draws missing a required half instead of filling empty groups.
There were 1,976 usable draws for the deep comparison of halves and
1,966 for the equal-mix gap. The original M2 gap range was −1,566 to
+420 Pa. The limited number of events per location leaves substantial
uncertainty about individual fault responses.

Prepare the [hydraulic histories and local receiver file](hydraulics.md#reproduction).
The [scorer](../scripts/loading_beats.py) verifies the original
coefficients, panel, endpoint histories, gap and resampling range.
The [published results](../research/loading/beats-results.json) include
all subset contributions, sensitivity analyses and cell means. All
individual histories stay in the local cache.

```sh
export PYTHONPATH="$PWD/.cache/loading/transfer/lib" CUTDE_USE_BACKEND=cpp
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- beats > .cache/loading/beats-simulation.json
.cache/loading/py/bin/python scripts/loading_beats.py > .cache/loading/beats-replay.json
diff -u research/loading/beats-results.json .cache/loading/beats-replay.json
python3 scripts/loading_beats_plot.py > .cache/loading/beats-replay.svg
diff -u docs/beats.svg .cache/loading/beats-replay.svg
.cache/loading/py/bin/python -m unittest scripts.test_loading_beats
(cd research/loading && cargo fmt --check)
cargo test --release --locked --manifest-path research/loading/Cargo.toml
cargo clippy --release --locked --manifest-path research/loading/Cargo.toml --all-targets -- -D warnings
```
