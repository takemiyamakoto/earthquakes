# Can Makoto Learn improve Soon?

**The new daily correction beat Soon in every year of the 2014–25 replay.**
Its gain was **+0.007231 nats per M5+ event**. About 90% of that gain
was already present with the new inputs and a linear fit. Makoto Learn
added a smaller, measurable advantage in the main comparison. The extra
advantage proved sensitive to the choice of time blocks and was unclear
in 2026. Weekly and monthly gains remain unproven.

[Open the offline comparison](index.html) · [How to read it](VIEW.md) ·
[All results](results/summary.md) · [Reproduce](RUN.md) · [Journal](JOURNAL.md)

This is an **exploratory** study on previously inspected, revised catalogs.
It passed the [planned criteria](PLAN.md) for advancing to a prospective
test. It gives no assurance about the time or location of a future
earthquake. The live system, previous showcase and frozen tests are unchanged.

## Why ridge won last time

In the [first study](../showcase/README.md), daily ridge scored +0.001516
over Soon and the rectified Makoto model scored +0.000830. The difference
was 14.28 total nats. Of this, 9.57 came from how the models divided the
forecast among recently active cells. Three checks help explain the gap.

* Ridge kept twelve slopes. Makoto's two sampled directions plus a few bends
  could represent only 75.3% of the weighted variation of the uncapped
  ridge correction on average. This is a measure of representation.
* The average cosine between consecutive ridge slope vectors was 0.983.
  The comparable measure for the two sampled affine proposals was 0.206.
  One alternate draw narrowly beat ridge. The original selection was
  sensitive to which examples the search saw.
* Compressing first cost 10.56 nats and introducing bends cost another
  3.71. Reversing the order changed the attribution. Adding the original
  bends to all twelve slopes at ridge's strength and refitting cost 10.75
  nats, or −0.000516 per event with a time-block range of −0.001261
  to +0.000107. The point change was negative at all three horizons under
  all four common schedules, with every range covering zero in 2014–25.
  The daily sign reversed in the short 2026 extension.

The [diagnosis](diagnosis/README.md) and [nested control](diagnosis/CONTROL.md)
implicate both lost linear information and poorly transferring bends.
Their effects interact, so the two paths do not identify unique causal
shares. This diagnosis concerns the earlier correction to Soon. The
earlier evidence for Makoto bends in Outlook concerns a separate model.

## New ways to use Makoto Learn

[Soon](../../docs/soon.md) combines two sequence forecasts and forests of
decision trees using the smaller and older catalog records. Its tree
corrections use a different learner from Makoto. Retain Soon's full
expected count in every cell as the starting point.
Fit all 16 standardized slopes in each of two populations. Near recent M4+
reports, integrate an activity kernel over the cell and describe sequence
age, concentration and alignment. Elsewhere, learn recurring local and
regional forecast errors from earlier blocks. These inputs describe
catalog patterns and do not establish a triggering mechanism.

The key change is **what Makoto learns**. Give the search residual rate
errors averaged over 512 groups of equal fitted exposure. Each training
row contributes, including cells without events. Two deterministic
partitions supply different views of the same history. The pinned crate
searches for axis splits, oblique partitions or short chains of rectified
units. Project each proposal off the linear fit. Then estimate its
remaining contribution from the original count likelihood, with
shrinkage and caps. An ordinary regression tree (CART) goes through the
same procedure. A separate variant holds regional recent-activity
totals fixed after fitting.

[Methods and equations](METHODS.md) · [Activity features](TRIGGERS.md) ·
[Makoto API and rule format](SEARCH.md) · [Saved fits](results/models)

Training began with 2000–03. On 2004–13 the unrestricted Deep model led
the four eligible designs at 24 hours with +0.002417 nats per event,
below the eventual usefulness threshold. Its weekly development gain
was negative. We [locked the daily winner](results/choice.json) for all
horizons before computing the new 2014–25 scores. Each two-year refit
uses completed earlier forecast windows. No later tuning or model
substitution occurred. All 18 versions, including controls and single
partitions, are reported.

## The main replay

Positive differences favor Deep. Scores include all empty cells and the
expected-count penalty. Parentheses give paired 95% ranges from 2,000
resamples of geographic regions crossed with quarters. Each comparison
uses identical outcomes, schedules and earlier Soon forecasts.

| Horizon | Events | Deep minus Soon | Deep minus ridge | Deep minus CART |
| --- | ---: | ---: | ---: | ---: |
| 24 hours | 20,821 | **+0.007231** (+0.005207, +0.009328) | **+0.000712** (+0.000183, +0.001225) | **+0.000698** (+0.000162, +0.001252) |
| 7 days | 20,761 | +0.000951 (−0.002681, +0.005046) | −0.000376 (−0.002237, +0.001437) | +0.000211 (−0.001723, +0.001919) |
| 30 days | 20,550 | −0.001246 (−0.004936, +0.002444) | −0.000267 (−0.001738, +0.001136) | −0.000143 (−0.001618, +0.001253) |

The daily replay covered 4,383 midnight UTC issues and 571,508,136 cell
forecasts. Ridge gained +0.006519 and CART +0.006533 over Soon. The
Makoto axis tree gained +0.006314, oblique search +0.006640 and Deep
with regional totals held fixed +0.004091. All ten [decision checks](results/verdict.json)
passed for the selected model, including the daily gain threshold of
0.005. The weekly and monthly checks only required point estimates of
at least zero and −0.005 respectively. Removing the ten busiest
region-quarters turned the weekly gain negative.

**What can be credited to Makoto?** The incremental daily gain over the
matched ridge is 9.85% of the total gain over Soon, split nearly equally
between the two populations. Of the gain over CART, 83% came from
outside the recent-activity group. This compares complete search and
refitting procedures. The result gives no separate estimate of how
much any individual new feature contributes.

## Where the daily gain came from

* **Score.** Soon scored −149,865.48 and Deep −149,714.93. Of the
  150.55 nats gained, 146.12 came from [relative placement within each
  day](results/allocation.json) and 4.43 from worldwide daily totals.
  A different accounting splits the event log terms from the penalty.
  The first and repeat log terms fell 5.70 and 5.58 nats. The penalty
  improved by 161.83. These are two identities for the same gain.
* **Geography.** Within the 9,946 events near recent activity the
  gain was +0.011523, compared with +0.003305 among 10,875 elsewhere.
  Within the overlapping deep Slab2 footprint it was +0.006665 on
  5,726 events. These are within-group scores. Longitude sectors
  measure consistency across the globe, without holding out entire
  regions from training.
* **Stability.** Deep beat Soon, ridge and CART in 12, 10 and 9 years
  respectively, and each in all four longitude sectors. Removing the
  busiest region-quarter left +0.007142 over Soon. Removing ten left
  +0.006530. [Leaving out any year](results/stability.json) kept all
  three pooled comparisons positive. Resampling whole years also favored
  Deep. A stricter [post hoc check](DELAYS.md) resampling just six full
  two-year windows gave −0.000002 to +0.001442 over ridge and +0.000272
  to +0.001243 over CART. The ridge result is sensitive to dependence.
* **Delayed reports.** Moving recent locations and magnitudes and
  delaying their availability lowered Deep's gain against Soon to
  +0.004826 (+0.002767, +0.006878). The matched delayed fits still
  trailed by 0.000748 for ridge and 0.000888 for CART. This stress test
  holds the upstream historical grids fixed. Actual issue-time data
  revisions remain unknown.
* **Occurrence.** Within the top 5% of area, misses fell from 1,504
  to 1,485. Mean Brier loss per million cell forecasts fell from 30.279
  to 30.254. Band error rose slightly from 0.07924 to 0.07970. For the
  457 Deep forecasts at or above 50%, the mean chance was 70.2% while
  263 (57.5%) recorded an event. The global expected count decreased
  from 20,512.35 to 20,350.52, 2.26% below the recorded count. A better
  count score does not guarantee good calibration in every band.

The [local examples](results/scenes.json) make the distinction concrete.
On 10 February 2021 at 22.78° S, 171.15° E, the cell with the largest
absolute contribution on the best day gained 2.940 nats over Soon and
lost 0.086 against ridge. It recorded 13 events on just 0.00686 expected
by Deep. On 30 July 2025 at 52.03° N, 160.36° E, [the traced rule](results/examples.json)
cut ridge's 10.154 expected events to 9.180. Soon expected 11.190 and
12 were recorded. That correction made the score worse.

## The separate 2026 replay

Through 21 December, across 355 daily issues and 1,971 events, Deep
gained **+0.013395** (+0.007082, +0.020473) over Soon. The difference
from ridge was +0.000098 (−0.001358, +0.001731), and from CART
−0.000670 (−0.002398, +0.000914). Deep trailed CART in all four
sectors, with its losses concentrated near recent activity. Among
53 high-probability cell forecasts the estimated mean was 71.8% and
21 recorded an event. Weekly and 30-day gains over Soon were −0.000838
and −0.001430. A single partial year cannot validate incremental skill.

## Verification and next test

A second fit reproduced each of the 36 component models and associated
gains for the main replay byte for byte. The [independent NumPy calculation](results/independent-replay.json)
recomputed all 324 model and block comparisons and their two parts,
with maximum discrepancy 2.92 × 10⁻¹² total nats. It shares the original
inputs and fitted parameters. [Removing 201,050 future records](results/prefix.json)
changed none of 14,082,336 predictions tested at 1 January 2014 with
upstream forecasts and fitted rules fixed. The archived inputs and
earlier release passed their checksum checks.

The next scientific step is an [independent prospective test](PROSPECTIVE.md)
using as-of reports, common baselines and genuinely unseen, unreserved
years. Failure against either matched learner would defeat the incremental
Makoto claim. This draft has not been registered. No 2027 event was
accessed and no live forecast was changed.

Data come from [USGS ComCat](https://earthquake.usgs.gov/data/comcat/).
The [earlier input record](../showcase/PREPARE.md) documents coverage,
source terms and gaps, including a narrow historical magnitude gap below
4.8. The Slab2 subset is used only for evaluation. See [source credits](../showcase/CREDITS.md),
[checksums](inputs.json) and the [code license](LICENSE).
