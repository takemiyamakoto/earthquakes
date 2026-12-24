# A longer record behind the background maps

Do earthquakes of 1973-1989 improve the background maps of `m40 early`, the best design so far
(`../soon-small`)? They are map input only. They never trigger, are never explained, and enter no
fit of productivity or decay. Every score here uses 2000-2013. Gains are nats per M5+ earthquake,
with 95% ranges in brackets.

**Yes, at every horizon. `m40 old quiet` passes the rule in docs/soon.md.** Old epicenters of
M4.8+ join all four maps, and the record since 1990 alone decides how much each region gets. It
adds no fitted parameter. Gain over `m40 early`, both with 26 features, a level correction, and
twelve forests with matched seeds:

| | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Physics alone, scored cells | +0.0205 [0.0174, 0.0235] | +0.0217 [0.0179, 0.0258] | +0.0202 [0.0155, 0.0248] |
| **Pipeline, scored cells** | **+0.0163 [0.0120, 0.0204]** | **+0.0187 [0.0149, 0.0228]** | **+0.0177 [0.0133, 0.0226]** |
| Pipeline, 60 new cells per earthquake | +0.0171 [0.0135, 0.0207] | +0.0185 [0.0148, 0.0227] | +0.0171 [0.0125, 0.0217] |

**The gain shrinks as the later record grows.** From 2008 on it is +0.0121, +0.0108 and +0.0129.
Expect less after 2014 (see "Later years").

Pipeline gain by window, twelve forests:

| | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 day, scored cells | .0379 | .0280 | .0083 | .0131 | .0233 | .0045 | .0102 |
| 1 day, 60 new cells | .0357 | .0337 | .0097 | .0145 | .0202 | .0064 | .0117 |
| 7 days, scored cells | .0340 | .0345 | .0154 | .0244 | .0178 | .0062 | .0095 |
| 7 days, 60 new cells | .0356 | .0354 | .0135 | .0242 | .0183 | .0040 | .0112 |
| 30 days, scored cells | .0399 | .0346 | .0161 | .0075 | .0170 | .0110 | .0107 |
| 30 days, 60 new cells | .0390 | .0331 | .0153 | .0101 | .0169 | .0077 | .0109 |

Physics gain by window, scored cells:

| | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 day | .0454 | .0307 | .0203 | .0191 | .0205 | .0056 | .0158 |
| 7 days | .0447 | .0336 | .0271 | .0182 | .0193 | .0073 | .0158 |
| 30 days | .0505 | .0374 | .0191 | .0172 | .0190 | .0037 | .0119 |

## The old record

`.cache/soon/old.csv` has 41,202 earthquakes of M4.8+ from 1973 through 1989.

- **Uneven recording.** M5+ per year is 1,260-1,790, inside the later range of 1,074-2,700.
  M4.8-4.9 per M5+ is 0.42-0.51 in the 1970s and about 0.6 later. South of 40S it is 0.23 in
  1973-1981 and 0.49 in 2000-2013.
- **Regional rates moved.** Between eras, log rates per region of about 1,100 km differ with a
  standard deviation near 0.5, also at M5.5+. Part looks real and part is recording. This is why
  old earthquakes do not set how much a region gets.
- **Locations are good enough.** The median distance to the third nearest M4.8+ epicenter of
  2005-2013 is 22-24 km for old epicenters and 21-22 km for later ones, so they get no extra blur.
- **Depths are no worse than those of the 1990s.** Default depths are 36-55%, against 60-69% in
  1996-2003.

## The math

For a window that starts at `s`, take all earthquakes before `s`: M4.8+ of 1973-1989, then the
record since 1990 down to M3.95 (fourth map) or M4.8 (the other three).

1. **Lone earthquakes.** Each gets a log proximity to its likeliest parent among *earlier* ones in
   the joined list. A threshold splits the two modes. Old ones are judged by the threshold of the
   M4.8+ list before `s`, later ones by that of the later list before `s`, because small
   earthquakes shift the threshold. One threshold for all changes the quick score of the maps by 0.0001.
2. **Due of a region.** With `S` smoothing over `B` km (150 here), `n` all lone epicenters, and
   `m` those of M4.8+ **since 1990**, each scaled to sum to one over the N cells:

       due(c) = (S[m](c) + 0.1/N) / (S[n](c) + 0.1/N)

   `S[n]` counts old and new epicenters alike, so an old one sharpens the map inside its region
   and adds nothing to the region's total. Counting old ones in `m` as well is worse (below).
3. **Maps.** Each epicenter is spread to its second neighbor (fourth map) or third (first), within
   18-120 km, with weight `due`. The "all" and "broad" maps keep their kernels and take the same
   weights. As before, 5% is spread evenly. With no old epicenters, the first three maps are
   exactly what they were, so the whole gain is due to old data.

The mean-depth and share-of-clustered maps still read the record since 1990 only. So do the
regional map, the early fit and the draw of scored cells.

## Experiments

### Physics at 1 day, over `m40 early`

| Variant | What changes | Gain |
| --- | --- | ---: |
| `m40 old none` | new code, old data unused | +0.0000 |
| `m40 old` | fourth map, level from both records | +0.0121 [0.0088, 0.0154] |
| `m40 old shape` | fourth map, level since 1990 | +0.0146 [0.0121, 0.0173] |
| `m40 old level10` | fourth map, level fades by e in 10 years | +0.0181 [0.0148, 0.0212] |
| `m40 old level5` | the same in 5 years | +0.0190 [0.0150, 0.0228] |
| `m40 old depth5` | `level5` and the depth map | +0.0190 [0.0151, 0.0230] |
| **`m40 old quiet`** | **all four maps, level since 1990** | **+0.0205 [0.0174, 0.0235]** |
| `m40 old quiet5` | all four maps, level fades in 5 years | +0.0245 [0.0199, 0.0287] |
| `m40 new level10` | fading level, **no old data** | +0.0030 [0.0018, 0.0040] |
| `m40 new level5` | the same in 5 years | +0.0035 [0.0014, 0.0053] |
| `m40 new quiet5` | all four maps, **no old data** | +0.0033 [0.0005, 0.0057] |

At 7 days `shape` gains +0.0164 [0.0132, 0.0198] and `quiet5` +0.0241 [0.0176, 0.0305]. At 30 they
gain +0.0156 [0.0120, 0.0197] and +0.0196 [0.0106, 0.0275].

### Pipeline over `m40 early`, twelve forests, scored cells

| Variant | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| `m40 old shape` | +0.0112 [0.0076, 0.0146] | +0.0159 [0.0125, 0.0192] | +0.0138 [0.0095, 0.0184] |
| **`m40 old quiet`** | **+0.0163 [0.0120, 0.0204]** | **+0.0187 [0.0149, 0.0228]** | **+0.0177 [0.0133, 0.0226]** |
| `m40 old quiet5` | +0.0149 [0.0100, 0.0197] | +0.0165 [0.0109, 0.0220] | +0.0141 [0.0071, 0.0209] |
| `m40 old quiet cluster` | +0.0153 [0.0109, 0.0197] | not run | not run |
| `m40 old level5` | +0.0099 [0.0058, 0.0140] | not run | not run |

- **The other three maps.** `quiet` over `shape` is +0.0051 [0.0029, 0.0070], +0.0028
  [-0.0000, 0.0055] and +0.0039 [0.0006, 0.0071]. At 1 day the dense draw gives +0.0046
  [0.0028, 0.0065]. It is clear at 1 and 30 days and not at 7.
- **Against the design in docs/next.md,** with four forests, `m40 old quiet` gains +0.1013
  [0.0864, 0.1178], +0.0748 [0.0575, 0.0919] and +0.0704 [0.0577, 0.0842].

### 60 new cells per earthquake (`dense`)

Cells come 40% from `m40 early`, 40% from `m40 old quiet` (both before learning) and 20% from wide
maps.

- **Totals.** The draw gives back each design's exact total to within 0.25% in every window. But it
  misses a little of `m40 early` every time, by up to 5 standard errors in 2000, and I have not found
  why. Exact totals would raise the physics gains of `m40 old quiet` by about 0.0005, 0.0006 and 0.0009
  at 1, 7 and 30 days, so the miss works against it. The effect on the pipeline was not measured.
- **Forests.** They are grown again and checked at a sample of cells. The mean relative difference from
  the cached ones is at most 7e-6 and the largest 0.006, probably where rounded features cross a split.

At 1 day:

| | Physics | Twelve forests |
| --- | ---: | ---: |
| `m40 old shape` over `m40 early` | +0.0149 [0.0124, 0.0175] | +0.0125 [0.0094, 0.0155] |
| **`m40 old quiet` over `m40 early`** | **+0.0204 [0.0174, 0.0233]** | **+0.0171 [0.0135, 0.0207]** |
| `m40 old quiet5` over `m40 early` | +0.0242 [0.0197, 0.0285] | +0.0155 [0.0112, 0.0198] |
| `m40 old quiet5` over `m40 old quiet` | | -0.0016 [-0.0039, 0.0007] |
| `m40 old quiet cluster` over `m40 old quiet` | +0.0000 | -0.0007 [-0.0016, 0.0002] |
| `m45 old quiet` over `m45 early` | +0.0204 [0.0175, 0.0233] | +0.0166 [0.0132, 0.0197] |

The cells were not drawn from an `m45` design, so that row is the least well covered.

### Second check, on `m45 early`

| `m45 old quiet` over `m45 early` | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Physics | +0.0203 [0.0172, 0.0235] | +0.0213 [0.0180, 0.0247] | +0.0205 [0.0160, 0.0249] |
| Pipeline, twelve forests | +0.0160 [0.0120, 0.0200] | +0.0195 [0.0156, 0.0236] | +0.0215 [0.0164, 0.0266] |
| Pipeline from 2008 | +0.0100 [0.0041, 0.0158] | +0.0115 [0.0066, 0.0164] | +0.0184 [0.0124, 0.0245] |

It scores the same earthquakes and years, so it tests the design and not the period.

### Maps alone (`maps`)

A quick screen with no fits: the mean log ratio of map probability (0.77 fourth, 0.23 first) at the
cells of 15,558 lone M5+ earthquakes in the scored windows, over `m40 early`. Standard errors are
0.001-0.002. It ranks maps and does not predict pipeline gains.

- Level from both records: fourth map +0.0184, one threshold +0.0185, all maps +0.0177.
- Level since 1990: fourth map +0.0248, one threshold +0.0247, **all maps +0.0297**.
- Fading level over 3, 5, 7, 10, 14, 20 and 40 years: +0.0347, +0.0354, +0.0340, +0.0314, +0.0286,
  +0.0260, +0.0224. Over 5 years in all maps: +0.0412.
- The same without old data, 3 to 20 years: +0.0099, +0.0105, +0.0094, +0.0076, +0.0060, +0.0045.
- Old epicenters that count less with age in the shape: over 20 years +0.0204, over 40 +0.0228,
  both below +0.0248 with no fading.

## What did not help

- **Age.** Fading the shape made maps worse. Fading the level over 5 years helps the physics at 1
  day, but the forests already learn it: in the pipeline `quiet5` is below `quiet` by 0.0014, 0.0022
  and 0.0037. No difference is clear of zero, so there is no case for the parameter.
- **Letting old earthquakes set the level.** It cost 0.0025 [0.0003, 0.0048] of physics at 1 day, and
  the gain in 2010 was negative.
- **Depth.** +0.0001 [-0.0002, 0.0003] at 1 day, physics only, on top of `level5`.
- **Share of clustered earthquakes.** -0.0009 [-0.0020, 0.0001] at 1 day.

## Later years

Windows from 2014 have 24-36 years of record since 1990, and the ones scored here 10-22. `lengths`
starts the later record in 1990, 1993, 1996 or 1999, moves the 17 old years up to end there, and
scores the same earthquakes each time (maps alone, standard errors 0.003-0.009):

| Record since | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1990 | .0569 | .0568 | .0285 | .0257 | .0242 | .0135 | .0151 |
| 1993 | .0737 | .0640 | .0366 | .0337 | .0268 | .0149 | .0145 |
| 1996 | | | .0543 | .0439 | .0320 | .0178 | .0215 |
| 1999 | | | | .0641 | .0397 | .0214 | .0223 |

Within a window, the gain falls roughly as the length to the power -0.8 or -0.9. That takes 20 years
to 24-34 with a factor near 0.75. Applied to the pipeline gains from 2008 on, it suggests +0.008 to
+0.010 nats. **I expect +0.005 to +0.010 at each horizon after 2014, and single windows near zero.**
This is a judgment. It extends a trend past the lengths tested, from maps alone, and has no range. The
gain also depends on the window: 2010 is the lowest at 1 and 7 days. Early windows may gain
through better maps in the training windows of the 1990s, which later ones will not need.

## How much was tried

These choices were made on the years that score them, so the gains are a little flattered.

- 11 variants with physics scores on `m40 early` and one on `m45 early`, besides `m40 old none`.
- 6 of these with forests: `shape`, `level5`, `quiet`, `quiet5`, `quiet cluster` and `m45 old quiet`.
- About 15 more settings by the quick screen only.
- Defined and never scored: `m40 old cluster`, `m40 old depth`, `m40 old cluster5`, `m45 old shape`,
  `m45 old level5`, `m45 new level5`, `m45 old quiet5`.

## Checks

- `cut` deletes every earthquake from 2004 on, works out all maps again and compares them through the
  2004 window. They are the same to the last bit for
  `m40 early`, `shape`, `quiet`, `depth` and `cluster5`.
- Tests cover time order across 1990, no reading from a window or later, equality with the earlier maps
  without old epicenters, and the regional weights.
- `sums` finds that `m40 old quiet` expects 23,537 M5+ in all cells before learning. `m40 early` expects
  23,689, and 25,635 were recorded.

Three files in this cache were links to parameters that the design in docs/next.md had fitted on later
years. No scoring command reads them. They were removed, after a few of the numbers were printed while
tracing them. None was used.

Not checked: anything after 2013, the `final` command, 7- and 30-day scores of `level5` and
`quiet cluster`, and why regional rates moved. Whether the old record in `old.csv` matches USGS was not
checked again here.

## Merge guide

Use `m40 old quiet`: `Past { sharp: true, quiet: true, level: Level::Later, apart: true, ..Past::NONE }`
on `m40 early` (floor 3.95, `broad` 150, `kth` 2, 26 features). `Past::NONE` already has `apart: true`
and no fading.

| File | Change |
| --- | --- |
| `old.rs` (new) | `Past`, `Level`, `Past::worth`, `Past::tag`, `Record::lone`, `Record::cut`, `fourth` |
| `sharp.rs` | `share` takes a `Worth`. New `dues` holds the regional factor. Pass `&\|_\| [1.; 2]` for the old behavior |
| `trial.rs` | `Setup.before` read in `Setup::new`, `Variant.old`, and `Variant::fitted` adds the tag to cache names |
| `trial.rs` | `maps` now calls `compose`, which takes the weights |
| `trial.rs` | `maps_for` takes the variant and calls `sharpened` (as before) or `lengthened`, which uses `record` |
| `engine.rs` | `Block::ages` is public, for `dense.rs` only |
| `dense.rs` (new) | `run`, for scores on new cells. The forecast does not need it |

- Every call of `maps_for` must pass the variant (`look`, `sums`, `whole`, `dense`), or fits and scores
  would use different maps.
- For the recommended variant, `Level::Fading`, `fade`, `depth`, `cluster`, `without` and
  `apart: false` can go.
- A live version needs `old.csv` at build time only. The maps of a window are fixed at its start.

Commands, from the repository root:

```sh
ATLAS_THREADS=8 research/soon-old/target/release/soon-old dev 1 "m40 early" "m40 old quiet" wide trees
ATLAS_THREADS=8 research/soon-old/target/release/soon-old dense 1 60 "m40 early" "m40 old quiet"
ATLAS_THREADS=8 research/soon-old/target/release/soon-old cut 1 "m40 early" "m40 old quiet"
```
