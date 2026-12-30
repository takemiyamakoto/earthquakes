# Does the path of a forecast help?

[Plan](PLAN.md) · [Development choice](results/choice.json) ·
[Methods and rerun](METHODS.md) · [2014–25](results/replay.json) ·
[Partial 2026](results/extension.json) · [Area test](results/coverage.json)

**Seven-day Makoto improved on matched ridge and CART under both
reporting scenarios in 2014–25.** The weaker daily results and
uncertain advantages over earlier Makoto forecasts limit the claim.
These are exploratory historical comparisons on previously examined
years. They provide no basis for a forecast deployment or statements
about future event times.

Start with the fifth study’s activity Makoto count and ask whether
the sequence is subsiding or growing again. At each issue, use
snapshots of daily forecasts up to 84 days ago, weekly report counts,
and errors in earlier daily forecasts with a full extra day for
reporting. Makoto Learn searches for nonlinear combinations. The
matched ridge and CART see the same predictors and earlier outcomes.
All three already contain Makoto through the starting forecast.

## Historical count scores

Nats per reported M5+ event over Soon. Positive favors the model.
Score all 130,392 cells, including zeros. The last column removes
the trailing path and refits Makoto on current inputs alone.

| Period | Reports | Days | Events | Starting model | Ridge | CART | Sequence Makoto | Without history |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014–25 | Revised | 1 | 20,821 | +0.009755 | +0.009820 | +0.009548 | +0.009056 | +0.009423 |
| 2014–25 | Revised | 7 | 20,761 | +0.006628 | +0.006883 | +0.006875 | +0.008453 | +0.007252 |
| 2014–25 | Revised | 30 | 20,550 | +0.007052 | +0.007337 | +0.008271 | +0.008096 | +0.007352 |
| 2014–25 | Delayed | 1 | 20,821 | +0.009608 | +0.009429 | +0.009508 | +0.009084 | +0.009272 |
| 2014–25 | Delayed | 7 | 20,761 | +0.007702 | +0.008308 | +0.008716 | +0.010129 | +0.008642 |
| 2014–25 | Delayed | 30 | 20,550 | +0.006322 | +0.006375 | +0.006930 | +0.007411 | +0.007172 |
| 2026 | Revised | 1 | 1,971 | +0.014089 | +0.015804 | +0.016540 | +0.015444 | +0.013977 |
| 2026 | Revised | 7 | 1,949 | +0.004617 | +0.006010 | +0.006649 | +0.007374 | +0.004717 |
| 2026 | Revised | 30 | 1,839 | +0.004941 | +0.002658 | +0.003192 | +0.005503 | +0.005713 |
| 2026 | Delayed | 1 | 1,971 | +0.016605 | +0.018444 | +0.019810 | +0.019396 | +0.017145 |
| 2026 | Delayed | 7 | 1,949 | +0.004421 | +0.006049 | +0.007183 | +0.007794 | +0.004773 |
| 2026 | Delayed | 30 | 1,839 | +0.004130 | +0.002174 | +0.002717 | +0.005070 | +0.005135 |

## What did Makoto add at seven days?

Differences favoring sequence Makoto in 2014–25, with paired 95% ranges.

| Reports | Comparison | Gain | Region-quarter | Two-year windows | Years won |
| --- | --- | ---: | --- | --- | ---: |
| Revised | Ridge | +0.001570 | +0.000492 to +0.002753 | +0.000643 to +0.002449 | 9/12 |
| Revised | CART | +0.001578 | +0.000970 to +0.002182 | +0.000948 to +0.002188 | 11/12 |
| Delayed | Ridge | +0.001821 | +0.000820 to +0.002872 | +0.001192 to +0.002398 | 12/12 |
| Delayed | CART | +0.001413 | +0.000808 to +0.002011 | +0.000881 to +0.002073 | 11/12 |

Leaving out any one region-quarter or two-year period preserved
all four advantages. However, both ranges included zero against
the earlier regional Makoto model, and every whole-window range
against the no-history refit included zero. The nonlinear method
showed a stronger result than the new information alone.

The revised weekly gain over the starting forecast came from
+16.67 nats on first events, +97.90 on repeats and −76.69 for
additional expected counts. With delays the terms were −19.42,
+73.61 and −3.80. The extra repeat score matters because many
events can occupy the same cell and issue.

## Does the lead repeat?

The 2026 replay covers 50 complete weekly issues through the
December 21 cutoff. It contains 1,949 events. The sequence
model expected 1,939.85 revised and 1,931.65 delayed, compared
with Soon's 1,965.23. The table gives the **sequence minus
comparison** count score, in nats per event. Compute the differences
before rounding. The last columns are total 2026 gains in nats.

| Comparison | 2014–25 revised | Delayed | 2026 revised | Delayed | 2026 total revised | Delayed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.008453 | +0.010129 | +0.007374 | +0.007794 | +14.372 | +15.191 |
| Two-part Makoto | +0.001711 | +0.002785 | +0.002456 | +0.002982 | +4.786 | +5.811 |
| Activity Makoto | +0.001825 | +0.002427 | +0.002758 | +0.003374 | +5.374 | +6.576 |
| Selected regional Makoto | +0.001421 | +0.002633 | +0.000861 | +0.001644 | +1.678 | +3.205 |
| Unselected unrestricted Makoto | +0.000452 | +0.001798 | +0.000661 | +0.001603 | +1.289 | +3.124 |
| Matched ridge | +0.001570 | +0.001821 | +0.001364 | +0.001746 | +2.659 | +3.402 |
| Matched CART | +0.001578 | +0.001413 | +0.000725 | +0.000612 | +1.414 | +1.192 |

Both primary paired ranges and the partial 2026 point comparison
favored Makoto against Soon and its matched controls at seven days.
The partial-year ranges against those controls still included zero.
Comparisons with earlier Makoto forecasts did not clear the stricter
[decision](results/verdict.json). No horizon passed every test.

## Did it improve placement at fixed area?

In the highest-ranked 6,520 cells per issue (about 5% of the globe),
weekly sequence Makoto missed 1,636 of 20,761 events in 2014–25
under either reporting scenario. Soon missed 1,668. Activity Makoto
missed 1,637 revised and 1,636 delayed. Through partial 2026,
sequence Makoto missed 131 revised and 133 delayed. Soon missed 155
and the activity offset missed 131 and 132. Nearly all of the
improvement on this area measure came from the starting forecast.
A better count score can reflect changes inside the same selected
area. See the [complete hit and miss counts](results/coverage.json).

## Audit

The [2012–13 development comparison](results/dev.json) selected
half strength before historical replay. The score tables retain
full strength, all controls, year totals, raw scores, exposures,
sensitivity to dominant blocks and first and repeat terms. Delays
are simulated and Soon is fixed. Actual historical revisions
cannot be reconstructed. Overlapping horizons and reporting
scenarios are dependent. The intervals do not correct for searching
across studies. This experiment evaluates counts and ranking only.

Run `python3 -B research/makoto-local/sequence/verify.py` for the
portable checks. The [methods](METHODS.md) describe the complete
rerun with the earlier archives.
