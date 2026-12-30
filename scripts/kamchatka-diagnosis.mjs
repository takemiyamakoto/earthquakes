// Retrospective only. The three blocks were identified in docs/direct.md.
// Rebuild the published projection and vary only frozen outputs, never refit.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { parseCatalog } from '../src/catalog.ts'
import { decode } from '../src/footprint.ts'
import { Cells } from '../src/outlook.ts'
import { bend, dip, ecef, geodetic, height } from '../src/patches.ts'
import { blockIndex } from './score-footprint.mjs'

assert.ok(process.argv.length === 2 || (process.argv.length === 3 && process.argv[2] === '--check'))
const asset = (name) => new URL('../public/data/' + name, import.meta.url)
const sha = (b) => createHash('sha256').update(b).digest('hex')
function read(name, digest) {
  const bytes = readFileSync(asset(name))
  if (digest) assert.equal(sha(bytes), digest, name)
  return bytes
}
const score = JSON.parse(read('direct-score.json'))
const previous = JSON.parse(read('discovery-score.json'))
const { power, samples, bands, components, minimum } = JSON.parse(
  read('direct-model.json', score.modelSha256),
)
const seeds = JSON.parse(read('discovery-volume.json', previous.volumeSha256))
const learned = JSON.parse(read('direct-volume.json', score.volumeSha256))
assert.deepEqual(learned.fit, seeds.fit)
assert.deepEqual(learned.fit.years, [1973, 2023])
assert.equal(components, seeds.patches.length)
assert.equal(components, learned.patches.length)
assert.equal(samples, 512)
assert.equal(minimum, 4.8)
const grid = new Cells(bands)
const n = grid.n
const { selected, catalogSha256 } = score.againstInitial
const csv = readFileSync(new URL('../data/catalog.csv', import.meta.url))
assert.equal(sha(csv), catalogSha256)
const southWest = [
  [50, 155],
  [50, 160],
  [45, 155],
]
const blocks = southWest.map(([lat, lon]) => blockIndex(lat, lon, 18))
const events = parseCatalog(csv.toString(), [])
  .filter(
    (e) =>
      e.time >= '2025-07' &&
      e.time < '2025-10' &&
      e.mag >= minimum &&
      blocks.includes(blockIndex(e.lat, e.lon, 18)),
  )
  .sort((a, b) => a.time.localeCompare(b.time))
const cellOf = (e) => grid.index(e.lat, e.lon)
const groups = Map.groupBy(events, cellOf)
const binary = read('direct.bin', score.mapsSha256)
assert.equal(binary.length, 12 * n)
function pair(other, reference) {
  const buf = Buffer.concat([binary.subarray(0, 4 * n), other])
  assert.equal(sha(buf), reference.mapSha256)
  return buf.buffer.slice(buf.byteOffset, buf.byteOffset + buf.length)
}
const shape = pair(binary.subarray(8 * n), score.againstInitial)
const control = pair(binary.subarray(4 * n, 8 * n), score.againstConstantDepth)
const baseline = pair(read('footprint.bin').subarray(4 * n), score.againstHistory)
const maps = {
  initial: decode(grid, shape, selected, events, n),
  direct: decode(grid, shape, selected, events),
  history: decode(grid, baseline, selected, events, n),
  fixed30: decode(grid, control, selected, events, n),
}
const sum = (arr, f) => arr.reduce((s, x, i) => s + f(x, i), 0)
const total = (arr) => sum(arr, (x) => x)
const relative = (a, b) => Math.abs(a / b - 1)
const byMap = (f) => Object.fromEntries(Object.entries(maps).map(([name, m]) => [name, f(m)]))
const { initial, direct } = maps
const gain = (list, a, b) => sum(list, (e) => Math.log(a[cellOf(e)] / b[cellOf(e)]))
const shapeGain = (list) => gain(list, direct.probability, initial.probability)
function summary(list) {
  const change = (m, d) =>
    sum(list, (e) => Number(direct.layer.selected[cellOf(e)] - m.layer.selected[cellOf(e)] === d))
  return {
    events: list.length,
    hits: byMap((m) => sum(list, (e) => m.layer.selected[cellOf(e)])),
    gained: byMap((m) => change(m, 1)),
    lost: byMap((m) => change(m, -1)),
    directMinusNats: byMap((m) => gain(list, direct.probability, m.probability)),
  }
}
const all = summary(events)
assert.equal(all.events, 707)
assert.equal(groups.size, 32)
assert.equal(all.hits.direct, 693)
assert.equal(all.gained.initial + all.lost.initial, 0)
assert.ok(Math.abs(shapeGain(events) + 18.38830689421391) < 1e-9)

// The same low-discrepancy proposal as research/footprint/src/direct.rs.
// (u,v,z) are in seed standard deviations. A node's physical location and
// grid assignment stay fixed, including when the learned shape is evaluated.
function reverse(i, base) {
  let place = 1,
    value = 0
  while (i > 0) {
    place /= base
    value += place * (i % base)
    i = Math.floor(i / base)
  }
  return value
}
function node(i) {
  const angle = 2 * Math.PI * reverse(i, 3)
  const r = 1.2 * Math.sqrt(-2 * Math.log(reverse(i, 2)))
  const z = 1.5 * Math.sqrt(-2 * Math.log(reverse(i, 5))) * Math.cos(2 * Math.PI * reverse(i, 7))
  return { u: r * Math.cos(angle), v: r * Math.sin(angle), z, base: ((r / 1.2) ** 2 + (z / 1.5) ** 2) / 2 }
}

const factors = ['length', 'width', 'thickness', 'heightAndTilt', 'curvature']
const full = (1 << factors.length) - 1
const seedTotal = sum(seeds.patches, (p) => p.weight)
const support = new Map(Array.from(groups.keys(), (id) => [id, []]))
function integrate(count, detail) {
  const nodes = Array.from({ length: count }, (_, i) => node(i + 1))
  const masks = detail ? Array.from({ length: full + 1 }, (_, i) => i) : [0, full]
  const projections = masks.map(() => new Float64Array(n))
  const originalMass = new Float64Array(n)
  const last = masks.length - 1
  for (const [k, p] of seeds.patches.entries()) {
    const q = learned.patches[k]
    assert.equal(p.n, q.n)
    assert.ok(p.origin.every((v, i) => Math.abs(v - q.origin[i]) < 1e-7))
    assert.ok(p.axes.every((row, i) => row.every((v, j) => Math.abs(v - q.axes[i][j]) < 1e-10)))
    const o = ecef(p.origin)
    const [a, b] = p.spread
    const dx = (a / q.spread[0]) ** 2,
      dy = (b / q.spread[1]) ** 2,
      dz = (p.sigma / q.sigma) ** 2
    const d = q.coef.map((v, i) => (v - p.coef[i]) / p.sigma)
    // Undo the constant term folded into the exported polynomial by
    // deform(). Curvature acts in the original centered basis.
    const center = d[3] * a * a + d[5] * b * b
    const parts = new Map()
    const sums = new Float64Array(masks.length)
    for (const { u, v, z, base } of nodes) {
      const x = a * u,
        y = b * v,
        w = height(p, x, y) + p.sigma * z
      const at = (i) => o[i] + x * p.axes[0][i] + y * p.axes[1][i] + w * p.axes[2][i]
      const [lat, lon, depth] = geodetic([at(0), at(1), at(2)])
      if (depth < 0 || depth > 700) continue
      const id = grid.index(lat, lon)
      if (!parts.has(id)) parts.set(id, new Float64Array(masks.length))
      const local = parts.get(id)
      const bend = d[3] * x * x + d[4] * x * y + d[5] * y * y - center
      const shift = d[0] + center + d[1] * x + d[2] * y
      for (let j = 0; j < masks.length; j++) {
        const mask = masks[j]
        const r = z - (mask & 8 ? shift : 0) - (mask & 16 ? bend : 0)
        const distance =
          u * u * (mask & 1 ? dx : 1) + v * v * (mask & 2 ? dy : 1) + r * r * (mask & 4 ? dz : 1)
        const weight = Math.exp(base - distance / 2)
        sums[j] += weight
        local[j] += weight
      }
    }
    assert.ok(sums.every((v) => v > 0))
    for (const [id, local] of parts) {
      for (let j = 0; j < masks.length; j++) projections[j][id] += (q.weight * local[j]) / sums[j]
      originalMass[id] += ((p.weight / seedTotal) * local[0]) / sums[0]
      if (detail && support.has(id)) {
        const before = local[0] / sums[0],
          after = local[last] / sums[last]
        support.get(id).push({ k, before, after, loss: q.weight * (before - after) })
      }
    }
  }
  for (const g of [...projections, originalMass]) assert.ok(Math.abs(total(g) - 1) < 1e-10)
  return { projections, originalMass }
}

// Cancel both the history prior and the smoothed control using the issued
// initial map. Renormalize over the globe, including empty cells everywhere.
const { projections, originalMass } = integrate(samples, true)
function forecast(g) {
  const raw = Float64Array.from(
    initial.probability,
    (p, i) => p * ((1 + n * g[i]) / (1 + n * projections[0][i])) ** power,
  )
  const norm = total(raw)
  return raw.map((v) => v / norm)
}
const estimated = projections.map(forecast)
const maximumRelativeError = estimated[full].reduce(
  (worst, p, i) => Math.max(worst, relative(p, direct.probability[i])),
  0,
)
const order = Array.from(estimated[full].keys()).sort(
  (a, b) => estimated[full][b] - estimated[full][a] || a - b,
)
const maskDifferences = sum(order, (id, i) => Number(direct.layer.selected[id] !== Number(i < selected)))
assert.ok(maximumRelativeError < 2e-7)
assert.equal(maskDifferences, 0)

// Average each marginal contribution over all 120 orders (Shapley values).
// Learned component weights remain identical for all 32 shape combinations.
function attribute(list) {
  const score = estimated.map((p) => gain(list, p, estimated[0]))
  const effects = {}
  const factorial = [1, 1, 2, 6, 24, 120]
  for (const [j, name] of factors.entries()) {
    const bit = 1 << j
    let sum = 0
    for (let mask = 0; mask < full; mask++) {
      if (mask & bit) continue
      const k = factors.filter((_, i) => mask & (1 << i)).length
      const fraction = (factorial[k] * factorial[factors.length - k - 1]) / factorial[factors.length]
      sum += fraction * (score[mask | bit] - score[mask])
    }
    effects[name] = sum
  }
  assert.ok(Math.abs(total(Object.values(effects)) - score[full]) < 1e-9)
  assert.ok(Math.abs(score[full] - shapeGain(list)) < 2e-7 * list.length)
  return effects
}
const ppm = (p) => 1e6 * p
function dimensions(p) {
  return {
    lengthKm: p.spread[0],
    widthKm: p.spread[1],
    thicknessKm: p.sigma,
    dipDegrees: dip(p, 0, 0),
    bendPerKm: bend(p, 0, 0),
  }
}
function component(id) {
  const entries = support.get(id)
  const { k, before, after, loss } = entries.reduce((a, b) => (b.loss > a.loss ? b : a))
  const p = seeds.patches[k],
    q = learned.patches[k]
  return {
    index: k,
    n: p.n,
    origin: p.origin,
    seedWeightPpm: ppm(p.weight / seedTotal),
    learnedWeightPpm: ppm(q.weight),
    initial: dimensions(p),
    direct: dimensions(q),
    initialShareToCell: before,
    directShareToCell: after,
    projectedLossPpm: ppm(loss),
  }
}
function example(list) {
  const { id, time, mag, lat, lon } = list.reduce((a, b) =>
    b.mag > a.mag || (b.mag === a.mag && b.time < a.time) ? b : a,
  )
  return { id, time, mag, lat, lon }
}
const byCell = Array.from(groups, ([id, list]) => ({
  id,
  lat: grid.lat[id],
  lon: grid.lon[id],
  events: list.length,
  nats: shapeGain(list),
  rank: byMap((m) => m.rank[id]),
  probabilityPpm: byMap((m) => ppm(m.probability[id])),
  components: support.get(id).length,
  initialProjectionPpm: ppm(projections[0][id]),
  directProjectionPpm: ppm(projections[full][id]),
})).sort((a, b) => a.nats - b.nats)
const largest = example(events)
const largestCell = cellOf(largest)
const mainCells = byCell.slice(0, 3)
for (const c of byCell) {
  const list = groups.get(c.id)
  if (mainCells.includes(c) || c.id === largestCell || c === byCell.at(-1)) {
    c.shapeNats = attribute(list)
  }
  if (c.shapeNats || Object.values(c.rank).some((r) => r <= selected !== c.rank.direct <= selected)) {
    c.largest = example(list)
  }
}
assert.ok(Math.abs(sum(byCell, (c) => c.nats) - shapeGain(events)) < 1e-10)
for (const c of mainCells) c.largestSourceOfLoss = component(c.id)
const first = (key) => Array.from(Map.groupBy(events, key).values(), (g) => g[0])
const firstPerMonth = first((e) => e.month * n + cellOf(e))
const firstPerCell = first(cellOf)
assert.equal(firstPerMonth.length, 66)
const after = events.filter((e) => e.time > largest.time)
const occupied = byMap((m) => sum(byCell, (c) => m.probability[c.id]))
const between = events.length * Math.log(occupied.direct / occupied.initial)
const report = {
  scope: {
    postHoc: true,
    from: '2025-07-01',
    untilExclusive: '2025-10-01',
    minimum,
    blockDegrees: 5,
    selected,
    cells: n,
  },
  blocks: blocks.map((b, i) => {
    const list = events.filter((e) => blockIndex(e.lat, e.lon, 18) === b)
    return { southWest: southWest[i], events: list.length, nats: shapeGain(list) }
  }),
  all,
  firstPerMonth: summary(firstPerMonth),
  firstPerCell: summary(firstPerCell),
  largestCell,
  afterLargest: { events: after.length, nats: shapeGain(after) },
  occupiedMass: occupied,
  occupiedMassNats: between,
  withinOccupiedNats: shapeGain(events) - between,
  learnedMassNatsAtInitialShape: gain(events, estimated[0], forecast(originalMass)),
  shapeNats: attribute(events),
  replay: { components, samples, power, maximumRelativeError, maskDifferences },
  byCell,
}
// Vary only the integration resolution, holding both sets of shapes and
// the learned weights fixed. Both maps use the same 4096 proposal points.
const fine = integrate(4096, false).projections.map(forecast)
report.replay.fine = { samples: 4096, nats: gain(events, fine[1], fine[0]) }

const path = asset('kamchatka-diagnosis.json')
const json =
  JSON.stringify(
    report,
    (_, value) => {
      if (typeof value !== 'number') return value
      assert.ok(Number.isFinite(value))
      return Number(value.toPrecision(8))
    },
    2,
  ) + '\n'
if (process.argv[2] === '--check') assert.equal(readFileSync(path, 'utf8'), json)
else writeFileSync(path, json)
console.log(process.argv[2] === '--check' ? 'Verified' : 'Wrote', path.pathname)
