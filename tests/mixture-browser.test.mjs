import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { loadTrial, comparison } from '../src/footprint.ts'
import { prepare, parseCatalog } from '../src/catalog.ts'
import { mixtureScores, mixtureDetail, amorgosReport } from '../src/mixture.ts'
const read = (name) => readFileSync(new URL('../' + name, import.meta.url))
const data = (name) => read('public/data/' + name)
const json = (name) => JSON.parse(data(name + '.json'))
const model = json('mixture-model')
const evidence = json('mixture-evidence')
const near = (x, y) => assert.ok(Math.abs(x - y) < 1e-6)
test('the expert forecasts and the second-stage refits stop at their issue boundaries', () => {
  assert.deepEqual(model.experts, ['density', 'activity', 'depthOnly'])
  assert.equal(model.windows.length, 11)
  for (const [i, w] of model.windows.entries()) {
    assert.equal(w.issue, 2004 + 2 * i)
    assert.equal(w.expertPairs, i + 1)
    assert.equal(w.through, w.issue - 1)
    assert.equal(w.targets === 0, i === 10)
  }
  assert.equal(model.trainingEvents, 40586)
  assert.equal(model.validationEvents, 24665)
  assert.equal(model.refitEvents, 65251)
  const { trials, selected } = model.validation
  assert.equal(trials[selected].merit, Math.max(...trials.map((t) => t.merit)))
  assert.equal(model.schedule, trials[selected].steps)
  for (const [i, g] of model.gates.entries()) assert.equal(g.steps, i === 3 ? 0 : model.schedule)
  const [, , without, uniform, global] = model.gates
  assert.ok(without.without)
  for (const j of [8, 9, 11, 13]) assert.ok(without.slopes.every((x) => x[j] === 0))
  assert.ok(uniform.slopes.flat().every((v) => v === 0) && uniform.bias.every((v) => v === 0))
  assert.ok(global.global && global.slopes.flat().every((v) => v === 0))
})
test('the published feature contributions reproduce both learned relative weights at Amorgós', () => {
  const [g, a, d] = evidence.weights
  for (const [key, q] of [
    ['geometryVsActivity', g],
    ['depthVsActivity', d],
  ]) {
    near(
      evidence.focal.reduce((n, row) => n + row[key], 0),
      Math.log(q / a),
    )
  }
  const mix = evidence.focal.find((t) => t.name === 'local vs regional magnitude mix')
  assert.ok(mix.value < 0 && mix.geometryVsActivity > 0 && mix.depthVsActivity > 0)
})
test('the globe reconstructs every paired rank, score and leading map from the saved weights', async (t) => {
  t.mock.method(globalThis, 'fetch', async (p) => new Response(data(p.split('/').pop())))
  const nodes = json('model').nodes
  prepare(nodes)
  const trial = await loadTrial(parseCatalog(read('data/catalog.csv').toString(), nodes))
  const { weights } = trial.mix
  const { cell, leaders } = evidence
  const maps = ['mixture', 'matched', 'without', 'density', 'activity', 'stats'].map((k) => trial.maps[k])
  assert.deepEqual(
    maps.map((m) => m.rank[cell]),
    evidence.ranks,
  )
  assert.deepEqual(evidence.ranks, [3839, 3665, 3787, 3894, 3609, 3888])
  const by = leaders.map(() => ({ colored: 0, events: 0, hits: maps.map(() => 0) }))
  const leader = (i) =>
    weights.subarray(3 * i, 3 * i + 3).indexOf(Math.max(...weights.subarray(3 * i, 3 * i + 3)))
  for (let i = 0; i < weights.length / 3; i++) {
    if ([0, 3, 4, 5].some((j) => maps[j].layer.selected[i])) by[leader(i)].colored++
  }
  for (const e of trial.events) {
    const i = maps[0].layer.cells.index(e.lat, e.lon)
    const rec = by[leader(i)]
    rec.events++
    maps.forEach((m, j) => (rec.hits[j] += m.layer.selected[i]))
  }
  assert.deepEqual(
    by,
    leaders.map(({ colored, events, hits }) => ({ colored, events, hits })),
  )
  for (const q of [
    'mix',
    'mix-fixed',
    'mix-without',
    'mix-geometry',
    'mix-activity',
    'mix-stats',
    'mix-level',
  ]) {
    const { geometry: left, history: right, scores: s } = comparison(trial, q)
    let total = 0,
      gained = 0,
      lost = 0
    for (const e of trial.events) {
      const i = left.layer.cells.index(e.lat, e.lon)
      total += Math.log(left.probability[i] / right.probability[i])
      const d = left.layer.selected[i] - right.layer.selected[i]
      if (d > 0) gained++
      if (d < 0) lost++
    }
    near(total / trial.events.length, s.gain)
    assert.deepEqual([gained, lost], [s.geometryOnly, s.historyOnly])
  }
  assert.match(mixtureDetail(trial, cell), /38.1%/)
  assert.match(mixtureScores(trial), /Incremental depth/)
  assert.match(amorgosReport(trial), /3,839/)
})
