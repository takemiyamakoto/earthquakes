// Revisit the first-event model's four development windows. The model and
// bins stay fixed. Empty cells on every scored day contribute expected mass.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { Cells } from '../src/outlook.ts'
import { mask } from '../src/learning.ts'
import { scoreMap } from '../src/clean-geometry.ts'
import { day } from '../src/feed.ts'
import { labels, labelsSha256 } from './clean-labels.mjs'
import { prior, historySha256 } from './clean-prior.mjs'
import { windowData } from './clean-sample.mjs'

const windows = [2016, 2018, 2020, 2022]
const cells = new Cells(240)
const record = JSON.parse(readFileSync('public/data/clean-model.json'))
const fit = record.validation.fits.uniform
assert.equal(fit.through, 2015)
assert.equal(record.historySha256, historySha256)
assert.equal(record.labelsSha256, labelsSha256)

// prior() checks the archive digest. Apply its unpinned-depth convention
// here to actual epicenters before computing distances to grid centers.
function smaller(year) {
  const months = prior(year, cells)
  const nearest = new Float64Array(cells.n).fill(Infinity)
  const mass = new Float64Array(cells.n)
  const start = String(year - 12), stop = String(year)
  const lines = readFileSync('.cache/footprint/history.csv', 'utf8').split(/\r?\n/)
  for (const line of lines.slice(1)) {
    if (line < start) continue
    if (line >= stop) break
    const [, y, x, depth, mag] = line.split(',')
    const z = +depth
    if (+mag < 4 || +mag >= 4.8 || !depth || !Number.isFinite(z) || z < 0 || z > 700) continue
    if (z === 5 || z === 10 || z === 33 || z === 35 || (z >= 100 && z % 50 === 0)) continue
    cells.near(+y, +x, 150, (i, _east, _north, km) => {
      nearest[i] = Math.min(nearest[i], km)
      mass[i] += Math.exp(-0.5 * (km / 50) ** 2)
    })
  }
  return { months, nearest, mass }
}

// Every row contains [outside observed, outside expected, inside observed,
// inside expected]. Each factor partitions the same cutoff neighborhood.
const groups = {
  all: ['band'],
  support: ['0-.25', '.25-.5', '.5-.75', '.75-1'],
  depthMark: ['negative', 'neutral', 'positive'],
  rolling: ['negative', 'neutral', 'positive'],
  localReporting: ['negative', 'neutral', 'positive'],
  reportingTrend: ['negative', 'neutral', 'positive'],
  nearestKm: ['0-30', '30-60', '60-120', '120+'],
  smallMass: ['0-1', '1-4', '4-10', '10+'],
  smallMonths: ['0', '1', '2', '3+'],
  largeMonths: ['0', '1', '2', '3+'],
  supportByTrend: ['lowDown', 'lowOther', 'higherDown', 'higherOther'],
}
function counters() {
  return {
    events: 0, hits: 0, within01: 0, within025: 0, within05: 0,
    bins: Object.fromEntries(Object.entries(groups).map(([k, names]) => [k, names.map(() => [0, 0, 0, 0])])),
  }
}
function add(row, side, observed, expected) {
  row[side] += observed
  row[side + 1] += expected
}
const sign = (value, edge) => value < -edge ? 0 : value > edge ? 2 : 1
function audit(year) {
  assert(windows.includes(year))
  const { daysUsed, basis, period } = windowData(year, 'early')
  const { months, nearest, mass } = smaller(year)
  const targets = labels(year).filter(e => e.first && !e.ten)
  const out = counters(), b = out.bins
  const x = new Float64Array(24), observed = new Uint8Array(cells.n)
  let last = -1, dirs, log = 0
  for (const { k, obs, p, t } of daysUsed) {
    if (k !== last) {
      last = k
      dirs = period(k)
    }
    const q = scoreMap(basis, dirs, p, fit.model)
    const selected = mask(q)
    let cut = Infinity
    for (let i = 0; i < q.length; i++) if (selected[i]) cut = Math.min(cut, q[i])
    assert(cut > 0 && Number.isFinite(cut))
    for (const i of obs) {
      const e = targets[out.events++]
      assert.equal(e.cell, i)
      assert.equal(Math.floor((e.time - Date.UTC(year, 0)) / day), t)
      observed[i]++
      log += Math.log(q[i])
      out.hits += selected[i]
      if (!selected[i]) {
        const gap = Math.log(cut / q[i])
        if (gap <= 0.1) out.within01++
        if (gap <= 0.25) out.within025++
        if (gap <= 0.5) out.within05++
      }
    }
    const lower = cut * Math.exp(-0.5), upper = cut * Math.exp(0.5)
    for (let i = 0; i < q.length; i++) {
      if (q[i] < lower || q[i] > upper) continue
      basis.features(i, p[i], dirs, x)
      const side = 2 * selected[i], o = observed[i], e = obs.length * q[i]
      let rolling = 0
      for (let j = 6; j < 12; j++) rolling += x[12 + j] * fit.model.shape[j]
      add(b.all[0], side, o, e)
      add(b.support[Math.floor(4 * x[9])], side, o, e)
      add(b.depthMark[sign(x[8], 0.1)], side, o, e)
      add(b.rolling[sign(rolling, 0.005)], side, o, e)
      add(b.localReporting[sign(x[1], 0.05)], side, o, e)
      add(b.reportingTrend[sign(x[3], 0.05)], side, o, e)
      const d = nearest[i], w = mass[i]
      add(b.nearestKm[d < 30 ? 0 : d < 60 ? 1 : d < 120 ? 2 : 3], side, o, e)
      add(b.smallMass[w < 1 ? 0 : w < 4 ? 1 : w < 10 ? 2 : 3], side, o, e)
      add(b.smallMonths[Math.min(3, months[10 * i + 9])], side, o, e)
      add(b.largeMonths[Math.min(3, months[10 * i + 8])], side, o, e)
      add(b.supportByTrend[2 * Number(x[9] >= 0.25) + Number(x[3] >= -0.05)], side, o, e)
    }
    for (const i of obs) observed[i] = 0
  }
  const ref = record.validation.years[year].uniform
  assert.equal(out.events, targets.length)
  assert.equal(out.events, ref.events)
  assert.equal(out.hits, ref.hits)
  assert(Math.abs(log / out.events - ref.log) < 1e-10)
  return out
}
function finish(out) {
  const all = out.bins.all[0]
  assert.equal(all[0], out.within05)
  for (const [key, rows] of Object.entries(out.bins)) {
    for (let j = 0; j < 4; j++)
      assert(Math.abs(rows.reduce((sum, r) => sum + r[j], 0) - all[j]) < 1e-6, key)
    out.bins[key] = Object.fromEntries(rows.map((row, i) =>
      [groups[key][i], row.map(v => +v.toFixed(6))]))
  }
  return out
}

const pooled = counters(), byWindow = {}
for (const year of windows) {
  const out = audit(year)
  for (const key of Object.keys(out)) {
    if (key === 'bins') continue
    pooled[key] += out[key]
  }
  for (const [key, rows] of Object.entries(out.bins))
    rows.forEach((row, i) => row.forEach((v, j) => pooled.bins[key][i][j] += v))
  byWindow[year] = finish(out)
  console.log(year, out.hits, 'hits in', out.events, 'events')
}
const result = {
  model: 'clean-model.json validation.fits.uniform',
  trainedThrough: fit.through,
  validation: [2016, 2023],
  target: 'First M4.8+ per cell per UTC month, then exclude exact 10 km',
  band: 'abs(log(cell probability / lowest selected probability)) <= 0.5',
  columns: ['outsideObserved', 'outsideExpected', 'insideObserved', 'insideExpected'],
  expected: 'Sum over scored days of eligible event count times daily cell probability',
  pooled: finish(pooled),
  byWindow,
}
const file = 'public/data/support-audit.json'
const bytes = JSON.stringify(result, null, 2) + '\n'
if (process.argv.includes('--check')) assert.equal(readFileSync(file, 'utf8'), bytes)
else writeFileSync(file, bytes)
