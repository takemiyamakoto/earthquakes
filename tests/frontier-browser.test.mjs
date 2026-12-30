import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { prepare, parseCatalog } from '../src/catalog.ts'
import { comparison, loadTrial } from '../src/footprint.ts'
import { frontierScores, frontierTraining, leaderReport, frontierDetail } from '../src/frontier.ts'
const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const data = (name) => read('public/data/' + name)
const model = JSON.parse(data('frontier-model.json'))

test('the two training schedules are chosen on earlier pairs with an empty issue packet', () => {
  assert.deepEqual(
    model.windows.map((w) => w.issue),
    Array.from({ length: 11 }, (_, i) => 2004 + 2 * i),
  )
  assert.ok(
    model.windows.every(
      (w) =>
        w.through === w.issue - 1 &&
        (w.issue === 2024 ? w.months === 0 && w.events === 0 : w.months > 0 && w.months <= w.events),
    ),
  )
  const total = (list) => list.reduce((n, w) => n + w.events, 0)
  assert.equal(total(model.windows.slice(0, 6)), model.trainingEvents)
  assert.equal(total(model.windows.slice(6)), model.validationEvents)
  assert.equal(total(model.windows), model.refitEvents)
  const v = model.validation
  assert.equal(model.probabilitySteps, v.intensityTrials.reduce((a, b) => (a.gain >= b.gain ? a : b)).steps)
  const r = v.trials[v.selected]
  assert.deepEqual(
    r.pairs.map((p) => p.issue),
    [2016, 2018, 2020, 2022],
  )
  assert.equal(r.merit, Math.max(...v.trials.map((t) => t.merit)))
  assert.equal(r.steps, model.steps)
  assert.equal(r.strength, model.strength)
  assert.equal(r.score.hits, v.hits)
  for (const head of ['months', 'repeats', 'boundary']) {
    assert.ok(model.models[0][head][2].some((x) => Math.abs(x) > 0.00001))
    assert.ok(model.models[2][head][2].every((x) => x === 0))
  }
})
test('one probability map determines every hit and log score on the globe', async (t) => {
  t.mock.method(globalThis, 'fetch', async (path) => new Response(data(path.split('/').pop())))
  const nodes = JSON.parse(data('model.json')).nodes
  prepare(nodes)
  const trial = await loadTrial(parseCatalog(read('data/catalog.csv').toString(), nodes))
  const { intensity, ranking, diagnosis } = trial.frontier
  const { frontier } = trial.maps
  const mask = frontier.layer.selected
  let bottom = Infinity,
    top = 0,
    changed = 0
  for (let i = 0; i < ranking.length; i++) {
    if (mask[i]) bottom = Math.min(bottom, ranking[i])
    else top = Math.max(top, ranking[i])
    const delta = frontier.probability[i] - intensity[i]
    if (Math.abs(delta) > 1e-10) {
      changed++
      assert.equal(delta > 0, Boolean(mask[i]))
    }
  }
  assert.ok(bottom > top && changed > 0)
  for (const key of Object.keys(trial.pairs).filter((k) => k.startsWith('frontier') || k === 'leaders')) {
    const { geometry: a, history: b, scores: s } = comparison(trial, key)
    let gains = 0,
      losses = 0,
      log = 0
    for (const e of trial.events) {
      const i = a.layer.cells.index(e.lat, e.lon)
      const d = a.layer.selected[i] - b.layer.selected[i]
      gains += +(d === 1)
      losses += +(d === -1)
      log += Math.log(a.probability[i] / b.probability[i])
    }
    assert.equal(gains, s.geometryOnly, key)
    assert.equal(losses, s.historyOnly, key)
    assert.ok(Math.abs(log / s.events - s.gain) < 1e-10, key)
  }
  assert.match(leaderReport(trial), /us7000patf/)
  assert.match(frontierTraining(trial), /22,079/)
  assert.match(frontierScores(trial), /108 shuffled/)
  const detail = frontierDetail(trial, diagnosis.examples.largestIncrementalOnly.cell)
  assert.match(detail, /Including repeats/)
  assert.match(detail, /-8.36%/)
  assert.match(detail, /\+0.14%/)
  const switches = [new Set(), new Set()]
  for (const e of trial.events) {
    const i = frontier.layer.cells.index(e.lat, e.lon)
    const change = frontier.layer.selected[i] - trial.maps.incremental.layer.selected[i]
    if (change) switches[Number(change < 0)].add(i)
  }
  assert.deepEqual(
    switches.map((a) => a.size),
    [16, 25],
  )
})
