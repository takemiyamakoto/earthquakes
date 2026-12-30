// Descriptive audit of an already scored 2024–25 replay. No fitting choices
// or thresholds depend on this output. Only the 2015–25 catalog is read.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { evolvingReplay } from '../src/deform.ts'
import { day, reports } from '../src/feed.ts'
import { Activity, firstIssue, mask } from '../src/learning.ts'
import { spatialKernel } from '../src/learning-geometry.ts'
import { Cells } from '../src/outlook.ts'

const url = (path) => new URL('../' + path, import.meta.url)
const read = (path) => readFileSync(url(path))
const file = url('public/data/fixed-losses.json')
const cells = new Cells(240)
const selected = Math.ceil(0.05 * cells.n)
const raw = read('public/data/stable.bin')
const block = (j) => Float32Array.from({ length: cells.n }, (_, i) => raw.readFloatLE((j * cells.n + i) * 4))
const seeds = { stable: block(0), muted: block(3) }
const fit = JSON.parse(read('public/data/direct-volume.json'))
const end = Date.UTC(2025, 11, 31) + day
const archive = reports(read('data/catalog.csv').toString()).map(({ id, lat, lon, time, mag, place }) => ({
  id,
  lat,
  lon,
  time: Math.round(time * day),
  mag,
  place,
}))
const history = archive.filter((e) => e.time < firstIssue)
const observed = archive.filter((e) => e.time >= firstIssue)
assert.equal(observed.length, 6382)
const names = ['constant', 'learning', 'local', 'flex', 'radial', 'muted']
const record = (f, keys = names) => Object.fromEntries(keys.map((k) => [k, f(k)]))
const iso = (time) => new Date(time).toISOString()
const tally = record(() => ({ hits: 0, log: 0 }))
const comparisons = [
  ['constant', 'learning'],
  ['learning', 'local'],
  ['local', 'flex'],
  ['constant', 'flex'],
].map(([from, to]) => ({ from, to, gained: 0, lost: 0 }))
const seen = new Set(),
  changes = []

const replay = evolvingReplay(cells, seeds, fit, history, observed, end, (f) => {
  const areas = record((k) => mask(f.issue[k].map()))
  const month = iso(f.time).slice(0, 7)
  for (const [j, i] of f.cells.entries()) {
    for (const k of names) {
      tally[k].hits += areas[k][i]
      tally[k].log += Math.log(f.issue[k].probability(i)) / observed.length
    }
    const key = month + '/' + i
    for (const c of comparisons) {
      const change = areas[c.to][i] - areas[c.from][i]
      if (!change) continue
      c[change > 0 ? 'gained' : 'lost']++
      if (c.from === 'constant' && c.to === 'flex') {
        const e = f.events[j]
        changes.push({
          time: f.time,
          cell: i,
          event: { ...e, time: iso(e.time), firstInCellMonth: !seen.has(key) },
        })
      }
    }
    seen.add(key)
  }
})

// Match the published event totals and every hit count before inspecting
// individual changes. A tied boundary is ordered by cell index.
assert.deepEqual(
  names.map((k) => tally[k].hits),
  [5846, 5845, 5844, 5844, 5845, 5845],
)
assert.deepEqual(
  comparisons.map(({ gained, lost }) => [gained, lost]),
  [
    [2, 3],
    [0, 1],
    [0, 0],
    [2, 4],
  ],
)
function position(issue, i) {
  const map = issue.map(),
    p = map[i]
  const cutoff = map.toSorted()[map.length - selected]
  let rank = 1
  for (let j = 0; j < map.length; j++) if (map[j] > p || (map[j] === p && j < i)) rank++
  assert.equal(rank <= selected, Boolean(mask(map)[i]))
  const { fast, slow } = issue.shares
  return { p, cutoff, rank, backgroundShare: 1 - fast - slow, logMargin: Math.log(p / cutoff) }
}

// Global renormalization alone cannot change rank. Express both the observed
// cell and the cutoff in units of the day's background share before comparing.
function effect(a, b) {
  const location = Math.log(b.p / b.backgroundShare / (a.p / a.backgroundShare))
  const cutoff = -Math.log(b.cutoff / b.backgroundShare / (a.cutoff / a.backgroundShare))
  return { location, cutoff, margin: location + cutoff }
}
const parameters = ['twoDay', 'thirtyDay', 'backgroundBlend', 'profileBlend']
// Average each daily coefficient's finite change over the 24 possible
// orders of restoring them, holding their earlier training path fixed.
function decompose(fields, state, cell, scores) {
  const variants = Array.from({ length: 16 }, (_, subset) => {
    const beta = state.beta.map((b, k) => (subset & (1 << k) ? b : 0))
    return position(fields('learning', { ...state, beta }), cell)
  })
  assert.deepEqual(variants[0], scores.constant)
  assert.deepEqual(variants[15], scores.learning)
  const parts = record((name) => {
    const bit = 1 << parameters.indexOf(name)
    const sum = { location: 0, cutoff: 0, margin: 0 }
    for (let s = 0; s < 16; s++) {
      if (s & bit) continue
      const weight = s === 0 || (s | bit) === 15 ? 1 / 4 : 1 / 12
      const delta = effect(variants[s], variants[s | bit])
      for (const k of Object.keys(sum)) sum[k] += weight * delta[k]
    }
    return sum
  }, parameters)
  parts.patchRates = effect(scores.learning, scores.local)
  parts.patchShape = effect(scores.local, scores.flex)
  const total = effect(scores.constant, scores.flex)
  for (const k of Object.keys(total))
    assert(Math.abs(Object.values(parts).reduce((s, p) => s + p[k], 0) - total[k]) < 1e-12)
  return { parts, total }
}

const activity = new Activity(cells, seeds, history, spatialKernel(cells, fit))
const scratch = Array.from({ length: 4 }, () => new Float64Array(cells.n))
let next = 0
const flips = changes.map(({ time, cell, event }) => {
  while (next < replay.events.length && replay.events[next].time < time) activity.add(replay.events[next++])
  const fields = activity.fields(time, scratch)
  const { issue } = replay.frame(time)
  const scores = record((k) => position(issue[k], cell))
  const { learning } = replay.states.get(time)
  const { parts, total } = decompose(fields, learning, cell, scores)
  const [a, b, c, d] = scratch.map((x) => x[cell])
  // Fractions of this cell's probability supplied by recent activity,
  // accounting for the different gates and daily normalization constants.
  const recent = record(
    (k) => {
      const [u, v] = replay.states.get(time)[k].beta.map(Math.exp)
      const h = issue[k].shares.shape
      const scale = scores[k].backgroundShare / (0.82 * scores[k].p)
      const fast = u * (a + h * (b - a)) * scale
      const slow = v * (c + h * (d - c)) * scale
      assert(fast >= 0 && slow >= 0 && fast + slow <= 1)
      return { fast, slow, background: 1 - fast - slow }
    },
    ['constant', 'learning'],
  )
  return {
    issue: iso(time).slice(0, 10),
    cell,
    event,
    change: scores.flex.rank <= selected ? 'gained' : 'lost',
    scores,
    recent,
    parts,
    total,
  }
})
const sources = [
  'data/catalog.csv',
  'public/data/stable.bin',
  'public/data/direct-volume.json',
  'src/catalog.ts',
  'src/patches.ts',
  'src/feed.ts',
  'src/outlook.ts',
  'src/learning-data.ts',
  'src/learning.ts',
  'src/learning-geometry.ts',
  'src/deform.ts',
  'scripts/fixed-losses.mjs',
]
const sha256 = record((path) => createHash('sha256').update(read(path)).digest('hex'), sources)
const result = {
  sha256,
  events: observed.length,
  selected,
  tally,
  comparisons,
  units: {
    scores:
      'p is the observed cell probability, cutoff is the final selected cell probability. Log margin is ln(p / cutoff).',
    recent: 'Shares of the observed cell probability from 2-day memory, 30-day memory and background.',
    parts:
      'Changes in log margin. Divide probabilities by daily background share to cancel global scaling. Location is the log cell change. Cutoff is the negative log boundary change. Average over daily parameter orders, then apply patch rates and shape.',
  },
  flips,
}
const saved = JSON.stringify(result, null, 2) + '\n'
if (process.argv[2] === '--check')
  assert(saved === readFileSync(file, 'utf8'), 'Fixed weight diagnosis changed')
else writeFileSync(file, saved)
console.log(comparisons)
for (const f of flips)
  console.log(
    f.issue,
    f.event.id,
    f.change,
    names.map((k) => f.scores[k].rank),
  )
