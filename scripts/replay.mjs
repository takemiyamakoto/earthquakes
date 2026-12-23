// Replay past years through the website's own forecast code, one issue at a time.
// Every issue reads only earlier events. The model for 2024-2025 was fitted
// through 2023 and sets how strongly aftershocks bunch. The model for 2026 was
// fitted through 2025 and tests the result.
//
//     node scripts/replay.mjs        # writes public/data/outlook-replay.json
import { readFileSync, writeFileSync } from 'node:fs'
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads'
import { reports, days } from '../src/feed.ts'
import { arrivals, chance, Forecaster, hotspots } from '../src/outlook.ts'

const at = (path) => new URL('../' + path, import.meta.url)
const eras = {
  tuning: ['2024-01-01', '2026-01-01'],
  replay: ['2026-01-01', '2026-12-22'],
}
const radius = 300,
  listed = 8,
  sizes = [5, 6, 7]

/** Part of one horizon. Every number is a sum and every list joins, so parts
 * add up. `plain` leaves out the surface and keeps ETAS alone. */
function replay({ era, span, plain, first, step }) {
  const folder = `.cache/outlook/${era}/`
  const model = JSON.parse(readFileSync(at(folder + 'outlook-model.json')))
  const [start, end] = eras[era].map((d) => days(d + 'T00:00:00.000Z'))
  if (Date.parse(model.trained_through) / 864e5 !== start) throw new Error('The model must end where its replay begins')
  if (plain) for (const h of model.horizons) h.surface = null
  const forecaster = new Forecaster(model, readFileSync(at(folder + 'outlook-maps.bin')))
  const events = ['data/catalog.csv', 'data/confirm-2026.csv'].flatMap((f) => reports(readFileSync(at(f), 'utf8'))).filter((e) => e.mag >= 5)
  const { cells } = forecaster
  const pace = (events.filter((e) => e.time >= start - 1461 && e.time < start).length / 1461) * span
  const out = { issues: 0, events: 0, expected: 0, score: 0, steady: 0, large: { expected: 0, recorded: 0, quiet: 0 }, circles: [], world: [] }
  for (let k = first; start + (k + 1) * span <= end; k += step) {
    const issue = start + k * span
    const f = forecaster.at(issue, events, span)
    const later = events.filter((e) => e.time >= issue && e.time < issue + span)
    const [total, usual] = [f.rate, f.usual].map((v) => v.reduce((a, b) => a + b, 0))
    out.issues++
    out.events += later.length
    out.expected += total
    out.score -= total
    out.steady -= pace
    for (const e of later) {
      const cell = cells.index(e.lat, e.lon)
      out.score += Math.log(f.rate[cell])
      out.steady += Math.log(pace * forecaster.share[cell])
    }
    const large = later.filter((e) => e.mag >= 6).map((e) => cells.index(e.lat, e.lon))
    out.large.expected += total * forecaster.larger(6)
    out.large.recorded += large.length
    // Large ones that struck where the odds stood below twice their usual level.
    out.large.quiet += large.filter((cell) => f.rate[cell] < 2 * f.usual[cell]).length
    if (plain) continue
    out.world.push({ expected: total, usual, came: sizes.map((m) => +later.some((e) => e.mag >= m)) })
    const struck = new Set(later.map((e) => cells.index(e.lat, e.lon)))
    for (const s of hotspots(cells, f, radius, listed)) {
      let came = 0
      cells.near(s.lat, s.lon, radius, (i) => struck.has(i) && (came = 1))
      out.circles.push({ expected: s.expected, usual: s.usual, came })
    }
  }
  return { ...out, shares: sizes.map((m) => forecaster.larger(m)) }
}

const add = (a, b) => ({
  ...a,
  ...Object.fromEntries(['issues', 'events', 'expected', 'score', 'steady'].map((k) => [k, a[k] + b[k]])),
  large: Object.fromEntries(Object.keys(a.large).map((k) => [k, a.large[k] + b.large[k]])),
  circles: [...a.circles, ...b.circles],
  world: [...a.world, ...b.world],
})
const mean = (list, f) => list.reduce((a, b) => a + f(b), 0) / list.length
const log = (p, came) => Math.log(came ? p : 1 - p)
const stated = (c, bunch) => chance(arrivals(c.expected, c.usual, 1, bunch))
const score = (circles, bunch) => mean(circles, (c) => log(stated(c, bunch), c.came))

/** The bunch size that makes past circles most likely. */
function tune(circles) {
  const tried = Array.from({ length: 91 }, (_, i) => 1 + i / 10)
  return tried.reduce((a, b) => (score(circles, b) > score(circles, a) ? b : a))
}

if (!isMainThread) parentPort.postMessage(replay(workerData))
else {
  const run = (workerData) =>
    new Promise((resolve, reject) => {
      const w = new Worker(new URL(import.meta.url), { workerData })
      w.on('message', resolve)
      w.on('error', reject)
    })
  // At most seven workers at once. Daily forecasts are split between several,
  // and every third day is plenty for one number.
  const parts = async (era, span, plain, firsts, step) => (await Promise.all(firsts.map((first) => run({ era, span, plain, first, step })))).reduce(add)
  const [t1, t7, t30] = await Promise.all([parts('tuning', 1, false, [0, 6, 12, 18], 24), parts('tuning', 7, false, [0], 1), parts('tuning', 30, false, [0], 1)])
  const [r1, p1, r7, p7] = await Promise.all([parts('replay', 1, false, [0, 1, 2, 3], 4), parts('replay', 1, true, [0], 1), parts('replay', 7, false, [0], 1), parts('replay', 7, true, [0], 1)])
  const [r30, p30] = await Promise.all([parts('replay', 30, false, [0], 1), parts('replay', 30, true, [0], 1)])
  const horizons = [[1, t1, r1, p1], [7, t7, r7, p7], [30, t30, r30, p30]].map(([span, tuning, full, plain]) => {
    const bunch = tune(tuning.circles)
    const bins = Array.from({ length: 10 }, () => [])
    for (const c of full.circles) bins[Math.min(9, Math.floor(10 * stated(c, bunch)))].push(c)
    return {
      days: span,
      bunch,
      issues: full.issues,
      events: full.events,
      expected: full.expected,
      expected_etas: plain.expected,
      gain_over_steady: (full.score - full.steady) / full.events,
      gain_over_etas: (full.score - plain.score) / full.events,
      large: full.large,
      // Mean log score of the listed chances, against ignoring bunches.
      bunch_gain: score(full.circles, bunch) - score(full.circles, 1),
      // Stated chance against the share of circles where an earthquake came.
      reliability: bins.filter((b) => b.length).map((b) => ({ n: b.length, forecast: mean(b, (c) => stated(c, bunch)), observed: mean(b, (c) => c.came) })),
      world: sizes.map((magnitude, i) => ({
        magnitude,
        forecast: mean(full.world, (w) => chance(arrivals(w.expected, w.usual, full.shares[i], bunch))),
        observed: mean(full.world, (w) => w.came[i]),
      })),
    }
  })
  const text = { tuning: eras.tuning, window: eras.replay, minimum_magnitude: 5, radius_km: radius, listed, horizons }
  writeFileSync(at('public/data/outlook-replay.json'), JSON.stringify(text) + '\n')
  const pc = (p) => (100 * p).toFixed(0)
  for (const h of horizons) {
    console.log(`${h.days} d: ${h.events} events, ${h.expected.toFixed(0)} expected (ETAS ${h.expected_etas.toFixed(0)}), gain ${h.gain_over_steady.toFixed(3)} over steady, ${h.gain_over_etas.toFixed(4)} over ETAS`)
    console.log(`   M6+ ${h.large.recorded} of ${h.large.expected.toFixed(1)}, ${h.large.quiet} without raised odds. Bunch ${h.bunch}, worth ${h.bunch_gain.toFixed(4)}`)
    console.log('   ' + h.reliability.map((b) => `${pc(b.forecast)}→${pc(b.observed)}% (${b.n})`).join('  '))
    console.log('   world ' + h.world.map((w) => `M${w.magnitude}+ ${pc(w.forecast)}→${pc(w.observed)}%`).join('  '))
  }
}
