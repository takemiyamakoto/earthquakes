import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { partition } from '../scripts/leader-diagnosis.mjs'

const read = (name) => JSON.parse(readFileSync(new URL('../public/data/' + name + '.json', import.meta.url)))
const near = (a, b, tolerance = 1e-10) => assert(Math.abs(a - b) < tolerance, a + ' differs from ' + b)
const report = read('leader-diagnosis')

test('joint misses keep empty cells in the mass term, and repeat every event in the conditional term', () => {
  const inc = { p: [0.5, 0.25, 0.1, 0.1, 0.05], rank: [1, 2, 3, 4, 5] }
  const stats = { p: [0.4, 0.1, 0.3, 0.1, 0.1], rank: [1, 3, 2, 4, 5] }
  const g = partition(inc, stats, [2, 1, 0, 0, 3], 2)
  assert.equal(g.incrementalOnly.events, 1)
  assert.equal(g.depthOnly.events, 0)
  assert.equal(g.neither.cells, 2)
  assert.equal(g.neither.occupied, 1)
  near(g.neither.massLogTotal, 3 * Math.log(0.2 / 0.15))
  near(g.neither.withinLogTotal, 3 * Math.log(0.1 / 0.2 / (0.05 / 0.15)))
  near(g.neither.depthLogTotal, 3 * Math.log(2))
})

test('earlier selection scores stay separate from replay and its diagnostics', () => {
  const { validation, samples, stages, areaChecks, intervals } = report
  assert.deepEqual(
    validation.pairs.map((p) => p.issue),
    [2016, 2018, 2020, 2022],
  )
  assert.equal(validation.events, 24665)
  assert.equal(validation.depthHits - validation.incrementalHits, 142)
  const { all, firstPerMonth, repeats } = samples
  assert.equal(firstPerMonth.events + repeats.events, all.events)
  near(
    firstPerMonth.events * firstPerMonth.depthLogGain + repeats.events * repeats.depthLogGain,
    all.events * all.depthLogGain,
  )
  const c = read('mixture-score').comparisons
  for (const name of ['all', 'firstPerMonth', 'uniqueCells', 'independent', 'withoutTen', '2024', '2025']) {
    const sample = (m) => (name === 'all' ? m : (m[name] ?? m.years[name]))
    const a = sample(c.incremental)
    const b = sample(c.depthOnly)
    assert.equal(samples[name].events, a.events)
    assert.equal(samples[name].depthHits, b.historyHits)
    assert.equal(samples[name].incrementalHits, a.historyHits)
    near(samples[name].depthLogGain, b.historyLogScore - a.historyLogScore)
  }
  const main = areaChecks.find((a) => a.area === report.area)
  assert.equal(main.selected, report.selected)
  assert.equal(main.incrementalHits, stages.incremental.hits)
  assert.equal(main.depthHits, stages.depth.hits)
  assert(intervals.incrementalHitRate[0] > 0)
  assert(intervals.depthLogGain[0] < 0 && intervals.depthLogGain[1] > 0)
})

test('the four agreement groups recover all events, both probability maps and both score gaps', () => {
  const { groups, cells, selected, samples } = report
  const total = (field) => Object.values(groups).reduce((sum, g) => sum + g[field], 0)
  assert.equal(total('cells'), cells)
  assert.equal(total('occupied'), samples.uniqueCells.events)
  assert.equal(total('events'), samples.all.events)
  assert.equal(groups.both.cells + groups.incrementalOnly.cells, selected)
  assert.equal(groups.both.cells + groups.depthOnly.cells, selected)
  assert.equal(
    groups.incrementalOnly.events - groups.depthOnly.events,
    samples.all.incrementalHits - samples.all.depthHits,
  )
  near(total('incrementalMass'), 1, 1e-6)
  near(total('depthMass'), 1, 1e-6)
  near(total('massLogTotal') + total('withinLogTotal'), samples.all.events * samples.all.depthLogGain)
})
