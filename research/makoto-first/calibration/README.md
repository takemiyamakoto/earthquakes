# Can a conventional curve improve the earlier forecasts?

**No model met the reliability rule at any horizon.** A smooth curve
trained on earlier forecast errors improved both proper scores for
Soon at 1 and 7 days. It worsened both for the previous two-part
Makoto, ridge and CART models at all three horizons in 2014–25.
Every expected count stayed fixed. This comparison isolates a change
in the chance of at least one reported M5+ event per cell.

[Plan](PLAN.md) · [Lock](lock.json) · [All bands, scores and ranges](tables.md)
· [Methods and commands](METHODS.md) · [Fixed groups](tails.json)

## Main replay

The conventional control first softens very large probabilities,
then uses a regularized spline fitted on earlier occupied and empty
cells. It refits every two years. Positive changes favor the curve.
Brier changes are per million cell forecasts, log gains in nats per
occupied cell and band changes in absolute error per occupied cell.
Each row compares against that model's original probabilities.
Soon has identical inputs in both scenarios.

| Model | Days | Reports | Brier | Log | Band | Brier years won |
| --- | ---: | --- | ---: | ---: | ---: | ---: |
| Soon | 1 | Both | +0.030272 | +0.003365 | +0.018871 | 9/12 |
| Soon | 7 | Both | +0.138057 | +0.001844 | +0.009484 | 9/12 |
| Soon | 30 | Both | −0.361967 | −0.001169 | +0.008242 | 2/12 |
| Makoto | 1 | Revised | −0.003715 | −0.004276 | −0.019135 | 3/12 |
| Makoto | 1 | Delayed | −0.004501 | −0.004396 | −0.022003 | 3/12 |
| Makoto | 7 | Revised | −0.015940 | −0.004487 | −0.018654 | 5/12 |
| Makoto | 7 | Delayed | −0.013764 | −0.004082 | −0.012997 | 6/12 |
| Makoto | 30 | Revised | −0.269393 | −0.000684 | +0.017595 | 4/12 |
| Makoto | 30 | Delayed | −0.276591 | −0.000741 | +0.016413 | 4/12 |

For Soon the daily log gain had a positive 95% range by year
[+0.000628, +0.006075]. The two-year range included zero
[−0.000149, +0.006954], as did the weekly two-year range
[−0.000285, +0.004162]. For delayed daily Makoto, both the Brier
and log ranges stayed negative by year and by two-year block. The
earlier 1- and 7-day corrections already used fitted probability
curves. The same extra adjustment can have different effects on
those forecasts and on Soon's simpler conversion.

## The upper tail changed across periods

Keep membership fixed at the **original** ≥50% chances for 30-day
Makoto with delayed reports. The first number in the occupied column
counts cell forecasts with at least one event.

| Period | Occupied | Observed | Original mean | New mean |
| --- | ---: | ---: | ---: | ---: |
| 2008–13 | 149/254 | 58.66% | 71.16% | 56.52% |
| 2014–25 | 131/187 | 70.05% | 70.08% | 57.50% |
| Partial 2026 | 24/42 | 57.14% | 69.46% | 59.35% |

In 2014–25 this group contributed −0.165190 of the −0.276591 Brier
change. The aggregate ten-band error improved even as the original
high group became substantially underconfident. Only 130 forecasts
remained in the high band, with 99 occupied. In 2026 the original
high group contributed +0.410043 to a net gain of +0.280206.
There were just 11 complete 30-day issues. The full-grid log gain
was +0.002005 and band error worsened by 0.008466. The 2026 Brier
changes at one and seven days remained negative in both scenarios.

## Rare occupancy

In 2014–25, 547,648,953 delayed daily Makoto forecasts started below
0.01%. They contained 1,775 occupied cells. Summed chances rose from
1,619 to 1,631. Most of the overall log loss came from the middle
group between 0.01% and 50%, contributing −0.004168 of −0.004396
nats per occupied cell. The [supplementary decomposition](TAILS.md)
does not change the decision.

In 2026 the lowest fitted knot called for about a 15.2% increase at
very small daily probabilities with delays. The rule that a chance
cannot exceed the expected count capped 40,310,645 of 46,289,160
forecasts (87.08%). A probability correction alone has limited room
to increase occupancy at a fixed low mean.

All 72 summaries and 240 rolling coefficient vectors passed an
independent arithmetic check. The earlier scores matched to within
6.55 × 10⁻¹¹. These are exploratory replays of previously examined
catalogs. Simulated delays affect the added correction only.
The intervals describe sensitivity to calendar sampling. Real-time
availability and future performance remain untested.
