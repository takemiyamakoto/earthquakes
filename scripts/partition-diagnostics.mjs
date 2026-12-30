// Read-only comparisons of frozen forecasts. No training or model selection.
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { Cells } from '../src/outlook.ts'

const read = name => readFileSync(new URL('../' + name, import.meta.url))
const results = name => JSON.parse(read('research/partition/results/' + name + '.json'))
const model = results('model')
const score = results('score')
const shuffles = model.order.slice(4)
const tasks = ['static', 'active']
const sample = (task, period) => period === 'pooled' ? score[task].pooled : score[task].years[period]
const beats = (s, id) => s.models.real.hits[2] > s.models[id].hits[2] &&
  s.models.real.meanLog > s.models[id].meanLog
for (const periods of [['pooled'], ['2024'], ['2025'], ['pooled', '2024', '2025']]) {
  const wins = shuffles.filter(id => periods.every(period =>
    tasks.every(task => beats(sample(task, period), id))))
  console.log(periods.join(' + '), 'strict wins against the same permutation on both metrics and tasks', wins.length)
}
for (const task of tasks) {
  const head = task === 'static' ? 'global' : 'active'
  const field = task === 'static' ? 'meanWithinRegionLog' : 'meanWithinRingLog'
  const { models, events } = score[task].pooled
  const fit = model.arms[0][head]
  console.log(task, events, 'outcomes, positive differences favor the full forecast')
  const before = ['transfer', 'transport'].map(name => {
    const s = JSON.parse(read('research/' + name + '/results/score.json'))[task].pooled
    assert.equal(s.events, events)
    return { name, base: s.models.summary, full: s.models.real }
  })
  console.table(before.map(({ name, base, full }) => ({
    previous: name,
    hitChange: models.real.hits[2] - full.hits[2],
    logChange: (models.real.meanLog - full.meanLog).toFixed(8),
    summaryChange: (models.summary.meanLog - base.meanLog).toFixed(8),
    correctionChange: ((models.real.meanLog - models.summary.meanLog) - (full.meanLog - base.meanLog)).toFixed(8)
  })))
  const selected = fit.trials[5 * fit.parent.selected + fit.local.selected]
  console.log('Earlier validation, selected pair', selected)
  console.table(model.experts.map((expert, i) => {
    const muted = models['without-' + expert]
    return {
      expert, parent: fit.parent.factor[i].toFixed(5), local: fit.local.factor[i].toFixed(5),
      hitChange: models.real.hits[2] - muted.hits[2],
      meanLogChange: (models.real.meanLog - muted.meanLog).toFixed(8),
      withinGroupChange: (models.real[field] - muted[field]).toFixed(8),
      shufflesUsingExpert: model.arms.slice(4).filter(a => a[head].parent.factor[i] > 0 || a[head].local.factor[i] > 0).length,
    }
  }))
}

// Locate observed static changes across the 5% cutoff relative to the
// matched depth-summary stage. Multiple reports can occupy one changed cell.
const grid = new Cells(240)
const maps = read('research/partition/results/maps.bin')
const cutoff = score.static.selected[2]
const counts = new Uint32Array(grid.n)
for (const line of read('data/catalog.csv').toString().split('\n')) {
  const [, time, lat, lon] = line.split(',', 4)
  if (/^202[45]-/.test(time)) counts[grid.index(+lat, +lon)]++
}
assert.equal(counts.reduce((n, k) => n + k, 0), score.static.pooled.events)
function forecast(name) {
  const start = grid.n * model.order.indexOf(name)
  const p = Array.from(counts, (_, i) => maps.readFloatLE(4 * (start + i)))
  const rank = new Uint32Array(grid.n)
  p.map((_, i) => i).sort((i, j) => p[j] - p[i] || i - j)
    .forEach((cell, i) => { rank[cell] = i + 1 })
  return { p, rank }
}
const real = forecast('real')
const summary = forecast('summary')
const changed = []
for (const [i, n] of counts.entries()) {
  if (!n || (summary.rank[i] <= cutoff) === (real.rank[i] <= cutoff)) continue
  changed.push({
    cell: i, latitude: grid.lat[i].toFixed(3), longitude: grid.lon[i].toFixed(3),
    summaryRank: summary.rank[i], realRank: real.rank[i],
    relativePercent: (100 * (real.p[i] / summary.p[i] - 1)).toFixed(3),
    hitChange: real.rank[i] <= cutoff ? n : -n,
  })
}
const pooled = score.static.pooled.models.summary
assert.equal(changed.reduce((n, c) => n + Math.max(0, c.hitChange), 0), pooled.realOnlyHits)
assert.equal(changed.reduce((n, c) => n - Math.min(0, c.hitChange), 0), pooled.modelOnlyHits)
console.log('Occupied cells crossing rank', cutoff, 'when adding geometry to the depth summary')
console.table(changed)

// After the freeze a separate run logged the real model's earlier validation
// windows and every occupied static cutoff crossing. These are diagnostics
// only. Verify all totals against the original trials and events.
function rows(name) {
  return read('research/partition/diagnostics/' + name + '.csv').toString()
    .trimEnd().split('\n').slice(1).map(line =>
      line.split(',').map(x => tasks.includes(x) ? x : Number(x)))
}
const windows = rows('windows')
const crossings = rows('crossings')
const issues = model.folds.filter(f => f.issue >= 2016 && f.issue < model.issue)
const locations = new Map(issues.map(f => [f.issue, new Uint32Array(grid.n)]))
for (const line of read('data/catalog.csv').toString().split('\n')) {
  const [, time, lat, lon] = line.split(',', 4)
  const year = Number(time?.slice(0, 4))
  const n = locations.get(year - year % 2)
  if (n) n[grid.index(+lat, +lon)]++
}
assert.equal(windows.length, issues.length * 25 * tasks.length)
const seen = new Set()
for (const [year, p, l, cell, lat, lon, before, after, n, change, delta] of crossings) {
  assert.equal(locations.get(year)[cell], n)
  assert.ok(n > 0 && grid.index(lat, lon) === cell && Number.isFinite(change))
  assert.ok((before <= cutoff) !== (after <= cutoff))
  assert.equal(delta, after <= cutoff ? n : -n)
  const key = [year, p, l, cell].join(',')
  assert.ok(!seen.has(key))
  seen.add(key)
}
let accounted = 0
for (const task of tasks) {
  const fit = model.arms[0][task === 'static' ? 'global' : 'active']
  for (const [i, trial] of fit.trials.entries()) {
    const parent = Math.floor(i / 5) / 4, local = (i % 5) / 4
    const sample = windows.filter(([, t, p, l]) => t === task && p === parent && l === local)
    assert.deepEqual(sample.map(r => r[0]), issues.map(f => f.issue))
    for (const [idx, [year, , , , n, , , , , hits]] of sample.entries()) {
      assert.equal(n, task === 'static' ? issues[idx].events : issues[idx].matches)
      if (task === 'static') {
        const changes = crossings.filter(([y, p, l]) => y === year && p === parent && l === local)
        assert.equal(changes.reduce((sum, r) => sum + r[10], 0), hits)
        accounted += changes.length
      }
    }
    const sum = col => sample.reduce((total, row) => total + row[col], 0)
    assert.equal(sum(5), trial.logGain)
    assert.equal(sum(6), trial.weightedGain)
    assert.equal(sample.filter(r => r[5] > 1e-10).length, trial.positiveWindows)
    assert.deepEqual([7, 8, 9, 10, 11].map(sum), trial.hitChange)
  }
}
assert.equal(accounted, crossings.length)
console.log('Verified', windows.length, 'window scores and', accounted, 'occupied cutoff crossings.')
console.log('Largest crossings with both static components at full strength')
console.table(crossings.filter(([, p, l]) => p === 1 && l === 1)
  .sort((a, b) => b[8] - a[8]).slice(0, 5)
  .map(([year, , , cell, , , before, after, , change, delta]) => ({
    year, cell, before, after, percent: (100 * change).toFixed(3), delta
  })))
