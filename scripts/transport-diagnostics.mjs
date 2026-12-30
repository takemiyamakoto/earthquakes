// Read-only comparisons of frozen forecasts. No training or model selection.
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { Cells } from '../src/outlook.ts'

const read = name => readFileSync(new URL('../' + name, import.meta.url))
const results = name => JSON.parse(read('research/transport/results/' + name + '.json'))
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
  console.table(model.experts.map((expert, i) => {
    const muted = models['without-' + expert]
    return {
      expert, multiplier: fit.factor[i].toFixed(5),
      hitChange: models.real.hits[2] - muted.hits[2],
      meanLogChange: (models.real.meanLog - muted.meanLog).toFixed(8),
      withinGroupChange: (models.real[field] - muted[field]).toFixed(8),
      shufflesUsingExpert: model.arms.slice(4).filter(a => a[head].factor[i] > 0).length,
    }
  }))
}

// Locate observed static changes across the 5% cutoff relative to the
// matched depth-summary stage. Multiple reports can occupy one changed cell.
const grid = new Cells(240)
const maps = read('research/transport/results/maps.bin')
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
