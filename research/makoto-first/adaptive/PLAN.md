# Which disagreements should move a forecast?

29 December 2026 UTC. Exploratory research on previously inspected
periods. Hash before constructing any new forecasts. Earlier studies
already reported that a longer forecast's contrast with the current
one-day rate helped weekly placement. Earlier two-part Makoto applied
different corrections to expected first and repeat counts. Its
2014–25 gains over controls had uncertain breadth and did not carry
consistently to the partial 2026 replay.

## Proposal

Use that two-part forecast as the common offset and keep it unchanged
outside the previous dynamic population. Inside, use **signed
disagreements as actions**. A zero disagreement cannot change a
prediction through its associated weight. Learn how strongly to act
as a function of the same four issue-time variables for every action
and all three horizons. These variables are the logged Soon daily
average, recent M4+ count, contrast with folded Outlook and share
of regional Soon activity. Quantize into 16 fixed bins per variable.

Actions are (1) contrast of today's one-day vs horizon-average Soon
rate relative to the regional contrast, with change from the previous
daily issue at one day, (2) two-part Makoto vs Soon, (3) two-part vs
direct Makoto, and (4) current Soon vs steady daily rate. The first
action uses only forecasts whose origin is at or before this issue.
No future morning's forecast enters. Use bounded fixed quantization.

Fit a varying-coefficient ridge starting from zero. For each action
group the four conditioning variables by **directional information**,
the earlier expected count times squared disagreement. A group tells
Makoto Learn how the count score would change by moving along this
action, after removing the common ridge update. Use the pinned
four-input executable from the prior study for Deep, ReLU and Geometry
and its matched CART comparison. Refit the resulting gate functions
jointly after projecting off the full linear model. Re-estimate the
ridge, gates and nonlinear terms after removing action 1. This
ablation measures its value conditional on all other inputs.

## Data boundaries

Start with the 2008–09 rolling forecast archive. Train on completed
earlier two-year blocks, pooling both reporting scenarios and all
three horizons with weight one sixth per copy. Include all cells
including zeros. Fixed cells receive the original two-part rate, so
their incremental score is exactly zero. Score global M5+ counts
at 1, 7 and 30 days with the earlier nonoverlapping windows. The
delayed simulation only affects the historical correction. No new
catalog, external source, reserved events or production changes.

Evaluate both a bounded direct adjustment and a redistribution that
retains the baseline dynamic mass within each Grid(18) region at
each issue. In 2010–13 choose the policy with the higher worst-case
Makoto gain over the unmodified two-part method across six scenarios.
Break ties toward regional conservation. Lock the design, code and
development results before processing new 2014–25 predictions.
Then evaluate through December 21, 2026 separately. Keep every
comparison. No switching after the lock.

## Decision

Use count log score including expected counts on every cell,
dividing paired total differences by recorded events. Require
positive lower 95% bounds using both paired region-quarter draws
(2,000 draws, seed 3) and exhaustive whole-window draws against
Soon, the earlier two-part Makoto, its corresponding ridge and CART
and the new matched ridge and CART on every horizon and in both
reporting scenarios. Require the point advantages again in partial
2026. Inspect earlier fully independent ridge and CART corrections
as additional controls. Count years won and sensitivity to dominant
blocks. To claim extra value for the temporal action, require both
main lower endpoints to exceed zero against the refit with that
action removed, plus positive 2026 gain. Separately disclose each
case. These tests cannot establish prospective reliability.
