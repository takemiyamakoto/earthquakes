# How much do the extra nonlinear corrections align with residuals?

Diagnostic added after seeing aggregate results, attribution and linear
refits. Before computing this decomposition, specify the exact identity
for each already fitted model. No parameter or change in shrinkage
will be fitted. For each issue and cell, take the archived ridge
expected count r, recorded count y, and the log-rate difference d
between the nonlinear forecast and ridge. Record two quantities,

    alignment = (y − r) d
    cost      = r [exp(d) − 1 − d].

Then the count gain over ridge is alignment minus cost. The cost
is always nonnegative. It is a consequence of the count score and
the size of the rate changes. It is unrelated to the ridge training
penalty. The sign of alignment concerns agreement with held-out
residuals at the recorded forecasts. Positive alignment alone need
not pay the cost of changes.

Use the existing Makoto mix, matched CART and full ridge forecasts
on the unchanged dynamic and fixed populations. Reconcile all gains
against saved per-block component scores. Report all horizons in
2014–25 and partial 2026 in both reporting scenarios. Normalize by
all events within a period and horizon. No growth or attenuation
of a proposed rule will be tested. This is a post hoc description.
