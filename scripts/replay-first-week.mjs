// Replay 2026 through the website's own code for both designs: the live
// forecast and the first-week design, each fitted through 2025. This is what
// the page does, so the level correction stays as it was when 2026 began.
//
//     node scripts/replay-first-week.mjs <files> <days> [every] [workers]
//
// `files` is what research/first-week writes from .cache/soon/2026. Records are
// today's corrected ones, not what a live feed held at the time.
import { readFileSync } from 'node:fs'
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads'
import { reports, days } from '../src/feed.ts'
import { FirstWeek } from '../src/first-week.ts'
import { arrivals, chance, Forecaster, hotspots } from '../src/outlook.ts'

const at = (path) => new URL('../' + path, import.meta.url)
const [start, end] = ['2026-01-01', '2026-12-22'].map((d) => days(d + 'T00:00:00.000Z'))
const radius = 300,
  listed = 8

function replay({ files, span, first, step }) {
  const read = (path) => new Uint8Array(readFileSync(path))
  const folder = '.cache/outlook/replay/'
  const live = new Forecaster(JSON.parse(readFileSync(at(folder + 'outlook-model.json'))), readFileSync(at(folder + 'outlook-maps.bin')))
  const model = JSON.parse(readFileSync(files + '/first-week.json'))
  if (model.through !== start || Date.parse(live.model.trained_through) / 864e5 !== start) throw new Error('Both forecasts must end where 2026 begins')
  const design = new FirstWeek(model, read(files + '/first-week.bin'))
  design.add(span, read(`${files}/first-week-${span}.bin`))
  const table = (path) => reports(readFileSync(at(path), 'utf8'))
  const events = ['data/catalog.csv', 'data/confirm-2026.csv'].flatMap(table).filter((e) => e.mag >= 5)
  const small = table('research/soon/2027/small.csv').filter((e) => e.time >= start)
  const large = table('data/confirm-2026.csv').filter((e) => e.time >= start)
  design.tell([...design.later, ...small, ...large])
  const { cells } = live
  const out = []
  for (let k = first; start + (k + 1) * span <= end; k += step) {
    const issue = start + k * span
    const came = events.filter((e) => e.time >= issue && e.time < issue + span).map((e) => cells.index(e.lat, e.lon))
    const struck = new Set(came)
    out.push(
      [live.at(issue, events, span), design.at(issue, span)].map((f) => {
        const circles = hotspots(cells, f, radius, listed).map((s) => {
          let hit = 0
          cells.near(s.lat, s.lon, radius, (i) => struck.has(i) && (hit = 1))
          return { expected: s.expected, usual: s.usual, came: hit }
        })
        const expected = f.rate.reduce((a, b) => a + b, 0)
        const share = came.length ? came.reduce((a, c) => a + Math.log(f.rate[c]), 0) : 0
        return { events: came.length, expected, score: share - expected, circles }
      }),
    )
  }
  return out
}

const mean = (list, f) => list.reduce((a, b) => a + f(b), 0) / list.length
if (!isMainThread) parentPort.postMessage(replay(workerData))
else {
  const [files, span, every = '1', workers = '3'] = process.argv.slice(2)
  const n = +workers
  const parts = Array.from({ length: n }, (_, i) => {
    const w = new Worker(new URL(import.meta.url), { workerData: { files, span: +span, first: i * +every, step: n * +every } })
    return new Promise((done, fail) => w.on('message', done).on('error', fail))
  })
  const issues = (await Promise.all(parts)).flat()
  const { bunch } = JSON.parse(readFileSync(at('public/data/outlook-replay.json'))).horizons.find((h) => h.days === +span)
  const events = issues.reduce((a, [f]) => a + f.events, 0)
  const score = (k) => issues.reduce((a, f) => a + f[k].score, 0) / events
  console.log(`${span} days: ${issues.length} forecasts, ${events} earthquakes. First-week design over the live forecast: ${(score(1) - score(0)).toFixed(3)} per earthquake`)
  for (const [k, name] of ['live forecast', 'first-week design'].entries()) {
    const circles = issues.flatMap((f) => f[k].circles)
    const stated = (c, b) => chance(arrivals(c.expected, c.usual, 1, b))
    const log = (b) => mean(circles, (c) => Math.log(c.came ? stated(c, b) : 1 - stated(c, b)))
    const best = Array.from({ length: 91 }, (_, i) => 1 + i / 10).reduce((a, b) => (log(b) > log(a) ? b : a))
    const bins = Array.from({ length: 10 }, () => [])
    for (const c of circles) bins[Math.min(9, Math.floor(10 * stated(c, bunch)))].push(c)
    const pc = (p) => (100 * p).toFixed(0)
    console.log(`  ${name}: ${issues.reduce((a, f) => a + f[k].expected, 0).toFixed(0)} expected. Listed places: ${pc(mean(circles, (c) => stated(c, bunch)))}% stated, ${pc(mean(circles, (c) => c.came))}% came, log score ${log(bunch).toFixed(4)} at bunch ${bunch}, best ${log(best).toFixed(4)} at ${best}`)
    console.log('    ' + bins.filter((b) => b.length).map((b) => `${pc(mean(b, (c) => stated(c, bunch)))}→${pc(mean(b, (c) => c.came))}% (${b.length})`).join('  '))
  }
}
