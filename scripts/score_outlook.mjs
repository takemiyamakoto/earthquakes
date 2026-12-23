// Score the live forecast on earthquakes it has not seen, for the 2027 test.
//
//     node scripts/score_outlook.mjs run <events.csv> <out.json>   # 2027, through confirm_outlook_2027.py
//     node scripts/score_outlook.mjs past                          # every year since 2000, and the 2026 rehearsal
//
// Forecasts come from the website's own code in src/outlook.ts. They never
// overlap, and each reads only earlier earthquakes. `past` needs the models
// that `outlook past` leaves in .cache/outlook/windows, each fitted to earlier
// years only, and writes public/data/outlook-years.json. It keeps the sums for
// finished years in .cache/outlook/scores. Delete them after changing a model
// or how sums are made.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads'
import { reports, days } from '../src/feed.ts'
import { arrivals, Cells, chance, Forecaster, hotspots } from '../src/outlook.ts'

const at = (path) => new URL('../' + path, import.meta.url)
const json = (path) => JSON.parse(readFileSync(at(path), 'utf8'))
export const spans = [1, 7, 30]
const sizes = [5, 6, 7],
  radius = 300,
  listed = 8
/** What each contrast compares. The flat surface exists for 24 hours only. */
export const contrasts = [
  ['folded', 'etas'],
  ['folded', 'flat'],
  ['etas', 'steady'],
]
/** Sums are kept in equal-area cells about 555 km across, by twelfths of the
 * window. Resampling blocks join them into areas about 1,100 km across, by
 * quarter. In past years smaller blocks gave narrower ranges, and larger ones
 * gave the same. */
export const fine = new Cells(36)
export const wide = new Cells(18)
export const months = 12
const home = Int32Array.from(fine.lat, (lat, i) => wide.index(lat, fine.lon[i]))
export const draws = 10_000

/** Sums over blocks of space and time. A forecast's log score is the sum of
 * ln(rate) over earthquakes minus everything it expected, so a gain has a part
 * from earthquakes and a part from expected counts. Both land in the block
 * where they belong. */
export function tally(rates, steady, struck, block, out) {
  for (const [k, [a, b]] of contrasts.entries()) {
    const [p, q] = [rates[a], b === 'steady' ? steady : rates[b]]
    if (!p || !q) continue
    const sums = out[k]
    for (let i = 0; i < p.length; i++) sums[block(i)] -= p[i] - q[i]
    for (const i of struck) sums[block(i)] += Math.log(p[i] / q[i])
  }
}

/** Join sums into resampling blocks. */
export function pool(sums) {
  const out = new Float64Array(wide.n * 4)
  sums.forEach((v, i) => (out[home[i % fine.n] + Math.floor((4 * i) / (fine.n * months)) * wide.n] += v))
  return out
}

/** Repeatable uniform numbers (mulberry32). */
export function random(seed) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

/** Gain per event and its 95% range, resampling whole blocks. Blocks without
 * earthquakes stay in, because a forecast can still expect some there. */
export function resample(gains, counts, times = draws, seed = 3) {
  const next = random(seed)
  const n = counts.reduce((a, b) => a + b, 0)
  const found = Float64Array.from({ length: times }, () => {
    let g = 0,
      m = 0
    for (let k = 0; k < gains.length; k++) {
      const i = Math.floor(next() * gains.length)
      g += gains[i]
      m += counts[i]
    }
    return g / m
  }).sort()
  const at = (q) => found[Math.round((times - 1) * q)]
  return { n, gain: gains.reduce((a, b) => a + b, 0) / n, interval: [at(0.025), at(0.975)] }
}

/** Part of one horizon. Every number is a sum and every list joins. */
function part({ folder, flat, files, start, end, span, first, step, brief }) {
  const model = json(folder + 'outlook-model.json')
  if (Date.parse(model.trained_through) / 864e5 > start) throw new Error('The model has seen part of the window')
  const forecaster = new Forecaster(model, readFileSync(at(folder + 'outlook-maps.bin')))
  const { cells } = forecaster
  const events = files.flatMap((f) => reports(readFileSync(at(f), 'utf8'))).filter((e) => e.mag >= 5).sort((a, b) => a.time - b.time)
  const horizon = model.horizons.find((h) => h.days === span)
  const surfaces = { etas: null, folded: horizon.surface }
  if (span === 1) {
    const other = json(flat)
    if (other.trained_through !== model.trained_through || other.events !== model.events) throw new Error('The flat surface was fitted to other data')
    surfaces.flat = other.surface
  }
  // A steady rate at the average pace of the four years before.
  const pace = (events.filter((e) => e.time >= start - 1461 && e.time < start).length / 1461) * span
  const steady = forecaster.share.map((s) => s * pace)
  const region = Int32Array.from(cells.lat, (lat, i) => fine.index(lat, cells.lon[i]))
  const blocks = fine.n * months
  const out = {
    issues: 0,
    counts: new Float64Array(blocks),
    gains: contrasts.map(() => new Float64Array(blocks)),
    expected: { etas: 0, folded: 0 },
    large: { expected: 0, recorded: 0, quiet: 0 },
    circles: [],
    world: [],
    shares: sizes.map((m) => forecaster.larger(m)),
  }
  for (let k = first; start + (k + 1) * span <= end; k += step) {
    const issue = start + k * span
    const late = Math.floor((months * (issue - start)) / (end - start)) * fine.n
    const block = (i) => region[i] + late
    const f = {}
    for (const [name, surface] of Object.entries(surfaces)) {
      horizon.surface = surface
      f[name] = forecaster.at(issue, events, span)
    }
    const later = events.filter((e) => e.time >= issue && e.time < issue + span)
    const struck = later.map((e) => cells.index(e.lat, e.lon))
    const rates = Object.fromEntries(Object.entries(f).map(([name, v]) => [name, v.rate]))
    tally(rates, steady, struck, block, out.gains)
    for (const i of struck) out.counts[block(i)]++
    out.issues++
    const total = (v) => v.reduce((a, b) => a + b, 0)
    const { rate, usual } = f.folded
    const all = total(rate)
    out.expected.folded += all
    out.expected.etas += total(rates.etas)
    const large = struck.filter((_, j) => later[j].mag >= 6)
    out.large.expected += all * forecaster.larger(6)
    out.large.recorded += large.length
    // Large ones that struck where the odds stood below twice their usual level.
    out.large.quiet += large.filter((i) => rate[i] < 2 * usual[i]).length
    if (brief) continue
    out.world.push({ expected: all, usual: total(usual), came: sizes.map((m) => +later.some((e) => e.mag >= m)) })
    const hit = new Set(struck)
    for (const s of hotspots(cells, f.folded, radius, listed)) {
      let came = 0
      cells.near(s.lat, s.lon, radius, (i) => hit.has(i) && (came = 1))
      out.circles.push({ expected: s.expected, usual: s.usual, came })
    }
  }
  return out
}

const plus = (a, b) => a.map((v, i) => v + b[i])
const join = (a, b) => ({
  ...a,
  issues: a.issues + b.issues,
  counts: plus(a.counts, b.counts),
  gains: a.gains.map((g, k) => plus(g, b.gains[k])),
  expected: Object.fromEntries(Object.keys(a.expected).map((k) => [k, a.expected[k] + b.expected[k]])),
  large: Object.fromEntries(Object.keys(a.large).map((k) => [k, a.large[k] + b.large[k]])),
  circles: [...a.circles, ...b.circles],
  world: [...a.world, ...b.world],
})
const mean = (list, f) => list.reduce((a, b) => a + f(b), 0) / list.length

/** Stated chances against what came true, in bins of ten percent. */
export function reliability(circles, bunch) {
  const stated = (c) => chance(arrivals(c.expected, c.usual, 1, bunch))
  const bins = Array.from({ length: 10 }, () => [])
  for (const c of circles) bins[Math.min(9, Math.floor(10 * stated(c)))].push(c)
  return bins.filter((b) => b.length).map((b) => ({ n: b.length, forecast: mean(b, stated), observed: mean(b, (c) => c.came) }))
}

/** At most `most` workers at once. */
let busy = 0
const queue = []
const most = 8
function work(data) {
  return new Promise((resolve, reject) => {
    const begin = () => {
      busy++
      const w = new Worker(new URL(import.meta.url), { workerData: data })
      const done = (f) => (v) => {
        busy--
        queue.shift()?.()
        f(v)
      }
      w.once('message', done(resolve))
      w.once('error', done(reject))
    }
    if (busy < most) begin()
    else queue.push(begin)
  })
}

/** All sums for one horizon. A name keeps them for the next time. */
async function sums(window, span, name) {
  const kept = at(`.cache/outlook/scores/${name}-${span}.json`)
  if (name && existsSync(kept)) return JSON.parse(readFileSync(kept, 'utf8'))
  const step = span === 1 ? 2 : 1
  const parts = await Promise.all(Array.from({ length: step }, (_, first) => work({ ...window, span, first, step })))
  const r = parts.reduce(join)
  if (!name) return r
  mkdirSync(new URL('.', kept), { recursive: true })
  writeFileSync(kept, JSON.stringify({ ...r, counts: [...r.counts], gains: r.gains.map((g) => [...g]) }))
  return r
}

/** Score one window. `bunches` sets the size of a bunch for stated chances. */
export async function score({ bunches, name, ...window }) {
  const horizons = await Promise.all(
    spans.map(async (span) => {
      const r = await sums(window, span, name)
      const counts = pool(r.counts)
      const events = r.counts.reduce((a, b) => a + b, 0)
      const out = {
        days: span,
        issues: r.issues,
        events,
        expected: r.expected.folded,
        expected_etas: r.expected.etas,
        contrasts: contrasts.flatMap(([added, reference], k) => (reference === 'flat' && span !== 1 ? [] : [{ added, reference, ...resample(pool(r.gains[k]), counts) }])),
        large: r.large,
      }
      if (!window.brief) {
        const bunch = bunches[span]
        out.bunch = bunch
        out.reliability = reliability(r.circles, bunch)
        out.world = sizes.map((magnitude, i) => ({
          magnitude,
          forecast: mean(r.world, (w) => chance(arrivals(w.expected, w.usual, r.shares[i], bunch))),
          observed: mean(r.world, (w) => w.came[i]),
        }))
      }
      return out
    }),
  )
  return { horizons }
}

const midnight = (date) => days(date + 'T00:00:00.000Z')
const bundled = ['data/catalog.csv', 'data/confirm-2026.csv']
const sizesOfBunches = () => Object.fromEntries(json('public/data/outlook-replay.json').horizons.map((h) => [h.days, h.bunch]))

async function run(csv, out) {
  const { window } = json('research/protocol-outlook-2027.json')
  const result = await score({
    folder: 'public/data/',
    flat: 'research/outlook-flat-2027.json',
    files: [...bundled, csv],
    start: days(window.start),
    end: days(window.end),
    bunches: sizesOfBunches(),
  })
  writeFileSync(at(out), JSON.stringify(result) + '\n')
}

async function past() {
  const years = []
  await Promise.all(
    Array.from({ length: 27 }, async (_, k) => {
      const year = 2000 + k
      const folder = `.cache/outlook/windows/${year - (year % 2)}/`
      const last = year === 2026
      const result = await score({
        name: last ? undefined : year,
        folder,
        flat: folder + 'flat.json',
        files: ['data/history.csv', ...bundled],
        start: midnight(`${year}-01-01`),
        end: last ? midnight('2026-12-22') : midnight(`${year + 1}-01-01`),
        bunches: sizesOfBunches(),
        brief: !last,
      })
      years[k] = { year, ...result }
      const daily = result.horizons[0]
      console.log(year, daily.events, daily.contrasts.map((c) => `${c.gain.toFixed(3)} [${c.interval.map((v) => v.toFixed(3))}]`).join('  '))
    }),
  )
  const about = 'Exploratory. Each year is scored with a model fitted to earlier years only. 2026 is a rehearsal of the 2027 test, not evidence, because it shaped the model.'
  writeFileSync(at('public/data/outlook-years.json'), JSON.stringify({ about, years }) + '\n')
}

if (!isMainThread) parentPort.postMessage(part(workerData))
else if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const [task, ...rest] = process.argv.slice(2)
  if (task === 'run' && rest.length === 2) await run(...rest)
  else if (task === 'past') await past()
  else throw new Error('usage: score_outlook.mjs run <events.csv> <out.json> | past')
}
