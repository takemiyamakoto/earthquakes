// How often did high 7-day odds come true? The notice on the main page quotes
// the answer, so it comes from the website's own forecast code.
//
//     node scripts/notice.mjs        # writes public/data/notice.json
//
// Every week since 2000 is forecast from earlier earthquakes only, by a model
// fitted to earlier years only. It needs the models that `outlook past` leaves
// in .cache/outlook/windows, and keeps the listed circles in .cache/notice.
// Delete those after changing how circles are made.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads'
import { reports, days } from '../src/feed.ts'
import { arrivals, chance, Forecaster, hotspots } from '../src/outlook.ts'

const at = (path) => new URL('../' + path, import.meta.url)
const read = (path) => readFileSync(at(path), 'utf8')
const span = 7,
  radius = 300,
  listed = 8,
  most = 6
/** The notice names a place when its chance of an M5+ is at least this. */
const limit = 0.8
const end = '2026-12-22T00:00:00Z'
const history = () => ['data/history.csv', 'data/catalog.csv', 'data/confirm-2026.csv'].flatMap((f) => reports(read(f))).filter((e) => e.mag >= 5).sort((a, b) => a.time - b.time)

/** The circles listed each week of one window, and the largest later size in each. */
function list({ year, end, first, step }) {
  const folder = `.cache/outlook/windows/${year}/`
  const model = JSON.parse(read(folder + 'outlook-model.json'))
  const start = days(`${year}-01-01T00:00:00Z`)
  if (days(model.trained_through) > start) throw new Error('The model has seen part of the window')
  const forecaster = new Forecaster(model, readFileSync(at(folder + 'outlook-maps.bin')))
  const { cells } = forecaster
  const events = history()
  const out = []
  for (let k = first; start + (k + 1) * span <= days(end); k += step) {
    const issue = start + k * span
    const f = forecaster.at(issue, events, span)
    const largest = new Map()
    for (const e of events) {
      if (e.time < issue || e.time >= issue + span) continue
      const cell = cells.index(e.lat, e.lon)
      largest.set(cell, Math.max(e.mag, largest.get(cell) ?? 0))
    }
    for (const { cell, lat, lon, expected, usual } of hotspots(cells, f, radius, listed)) {
      let came = 0
      cells.near(lat, lon, radius, (i) => (came = Math.max(came, largest.get(i) ?? 0)))
      out.push({ issue, cell, lat, lon, expected, usual, came, shares: [5, 6, 7].map((m) => forecaster.larger(m)) })
    }
  }
  return out
}

async function circles() {
  const kept = at('.cache/notice/circles.json')
  if (existsSync(kept)) return JSON.parse(readFileSync(kept, 'utf8'))
  const step = 2
  const jobs = Array.from({ length: 14 }, (_, k) => 2000 + 2 * k).flatMap((year) =>
    Array.from({ length: step }, (_, first) => ({ year, end: year === 2026 ? end : `${year + 2}-01-01T00:00:00Z`, first, step })),
  )
  const found = []
  const next = async () => {
    for (let job = jobs.shift(); job; job = jobs.shift())
      found.push(
        ...(await new Promise((resolve, reject) => {
          const w = new Worker(new URL(import.meta.url), { workerData: job })
          w.once('message', resolve)
          w.once('error', reject)
        })),
      )
  }
  await Promise.all(Array.from({ length: most }, next))
  found.sort((a, b) => a.issue - b.issue)
  mkdirSync(new URL('.', kept), { recursive: true })
  writeFileSync(kept, JSON.stringify(found))
  return found
}

const share = (list, f) => list.filter(f).length
const mean = (list, f) => list.reduce((a, b) => a + f(b), 0) / list.length

/** What followed the places the notice would have named. */
export function summary(circles, events, bunch, next) {
  const stated = (c) => chance(arrivals(c.expected, c.usual, 1, bunch))
  const year = (c) => new Date(c.issue * 864e5).getUTCFullYear()
  const named = circles.filter((c) => stated(c) >= limit)
  const issues = [...new Set(circles.map((c) => c.issue))]
  // One sequence can fill many weeks, so the range resamples whole quarters.
  const quarters = Map.groupBy(named, (c) => Math.floor(c.issue / 91.3125))
  const blocks = Array.from({ length: Math.ceil((issues.at(-1) - issues[0]) / 91.3125) }, (_, k) => quarters.get(Math.floor(issues[0] / 91.3125) + k) ?? [])
  const drawn = Array.from({ length: 10_000 }, () => {
    let n = 0,
      hit = 0
    for (let k = 0; k < blocks.length; k++) {
      const block = blocks[Math.floor(next() * blocks.length)]
      n += block.length
      hit += share(block, (c) => c.came >= 5)
    }
    return n ? hit / n : 1
  }).sort((a, b) => a - b)
  // Large earthquakes, and those that struck inside a place named that week.
  const byIssue = Map.groupBy(named, (c) => c.issue)
  const angle = (a, b) => {
    const r = Math.PI / 180
    return Math.acos(Math.min(1, Math.sin(a.lat * r) * Math.sin(b.lat * r) + Math.cos(a.lat * r) * Math.cos(b.lat * r) * Math.cos((a.lon - b.lon) * r)))
  }
  const inside = (c, e) => 6371 * angle(c, e) <= radius
  // Places where an M6+ had struck in the 30 days before.
  const followed = share(named, (c) => events.some((e) => e.mag >= 6 && e.time < c.issue && e.time > c.issue - 30 && inside(c, e)))
  const large = [6, 7].map((magnitude) => {
    let recorded = 0,
      named = 0
    for (const e of events) {
      if (e.mag < magnitude) continue
      const issue = issues.find((t) => e.time >= t && e.time < t + span)
      if (issue === undefined) continue
      recorded++
      if (byIssue.get(issue)?.some((c) => inside(c, e))) named++
    }
    return { magnitude, recorded, named }
  })
  const bins = Array.from({ length: 10 }, () => [])
  for (const c of circles) bins[Math.min(9, Math.floor(10 * stated(c)))].push(c)
  const recent = named.filter((c) => year(c) >= 2014)
  return {
    about: 'Exploratory. Weekly forecasts from 2000 to 21 December 2026, each by a model fitted to earlier years only. The limit was chosen after seeing these numbers.',
    days: span,
    radius_km: radius,
    limit,
    from: 2000,
    weeks: issues.length,
    weeks_named: byIssue.size,
    named: named.length,
    stated: mean(named, stated),
    came: share(named, (c) => c.came >= 5),
    range: [drawn[249], drawn[9750]],
    followed,
    came_strong: share(named, (c) => c.came >= 6),
    since_2014: { named: recent.length, came: share(recent, (c) => c.came >= 5) },
    large,
    reliability: bins.filter((b) => b.length).map((b) => ({ n: b.length, forecast: mean(b, stated), observed: share(b, (c) => c.came >= 5) / b.length })),
  }
}

if (!isMainThread) parentPort.postMessage(list(workerData))
else if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const { bunch } = JSON.parse(read('public/data/outlook-replay.json')).horizons.find((h) => h.days === span)
  // Only here, because that script starts scoring when a worker imports it.
  const { random } = await import('./score_outlook.mjs')
  const out = summary(await circles(), history(), bunch, random(3))
  writeFileSync(at('public/data/notice.json'), JSON.stringify(out) + '\n')
  console.log(out)
}
