# Follow-up on the conflicting binary and count scores

The first decomposition revealed a positive 2026 binary log gain against
matched ridge even though count gain was negative. This second accounting
is explicitly post hoc. Seal this note before calculating the cross terms.

Use the same data, periods and assumptions as PLAN.md. Compare Makoto to
both ridge references and the matched ridge to the anchor. At frozen
forecasts break the gains down by observed cell count 0, 1, 2–4, 5–9 and
10+. Report the exact change from binary to count log scores by separating
the extra copies of the occupancy log ratio, the log ratio of conditional
positive means weighted by all events, the change of expected counts and
the subtraction of empty-cell binary log contributions.

For anchor to matched and matched to Makoto cross the two order-averaged
forecast components with the first-observed-event log, repeat log and
exposure terms. Verify both margins against results.json. Include all
issues and cells and change no forecasts. Outcome-based bins describe
where scores arose. They cannot be used to select a forecast in advance.
