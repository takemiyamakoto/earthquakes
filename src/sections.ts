import { profile } from './density.ts'
import { slabDepths, slabName } from './slab-query.ts'
import type { SlabMesh } from './slabs.ts'
import type { Fit } from './subsurface.ts'
import {
  band,
  colors,
  count,
  clamp,
  rad,
  formatCoordinate,
  frame,
  levelNames,
  predict,
  slope,
  type Feature,
  type Model,
  type Quake,
} from './catalog.ts'
import { crossings, depth, gradient, supported, sheetColors, seamColor } from './manifolds.ts'
import type { Contribution } from './results.ts'
import { $ } from './globe.ts'

const link = (href: string, text: string) =>
  '<a href="' + href + '" target="_blank" rel="noopener">' + text + ' ↗</a>'
const terms = link(
  'https://earthquake.usgs.gov/data/comcat/data-eventterms.php#depth',
  'USGS depth conventions',
)
const fixed = (n: number) => n.toFixed(1)
const coordinates = (f: Feature) => formatCoordinate(...f.center)
export function showInfo(model: Model, local: Feature[], data: boolean, csv: string) {
  const el = document.querySelector('dialog')!
  $('contents').innerHTML = data
    ? `
    <h2>Open data</h2><h1 id="title">Data &amp; credits</h1>
    <h3>Earthquake catalog</h3>
    <p>${link('https://doi.org/10.5066/F7MS3QZH', 'USGS ANSS ComCat')} · ${count(model.train + model.test)} earthquakes of magnitude 4.8 or greater from January 2015 through December 2025 UTC. This snapshot may differ from later revisions.</p>
    <p>Where letters are missing from place names, the map uses spellings from other ComCat records and ${link('https://www.geonames.org/export/', 'GeoNames')} (CC BY). The CSV keeps the original labels.</p>
    <p>The Live card asks USGS for the past week of earthquakes, M2.5 and larger, once a minute while the page is visible. The forecast asks again for M5 and larger every five minutes. Its first-week design also asks for M4 and larger. These are first reports, so sizes and places can change. The map filters don't apply to them. We drop their depth on arrival, because our <a href="#findings/deep">2027 test</a> scores depths that nobody here may see early.</p>
    <p>Historical dots use reported depths when the learned geometry or see-through Earth is on. Recent events stay at the surface. Larger dots mean higher magnitude. Color shows reported depth. About 45% have a depth of exactly 10 km, a value sometimes assigned when depth is uncertain. See ${terms}.</p>
    <div class="downloads"><a download="catalog.csv" href="${csv}">Catalog CSV ↓</a><a download href="./data/structures.json">Learned geometry ↓</a><a download href="./data/model.json">First depth model ↓</a><a download href="./data/early.json">Early surfaces ↓</a><a download href="./data/occurrence.json">First study ↓</a></div>
    <p>All other results are listed under <a href="#findings/data">Findings → Downloads</a>.</p>
    <h3>2024–25 location test</h3>
    <p>The forecasts use 505,197 M4+ ComCat epicenters from 1900–2023. A separate layer adds 2,546 earlier locations from the ${link('https://doi.org/10.7289/V5TD9V7K', 'NCEI/WDS Global Significant Earthquake Database')} (NGDC/WDS, NOAA NCEI, accessed December 26, 2026). These records favor large or damaging events and coverage varies. The forecast fit uses 269,389 M4+ nondefault depths from 1973–2023. The original fit uses the smaller atlas sample.</p>
    <p><a href="#backtest">Test the geometry on this globe</a> · <a download href="./data/trust-score.json">Adaptive scores ↓</a> · <a download href="./data/trust-model.json">Weight model ↓</a> · <a download href="./data/kamchatka-diagnosis.json">Kamchatka cells ↓</a> · <a download href="./data/direct-score.json">Direct scores ↓</a> · <a download href="./data/direct-volume.json">3D fit ↓</a> · <a download href="./data/direct-model.json">Training trace ↓</a> · <a download href="./data/direct-validation.json">Validation checks ↓</a> · <a download href="./data/footprint-diagnosis.json">First fit analysis ↓</a></p>
    <h3>Independent evidence</h3>
    <p>None of these shaped the fits. They are drawn as reference layers or used to check the results.</p>
    <ul>
      <li>${link('https://doi.org/10.5066/F7PV6JNV', 'Slab2')} slab depths by Hayes et al. (2018), U.S. Geological Survey, public domain, resampled.</li>
      <li>${link('https://www.globalcmt.org', 'Global CMT')} earthquake mechanisms, Dziewonski et al. (1981) and ${link('https://doi.org/10.1016/j.pepi.2012.04.002', 'Ekström et al. (2012)')}. We share derived statistics only.</li>
      <li>${link('https://www.earthscope.org', 'EarthScope')} station metadata. Networks that do not share metadata there are missing.</li>
    </ul>
    <h3>Antarctica</h3>
    <ul>
      <li>Events from ${link('https://doi.org/10.5281/zenodo.10710522', 'Peña Castro et al.')}, CC BY 4.0, described in ${link('https://doi.org/10.1785/0220240076', 'Seismological Research Letters')}. We removed most events beside Mount Erebus from the map file.</li>
      <li>Mantle temperature from ${link('https://doi.org/10.5281/zenodo.11516434', 'Li et al. (2025)')}, CC BY 4.0, resampled.</li>
      <li>Bedrock from ETOPO 2022, resampled.</li>
    </ul>
    <h3>Map credits</h3><p>Terrain and seafloor relief from ${link('https://doi.org/10.25921/fd45-gt74', 'NOAA NCEI ETOPO 2022')}, resampled for display. The night side follows the Sun's position now. Dashed lines show the ${link('https://doi.org/10.1029/2001GC000252', 'PB2002')} plate boundaries by Peter Bird, via Hugo Ahlenius, Nordpil and csterling, ${link('https://github.com/fraxen/tectonicplates', 'tectonicplates')} under ${link('https://opendatacommons.org/licenses/by/1-0/', 'ODC-By 1.0')}. Neither layer enters the fit.</p>
    <h3>Reproduce the analysis</h3><p>Find the acquisition scripts, Rust fitter, tests and methodology in the ${link('https://github.com/takemiyamakoto/earthquakes', 'public repository')}. Code is licensed under Apache 2.0.</p>
  `
    : `
    <h2>makoto-learn</h2><h1 id="title">How the 3D geometry is learned</h1>
    <h3>Forecast lab · Learned motion</h3>
    <p>Makoto Learn used 9,857 earlier first events to learn how far to shift, tilt and bend 4,048 fitted patches. It learned from probability errors and from competition for the last place in the top 5% of cells.</p>
    <p>In the exploratory 2024–25 replay the model selected on earlier years tied movement off at 2,265 hits. Omitting two historical error maps caught 2,266. A follow-up used six learned adjustments and kept that shape fixed. It caught 2,267 of 2,348 first events away from 10 km with a mean log score of −7.394126. We tried this version after seeing the replay. Both paired ranges include zero.</p>
    <p><a href="#backtest?compare=learning&amp;arm=novel&amp;fit=six&amp;ref=off&amp;day=2024-01-19&amp;cell=69575">Gain near Salcha →</a> · <a href="#backtest?compare=learning&amp;arm=novel&amp;fit=lean&amp;ref=off&amp;day=2025-10-30&amp;cell=68202">Weekly movement lost Fox River →</a> · <a href="./data/warp-weekly.json" download>Weekly comparisons ↓</a></p>
    <h3>Forecast lab · Gated 3D</h3>
    <p>Makoto Learn fitted weekly shifts, tilts and curvature changes from earlier forecast errors. It compared suggestions from two magnitude bands on each patch. Changes affect the odds most near the top 5% cutoff.</p>
    <p>In the exploratory 2024–25 replay, gated 3D caught 2,265 of 2,348 first events away from 10 km. That beat every earlier model on both scores. Turning movement off kept every hit. Its mean log score of −7.394398 was close to −7.394261 with movement. The paired range includes zero.</p>
    <p>Compare with the earlier fixed refit on the globe. <a href="#backtest?compare=learning&amp;arm=novel&amp;fit=gate&amp;ref=earlier&amp;day=2024-08-26&amp;cell=47683">Hit off the Dominican Republic →</a> · <a href="#backtest?compare=learning&amp;arm=novel&amp;fit=gate&amp;ref=earlier&amp;day=2024-08-22&amp;cell=32321">Miss south of Kokopo →</a> · <a href="./data/gate-score.json" download>Scores ↓</a></p>
    <h3>Previous weekly model · Local support</h3>
    <p><a href="#backtest?compare=learning&amp;arm=novel&amp;fit=support&amp;ref=off&amp;day=2024-01-19&amp;cell=60347">Inspect Azerbaijan in 3D →</a> The weekly model ranked this M4.8 event 3,242, inside the 3,667 selected cells. The earlier model ranked it 3,776. Turning off the new geometry updates still caught it at 3,267.</p>
    <p>In the exploratory 2024–25 replay, local support caught 2,261 of 2,348 first events at depths other than 10 km. The earlier fixed refit caught one more. Turning off the new geometry updates kept the same hits and improved mean log from −7.398724 to −7.397030. The old rolling rule changed 16,088 daily selections without changing a single hit. The local support rule <a href="#backtest?compare=learning&amp;arm=novel&amp;fit=support&amp;ref=off&amp;day=2025-11-22&amp;cell=30892">gained one near Alotau</a> over the historical adjustment alone. <a href="./data/support-score.json" download>Scores ↓</a> · <a href="./data/support-switches.json" download>Rank changes ↓</a></p>
    <h3>Earlier first-event models</h3>
    <p>Makoto Learn used 29,507 earlier events to fit an update that depends on depth, past reporting and recent activity. Each day, every model ranked the cells without a prior M4.8+ report that month. We kept only the first M4.8+ event per cell per UTC month and excluded reports at exactly 10 km after ranking.</p>
    <p>In the exploratory 2024–25 replay, moving 3D caught 2,261 of 2,348. <a href="#backtest?compare=learning&amp;arm=novel&amp;fit=clean&amp;day=2025-05-05&amp;cell=47193">Mexico</a> was the only gain over switching movement off. The separately trained fixed model caught one more in <a href="#backtest?compare=learning&amp;arm=novel&amp;fit=clean&amp;ref=refit&amp;day=2024-01-19&amp;cell=60347">Azerbaijan</a>. The <a href="#backtest?compare=learning&amp;arm=novel&amp;fit=calibrated&amp;day=2025-03-14&amp;cell=61038">calibrated follow-up</a> improved mean log but caught 2,255. These models reflect catalog reporting and cannot establish fault motion or forecast times. <a href="./data/clean-score.json" download>Scores ↓</a> · <a href="./data/calibrated-score.json" download>Follow-up ↓</a></p>
    <h3>Forecast lab · Adaptive field</h3>
    <p><a href="#backtest?compare=learning&amp;arm=novel&amp;fit=joint&amp;first=1&amp;day=2024-05-12&amp;cell=43961">See the Colombia gain</a> or <a href="#backtest?compare=learning&amp;arm=novel&amp;fit=joint&amp;first=1&amp;day=2024-05-20&amp;cell=27319">inspect the Peru miss</a>. Makoto Learn fitted the update rule on 2004–23. It uses earlier epicenters, including M4.0–4.79 activity, to adjust the position, slope and curvature of 4,048 patches every 14 days. These fitted changes cannot establish fault motion.</p>
    <p>Joint training caught 5,893 of 6,382 M4.8+ events in the exploratory 2024–25 replay. Counting the first per cell each month, it caught 3,741 of 4,175. Moving the patches added four first-event hits but cost 0.000810 nats per first event. Reranking only the cells still eligible improved both measures slightly over the same rule with movement off. <a href="./data/novel-score.json" download>Field scores ↓</a> · <a href="./data/novel-paired.json" download>Joint comparison ↓</a></p>
    <h3>Forecast lab · Learned response</h3>
    <p><a href="#backtest?compare=learning&amp;arm=response&amp;day=2025-06-14&amp;cell=14804">Inspect the four changed hits</a>. Makoto Learn used 65,251 events from 2004–23 to learn how much to shift, tilt and bend historical patches after each new epicenter. Estimates update daily using the preceding 90 days. Only earlier data enter a forecast.</p>
    <p>In the exploratory 2024–25 replay it caught 5,852 of 6,382 events, six more than fixed weights. Its mean log score was −7.280970. Choose “Step disabled” to isolate the shape change. It added 0.000075 nats per event and changed no hits. The four extra hits against a separately retrained fixed shape were all in one cell on one day. <a href="./data/response-score.json" download>Response scores ↓</a></p>
    <h3>Daily learning</h3>
    <p>In <a href="#backtest?compare=learning">Daily learning</a> each UTC day gets a new map. After scoring the recorded M4.8+ epicenters, the model adjusts how strongly to use recent activity and similar depth profiles. Select a date to see the weights and mapped outcomes.</p>
    <p><a href="#backtest?compare=learning&amp;arm=flex&amp;day=2026-10-03">Evolving 3D</a> also adjusts the fitted shapes each week. Choose “Hold shapes fixed” to isolate what changing shape adds. In the 2024–25 replay it raised mean log score by 0.000057 per event and changed no hits. The updates use no new depths and cannot establish a physical cause.</p>
    <p>In 2024–25 Daily learning caught 5,845 of 6,382 events. Keeping the weights fixed caught one more. Learning improved mean log score by 0.0324 nats per event. That advantage reversed when we counted only the first event per cell each month. The replay is exploratory.</p>
    <p>The browser stores recent USGS epicenters, times, magnitudes and identifiers to catch up after an outage. Updates stop before the reserved 2027 observations. <a href="./data/learning-score.json" download>Daily replay scores ↓</a></p>
    <h3>Forecast test · Stable 3D</h3>
    <p>In the <a href="#backtest">2024–25 replay</a>, Makoto Learn uses earlier forecast errors to decide how much to trust fitted shapes. It compares the depth and thickness of curved sheets at two scales. The model gives less weight to features whose effects vary across earlier years.</p>
    <p>Stable 3D caught 5,700 of 6,382 events in the top 5% of Earth. Combined caught 13 more. Stable 3D had a higher mean log score than all 49 earlier maps. Muting its extra geometry terms tied hits and slightly improved log score. Neither difference with Combined was clear. The replay is exploratory.</p>
    <p><a href="#backtest?compare=stable-muted">Check the extra geometry →</a> · <a href="./data/stable-score.json" download>Scores ↓</a> · <a href="./data/stable-model.json" download>Model ↓</a></p>
    <h3>Residual 3D</h3>
    <p>In the <a href="#backtest?compare=residual">2024–25 replay</a>, Combined takes the top 5% of cells from Incremental depth and adjusts Depth stats probabilities to keep that selection. Makoto learns where to change each estimate from earlier errors. It compares activity along fitted 3D sheets with the same activity spread in all directions. Corrections shrink when earlier periods disagree.</p>
    <p>Residual 3D caught 5,710 of 6,382 events. Combined caught three more. Residual 3D improved mean log probability by 0.000465 nats per event, but that gain reversed when we counted only the first event per cell each month. Both differences are uncertain. These years were already inspected, so this replay is exploratory.</p>
    <p><a href="#backtest?compare=residual-muted">Isolate the new 3D terms →</a> · <a href="#backtest?compare=transport">Check direction →</a> · <a href="./data/residual-score.json" download>Scores ↓</a> · <a href="./data/residual-model.json" download>Model ↓</a></p>
    <h3>Forecast test · Activity and repeats</h3>
    <p>In the <a href="#backtest?compare=frontier">Frontier replay</a>, Makoto learns which cells tend to be active and how many events tend to follow within an active month. Both estimates use the fitted 3D volume, depth statistics and activity through 2023. A separate fit adjusts the ranking near the top 5% cutoff. One probability map gives both the hits and the log score.</p>
    <p>Frontier caught 5,712 of 6,382 events, one fewer than Incremental depth. It scored slightly better than Depth stats on log probability. The <a href="#backtest?compare=frontier-initial">starting map</a> kept Incremental depth’s 5,713 hits and scored slightly better than Frontier on log probability. The earlier maps were chosen after inspecting these years. The comparison remains exploratory.</p>
    <p><a href="#backtest?compare=leaders">Compare the earlier leaders →</a> · <a href="./data/frontier-score.json" download>Scores ↓</a> · <a href="./data/frontier-model.json" download>Model ↓</a></p>
    <h3>Forecast test · Learned mixture</h3>
    <p>In the <a href="#backtest?compare=mix">2024–25 replay</a> Makoto learns how much to use three maps in each cell. These maps describe recurring activity, local depth statistics and fitted 3D shapes. All five new forecasts use only pre-2024 data. The live forecast stays separate.</p>
    <p>Mixture caught 5,655 of 6,382 events. The fixed-depth mixture caught 5,681. One cell <a href="#backtest/us7000patf?compare=mix-fixed">near Amorgós</a> accounted for 27 misses. The <a href="#backtest?compare=mix&weight=on">weight layer</a> shows the strongest input in each cell. Select any event for the full split.</p>
    <p><a href="./data/mixture-score.json" download>All comparisons ↓</a> · <a href="./data/mixture-model.json" download>Model ↓</a> · <a href="./data/amorgos.json" download>Amorgós ↓</a></p>
    <h3>Forecast test · Density 3D</h3>
    <p>The <a href="#backtest?compare=density">Density 3D replay</a> compares 6,382 observed M4.8+ epicenters with a map fitted through 2023. Makoto learns from recurring activity and from the fitted shapes. The map caught 5,652 events in the highest-ranked 5% of Earth. Original history caught 5,585. Holding eligible depths at 30 km caught 5,681.</p>
    <p>Check <a href="#backtest/us7000patf?compare=density-fixed">the 27 misses near Amorgós</a> to see how the model moved probability. Removing fitted surfaces while keeping depth summaries slightly improved both scores. These comparisons are exploratory. <a href="./data/density-score.json" download>Replay scores ↓</a> · <a href="./data/density-model.json" download>Learned weights ↓</a></p>
    <h3>Forecast test · Adaptive 3D</h3>
    <p>How much should the fitted volume change the history map? In the <a href="#backtest?weight=on">geometry weight layer</a>, violet gives more weight to history and gold gives more to geometry. A weight of 50% applies half the change in log probability. The forecast then normalizes probabilities across Earth. Click an event to see what drove the weight.</p>
    <p>Makoto learned from the errors of earlier two-year forecasts. At each issue the inputs included earlier local performance, persistence, clustering, agreement between maps and geometry. Training used 2002–15. We chose when to stop on 2016–23, refitted through 2023 and froze both maps for two years. The <a href="#backtest?compare=control">30 km comparison</a> repeated training with the same eligible locations at a constant input depth.</p>
    <p>The <a href="#backtest?compare=ungated&case=kamchatka">Kamchatka case study</a> shows how a region can gain probability and lose hits. We chose these regions after seeing the earlier results. Training uses the same rule worldwide. The live forecast is separate.</p>
    <h3>Forecast test · Direct 3D</h3>
    <p>In the <a href="#backtest?compare=direct">Direct 3D replay</a>, makoto-learn reshapes a 3D volume to improve forecasts of later epicenters. The initial fit groups nearby M4+ earthquakes, then fits a curved surface with variable thickness to each group. The final fit started from 269,389 eligible depths from 1973–2023 and kept 4,048 components. No external geology enters training.</p>
    <p>For each two-year period we built a forecast from earlier records. We computed how changing each component’s dimensions, height, tilt, bend and weight would change the score. Makoto learned to apply these changes from 15 properties of the group and its history. The group centers and axes stay fixed.</p>
    <p>We trained on 2000–15 and checked progress on 2016–23. The score rewards probability at recorded epicenters and includes a gradual cutoff for the best 5% of Earth. The best validation score came after five updates. We repeated those updates using all periods through 2023. The 30 km control used the same procedure and selected six updates.</p>
    <p><a href="#backtest?compare=shape&cut=tonga">Compare the two shapes below Tonga</a> with identical weights. The blue density is scaled to the number of training events. The forecast integrates the volume, normalizes each component over 0–700 km and adjusts history using the ratio to a smoothed epicenter map. History and fixed-depth controls show the blue volume only for comparison.</p>
    <p>The <a href="#backtest?compare=history">earlier experiment</a> chose among six geometry settings and four strengths. All comparisons on 2024–25 are exploratory because the years had been studied before. Reported depth never determines an event’s forecast rank.</p>
    <h3>Explorer and original 3D fit</h3>
    <p>We fitted the 3D distribution of 53,096 earthquake locations and depths from 1990–2023. We excluded 44,814 events at depths often assigned by convention. Neither plate boundaries nor Slab2 enters the fit.</p>
    <p>Nearby earthquakes can belong to several groups. The model alternates between estimating memberships and learning each group’s shape. Within each group, makoto-learn fits how height varies in two directions along that group’s own axes. The group also has a fitted thickness, width and weight.</p>
    <p>The blue glow samples the combined density of all 355 fitted components. As you zoom in, the globe tilts to show a surface traced at the chosen density. Slide two fingers up or down to tilt, sideways to turn, or pinch to zoom. In Chrome, hold the lower finger still and sweep the upper finger left or right in a small arc. If nothing moves, start with a short sideways slide using both fingers. For 1° steps, focus Turn and press ← or →. On a touchscreen or in Safari on a Mac, twist two fingers in place. With a mouse, hold Shift and drag or use the controls under Subsurface.</p>
    <p>Broader levels can join separate concentrations. Higher levels can split them. The broad background is omitted. The 10 km sampling grid can miss thin features.</p>
    <p>Each level is in fitted events per million cubic kilometres over the training period. The geometry stays fixed as you filter the 2015–2025 catalog. <strong>These concentrations do not identify a unique fault or establish what caused an event.</strong> Live odds use a separate model of location and recent activity. Choose “Why did the first fit lose?” to replay that original location test.</p>
    <button class="action" id="tonga">Zoom to Tonga in 3D →</button>
    <h3>First study · comparison layers</h3>
    <p>Could earthquakes trace the shape of structures underground? We used only epicenters and reported depths to fit curved sheets. A sheet describes a pattern in those observations. Many different structures could produce the same pattern.</p>
    <p><strong>This is our first model.</strong> A <a href="#findings/crossings">later study</a> found that most of its crossings lie near default depths, and that crossings seldom repeat.</p>

    <h3>From broad regions to local groups</h3>
    <p>We grouped ${count(model.train)} epicenters from 2015–23 by proximity on a sphere. Each group can split again at the next scale. In every group, ${link('https://github.com/soramitsu/makoto/tree/master/crates/makoto-learn', 'makoto-learn')} fits a quadratic curve in two directions, east and north. We also try two sheets, alternating between assigning each training event to its closer sheet in depth and refitting both sheets.</p>
    <p>We keep a pair when the error falls by over 45% and over 5 km, with enough observations spread across both sheets. ${local.filter((f) => f.surface.sheets.length === 2).length} of ${local.length} local groups meet these criteria. ${local.filter((f) => crossings(f).length).length} contain a crossing.</p>
    <h3>Reading the layers</h3>
    <p>Curvature shows the sharpest bend across the sheets under a location. Warmer colors mean a tighter bend. We limit each sheet to an ellipse twice the spread of its observations along each principal axis and depths of 0–700 km. Selecting a group outlines its ellipses. They can span gaps in the data.</p>
    <p>Mint lines trace crossings between sheets in the same group, inside both ellipses and at least 5° apart. Select a line or diamond to inspect its group. Filters change the visible earthquakes. Fits stay fixed.</p>
    <h3>Three separate tests</h3>
    <p>Open the <a href="#results">first study</a> to compare depth errors with a plane and group median, or explore where and when later events occurred. The activity tests use an earlier fit through 2020 to keep geometry separate from the years used for calibration. These exploratory comparisons cannot identify causes or predict earthquake dates.</p>
    <p>About 45% of depths are exactly 10 km. We repeated the activity study excluding those depths from the geometry. See ${terms}.</p>
  `
  el.showModal()
  el.scrollTop = 0
}

/** The profile is conditional on location alone. The catalog depth is
 * drawn last, so it cannot select a branch or move a peak. */
function column(e: Quake, fit: Fit, forecastWeights: boolean) {
  const values = profile(fit.patches,fit.fit.events,e.lat,e.lon)
  const peak = Math.max(...values)
  const line = values.map((d,z) => (z ? 'L' : 'M') + (5+z*.4).toFixed(1)+' '+(67-60*d/(peak || 1)).toFixed(2)).join('')
  const at = 5 + e.depth*.4
  return `<h3>Learned density by depth</h3>
    <svg viewBox="0 0 290 92" class="profile" role="img" aria-label="Relative fitted density from 0 to 700 km. Reported depth ${e.depth} km.">
      <path d="${line} V67H5Z" fill="#50d7ff29"/><path d="${line}" fill="none" stroke="#57d8fa" stroke-width="1.6"/>
      <path d="M5 68H285" stroke="#8294a6"/>
      <path d="M${at} 3V68" stroke="${colors[band(e.depth)]}" stroke-width="2"/>
      <text x="5" y="85">0</text><text x="145" y="85" text-anchor="middle">350</text><text x="285" y="85" text-anchor="end">700 km</text>
    </svg>
    <p>${peak < .1 ? 'Very little fitted density here.' : 'Highest density at ' + values.indexOf(peak) + ' km · ' + plainCount(peak) + (forecastWeights ? ' weighted events per million km³ before depth normalization.' : ' fitted events per million km³.')} The vertical line marks the reported depth.${e.depth === 10 ? ' The catalog sometimes uses 10 km as a default.' : ''} A match cannot establish a cause.</p>`
}
const plainCount = (value: number) => value >= 10 ? count(Math.round(value)) : fixed(value)
export function showEvent(e: Quake, level: number, fit?: Fit, slabs?: SlabMesh, forecastWeights = false) {
  const f = e.branch[level]
  const xy = frame(f).project(e.point)
  const estimate = clamp(depth(f.surface.pooled, ...xy), 0, 700)
  $('detail').innerHTML = `<h2>Earthquake · ${e.time.slice(0, 10)}</h2>
    <h1>M${fixed(e.mag)} <span>· ${e.depth} km</span></h1>
    <p id="place"></p><p class="mono">${formatCoordinate(e.lat, e.lon)}<br>${e.time.slice(11, 19)} UTC</p>
    ${fit ? column(e,fit,forecastWeights) : ''}
    ${slabs ? '<p>Slab2 comparison · ' + (slabDepths(slabs,e.lat,e.lon).map(s => slabName(s.slab) + ' ' + fixed(s.depth) + ' km').join(', ') || 'No coverage here') + '</p>' : ''}
    <button class="action" id="event-zoom">Zoom to this event in 3D</button>
    <details><summary>First study · depth estimates</summary>
    <dl><dt>Plane depth</dt><dd>${fixed(predict(f, ...xy))} km</dd><dt>Pooled curve depth</dt><dd>${fixed(estimate)} km</dd><dt>Observed − curve</dt><dd>${fixed(e.depth - estimate)} km</dd></dl>
    <button class="action" id="event-section">${levelNames[level]} depth section →</button></details>
    <p>${link('https://earthquake.usgs.gov/earthquakes/eventpage/' + encodeURIComponent(e.id), 'View USGS event')}</p>`
  $('place').textContent = e.place
}

export function showSection(f: Feature, level: number, filtered: Quake[], contribution?: Contribution) {
  const points = filtered.filter((e) => e.branch[level] === f)
  const sheets = f.surface.sheets
  const trace = crossings(f).flat()
  // Take a transverse slice through the crossing nearest the group center.
  // If the sheets never cross, cut through their centers to show both.
  const nearest = trace.length
    ? trace.reduce((a, b) => (Math.hypot(a[0], a[1]) < Math.hypot(b[0], b[1]) ? a : b))
    : null
  const [[x1, y1], [x2, y2]] = [sheets[0].center, (sheets[1] ?? sheets[0]).center]
  const x0 = nearest?.[0] ?? (x1 + x2) / 2,
    y0 = nearest?.[1] ?? (y1 + y2) / 2
  let angle = slope(f).angle
  if (nearest) {
    const [[u, v], [w, t]] = sheets.map((sheet) => gradient(sheet.coef, x0, y0))
    angle = Math.atan2(v - t, u - w)
    if (Math.abs(w) + Math.abs(t) > Math.abs(u) + Math.abs(v)) angle += Math.PI
  } else if (Math.hypot(x2 - x1, y2 - y1) > 1) angle = Math.atan2(y2 - y1, x2 - x1)
  const c = Math.cos(angle),
    s = Math.sin(angle)
  const { project } = frame(f)
  const along = (x: number, y: number) => c * (x - x0) + s * (y - y0)
  const rows = points.map((e) => ({ x: along(...project(e.point)), depth: e.depth }))
  const extent = Math.max(
    10,
    ...rows.map((p) => Math.abs(p.x)),
    ...sheets.map(
      (sheet) =>
        Math.abs(along(...sheet.center)) +
        2 *
          Math.hypot(
            sheet.spread[0] * Math.cos(angle - sheet.spread[2]),
            sheet.spread[1] * Math.sin(angle - sheet.spread[2]),
          ),
    ),
  )
  const range = Math.ceil(extent / 10) * 10
  const curves = sheets.map((sheet) =>
    Array.from({ length: 401 }, (_, i) => {
      const t = range * (i / 200 - 1),
        x = x0 + c * t,
        y = y0 + s * t
      return { x: t, depth: depth(sheet.coef, x, y), visible: supported(sheet, x, y) }
    }),
  )
  const deepest = Math.max(
    50,
    ...rows.map((p) => p.depth),
    ...curves
      .flat()
      .filter((p) => p.visible)
      .map((p) => p.depth),
  )
  const bottom = Math.ceil(deepest / 50) * 50
  const X = (v: number) => 36 + (1 + v / range) * 139
  const Y = (v: number) => 12 + (v / bottom) * 138
  const ticks = [0, 0.5, 1]
    .map(
      (v) =>
        `<path d="M36 ${Y(v * bottom)}h278" stroke="#ffffff22"/><text x="28" y="${Y(v * bottom) + 4}" text-anchor="end">${v * bottom}</text>`,
    )
    .join('')
  const paths = curves
    .map((curve, i) => {
      const d = curve
        .map((p, j) =>
          p.visible ? (curve[j - 1]?.visible ? 'L' : 'M') + fixed(X(p.x)) + ' ' + fixed(Y(p.depth)) : '',
        )
        .join('')
      return `<path d="${d}" stroke="${sheetColors[i]}" fill="none" stroke-width="2.3"/>`
    })
    .join('')
  const depths = trace.map((p) => p[2])
  const note = nearest
    ? `<b>Crossing at ${fixed(nearest[2])} km</b> in this slice. Across this group the fitted crossings span ${fixed(Math.min(...depths))}–${fixed(Math.max(...depths))} km depth.`
    : sheets.length === 1
      ? 'The model selected a single sheet.'
      : 'No crossing met the overlap, depth and angle criteria.'
  $('detail').innerHTML = `<h2>${levelNames[level]} feature ${String(f.id).padStart(2, '0')}</h2>
    <h1>Depth section<button id="show3d">Zoom to 3D</button></h1><p class="mono">Group center · ${coordinates(f)}</p>
    <div id="scales" class="segmented">${levelNames.map((label, i) => '<button aria-pressed="' + (i === level) + '">' + label + '</button>').join('')}</div>
    <div class="key">Depth (km)<span>Sheet 1</span>${sheets[1] ? '<span>Sheet 2</span>' : ''}${nearest ? '<span class="cut">Crossing</span>' : ''}</div>
    <svg id="plot" role="img" aria-label="Slice through the fitted sheets with ${rows.length} projected observations" viewBox="0 0 330 179">
    ${ticks}<text x="36" y="170">−${range}</text><text x="175" y="170" text-anchor="middle">0 km</text><text x="314" y="170" text-anchor="end">+${range}</text>
    ${rows.map((p) => '<circle cx="' + fixed(X(p.x)) + '" cy="' + fixed(Y(p.depth)) + '" r="1.9" opacity=".68" fill="' + colors[band(p.depth)] + '"/>').join('')}
    ${paths}${nearest ? `<circle cx="175" cy="${Y(nearest[2])}" fill="${seamColor}" stroke="#11312f" r="4.3"/>` : ''}</svg>
    <p class="cut-note">${note}</p>
    <p>${rows.length ? count(rows.length) + ' events projected onto a slice at ' + (Math.round(450 - angle / rad) % 360) + '° from north.' : 'No events match these filters.'} The lines show only this slice. Axis scales differ.</p>
    <dl><dt>Training events</dt><dd>${count(f.train)}</dd>
    <dt>At exactly 10 km</dt><dd>${count(f.at_ten)}</dd>
    ${
      f.test.n
        ? `<dt>Test events</dt><dd>${count(f.test.n)}</dd>
    <dt>Pooled curve error</dt><dd>${fixed(f.test.curve)} km</dd>
    <dt>Plane error</dt><dd>${fixed(f.test.plane)} km</dd>
    <dt>Median baseline error</dt><dd>${fixed(f.test.median)} km</dd>`
        : ''
    }</dl>
    ${
      contribution
        ? `<h2>Study · 2024–25</h2><dl>
      <dt>Test events</dt><dd>${count(contribution.n)}</dd>
      <dt>In Jul–Dec 2025</dt><dd>${count(contribution.last_six)}</dd>
      <dt>Location gain</dt><dd>${(contribution.spatial / contribution.n).toFixed(4)}</dd>
      <dt>Timing gain</dt><dd>${(contribution.temporal / contribution.n).toFixed(4)}</dd></dl>
      <p>Mean log score gain in nats per event for this group. Positive values favor adding both features to the global model. Filters only change the plot.</p>`
        : `<p>${f.test.n ? 'Mean absolute errors use all 2024–25 events in this group. The pooled curve fits all training depths together.' : 'No depth test scores for this fit.'}</p>`
    }
    <button class="text-action" id="how">How the model works ↗</button>`
}
