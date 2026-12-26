import { count, ink, intervals, odds, percent, plain, plot, row, section, signed, type Everything } from './findings.ts'

const mark = (kind: 'yes' | 'no' | 'open', text: string) => `<i class="mark ${kind}"></i>${text}`
const paper = (text: string, doi: string) => `<a href="https://doi.org/${doi}">${text}</a>`
const months = (iso: string) => new Date(iso).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' })

export function story(all: Everything) {
  const { depths, places, sequences, built, synthetic, observation, diagnosis, polar, confirmation, forecast, outlook, replay, model, study } = all
  const [kam, decades, slab, seams] = [diagnosis.kamchatka, built.decades, built.slab2, built.decades.seams_repeated]
  const contrast = (added: string, reference: string, events = 'all') => depths.contrasts.find((c) => c.added === added && c.reference === reference && c.events === events)!
  const score = (name: string) => depths.scores.find((s) => s.model === name)!
  const curved = contrast('curved', 'flat')
  const scene = (name: string, pins: boolean, events: number) => synthetic.rows.find((r) => r.scene === name && r.default_depths === pins && r.events === events)!
  const deep = built.mechanisms.filter((m) => m.depths === '70-300 km' || m.depths === '300-700 km')
  const shallow = built.mechanisms.filter((m) => !deep.includes(m))
  const place = polar.location.all.leave_one_sector_out
  const rotation = polar.location.all.rotation_null.temperature
  const whillans = polar.rhythm.find((r) => r.site === 'Whillans Ice Stream' && r.depths === 'subsurface')!
  const year = (y: number) => observation.years.find((v) => v.year === y)!
  const off = built.patches.filter((p) => p.sheet && !p.slab)
  const steep = off.reduce((a, b) => (a.dip > b.dip ? a : b))
  const tested = confirmation.protocol.verdicts
  const passed = tested.filter((v) => v.passed).length
  const words = ['', 'one', 'two', 'three', 'four', 'five']
  // The first two quantities listed for a claim are gains over all events and
  // over declustered events, both in nats per event.
  const short: Record<string, string> = { H1: 'Bent over flat', H2: 'Sheets with history', H3: 'Crossings', H4: 'Curvature', H5: 'Geometry in aftershocks' }
  const confirmationRows = tested.flatMap((v) => v.estimates.slice(0, 2).map((g, i) => row(short[v.id] + (i ? ', declustered' : ''), g, { hollow: i === 1 })))
  const held = (id: string) => tested.find((v) => v.id === id)!.passed

  // Gain in forecast depth over earlier events and the sequence in progress.
  const deeper = (era: 'retrospective' | 'inspected' | 'rehearsal', events: string, joint = false) =>
    forecast[era].find((g) => g.events === events)!.contrasts.find((c) => c.added === 'history+sequence+sheets' + (joint ? '+joint' : '') && c.reference === 'history+sequence')!
  const steady = (group: 'isolated' | 'clustered') => forecast.years.filter((y) => y[group].interval[0] > 0).length

  const spans = [['1', '24 hours'], ['7', '7 days'], ['30', '30 days']] as const
  const daily = replay.horizons[0]
  // Pool the replay's circles over all three time windows.
  const circles = Array.from({ length: 10 }, (_, i) => {
    const bins = replay.horizons.flatMap((h) => h.reliability).filter((b) => Math.min(9, Math.floor(10 * b.forecast)) === i)
    const n = bins.reduce((a, b) => a + b.n, 0)
    const mean = (f: (b: { forecast: number; observed: number }) => number) => (n ? bins.reduce((a, b) => a + b.n * f(b), 0) / n : null)
    return { label: `${10 * i}–${10 * i + 10}%`, n, forecast: mean((b) => b.forecast), observed: mean((b) => b.observed) }
  }).filter((c) => c.n >= 20)

  const registered = (added: string, reference: string) => confirmation.depths.contrasts.find((c) => c.added === added && c.reference === reference && c.events === 'all')!
  const [bent, joined] = [registered('curved', 'flat'), registered('curved+history', 'history')]
  const answers = ([
    ['Do sheets add to a map of past earthquakes?', held('H2') ? 'yes' : 'open', held('H2') ? 'Yes, confirmed' : 'Unclear', 'Together they located later earthquakes better than the map alone, in 2024–25 and again in 2026.', 'sheets'],
    ['Are the sheets bent?', held('H1') ? 'yes' : 'open', held('H1') ? 'Yes, confirmed' : 'Probably', 'Bending improved 3D locations in both tests. Its gain in depth was unclear in 2026, so our full claim did not pass.', 'confirm'],
    ['Are the sheets known structures?', 'yes', 'Mostly', `${slab.on_slab} of ${slab.sheets} lie on slabs already mapped by USGS. None points to an unknown structure.`, 'sheets'],
    ['Do larger sheets guide smaller ones?', 'no', 'Not measurably', 'Tying local sheets to regional ones changed nothing we could detect.', 'sheets'],
    ['Do the sheets really cross?', 'no', 'Not shown', 'Crossings fitted to one period seldom reappear in another.', 'crossings'],
    ['Do bends and crossings help say where?', 'no', 'Barely, if at all', 'A map of past earthquakes already holds nearly all the information.', 'where'],
    ['Do they help say when?', 'no', 'No', 'They add nothing to a standard aftershock model.', 'when'],
    ['Can we forecast the next earthquakes?', 'open', 'Only as odds', 'Recent activity says where chances rise. Nobody can name the time, place and size of the next one.', 'outlook'],
    ['Do sheets help say how deep?', 'open', 'A little', 'They improve depth forecasts for earthquakes that do not follow others. A test on 2027 is planned.', 'deep'],
    ['Does bending stress explain deep Antarctic events?', 'open', 'Not supported', 'The deep events we could compare lean the other way, but there are few of them.', 'antarctica'],
  ] as const).map(([q, kind, a, why, id]) => `<tr><th scope="row"><a href="#findings/${id}">${q}</a></th><td>${mark(kind, a)}</td><td>${why}</td></tr>`).join('')

  const parts: [string, string, string][] = [
    ['sheets', 'Curved sheets', section('sheets', 'Earthquakes trace curved sheets', `
      <p>We described where earthquakes concentrate in three ways: round clouds, flat sheets and bent sheets. Each was fitted to ${count(depths.train)} earthquakes from 2015–2023, then scored on ${count(depths.test)} later ones. Bending a flat sheet raised the probability density at the later hypocenters by ${percent(Math.exp(curved.place.gain) - 1)} on average.</p>
      ${intervals({
        title: 'Gain in locating later earthquakes in 3D',
        note: 'Mean log density difference in nats per event, 2024–25. Lines show 95% block resampling ranges.',
        unit: 'nats/event',
        rows: [
          row('Bent over flat sheets', curved.place),
          row('Bent, declustered', contrast('curved', 'flat', 'declustered').place, { hollow: true }),
          row('Bent sheets over local history', contrast('curved', 'history').place),
          row('Both over local history', contrast('curved+history', 'history').place),
          row('Parent guidance over none', contrast('guided', 'curved').place),
        ],
        better: 'Right is better',
      })}
      <p>Sheets alone match a detailed map of past earthquakes and do not beat it. Combining the two beats either. Letting larger regional sheets guide local ones made no measurable difference, so we found <strong>no benefit from the hierarchy</strong> beyond grouping. The <a href="#findings/confirm">2026 test</a> confirmed the gain from combining sheets with history.</p>
      ${intervals({
        title: 'Typical depth error, given the epicenter',
        note: `Mean absolute error in km on the same ${count(depths.test)} events, defaults excluded.`,
        unit: 'km',
        signs: false,
        digits: 1,
        range: [0, 60],
        rows: [['blob', 'Round clouds', ink.other], ['flat', 'Flat sheets', ink.other], ['history', 'Nearest past events', ink.other], ['curved', 'Bent sheets', ink.main], ['curved+history', 'Bent sheets and past events', ink.main]].map(([key, label, color]) => ({ label, value: score(key).depth_mae, color })),
        better: 'Left is better',
      })}
      <h3>The same sheets come back from different decades</h3>
      <p>We fitted 1990–2014 and 2015–2023 separately, with no shared events. Of ${decades.earlier.sheets} sheets in the earlier fit, ${decades.within_15_km_and_20_degrees} have a later counterpart within 15 km and 20°. Where the two fits overlap, the median gap is ${plain(decades.median_distance_km, 0)} km and ${plain(decades.median_angle, 0)}°.</p>
      <h3>Most of them are subducting slabs</h3>
      <p>We compared the sheets with ${paper('Slab2', '10.1126/science.aat4723')}, the USGS model of sinking plates. ${slab.on_slab} of ${slab.sheets} sheets lie over a modeled slab, at a median angle of ${plain(slab.median_angle, 0)}°. Sheets with borrowed orientations sit at ${plain(slab.borrowed_angle.median, 0)}°. Sheets that bend more sharply lie where Slab2 does too (rank correlation ${plain(slab.curvature.spearman)}, ${odds(slab.curvature.p)}). Slab2 used some of the same earthquakes, so this checks the method and reveals no new structure.</p>
      ${intervals({
        title: 'Angle between each sheet and independent evidence',
        note: 'Mean or median degrees. Cyan shows the same comparison after shuffling or turning the sheets. Stress axes are pressure or tension axes from earthquake mechanisms.',
        unit: 'degrees',
        signs: false,
        digits: 1,
        range: [0, 50],
        rows: [
          { label: 'Slab2 surface', value: slab.median_angle, note: `${slab.on_slab} sheets` },
          { label: 'Slab2, shuffled', value: slab.borrowed_angle.median, color: ink.other },
          ...deep.flatMap((m) => [
            { label: `Stress axis, ${m.depths.replace('-', '–')}`, value: m.stress_axis.mean_angle, note: `${m.stress_axis.sheets} sheets` },
            { label: 'Turned sheets', value: m.stress_axis.turned, color: ink.other },
          ]),
          ...shallow.flatMap((m) => [
            { label: `Fault plane, ${m.depths.replace('-', '–')}`, value: m.nodal_plane.mean_angle, note: `${m.nodal_plane.sheets} sheets` },
            { label: 'Turned sheets', value: m.nodal_plane.turned, color: ink.other },
          ]),
        ],
        better: 'Smaller means closer',
      })}
      <p>Below 70 km, stress axes run close to the plane of the sheet. Above 70 km, one of the two possible fault planes lies closer to the sheet than chance. Both patterns match the long-established picture of plates sliding past each other near the surface and ${paper('stress guided along the slab at depth', '10.1029/RG009i001p00103')}. Our model never saw mechanisms.</p>
      <h3>What lies off the known slabs</h3>
      <p>${off.length} sheets match no part of Slab2. ${off.filter((p) => p.dip < 15).length} of them are nearly level and span broad belts of shallow earthquakes. The exception stands at ${plain(steep.dip, 0)}° beneath the Marianas, ${plain(steep.center[2], 0)} km down. Slab2 stops near 310 km there. Published tomography shows ${paper('the Mariana slab continuing into the lower mantle', '10.1038/353037a0')}, so the sheet probably follows a known slab past the edge of the reference model. Neither decade alone had enough events to repeat it.</p>
      <p>We found <strong>no sheet that points to an unknown structure</strong>.</p>
      <p><a class="action" href="#lab/tonga?slab=1">Compare Tonga with Slab2 →</a><a class="action" href="#lab/mariana?slab=1">See the Mariana sheet →</a></p>`)],

    ['crossings', 'Crossings', section('crossings', 'The crossings do not hold up', `
      <p>The first model found crossing sheets in ${diagnosis.crossings.with_crossing} of ${diagnosis.crossings.groups} local groups. In ${diagnosis.crossings.mostly_within_8_km_of_10_km} of those, most of the crossing lies within 8 km of 10 km depth, the value catalogs assign when they cannot resolve one. Those lines may mark where a dipping sheet meets a reporting convention.</p>
      <p>The revised model ignores default depths and can represent vertical sheets. It still finds ${built.seams.length} crossings, but few of them appear again in a separate fit.</p>
      ${intervals({
        title: 'Share of crossing line found again within 25 km',
        note: 'Two separate fits, 1990–2014 and 2015–2023. Cyan shows ordinary points on the same sheets.',
        unit: 'percent',
        signs: false,
        digits: 1,
        range: [0, 100],
        rows: [
          { label: 'Earlier crossings', value: 100 * seams.within_25_km, note: `${seams.seams} crossings` },
          { label: 'Ordinary points', value: 100 * seams.ordinary_points, color: ink.other },
          { label: 'Later crossings', value: 100 * decades.seams_repeated_reverse.within_25_km, note: `${decades.seams_repeated_reverse.seams} crossings` },
          { label: 'Ordinary points', value: 100 * decades.seams_repeated_reverse.ordinary_points, color: ink.other },
        ],
      })}
      <h3>Could the method find a real one?</h3>
      <p>Yes, with enough data. We simulated a bending slab cut by a vertical fault, added realistic location errors and default depths, and refitted each of ${synthetic.replicates} synthetic catalogs.</p>
      ${plot({
        title: 'Synthetic catalogs in which a crossing was found',
        note: 'Slab cut by a vertical fault, with default depths. The true crossing exists in every catalog.',
        x: ['80 events', '250 events', '800 events'],
        kind: 'bar',
        range: [0, 1],
        format: percent,
        series: [
          { name: 'Revised model', color: ink.main, values: [80, 250, 800].map((n) => scene('crossing', true, n).revised_crossing_rate) },
          { name: 'First model', color: ink.other, values: [80, 250, 800].map((n) => scene('crossing', true, n).original_crossing_rate) },
        ],
      })}
      <p>The first model writes depth as a function of map position, so it cannot draw a vertical fault. Given a single slab, the revised model reported a false crossing in at most ${percent(Math.max(...synthetic.rows.filter((r) => r.scene === 'slab').map((r) => r.revised_crossing_rate)))} of catalogs. The first model did so in ${percent(scene('slab', true, 80).original_crossing_rate)} of catalogs with 80 events and default depths. Real groups may hold more than two sheets and messier errors.</p>`)],

    ['where', 'Where', section('where', 'Bends and crossings barely help say where', `
      <p>We divided the globe into ${count(places.cells)} equal cells and scored ${count(places.events)} earthquakes in two-year steps from 2000 through 2025. At each step, geometry, history and weights came only from earlier years. The comparison model already knows plate boundaries, past activity and whether a sheet lies underneath.</p>
      ${intervals({
        title: 'Location gain per event, 2000–2025',
        note: 'Nats per event with 95% block resampling ranges. Hollow marks count only events outside clusters.',
        unit: 'nats/event',
        digits: 4,
        rows: ([['history', 'boundary', 'Past activity over plate boundaries'], ['support', 'history', 'Sheets over past activity'], ['curvature', 'support', 'Curvature over sheets'], ['crossing', 'support', 'Crossings over sheets']] as const).slice(1).flatMap(([a, b, label]) => {
          const w = places.pooled[`${a} over ${b}`]
          return [row(label, w['every event']!), row(label.split(' over')[0] + ', declustered', w.declustered!, { hollow: true })]
        }),
        better: 'Right favors geometry',
      })}
      ${plot({
        title: 'The same test in each two-year window',
        note: 'Average gain per event over the model with sheets. Windows from 2014 on overlap years we had already examined.',
        x: places.windows.map((w) => String(w.start)),
        every: 2,
        format: (v) => signed(v, 3),
        series: [
          { name: 'Crossings', color: ink.main, values: places.windows.map((w) => w.crossing) },
          { name: 'Curvature', color: ink.other, values: places.windows.map((w) => w.curvature) },
        ],
      })}
      <ul>
        <li><strong>Past earthquakes do nearly all the work.</strong> Adding them to plate boundaries gains ${plain(places.pooled['history over boundary']['every event']!.gain)} nats per event. No geometric feature adds more than ${plain(Math.max(...['support over history', 'curvature over support', 'crossing over support'].map((k) => Math.abs(places.pooled[k]['every event']!.gain))), 4)} in either direction.</li>
        <li><strong>Curvature made predictions slightly worse</strong> over the full period.</li>
        <li><strong>Crossings leave a trace too small to matter.</strong> Spinning each crossing about its sheet gave a smaller gain in ${places.scrambled.crossing.null.filter((v) => v < places.scrambled.crossing.actual).length} of ${places.scrambled.crossing.null.length} trials (${odds(places.scrambled.crossing.p)}). But the gain is about a tenth of a percent, appears only after 2014, and shrinks to ${plain(places.regions.crossing.gain, 4)} in regions left out of the fit.</li>
      </ul>`)],

    ['kamchatka', 'Kamchatka', section('kamchatka', 'One sequence made the first model look good', `
      <p>The first study reported a small location gain of ${signed(kam.published.gain, 4)} nats per event, led by one group near Kamchatka. We traced it to the aftershocks of the magnitude ${kam.mainshock.mag} earthquake of ${months(kam.mainshock.time)}.</p>
      ${intervals({
        title: 'What is left of the published gain',
        note: 'Location gain from curvature and crossings together, 2024–25. Each row refits both models. The coefficients never see the test years.',
        unit: 'nats/event',
        digits: 4,
        rows: [
          { label: 'As published', value: kam.published.gain, note: `${count(kam.published.events)} events` },
          { label: 'Without the sequence', value: kam.without_sequence.gain, note: `${count(kam.without_sequence.events)} events` },
          { label: 'One event per cell', value: kam.one_event_per_cell.gain, note: `${count(kam.one_event_per_cell.events)} events` },
          { label: 'With history from 1990', value: kam.with_history.gain, note: `${count(kam.with_history.events)} events` },
          { label: 'History, no sequence', value: kam.with_history_without_sequence.gain, note: `${count(kam.with_history_without_sequence.events)} events` },
        ],
        better: 'Right favors geometry',
      })}
      <ul>
        <li>One 63 km cell holds ${kam.top_cells[0].events} of the test events and ${percent(kam.top_cell_share['1'])} of the total gain.</li>
        <li>From 2015 through 2020, that cell had only ${kam.top_cells[0].before} events, so the baseline called it quiet. Since 1990 it has had ${kam.top_cells[0].since_1990}. The geometry was making up for a short memory.</li>
        <li>Moving a sequence of the same size to each of ${kam.same_sequence_elsewhere.groups} groups gave a positive total in ${kam.same_sequence_elsewhere.positive}. The geometry helps in some places and hurts in most.</li>
      </ul>
      <p><a class="action" href="#lab/kamchatka">Explore Kamchatka in 3D →</a><a class="action" href="#kamchatka">See the first study's map →</a></p>`)],

    ['when', 'When', section('when', 'Sheet geometry does not improve timing', `
      <p>Most earthquakes at this scale follow others. The standard ${paper('epidemic-type aftershock model', '10.1023/A:1003403601725')} (ETAS) captures that. We asked whether curvature and crossings change the steady background rate or the number of aftershocks.</p>
      ${intervals({
        title: 'Gain from adding geometry to ETAS',
        note: 'Magnitude 5 and above, in nats per event. Labels say which part of the model uses geometry. Each two-year window is scored with a model fitted to the four years before.',
        unit: 'nats/event',
        digits: 4,
        rows: (['background', 'triggering', 'both'] as const).flatMap((k) => {
          const label = { background: 'Background', triggering: 'Aftershocks', both: 'Both' }[k]
          return [row(label + ', 2000–13', sequences.retrospective[k + ' over etas']), row(label + ', 2014–25', sequences.inspected[k + ' over etas'], { hollow: true })]
        }),
        better: 'Right favors geometry',
      })}
      <p>ETAS itself gains ${plain(sequences.retrospective['etas over poisson'].gain, 1)} nats per event over a steady rate, because aftershocks cluster. Adding geometry to aftershock numbers lowered the score for 2000–2013 and made no clear difference after that. Nothing here says when an earthquake will happen.</p>`)],

    ['outlook', 'Live forecast', section('outlook', 'Folds in eleven dimensions sharpen the odds a little', `
      <p>The <a href="#live">forecast</a> starts from the aftershock model above and issues odds ahead of time. We asked whether a richer description of each place and moment improves them. Eleven numbers cover recent activity, long-run rates, typical depth and clustering, so every place and moment is a point in eleven dimensions. makoto-learn searched that space for folds: lines past which the standard model runs too high or too low.</p>
      ${intervals({
        title: 'What each part adds to the forecast, 2000–2026',
        note: 'Nats per event with 95% block resampling ranges, magnitude 5 and above. Each two-year window is scored with a model fitted to earlier years.',
        unit: 'nats/event',
        rows: spans.flatMap(([h, span]) => [
          row('Surface over ETAS, ' + span, outlook[h].pooled['folded over etas']),
          row('Folds alone, ' + span, outlook[h].pooled['folded over flat'], { hollow: true }),
          row('Adding sheets, ' + span, outlook[h].pooled['shape, folded'], { color: ink.other }),
        ]),
        better: 'Right is better',
      })}
      ${plot({
        title: 'Gain over ETAS in each two-year window',
        note: 'Average per event. The last window ends in December 2026.',
        x: outlook['1'].windows.map((w) => String(w.start)),
        every: 2,
        format: (v) => signed(v, 2),
        series: spans.map(([h, span], i) => ({ name: span, color: [ink.main, ink.other, ink.third][i], values: outlook[h].windows.map((w) => w.gains[1]) })),
      })}
      <ul>
        <li><strong>The surface helps a little.</strong> Over 24 hours it raised the probability of what happened by ${percent(Math.exp(outlook['1'].pooled['folded over etas'].gain) - 1)} on average. ETAS alone raises it ${plain(Math.exp(outlook['1'].pooled['etas over steady'].gain), 1)} times over a steady rate. The surface gained in ${spans.map(([h, span]) => `${outlook[h].windows.filter((w) => w.gains[1] > 0).length} of ${outlook[h].windows.length} windows at ${span}`).join(', ')}.</li>
        <li><strong>Folds give part of that.</strong> They supply ${percent(outlook['1'].pooled['folded over flat'].gain / outlook['1'].pooled['folded over etas'].gain)} of the gain at 24 hours and less at longer times. A flat surface over the same eleven numbers gives the rest.</li>
        <li><strong>Sheets add nothing we can measure.</strong> We also tried their number, curvature, crossings and strike, with the trend of past epicenters. Every range spans zero, so the live forecast leaves them out.</li>
        <li><strong>Size stays unpredictable.</strong> Letting the same space favor larger or smaller earthquakes gained ${plain(outlook.size.pooled.folded.gain, 3)} nats per event, under 1%. The page uses one size distribution for the whole Earth.</li>
      </ul>
      <h3>Do the stated chances come true?</h3>
      <p>We replayed 2026 through the code this website runs, with a model fitted only through 2025. The daily forecasts expected ${count(Math.round(daily.expected))} earthquakes of magnitude 5 and above, and ${count(daily.events)} came. They expected ${plain(daily.large.expected, 0)} of magnitude 6 and above, and ${daily.large.recorded} came. Aftershocks arrive in bunches, which leaves fewer separate chances to see one. We allow for that, with the size of a bunch set on 2024–2025.</p>
      ${plot({
        title: 'Stated chance against how often an earthquake came',
        note: `The ${replay.listed} listed circles of ${replay.radius_km} km in every 2026 forecast, for all three time windows. Groups with fewer than 20 circles are left out.`,
        x: circles.map((c) => c.label),
        every: 1,
        kind: 'bar',
        range: [0, 1],
        format: percent,
        series: [
          { name: 'Stated chance', color: ink.other, values: circles.map((c) => c.forecast) },
          { name: 'Earthquake came', color: ink.main, values: circles.map((c) => c.observed) },
        ],
      })}
      <p>All of this is exploratory. We had already examined these years, including 2026, and corrected the model after a first replay showed chances set too high. A chance is not a warning. Of the ${daily.large.recorded} earthquakes of magnitude 6 and above in the replay, ${daily.large.quiet} struck where the odds that day stood below twice their usual level.</p>
      <p><a class="action" href="#live">Open the live forecast →</a><a class="action" href="https://github.com/takemiyamakoto/earthquakes/blob/master/docs/outlook.md">Read the method →</a></p>`)],

    ['deep', 'How deep', section('deep', 'Sheets help say how deep an isolated earthquake is', `
      <p>Suppose an earthquake has just struck and we know only its place on the map. How deep is it? Earlier earthquakes nearby are a good guide, and so are the aftershocks in progress. We asked what sheets add once a forecast already uses both.</p>
      ${intervals({
        title: 'Gain in forecast depth from adding sheets',
        note: 'Nats per event with 95% block resampling ranges, on earthquakes later than each fit. Hollow marks show clustered events, for the version that suited them best.',
        unit: 'nats/event',
        rows: ([['retrospective', '2002–13'], ['inspected', '2014–25'], ['rehearsal', '2026']] as const).flatMap(([era, years]) => [
          row('Isolated, ' + years, deeper(era, 'isolated').depth_log),
          row('Clustered, ' + years, deeper(era, 'clustered', true).depth_log, { hollow: true }),
        ]),
        better: 'Right favors sheets',
      })}
      ${plot({
        title: 'The same gain in each year',
        note: 'Average gain per event from adding sheets.',
        x: forecast.years.map((y) => String(y.year)),
        every: 4,
        format: (v) => signed(v, 2),
        series: [
          { name: 'Isolated', color: ink.main, values: forecast.years.map((y) => y.isolated.gain) },
          { name: 'Clustered', color: ink.other, values: forecast.years.map((y) => y.clustered.gain) },
        ],
      })}
      <ul>
        <li><strong>Isolated earthquakes gain a little, every year.</strong> The range lies above zero in ${steady('isolated')} of ${forecast.years.length} single years. In 2014–25 the depth score improved by ${plain(deeper('inspected', 'isolated').depth_crps.gain, 1)} km, about ${percent(deeper('inspected', 'isolated').depth_crps.gain / forecast.inspected[0].scores[1].depth_crps)}.</li>
        <li><strong>Aftershocks gain little that lasts.</strong> The depths of the events before them already say most of it. The range lies above zero in ${steady('clustered')} of ${forecast.years.length} years.</li>
      </ul>
      <p>We designed this forecast after seeing results for 2002–2025, and had already examined 2026, so all of this is exploratory. A <a href="https://github.com/takemiyamakoto/earthquakes/blob/master/research/protocol-2027.json">written protocol</a> will test it on earthquakes from 2027. It assumes the place is known. It cannot say where or when an earthquake will happen.</p>`)],

    ['antarctica', 'Antarctica', section('antarctica', 'In Antarctica, instruments decide what we see', `
      <p>A ${paper('2024 catalog', '10.1785/0220240076')} lists ${count(polar.events)} Antarctic events from 2000 to 2020. ${count(polar.near_erebus)} of them lie within 50 km of Mount Erebus, beside a dense network. For at least a year in total, only ${percent(polar.coverage.share_watched_a_year[2])} of the continent had four stations within 200 km.</p>
      ${intervals({
        title: 'What predicts where Antarctic events were recorded',
        note: 'Scored on 45° sectors left out of each fit, in nats per cell-month. Mantle temperature is from an independent model.',
        unit: 'nats/cell-month',
        digits: 2,
        rows: [
          { label: 'Stations over nothing', value: place['stations over uniform'].gain, interval: place['stations over uniform'].interval, color: ink.other },
          { label: 'Mantle temperature over stations', value: place['temperature over stations'].gain, interval: place['temperature over stations'].interval },
          { label: 'Temperature gradient over stations', value: place['gradient over stations'].gain, interval: place['gradient over stations'].interval },
        ],
        better: 'Right is better',
      })}
      <ul>
        <li><strong>Warm mantle is a lead.</strong> Within the fitted data, warm mantle goes with more events than any of ${rotation.rotations} rotations of the same map about the pole (${odds(rotation.p)}). It did not reliably predict sectors left out.</li>
        <li><strong>We found no support for bending stress.</strong> If deep events gather where strong mantle meets weak, they should sit on steep temperature gradients. The ${polar.deep_against_shallow.deep} deep events we could compare leaned the other way (${odds(polar.deep_against_shallow.gradient_p)}). This catalog stops at 100 km, so it cannot test the ${paper('deeper upper-mantle earthquakes', '10.1126/science.aea9895')} reported in 2026.</li>
        <li><strong>A resolved depth does not mean a tectonic earthquake.</strong> At Whillans Ice Stream, ${whillans.independent} separate events placed below the surface follow the daily and twice-daily tides (${odds(Math.max(whillans.solar_day, whillans.m2_tide))}). Ice slip there is ${paper('known to follow the tides', '10.1038/nature06990')}. The catalog does not label event types.</li>
      </ul>
      <p><a class="action" href="#antarctica">Go to Antarctica →</a></p>`)],

    ['blind', 'Blind spots', section('blind', 'What the catalogs cannot show', `
      <p>Many reported depths are placeholders. When arrival times cannot fix a depth, catalogs assign one, often 33 km in older records and 10 km today. Such values draw flat layers that no earthquake made.</p>
      ${plot({
        title: 'Share of earthquakes with a default depth',
        note: 'Magnitude 4.8 and above. All defaults also counts 5 km, 35 km and multiples of 50 km from 100 km down.',
        x: observation.years.map((y) => String(y.year)),
        every: 5,
        format: percent,
        range: [0, 0.7],
        series: [
          { name: 'All defaults', color: ink.main, values: observation.years.map((y) => y.pinned) },
          { name: 'Exactly 10 km', color: ink.other, values: observation.years.map((y) => y.ten) },
          { name: 'Exactly 33 km', color: ink.third, values: observation.years.map((y) => y.thirty_three) },
        ],
      })}
      <ul>
        <li>The share reached ${percent(year(2025).pinned)} in 2025. Our geometry fits skip these depths and may lose some real ones.</li>
        <li>Where a depth was resolved, its median reported error is ${plain(observation.summary.median_depth_error_km, 1)} km.</li>
        <li>We could estimate the smallest reliably recorded magnitude in ${observation.summary.cells_with_completeness} regions. In ${observation.summary.completeness_above_4_8} it exceeds our 4.8 cutoff, so quiet there may only mean unrecorded.</li>
      </ul>
      <p>To see this on the globe, open <a href="#">Comparison layers</a> and choose a <b>Map fill</b>.</p>`)],

    ['confirm', 'The 2026 test', section('confirm', `2026 ${passed === tested.length ? 'confirmed every claim' : passed ? 'confirmed ' + words[passed] + ' of ' + words[tested.length] + ' claims' : 'confirmed none of our claims'}`, `
      <p>Any model can look good on data that shaped it. On ${months(confirmation.protocol.frozen_at)} we wrote down five claims, how to test each one and what we expected, and recorded a digest of the code. Only then did we download ${count(confirmation.events)} earthquakes from 2026 and run the test, once.</p>
      <table class="verdicts"><thead><tr><th scope="col">Claim</th><th scope="col">Result</th><th scope="col">Beforehand</th></tr></thead><tbody>${tested
        .map((v) => `<tr><th scope="row">${v.claim}</th><td>${v.passed ? mark('yes', 'Passed') : mark('no', 'Did not pass')}</td><td>${v.expected === 'pass' ? 'Expected to pass' : 'Not expected to pass'}</td></tr>`)
        .join('')}</tbody></table>
      ${intervals({
        title: 'Gains on 2026 earthquakes',
        note: 'Nats per event with 95% block resampling ranges. Hollow marks leave out clustered events. A claim passes only if every range it lists lies above zero.',
        unit: 'nats/event',
        digits: 4,
        rows: confirmationRows,
        better: 'Right supports the claim',
      })}
      <h3>Why the first claim did not pass</h3>
      <p>It required bent sheets to improve both the 3D location and the depth. Location improved, by ${signed(bent.place.gain, 3)} nats per event. Depth scores improved by ${plain(bent.depth_crps.gain, 1)} km with a range of ${signed(bent.depth_crps.interval[0], 1)} to ${signed(bent.depth_crps.interval[1], 1)} km, so the data leave that part open.</p>
      <h3>The gains shrank</h3>
      <p>Bending gained ${percent(bent.place.gain / curved.place.gain)} of what it did in 2024–25. Adding sheets to history gained ${percent(joined.place.gain / contrast('curved+history', 'history').place.gain)}. Results on years that shaped a model often look better than they should.</p>
      <p>Recent catalog entries can still change as analysts review them. The run is final, and 2026 now counts as inspected data.</p>`)],

    ['maths', 'How it works', section('maths', 'How it works', `
      <h3>A sheet</h3>
      <p>Picture a sheet of paper floating underground at any tilt. It can bend like a saddle or a gutter, and it has a thickness. Earthquakes are likely near the paper and rare far from it. The model finds the position, tilt, bend and thickness that make the recorded locations most probable. <a href="https://github.com/soramitsu/makoto/tree/master/crates/makoto-learn">makoto-learn</a> solves for the bend.</p>
      <h3>Curvature</h3>
      <p>A gutter bends one way and is flat along its length. A saddle bends both ways. The two numbers are called principal curvatures. A curvature of 2 per 1,000 km matches a circle 500 km in radius.</p>
      <h3>Nats</h3>
      <p>A nat measures how much more probability one model gave to what happened. A gain of 0.1 nats per event means about ${percent(Math.exp(0.1) - 1)} more, on average. Zero is a tie. When a 95% range includes zero, the data do not settle it.</p>
      <h3>Fair scoring</h3>
      <p>Every model is fitted before the events it is scored on. No score picks a sheet by looking at the depth it is trying to predict. We had already looked at events from 2015 to 2025 while building the models, so only 2026 counts as confirmation.</p>
      <p><a class="action" href="#model">How the geometry is learned →</a><a class="action" href="#results">The first study →</a></p>
      <p>The <a href="https://github.com/takemiyamakoto/earthquakes/blob/master/docs/methods.md">methods page</a> gives every equation and setting.</p>`)],

    ['data', 'Downloads', section('data', 'Downloads', `
      <p>Every number on this page comes from these files.</p>
      <ul class="files">${([
        ['structures.json', 'Sheets, crossings and comparisons'], ['depths.json', 'Location and depth scores'], ['places.json', 'Where: 26 years of windows'],
        ['sequences.json', 'When: triggering models'], ['forecast.json', 'How deep: forecasts by year'], ['outlook.json', 'Live forecast: scores by window'], ['outlook-replay.json', 'Live forecast: 2026 replayed'], ['confirmation.json', 'The 2026 test'], ['diagnosis.json', 'Kamchatka and the first crossings'],
        ['synthetic.json', 'Synthetic recovery'], ['observation.json', 'Completeness and depth quality'], ['antarctica.json', 'Antarctic results'],
        ['antarctica-events.json', 'Antarctic events shown on the map'], ['model.json', 'First model'], ['occurrence.json', 'First occurrence study'],
      ] as const).map(([f, about]) => `<li><a href="./data/${f}" download>${f}</a><small>${about}</small></li>`).join('')}</ul>
      <p>The first model used ${count(model.train + model.test)} earthquakes. Catalogs, sources and licenses are listed under <a href="#data">Data</a>.</p>`)],
  ]

  return `<div class="story"><div class="contents" role="navigation" aria-label="Findings">${parts.map(([id, short]) => `<a href="#findings/${id}">${short}</a>`).join('')}</div>
    <article><h1>What earthquakes reveal about the shapes below</h1>
      <p class="lede">Earthquakes outline curved sheets underground, and most of those sheets are plates sinking into the mantle. Adding them sharpened a map of past earthquakes, even on 2026 events we had never examined. Their bends and crossings barely help say where later earthquakes occur, and do not help say when.</p>
      <table class="verdicts"><thead><tr><th scope="col">Question</th><th scope="col">Answer</th><th scope="col">Why</th></tr></thead><tbody>${answers}</tbody></table>
      ${parts.map((p) => p[2]).join('')}</article></div>`
}
