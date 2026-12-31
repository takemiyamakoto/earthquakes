// Score the daily forecasts that read only what USGS had listed, for the test
// of late reports on 2027.
//
//     node scripts/score_late.mjs <forecasts> <live> <end> <events.csv> <earlier.csv ...> <out.json>
//
// <forecasts> is the folder that research/late's `issue` wrote: one <arm>.bin for
// each forecast, with the expected count of every cell for every issue, and
// about.json. The live forecast comes from the website's own code, read from
// <live>. <events.csv> says when each report was listed. Those in the earlier
// tables count as listed when they struck. Blocks, resampling and the rule that a
// forecast also pays for what it expects are those of score_outlook.mjs, the test
// of the live forecast itself.
import { closeSync, openSync, readFileSync, readSync, writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { days, fields, reports } from '../src/feed.ts'
import { Forecaster } from '../src/outlook.ts'
import { fine, months, pool, resample } from './score_outlook.mjs'

/** What each contrast compares. "aware" allows for reports still on their way,
 * "unchanged" does not, "large" reads M4.8 and above, "live" is the website's
 * model and "complete" reads every report as soon as the earthquake struck. */
export const contrasts = [
  ['aware', 'unchanged'],
  ['aware', 'large'],
  ['aware', 'live'],
  ['unchanged', 'complete'],
  ['aware', 'complete'],
  ['unchanged', 'large'],
]
export const issued = ['aware', 'unchanged', 'large', 'complete']
const arms = [...issued, 'live']
const span = 1
const large = 6
/** A cell is behind a large earthquake if one of at least this size struck within
 * so many km and days before the issue, listed or not. Sizes come in tenths, so
 * 6.45 stands for M6.5. */
export const after = { magnitude: 6.5, least: 6.45, km: 300, days: 30 }

/** The new table with listing times, and the older ones. */
export function table(events, ...earlier) {
  const [head, ...rows] = events.trim().split(/\r?\n/).map(fields)
  const [id, listed] = ['id', 'listed'].map((k) => head.indexOf(k))
  if (id < 0 || listed < 0) throw new Error('The events need a column with listing times')
  if (head.includes('depth')) throw new Error('The events must not carry depth')
  const told = new Map(rows.map((r) => [r[id], days(r[listed])]))
  const fresh = reports(events).map((e) => ({ ...e, listed: told.get(e.id) }))
  if (told.size !== rows.length || fresh.length !== rows.length) throw new Error('An event comes twice or is not complete')
  if (!fresh.every((e) => e.listed >= e.time)) throw new Error('An event is listed before it struck')
  const old = earlier.flatMap(reports).map((e) => ({ ...e, listed: e.time }))
  if (fresh.length && old.some((e) => e.time >= fresh[0].time)) throw new Error('The earlier events overlap the new ones')
  return [...old, ...fresh].sort((a, b) => a.time - b.time)
}

/** What a forecast issued at a time may read. */
export const known = (events, issue) => events.filter((e) => e.listed < issue)

/** Cells within reach of a large earthquake of the days before an issue. */
export function behind(cells, events, issue) {
  const out = new Uint8Array(cells.n)
  for (const e of events)
    if (e.mag >= after.least && e.time < issue && e.time >= issue - after.days) cells.near(e.lat, e.lon, after.km, (i) => (out[i] = 1))
  return out
}

/** Add one issue to sums over blocks of space and time. An earthquake adds the
 * log ratio of the two rates, and every cell takes away their difference, cut to
 * the `share` of earthquakes that count. `blocks` holds the block of each cell.
 * With `mask`, only cells marked there count. */
export function tally(rates, struck, blocks, sums, share = 1, mask = null) {
  for (const [k, [a, b]] of contrasts.entries()) {
    const [p, q, sum] = [rates[a], rates[b], sums[k]]
    for (let i = 0; i < p.length; i++) if (!mask || mask[i]) sum[blocks[i]] -= share * (p[i] - q[i])
    for (const i of struck) if (!mask || mask[i]) sum[blocks[i]] += Math.log(p[i] / q[i])
  }
}

/** Read one issue of every forecast at a time, because a year of one fills 190 MB. */
function* issues(folder, about) {
  const files = issued.map((arm) => openSync(`${folder}/${arm}.bin`, 'r'))
  try {
    for (const [k, start] of about.starts.entries()) {
      const rates = {}
      for (const [j, arm] of issued.entries()) {
        const rate = new Float32Array(about.cells)
        const size = rate.byteLength
        if (readSync(files[j], rate, 0, size, k * size) !== size) throw new Error(arm + ' is incomplete')
        if (!rate.every((v) => v >= 0 && v < Infinity)) throw new Error(arm + ' expects a count that cannot be')
        rates[arm] = rate
      }
      yield { start, rates }
    }
  } finally {
    files.forEach(closeSync)
  }
}

const total = (v) => v.reduce((a, b) => a + b, 0)
const zeros = () => Object.fromEntries(arms.map((a) => [a, 0]))

/** Score the whole window. `events` come from `table`, and `times` sets the
 * number of resamples. */
export function horizon({ forecasts, live, end, events, times }) {
  const json = (path) => JSON.parse(readFileSync(path, 'utf8'))
  const about = json(forecasts + '/about.json')
  const model = json(live + '/outlook-model.json')
  const start = about.starts[0]
  if (about.days !== span || !(about.through <= start) || !(days(model.trained_through) <= start)) throw new Error('A forecast does not fit the window')
  if (about.starts.some((s, k) => Math.abs(s - start - k * span) > 1e-9)) throw new Error('The issues do not follow each other')
  if (about.starts.length !== Math.floor((end - start) / span + 1e-9)) throw new Error('The forecasts do not fill the window')
  const forecaster = new Forecaster(model, readFileSync(live + '/outlook-maps.bin'))
  const { cells } = forecaster
  if (cells.n !== about.cells) throw new Error('The forecasts use different cells')
  const scored = events.filter((e) => e.mag >= 5)
  const region = Int32Array.from(cells.lat, (lat, i) => fine.index(lat, cells.lon[i]))
  const part = () => ({ counts: new Float64Array(fine.n * months), sums: contrasts.map(() => new Float64Array(fine.n * months)), expected: zeros() })
  const [all, near, big] = [part(), part(), part()]
  const share = forecaster.larger(large)
  for (const { start: issue, rates } of issues(forecasts, about)) {
    // This code keeps nothing between issues but the reach of each earthquake,
    // and has no correction of its own, so a report it is not given leaves no trace.
    rates.live = forecaster.at(issue, known(scored, issue), span).rate
    const late = Math.floor((months * (issue - start)) / (end - start)) * fine.n
    const block = region.map((r) => r + late)
    const later = scored.filter((e) => e.time >= issue && e.time < issue + span)
    const struck = later.map((e) => cells.index(e.lat, e.lon))
    const mask = behind(cells, scored, issue)
    const m6 = struck.filter((_, j) => later[j].mag >= large)
    tally(rates, struck, block, all.sums)
    tally(rates, struck, block, near.sums, 1, mask)
    // M6+ only, with every expected count cut to the share of that size.
    tally(rates, m6, block, big.sums, share)
    for (const i of struck) all.counts[block[i]]++
    for (const i of struck) near.counts[block[i]] += mask[i]
    for (const i of m6) big.counts[block[i]]++
    for (const a of arms) {
      const sum = total(rates[a])
      all.expected[a] += sum
      big.expected[a] += share * sum
      near.expected[a] += rates[a].reduce((s, v, i) => s + mask[i] * v, 0)
    }
  }
  const minus = (a, b) => a.map((v, i) => v - b[i])
  const far = {
    counts: minus(all.counts, near.counts),
    sums: all.sums.map((s, k) => minus(s, near.sums[k])),
    expected: Object.fromEntries(arms.map((a) => [a, all.expected[a] - near.expected[a]])),
  }
  const score = ({ counts, sums, expected }) => ({
    events: total(counts),
    expected,
    contrasts: contrasts.map(([added, reference], k) => ({ added, reference, ...resample(pool(sums[k]), pool(counts), times) })),
  })
  const whole = score(all)
  const gain = (a, b) => whole.contrasts.find((c) => c.added === a && c.reference === b).gain
  return {
    days: span,
    issues: about.starts.length,
    ...whole,
    // The part of what late reports cost that allowing for them wins back.
    won_back: gain('aware', 'unchanged') / -gain('unchanged', 'complete'),
    large: { magnitude: large, ...score(big) },
    after_large: { magnitude: after.magnitude, km: after.km, days: after.days, ...score(near) },
    elsewhere: score(far),
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const [forecasts, live, end, events, ...files] = process.argv.slice(2)
  const out = files.pop()
  if (!files.length) throw new Error('usage: score_late.mjs <forecasts> <live> <end> <events.csv> <earlier.csv ...> <out.json>')
  const read = (f) => readFileSync(f, 'utf8')
  const given = table(read(events), ...files.map(read))
  writeFileSync(out, JSON.stringify({ horizons: [horizon({ forecasts, live, end: days(end + 'T00:00:00.000Z'), events: given })] }) + '\n')
}
