# Learned latent features

**In short:** richer features are not what the forecast lacks. Averaging a small neural net
with the best design so far adds about 0.2% more probability to what happened at 24 hours,
on years held back until the end. We cannot tell whether the features it learned deserve
any of that.

Can features learned from the raw past beat the ones we made by hand? This page builds on
the design in [Toward a better forecast](next.md). *Everything here is exploratory.* The
2027 tests use the frozen model, and nothing on this page changes it.

## Rules set before scoring

- Every choice is made on 2000–2013. The years 2014–2025 are scored once, for one
  finished design. 2026 is reported apart.
- The model to beat is the average of four forests in [next.md](next.md), on the same
  rows and with the same physics underneath.
- A variant wins only if it beats the forests on **both** scores at 24 hours: every
  earthquake counted, and each cell counted once per day. The second stops a few
  aftershock storms from deciding the answer.
- Each two-year window is forecast by models fitted to earlier windows only.

## What we tried

The past ten years around each cell become one vector of 840 counts: ten distances, up to
the whole Earth, by fourteen ages, by six sizes. An encoder turns it into a few *channels*,

```text
z_k = ln(1 + Σ_b n_b · exp(g_k(b)))
```

where `n_b` counts earthquakes in bin *b* and `g_k` is a smooth function learned from
distance, age and size. ETAS is one such sum with a fixed form, so a channel can repeat it,
correct it or measure something else. A small decoder reads the channels and the 20 known
features, and returns the log ratio of the true rate to the rate from the new physics.
The channels never read depth.

We compared this with lifts that learn nothing: 512 random waves of the known features,
and principal components of the same counts.

## Results on 2000–2013, 24 hours

Gain over the forests in nats per event, for 25,635 earthquakes. *Averaged* means the mean
log rate of the variant and the forests. Brackets hold 95% ranges.

| Variant | Alone, every event | Averaged, every event | Averaged, each cell once |
| --- | ---: | ---: | ---: |
| Net, no channels (the control) | −0.002 | +0.0036 [0.0014, 0.0060] | +0.0040 [0.0023, 0.0060] |
| Net, 2 channels | −0.001 | +0.0056 [0.0030, 0.0085] | +0.0024 [0.0005, 0.0045] |
| **Net, 4 channels** | −0.002 | **+0.0057 [0.0028, 0.0087]** | **+0.0026 [0.0006, 0.0048]** |
| Net, 8 channels | −0.003 | +0.0058 [0.0025, 0.0096] | +0.0012 [−0.0011, 0.0036] |
| Net, 16 channels | −0.001 | +0.0065 [0.0033, 0.0102] | +0.0015 [−0.0007, 0.0037] |
| Net, 32 channels † | −0.001 | +0.0071 [0.0040, 0.0106] | +0.0017 [−0.0004, 0.0041] |
| 16 channels, half the updates † | −0.003 | +0.0044 [0.0020, 0.0071] | +0.0006 [−0.0014, 0.0025] |
| 16 channels, ten times the penalty † | −0.004 | +0.0040 [0.0014, 0.0068] | +0.0007 [−0.0014, 0.0027] |
| 16 channels, background and followers apart † | −0.003 | +0.0059 [0.0028, 0.0096] | +0.0014 [−0.0008, 0.0038] |
| 16 channels, storms share their weight | −0.019 | +0.0005 [−0.0036, 0.0044] | +0.0055 [0.0026, 0.0083] |
| Forests that also read 8 channels | +0.001 | +0.0029 [0.0005, 0.0053] | −0.0017 [−0.0031, −0.0004] |
| Forests that also read 8 principal components | −0.004 | −0.0000 [−0.0017, 0.0015] | −0.0017 [−0.0027, −0.0007] |
| 512 random waves of the known features | −0.005 | +0.0016 [−0.0003, 0.0036] | +0.0030 [0.0013, 0.0048] |

† Scored after the design was fixed, to see how much the settings matter.

- **Nothing clearly beats the forests alone.** The best variant gains 0.001, well within its
  range, and loses once each cell counts once.
- **Averaging helps a little.** Four channels was chosen because both of its ranges clear
  zero and its two scores have the highest mean. The control came close behind.
- **More dimensions mostly fit storms.** From 2 to 32 channels, the score that counts every
  aftershock creeps up. The score that counts each cell once does not.
- **The nets find nothing where there is nothing.** With every earthquake replaced by one
  drawn from the reference, they score −0.001.

## The design, fixed before opening 2014–2026

Four learned channels, two starts, 2,000 updates, averaged in log rate with the four forests.
The same net without channels is the control. Fixed at 2026-12-23T13:07:50Z with code digest
`8d672cb6b08458c305a74edc99a1797ec95084d318376ff11e4309c85096f79c`.

## Held-back years

Four channels averaged with the forests, over the forests alone:

| | Every event | Each cell once |
| --- | ---: | ---: |
| **24 hours, 2014–2025** (20,821 earthquakes) | **+0.0023 [0.0004, 0.0042]** | **+0.0024 [0.0009, 0.0041]** |
| 7 days, 2014–2025 | +0.0036 [0.0005, 0.0069] | +0.0056 [0.0034, 0.0078] |
| 30 days, 2014–2025 | +0.0079 [0.0043, 0.0113] | +0.0077 [0.0052, 0.0102] |
| 24 hours, 2026 (1,971 earthquakes) | +0.0066 [0.0007, 0.0123] | +0.0049 [0.0003, 0.0097] |
| 7 days, 2026 | +0.0038 [−0.0079, 0.0141] | +0.0087 [0.0028, 0.0146] |
| 30 days, 2026 | +0.0096 [−0.0000, 0.0188] | −0.0007 [−0.0069, 0.0060] |

The design passes its own rule at 24 hours. The gain is tiny. On the same years, the forests
gain 0.045 over the physics alone. The 30-day gain deserves less trust, because the same
design lost 0.003 on 2000–2013 and most of the gain falls in 2014 and 2015.

### Did the learned channels earn it?

Not clearly. The same average can be scored against the control, whose net has no channels.
This check was added after the held-back years were opened.

| Channels over the control | Every event | Each cell once |
| --- | ---: | ---: |
| 24 hours, 2000–2013 | +0.0021 [−0.0005, 0.0051] | −0.0014 [−0.0032, 0.0000] |
| 24 hours, 2014–2025 | +0.0014 [−0.0005, 0.0034] | +0.0012 [0.0001, 0.0023] |
| 7 days, 2000–2013 | −0.0010 [−0.0048, 0.0023] | −0.0032 [−0.0050, −0.0015] |
| 7 days, 2014–2025 | +0.0013 [−0.0011, 0.0038] | +0.0037 [0.0023, 0.0050] |
| 30 days, 2000–2013 | +0.0019 [−0.0009, 0.0049] | −0.0021 [−0.0043, −0.0000] |
| 30 days, 2014–2025 | −0.0006 [−0.0040, 0.0033] | −0.0011 [−0.0024, 0.0002] |

The sign changes between periods and scores. At 24 hours on 2014–2025, the +0.0014 falls to
zero without the ten best and ten worst days. The safer reading is that averaging two
different kinds of model helps a little, whatever the second one reads.

## Why the channels add so little

*This is interpretation.* An early version of these nets, built on the live model's
11 features, gained +0.050 over the live forecast on 2000–2013 with 16 channels. The new
design in [next.md](next.md) gains +0.062 there without any, and adding channels to it
changes little. The channels had probably found what sequence learning and M4.8 triggers
now supply. That early code was replaced, so its score cannot be rerun here.

If so, more dimensions only describe the same earthquakes again, and new information should
help more. Letting M4.8 and M4.9 earthquakes trigger gained 0.029 over the live ETAS. That
was measured before sequence learning, so the two gains cannot be compared directly.

## Limits

- The project had already used 2014–2026 for other models. Only earthquakes that have not
  happened yet can confirm a gain this small.
- About 25 variants were tried over two versions, all on 2000–2013. A larger search might
  find a better net.
- Channels read counts by distance, age, size and role. Direction, depth and waveforms are
  left out.
- Rows, physics and forests come from research/next. If that design changes, rerun this.

## What to try next

1. Earthquakes below M4.8, down to M4.5 or M4.0. This needs a larger catalog before 2015.
2. Then try four channels again. Smaller earthquakes give an encoder more to read.

## Reproduce it

Needs the files that `next dev` and `next final` leave in `.cache/next`, for each time window.

```sh
cargo build --release --locked --manifest-path research/latent/Cargo.toml
research/latent/target/release/latent dev 1 known latent2 latent4 latent8 latent16
research/latent/target/release/latent placebo 1 known latent16
research/latent/target/release/latent final 1 known latent4
python3 research/latent/paired.py 1
```

Replace 1 by 7 or 30 for the other time windows. `latent dev 1` alone also runs a few
variants not reported here. Printed scores are in
[research/latent/results](../research/latent/results).
