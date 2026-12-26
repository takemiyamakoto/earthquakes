// Descriptive decomposition of the original model. This script never fits
// or selects a model. No counterfactual is a candidate for the new forecast.
import { readFileSync, writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { Cells } from '../src/outlook.ts'
import { parseCatalog, prepare } from '../src/catalog.ts'

const at = (path) => new URL('../' + path, import.meta.url)
const read = (path) => readFileSync(at(path))
const json = (name) => JSON.parse(read('public/data/' + name + '.json'))
const { reference, geometry, columns } = json('footprint-model')
const scores = json('footprint-score')
const grid = new Cells(scores.bands)
const bytes = read('.cache/footprint/original-x.bin')
const original = read('public/data/footprint.bin')
assert.equal(bytes.length, 12 * 8 * grid.n)
const nodes = json('model').nodes
prepare(nodes)
const observed = parseCatalog(read('data/catalog.csv').toString(), nodes).filter(
  (e) => e.time >= '2024' && e.time < '2026' && e.mag >= 4.8,
)
const cells = observed.map((e) => grid.index(e.lat, e.lon))
assert.equal(cells.length, scores.events)

function probabilities(s, mask) {
  const raw = Float64Array.from({ length: grid.n }, (_, i) => {
    const row = (k) => bytes.readDoubleLE((i * 12 + k) * 8)
    const z = s.columns.map((k) =>
      k >= 7 && !(mask & (1 << (k - 7)))
        ? 0
        : Math.max(-4, Math.min(4, (row(k + 1) - s.mean[k]) / s.deviation[k])),
    )
    const linear = s.tilt.reduce((sum, v, j) => sum + v * z[j], 0)
    const bent = s.creases.reduce(
      (sum, c) => sum + c.weight * Math.max(0, c.axes.reduce((v, [k, a]) => v + a * z[k], 0) + c.bias),
      0,
    )
    return row(0) * Math.exp(Math.max(-3, Math.min(3, s.bias + linear + bent)))
  })
  const total = raw.reduce((a, b) => a + b, 0)
  return Float32Array.from(raw, (p) => p / total)
}
const history = probabilities(reference, 0)
const table = Array.from({ length: 16 }, (_, mask) => {
  const p = probabilities(geometry, mask)
  if (mask === 15)
    for (let i = 0; i < p.length; i++) {
      assert.equal(p[i], original.readFloatLE(4 * i))
      assert.equal(history[i], original.readFloatLE(4 * (i + grid.n)))
    }
  const order = Array.from(p.keys()).sort((a, b) => p[b] - p[a] || a - b)
  const top = new Set(order.slice(0, scores.selected))
  return {
    mask,
    hits: cells.filter((c) => top.has(c)).length,
    gain: cells.reduce((sum, c) => sum + Math.log(p[c] / history[c]), 0) / cells.length,
  }
})
assert.equal(table[15].hits, scores.hits)
assert.ok(Math.abs(table[15].gain - scores.gain) < 1e-12)
const effects = columns.slice(7).map((name, j) => {
  let hits = 0,
    gain = 0
  for (const v of table) {
    const bit = 1 << j
    if (v.mask & bit) continue
    const w = [1 / 4, 1 / 12, 1 / 12, 1 / 4][v.mask.toString(2).split('1').length - 1]
    const after = table[v.mask | bit]
    hits += w * (after.hits - v.hits)
    gain += w * (after.gain - v.gain)
  }
  return { name, hits, gain }
})
const result = {
  about:
    'Post hoc. Hold the original joint model fixed. Replace absent geometry features by training means. Recompute global ranks and average each change across all 24 feature orders. Imputed combinations may be unrealistic. No physical interpretation or independent test.',
  catalogSha256: scores.catalogSha256,
  mapSha256: scores.mapSha256,
  historyHits: scores.historyHits,
  meanGeometryHits: table[0].hits,
  originalHits: table[15].hits,
  effects,
  table,
}
writeFileSync(at('public/data/footprint-attribution.json'), JSON.stringify(result, null, 2) + '\n')
console.log(result.meanGeometryHits, effects)
