// Score the first-week design against the earlier design and the live
// forecast, for its 2027 test.
//
//     node scripts/score_soon.mjs <new> <earlier> <live> <end> <days> <events.csv ...> <out.json>
//
// <new> and <earlier> are folders with <days>.bin and .json from `soon issue`
// and `next issue`: expected counts for every cell and issue. The live forecast
// comes from the website's own code, read from <live>. Blocks, resampling and
// the rule that a forecast also pays for what it expects are those of
// score_outlook.mjs, the test of the live forecast itself.
import { closeSync, openSync, readFileSync, readSync, writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { days, reports } from '../src/feed.ts'
import { Forecaster } from '../src/outlook.ts'
import { fine, months, pool, resample } from './score_outlook.mjs'

const json = (path) => JSON.parse(readFileSync(path, 'utf8'))
/** What each contrast compares. "new" is the first-week design, "physics" the
 * same without its forests and level correction, "earlier" the design of
 * docs/next.md, "folded" the live forecast and "etas" the live one without its
 * surface. */
export const contrasts = [
  ['new', 'earlier'],
  ['new', 'folded'],
  ['new', 'etas'],
  ['new', 'physics'],
  ['physics', 'earlier'],
  ['earlier', 'folded'],
]
const large = 6

/** Add one issue to sums over blocks of space and time. An earthquake adds the
 * log ratio of the two rates, and every cell takes away their difference, cut to
 * the `share` of earthquakes that count. `blocks` holds the block of each cell. */
export function tally(rates, struck, blocks, sums, share = 1) {
  for (const [k, [a, b]] of contrasts.entries()) {
    const [p, q, sum] = [rates[a], rates[b], sums[k]]
    for (let i = 0; i < p.length; i++) sum[blocks[i]] -= share * (p[i] - q[i])
    for (const i of struck) sum[blocks[i]] += Math.log(p[i] / q[i])
  }
}

/** Read one issue at a time, because a year of them fills hundreds of megabytes.
 * Each holds a forecast for every cell, then its physics alone. */
function* issues(path, about) {
  const file = openSync(path + '.bin', 'r')
  try {
    for (const [k, start] of about.starts.entries()) {
      const both = new Float32Array(2 * about.cells)
      const size = both.byteLength
      if (readSync(file, both, 0, size, k * size) !== size) throw new Error(path + ' is incomplete')
      yield { start, whole: both.subarray(0, about.cells), physics: both.subarray(about.cells) }
    }
  } finally {
    closeSync(file)
  }
}

const total = (v) => v.reduce((a, b) => a + b, 0)

/** Score one time window. `times` sets the number of resamples. */
export function horizon(span, { fresh, earlier, live, end, events, times }) {
  const [about, before] = [fresh, earlier].map((folder) => json(`${folder}/${span}.json`))
  const model = json(live + '/outlook-model.json')
  const start = about.starts[0]
  const fits = (a) => a.days === span && a.through <= start
  if (!fits(about) || !fits(before) || days(model.trained_through) > start) throw new Error('A forecast does not fit the window')
  const forecaster = new Forecaster(model, readFileSync(live + '/outlook-maps.bin'))
  const { cells } = forecaster
  if (cells.n !== about.cells || cells.n !== before.cells) throw new Error('The forecasts use different cells')
  const same = about.starts.length === before.starts.length && about.starts.every((s, k) => Math.abs(s - before.starts[k]) < 1e-9)
  if (!same) throw new Error('The forecasts were issued at different times')
  const setting = model.horizons.find((h) => h.days === span)
  const { surface } = setting
  const region = Int32Array.from(cells.lat, (lat, i) => fine.index(lat, cells.lon[i]))
  const blocks = () => new Float64Array(fine.n * months)
  const [counts, sums, some, more] = [blocks(), contrasts.map(blocks), blocks(), contrasts.map(blocks)]
  const expected = { new: 0, physics: 0, earlier: 0, folded: 0, etas: 0 }
  const old = issues(`${earlier}/${span}`, before)
  for (const { start: issue, whole, physics } of issues(`${fresh}/${span}`, about)) {
    if (issue + span > end + 1e-9) throw new Error('A forecast runs past the window')
    const rates = { new: whole, physics, earlier: old.next().value.whole }
    for (const [name, s] of [['folded', surface], ['etas', null]]) {
      setting.surface = s
      rates[name] = forecaster.at(issue, events, span).rate
    }
    const late = Math.floor((months * (issue - start)) / (end - start)) * fine.n
    const block = region.map((r) => r + late)
    const later = events.filter((e) => e.time >= issue && e.time < issue + span)
    const struck = later.map((e) => cells.index(e.lat, e.lon))
    tally(rates, struck, block, sums)
    for (const i of struck) counts[block[i]]++
    // M6+ only, with every expected count cut to the share of that size.
    const big = struck.filter((_, j) => later[j].mag >= large)
    tally(rates, big, block, more, forecaster.larger(large))
    for (const i of big) some[block[i]]++
    for (const k in expected) expected[k] += total(rates[k])
  }
  old.return()
  const score = (gains, n) => contrasts.map(([added, reference], k) => ({ added, reference, ...resample(pool(gains[k]), pool(n), times) }))
  return { days: span, issues: about.starts.length, events: total(counts), expected, contrasts: score(sums, counts), large: { magnitude: large, contrasts: score(more, some) } }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const [fresh, earlier, live, end, span, ...files] = process.argv.slice(2)
  const out = files.pop()
  if (!files.length) throw new Error('usage: score_soon.mjs <new> <earlier> <live> <end> <days> <events.csv ...> <out.json>')
  const events = files.flatMap((f) => reports(readFileSync(f, 'utf8'))).filter((e) => e.mag >= 5).sort((a, b) => a.time - b.time)
  writeFileSync(out, JSON.stringify({ horizons: [horizon(+span, { fresh, earlier, live, end: days(end + 'T00:00:00.000Z'), events })] }) + '\n')
}
