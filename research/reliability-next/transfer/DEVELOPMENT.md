# Why uniform pair corrections lost to ridge in development

The [supporting study](PLAN.md) evaluates one way to reuse Makoto
Learn's earlier multivariate rules and shrink noisy pair contributions.
The uniform corrections from both Makoto and CART had already lost
to the stronger ridge in 2004–13. All estimates below are from that
development period, on 20,119 recorded M5+ events and all empty
cell forecasts.

## Loss of alignment and overlap between pairs

For a held forecast, start at new ridge expected count w. Let uⱼ be
the new pair's predicted log adjustment including the constant 0.8
and uniform 0.55 factors and the pair's individual clipping. Before
any clipping of the combined prediction, the change in count score has
a second-order approximation

    Σ (y − w) Σⱼ uⱼ  −  ½ Σ w Σⱼ uⱼ²  −  Σ w Σⱼ<ₖ uⱼuₖ.

The first term measures whether the proposed direction matches the
later residual. The next is the likelihood cost of the individual
adjustments. The last is the cost of overlap across pairs. All three
are computed on **forward-scored** exposures. The final column uses
the true capped log multipliers and exact count likelihood.

| Population and rules | Alignment | Individual cost | Overlap cost | Approximate gain | Exact gain |
| --- | ---: | ---: | ---: | ---: | ---: |
| Dynamic Makoto mix | −5.819 | 12.970 | 1.682 | −20.471 | −19.334 |
| Fixed Makoto mix | +9.065 | 8.032 | 3.261 | −2.227 | −2.114 |
| Dynamic CART | −1.989 | 33.977 | 2.168 | −38.134 | −36.978 |
| Fixed CART | +21.412 | 21.836 | 10.574 | −10.998 | −8.585 |

All entries are **total nats** relative to new ridge with half weight
for each reporting scenario. See the [stored decomposition](results/noise-dev.json)
and [calculation](noise.py). Dynamic rows contributed most of the
loss. Their collective alignment with future count errors was negative,
even though the pairs had been fitted to earlier residuals. For example,
the pair comparing integrated recent activity to its spatial concentration
had an approximate −7.43 nats on its own for the Makoto mix. No dynamic
Makoto pair's separate quadratic gain was positive in more than three of
the five forward windows. In fixed cells alignment was positive, but
the individual adjustments used almost all of it. Overlap between terms
accounted for a further cost of 3.26 nats. Individual pair regressions
can share information even when each projects out its own input slopes.

These are accounting identities and local approximations. They identify
possible sources of overfitting without establishing that sampling noise,
a particular input, or an unmeasured change in the underlying process is
the sole cause.

## Did learning transfer weights help?

The [fixed transfer procedure](METHODS.md) estimates nonnegative
weights on the actual earlier Deep or CART correction and on the new
pairs. Only prior forward predictions can receive credit in fitting
these weights. In 2004–05 the pair weights were zero by construction.
Across later windows the Makoto fit assigned positive weight to 12
of 40 possible dynamic pair contributions and 11 of 32 fixed ones.
At the start of 2012 the old Deep component had weight 0.564 in
dynamic cells and 0.385 in fixed cells. The only dynamic pair
remaining above zero was nearest distance and local persistence
(weight 0.126, compared to 0.55 in the uniform correction).

| Daily gain over Soon in nats per event | Revised | Delayed |
| --- | ---: | ---: |
| New ridge | +0.003455 | +0.002100 |
| New CART with uniform pair weights | +0.000862 | +0.000163 |
| New Makoto mix with uniform pair weights | +0.002262 | +0.001161 |
| Matched transfer of the old ridge difference | +0.003657 | +0.002315 |
| Matched transfer with old and new CART terms | +0.003792 | +0.002238 |
| **Selected transfer with old and new Makoto terms** | **+0.003680** | **+0.002254** |
| Refit without old Deep terms | +0.003552 | +0.002167 |
| Refit without new Makoto pairs | +0.003799 | +0.002414 |

Transfer improved on uniform weights but provided no consistent
advantage over the matched linear or tree fits. The refit without
the new pairs tied the selected design in the initial block, then
outscored it in each of the four remaining windows in both scenarios.
This ablation is a diagnostic. The predeclared design remains the
complete Makoto transfer. [All comparisons](results/dev.json) and
[the development seal](results/choice.json) preserve the distinction.

## Record

* 14:10:20 UTC on 29 December 2026. Hashed the separate plan before
  running the transfer comparison. Only the earlier study's results
  and parent study's development comparisons were available to design it.
* 14:13. Reconstructed development forecasts and reconciled the current
  and earlier reference gains. The complete transfer gained +0.000226
  and +0.000154 per event over new ridge under the two scenarios.
* 14:14–14:15. Added the explanatory decomposition of the development
  loss. Nine tests passed. A second run reproduced all development
  forecast and score records exactly.
* 14:15:22. Sealed the transfer code, inputs and development results
  before opening any new 2014–25 model comparisons. SHA-256
  c7bfb39994f56f74c42babfef5ba6acf828161b650266496dfa3aa286ba3f32b.
