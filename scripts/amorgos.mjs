// Post-hoc inspection of one published map disagreement. No fitting or changes to the issued rankings.
// Node 24, from repo root: node scripts/amorgos.mjs [--check] [trust directory]
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { dot, parseCatalog, rad, R } from '../src/catalog.ts'
import { Cells } from '../src/outlook.ts'

const args = process.argv.slice(2)
const check = args[0] === '--check'
if (check) args.shift()
assert(args.length <= 1 && !args[0]?.startsWith('-'))
const trust = args[0] ?? '.cache/footprint/trust'
const cell = 58440
const out = 'public/data/amorgos.json'
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const read = (file, hash) => {
  const bytes = readFileSync(file)
  if (hash) assert.equal(sha(bytes), hash, file)
  return bytes
}
const lock = JSON.parse(read('public/data/density-lock.json'))
const model = JSON.parse(read('public/data/density-model.json', lock.modelSha256))
const binary = read('public/data/density.bin', lock.mapsSha256)
const { issue, through, minimum, order } = model
assert.deepEqual([issue, through, minimum, model.trainingTargetsAtIssue], [2024, 2025, 4.8, 0])
assert.deepEqual(order, ['trained', 'fixed', 'activity', 'history', 'depthOnly'])
const grid = new Cells(model.bands)
const selected = Math.ceil(model.area * grid.n)
const lat = grid.lat[cell],
  lon = grid.lon[cell]
const sum = (a, f) => a.reduce((s, x) => s + f(x), 0)
const distinct = (a, k) => new Set(a.map((x) => x.time.slice(0, k))).size
const maps = Object.fromEntries(
  order.map((name, j) => {
    const p = Float32Array.from({ length: grid.n }, (_, i) => binary.readFloatLE(4 * (j * grid.n + i)))
    const rank = Array.from(p.keys()).sort((a, b) => p[b] - p[a] || a - b)
    const probability = p[cell],
      cutoff = p[rank[selected - 1]]
    const place = rank.indexOf(cell) + 1
    return [
      name,
      { rank: place, probability, cutoff, ratio: probability / cutoff, selected: place <= selected },
    ]
  }),
)

// Reconstruct the adaptive kernel in density/fields.rs only at the study cell.
// Every source's bandwidth depends on the full active-month count at its own cell.
const archive = JSON.parse(read('data/footprint-history.meta.json'))
const eligible = (z) => z >= 0 && z <= 700 && ![5, 10, 33, 35].includes(z) && !(z >= 100 && z % 50 === 0)
function supportAtCell() {
  const months = new Uint16Array(grid.n)
  const last = new Array(grid.n)
  const here = [],
    nearby = []
  const lines = read('.cache/footprint/history.csv', archive.sha256).toString().trimEnd().split('\n')
  assert.equal(lines.length, archive.events + 1)
  for (const line of lines.slice(1)) {
    const [time, a, b, km, m, id] = line.split(',')
    const y = Number(time.slice(0, 4))
    assert(y < issue && +m >= 4)
    if (y < 1973) continue
    const i = grid.index(+a, +b),
      month = time.slice(0, 7)
    if (last[i] !== month) months[i]++
    last[i] = month
    // No kernel reaches beyond 3.5 × 65 km.
    if (Math.abs(+a - lat) * rad * R > 3.5 * 65) continue
    const e = { id, time, lat: +a, lon: +b, mag: +m, depth: km === '' ? NaN : +km, i }
    nearby.push(e)
    if (i === cell) here.push(e)
  }
  let all = 0,
    big = 0,
    two = 0,
    n = 0,
    z = 0,
    z2 = 0
  const beyond = [0, 0, 0]
  for (const e of nearby) {
    const width = Math.max(16, Math.min(65, 90 / Math.sqrt(1 + months[e.i])))
    let value = 0,
      total = 0
    grid.near(e.lat, e.lon, Math.max(130, 3.5 * width), (j, _x, _y, d) => {
      const k = Math.exp(-0.5 * (d / width) ** 2)
      if (j === cell) value = k
      total += k
    })
    if (!value) continue
    const weight = value / total
    all += weight
    if (e.mag >= minimum) big += weight
    if (+e.time.slice(0, 4) >= issue - 2) two += weight
    if (!eligible(e.depth)) continue
    n += weight
    z += weight * e.depth
    z2 += weight * e.depth ** 2
    for (const [j, cut] of [35, 70, 180].entries()) if (e.depth > cut) beyond[j] += weight
  }
  const large = here.filter((e) => e.mag >= minimum)
  const retained = here.filter((e) => eligible(e.depth))
  const before = {
    from: 1973,
    through: issue - 1,
    events: here.length,
    large: large.length,
    months: months[cell],
    years: distinct(here, 4),
    largeMonths: distinct(large, 7),
    largeYears: distinct(large, 4),
    largeEvents: large.map(({ id, time, mag, depth }) => ({ id, time, mag, depth })),
    eligible: retained.length,
    deep: retained.filter((e) => e.depth > 70).length,
    rangeKm: [Math.min(...retained.map((e) => e.depth)), Math.max(...retained.map((e) => e.depth))],
  }
  const meanKm = z / n
  const support = {
    all,
    eligible: n,
    big,
    two,
    beyond,
    share: n / (all + 3),
    meanKm,
    spreadKm: Math.sqrt(Math.max(0, z2 / n - meanKm ** 2)),
  }
  return { before, support }
}
const { before, support } = supportAtCell()

// The snapshot JSON uses the shortest decimal round-trip representation of f32.
// Restore f32 before promoting to JS double, as in the Rust exporter.
function shape(kind) {
  const s = JSON.parse(read(join(trust, '2024-' + kind + '.json')))
  assert.deepEqual([s.issue, s.fitted_through, s.fixed], [issue, issue - 1, kind === 'flat'])
  assert(s.counts.length === grid.n && s.counts.every((y) => y === 0))
  const history = Math.fround(s.history[cell])
  assert.equal(history, maps.history.probability)
  const log = Math.log(Math.fround(s.geometry[cell]) / history)
  const shift = Math.log(Math.fround(s.geometry[cell]) / Math.fround(s.initial[cell]))
  const context = s.context[cell].map(Math.fround)
  const dip = context[4],
    bend = context[5]
  const { all, eligible: n, big, two, share, meanKm, spreadKm } = support
  const w = n / (n + 5)
  const [f35, f70, f180] = support.beyond.map((v) => (s.fixed ? 0 : v / (n + 5)))
  const mean = ((s.fixed ? 30 : meanKm) * w) / 100,
    spread = s.fixed ? 0 : (spreadKm * w) / 60
  const months = Math.log((before.months + 2) / (before.events + 3))
  const span = issue - before.from
  const local = Math.log(((big + 1) / (all + 4)) * 4)
  const recent = Math.log((two + 1) / (1 + (all * 2) / span))
  const h = 0.6 * (Math.log1p(history * grid.n) - 3)
  return [
    log,
    shift,
    ...context,
    log * share,
    log * f70,
    log * months,
    log * h,
    share,
    f35,
    f70,
    f180,
    mean,
    spread,
    (f70 * before.years) / span,
    f70 * local,
    f70 * recent,
    f70 * h,
    f70 * months,
    f70 * dip,
    f70 * bend,
    log * dip,
    log * bend,
    log * spread,
  ].map((v) => Math.max(-3, Math.min(3, v)))
}

const real = shape('3d'),
  flat = shape('flat')
assert.equal(real[16], flat[16])
const weights = [...model.shape, model.withoutSurface].map((s) => s.beta.flat())
const group = (j) =>
  j < 2 || (j >= 12 && j < 16) || j >= 29
    ? 'projection'
    : j < 8 || j >= 27
      ? 'shape'
      : j < 12
        ? 'activity'
        : 'depth'
const terms = model.features
  .slice(2)
  .flat()
  .map((name, j) => {
    const x = real[j],
      y = flat[j],
      a = weights[0][j],
      b = weights[1][j]
    const trained = a * x,
      fixed = b * y
    const depthOnly = group(j) === 'depth' ? weights[2][j] * x : 0
    // Symmetric product decomposition. Input and coefficient changes can both matter.
    return {
      name,
      group: group(j),
      x,
      y,
      trained,
      fixed,
      depthOnly,
      delta: trained - fixed,
      inputs: ((x - y) * (a + b)) / 2,
      coefficients: ((a - b) * (x + y)) / 2,
    }
  })
const offsets = Object.fromEntries(
  ['trained', 'fixed', 'depthOnly'].map((key) => {
    const raw = sum(terms, (t) => t[key])
    const logRatio = Math.log(maps[key].probability / maps.activity.probability)
    const clipped = Math.min(2.5, Math.max(-2.5, raw))
    return [key, { raw, clipping: clipped - raw, normalization: logRatio - clipped, logRatio }]
  }),
)
// The independent full-world Rust reconstruction supplies a check on all four
// groups and the remaining clipping / normalization term, including f32 rounding.
const exportBytes = read('public/data/density-effects.bin')
const groups = ['projection', 'shape', 'activity', 'depth']
const totals = groups.map((g) => sum(terms, (t) => (t.group === g ? t.delta : 0)))
const difference = offsets.trained.logRatio - offsets.fixed.logRatio
totals.push(difference - sum(totals, (v) => v))
for (const [j, v] of totals.entries()) assert(Math.abs(v - exportBytes.readFloatLE(4 * (cell * 5 + j))) < 3e-7)

// Outcomes enter only here. Retain the original map denominators and threshold
// for all post-hoc sensitivities. No event depth is used to select a location.
const score = JSON.parse(read('public/data/density-score.json'))
assert.equal(score.mapsSha256, lock.mapsSha256)
assert.equal(score.modelSha256, lock.modelSha256)
const entire = parseCatalog(read('data/catalog.csv', score.catalogSha256).toString(), []).filter(
  (e) => e.time >= '2024' && e.time < '2026' && e.mag >= minimum,
)
assert.equal(entire.length, score.againstConstantDepth.events)
const events = entire
  .filter((e) => grid.index(e.lat, e.lon) === cell)
  .sort((a, b) => a.time.localeCompare(b.time))
const compact = ({ id, time, lat, lon, mag }) => ({ id, time, lat, lon, mag })
const feb = events.filter((e) => e.time.startsWith('2025-02'))
const daily = Object.fromEntries(
  [...Map.groupBy(events, (e) => e.time.slice(0, 10))].map(([k, v]) => [k, v.length]),
)
const replay = {
  events: events.length,
  first: compact(events[0]),
  last: compact(events.at(-1)),
  exactTen: events.filter((e) => e.depth === 10).length,
  february: feb.length,
  februaryHours: (Date.parse(feb.at(-1).time) - Date.parse(feb[0].time)) / 3600000,
  februaryDiameterKm: R * Math.acos(Math.min(...feb.flatMap((a) => feb.map((b) => dot(a.point, b.point))))),
  februaryLast: compact(feb.at(-1)),
  activeMonths: distinct(events, 7),
  daily,
  ids: events.map((e) => e.id),
  magnitudes: [Math.min(...events.map((e) => e.mag)), Math.max(...events.map((e) => e.mag))],
}
const controls = {
  fixed: score.againstConstantDepth,
  activity: score.againstActivity,
  depthOnly: score.againstDepthOnly,
  history: score.againstHistory,
}
const intervals = Object.fromEntries(Object.entries(controls).map(([key, s]) => [key, s.bootstrap]))
function countOnce(keep) {
  const removed = events.length - keep
  const n = entire.length - removed
  const vs = Object.fromEntries(
    Object.entries(controls).map(([key, s]) => {
      const gap = Number(maps.trained.selected) - Number(maps[key].selected)
      const local = Math.log(maps.trained.probability / maps[key].probability)
      return [
        key,
        { hits: s.hits - s.historyHits - removed * gap, gain: (s.gain * entire.length - removed * local) / n },
      ]
    }),
  )
  return { events: n, vs }
}
const sensitivity = {
  all: countOnce(events.length),
  once: countOnce(1),
  omit: countOnce(0),
  perMonth: countOnce(replay.activeMonths),
}
const result = {
  cell,
  selected,
  lat,
  lon,
  issue,
  through,
  minimum,
  maps,
  before,
  support,
  terms,
  offsets,
  replay,
  sensitivity,
  intervals,
  sources: {
    modelSha256: lock.modelSha256,
    mapsSha256: lock.mapsSha256,
    historySha256: archive.sha256,
    catalogSha256: score.catalogSha256,
    effectsSha256: sha(exportBytes),
  },
}
result.notes = [
  'The cell was chosen after inspecting 2024–25 errors. The probability is conditional on a recorded M4.8+ event somewhere on Earth.',
  'Before counts exact-cell events. Support uses adaptive kernel weights from the broader neighborhood. Its share is eligible / (all + 3). Depth is in km.',
  'For each term x and y are the trained and fixed feature values. Delta subtracts the fixed log contribution from the trained one. Inputs and coefficients split this difference using the mean coefficient and mean input respectively.',
  'Sensitivity changes only this cell’s contribution to global scores. Intervals refer to the original worldwide replay, resampling regions and quarters. They do not quantify confidence for this one cell.',
  'Repeated epicenters and fitted thickness do not establish related events, physical causes or a future hazard.',
]
const bytes =
  JSON.stringify(
    result,
    (_k, v) => {
      if (typeof v !== 'number') return v
      assert(Number.isFinite(v))
      return +v.toPrecision(11)
    },
    2,
  ) + '\n'
if (check) assert.equal(read(out).toString(), bytes)
else writeFileSync(out, bytes)
