// Rebuild the learned weights from the rolling packets. Only after every
// cell checks out, inspect the previously identified Amorgós case.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { Cells } from '../src/outlook.ts'

const dir = process.argv[2] ?? '.cache/footprint/mixture-v1'
const read = (name) => readFileSync('public/data/' + name)
const model = JSON.parse(read('mixture-model.json'))
const grid = new Cells(model.bands)
const n = grid.n
const chosen = Math.ceil(n * model.area)
const weights = read('mixture-weights.bin')
const { bias, slopes } = model.gates[0]
const sum = (a) => a.reduce((x, y) => x + y, 0)
const archive = (issue) => {
  const s = JSON.parse(readFileSync(join(dir, issue + '.json')))
  assert.equal(s.issue, issue)
  assert.equal(s.through, issue - 1)
  assert.equal(s.pairs, (issue - 2002) / 2)
  assert.equal(sum(s.counts), model.windows.find((w) => w.issue === issue).targets)
  return s
}
const past = Array.from({ length: n }, () => [0, 0, 0, 0])
for (let issue = 2004; issue < 2024; issue += 2) {
  const s = archive(issue)
  const m = sum(s.counts)
  assert(m > 0)
  for (let i = 0; i < n; i++) {
    const y = s.counts[i]
    const [g, a, d] = [0, 1, 2].map((j) => Math.fround(s.maps[j][i]))
    const t = past[i]
    t[0] += m * a
    t[1] += y - m * a
    t[2] += y * Math.log(d / a) - m * (d - a)
    t[3] += y * Math.log(g / d) - m * (g - d)
  }
}
const s = archive(2024)
assert.equal(sum(s.counts), 0)
const cutoff = s.maps[1].map(Math.fround).sort((a, b) => b - a)[chosen - 1]
function features(i) {
  const track = past[i].slice()
  grid.near(grid.lat[i], grid.lon[i], 330, (j, _east, _north, r) => {
    const k = Math.exp(-0.5 * (r / 110) ** 2)
    for (let l = 0; l < 4; l++) track[l] += k * past[j][l]
  })
  const [years, months, peak, two, region, local] = s.activity[i].map(Math.fround)
  const [support, deep, spread, thick, , , , dominance] = s.context[0][i].map(Math.fround)
  const [g, a, d] = [0, 1, 2].map((j) => Math.fround(s.maps[j][i]))
  const root = Math.sqrt(track[0] + 16)
  return [
    Math.log(a / cutoff) / 2,
    2 * years,
    months,
    two / 2,
    local - region,
    support,
    deep,
    spread,
    thick,
    dominance,
    3 * Math.log(d / a),
    4 * Math.log(g / d),
    (4 * track[2]) / root,
    (5 * track[3]) / root,
    (0.4 * track[1]) / root,
    2 * peak,
  ].map((v) => Math.max(-3, Math.min(3, v)))
}
function terms(i) {
  const x = features(i)
  return [...x, 1].map((v, j) => ({
    name: model.features[j] ?? 'Intercept',
    value: v,
    contribution: slopes.map((row, k) => v * (row[j] ?? bias[k])),
  }))
}
const load = (file, j) => Array.from({ length: n }, (_, i) => file.readFloatLE((j * n + i) * 4))
const ranks = (p) => {
  const order = Array.from(p.keys()).sort((i, j) => p[j] - p[i] || i - j)
  const rank = new Uint32Array(n)
  order.forEach((i, j) => (rank[i] = j + 1))
  return rank
}
const data = read('mixture.bin')
const density = read('density.bin')
const ranksByMap = [load(data, 0), load(data, 1), load(data, 2), ...[0, 2, 4].map((j) => load(density, j))].map(
  ranks,
)
const support = new Uint8Array(n)
const largest = new Uint8Array(n)
for (let i = 0; i < n; i++) {
  const raw = terms(i)
  const probs = bias.map((_, k) => Math.exp(sum(raw.map((v) => v.contribution[k]))))
  const z = sum(probs)
  largest[i] = probs.indexOf(Math.max(...probs))
  for (let k = 0; k < 3; k++)
    assert(Math.abs(probs[k] / z - weights.readFloatLE((i * 3 + k) * 4)) < 1e-6, 'weight at ' + i)
  support[i] = Number([0, 3, 4, 5].some((j) => ranksByMap[j][i] <= chosen))
}
const { cell } = JSON.parse(read('amorgos.json'))
const focal = terms(cell).map(({ name, value, contribution: c }) => ({
  name,
  value,
  geometryVsActivity: c[0] - c[1],
  depthVsActivity: c[2] - c[1],
}))
const counts = new Uint32Array(n)
for (const row of readFileSync('data/catalog.csv', 'utf8').trim().split('\n').slice(1)) {
  const [, date, lat, lon, , mag] = row.split(',', 6)
  if (date >= '2024' && date < '2026' && Number(mag) >= 4.8) counts[grid.index(+lat, +lon)]++
}
const leaders = model.experts.map((name, k) => {
  let colored = 0,
    events = 0
  const hits = Array(6).fill(0)
  for (let i = 0; i < n; i++)
    if (largest[i] === k) {
      colored += support[i]
      events += counts[i]
      for (let j = 0; j < 6; j++) if (ranksByMap[j][i] <= chosen) hits[j] += counts[i]
    }
  return { name, colored, events, hits }
})
const record = {
  cell,
  chosen,
  weights: model.experts.map((_, k) => weights.readFloatLE((cell * 3 + k) * 4)),
  order: ['mixture', 'fixed', 'noGeometry', ...model.experts],
  ranks: ranksByMap.map((r) => r[cell]),
  focal,
  leaders,
  note: 'Add the terms to obtain the log weight ratios to Activity. Colored counts cover the union of the four top areas. Events include all cells. Rankings and leaders use forecasts alone. The Amorgós inspection is descriptive.',
}
writeFileSync(
  'public/data/mixture-evidence.json',
  JSON.stringify(record, (_k, v) => (typeof v === 'number' ? +v.toPrecision(10) : v), 2) + '\n',
)
