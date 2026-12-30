import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { loadTrial, comparison, localScores } from '../src/footprint.ts'
import { densityTraining, densityScores, densityDetail } from '../src/recurrence.ts'
import { prepare, parseCatalog } from '../src/catalog.ts'
const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const asset = (name) => read('public/data/' + name)
test('the activity map and both depth corrections use only earlier windows and one shared schedule', () => {
  const m = JSON.parse(asset('density-model.json'))
  const { shape, activity, withoutSurface } = m.validation
  assert.equal(m.trainingTargetsAtIssue, 0)
  assert.equal(m.refitEvents, m.trainingEvents + m.validationEvents)
  for (const [search, fits] of [
    [activity, [m.activity]],
    [shape, [...m.shape, m.withoutSurface]],
  ]) {
    const merits = search.trials.map((t) =>
      t.total.reduce((sum, row) => sum + row.gain + (2 * row.hits) / row.events, 0),
    )
    assert.equal(search.index, merits.indexOf(Math.max(...merits)))
    const chosen = search.trials[search.index]
    for (const f of fits) {
      assert.equal(f.steps, chosen.steps)
      assert.equal(f.focus, chosen.focus)
    }
    for (const pair of [...chosen.by_pair, withoutSurface]) {
      assert.deepEqual(
        pair.map((s) => s.issue),
        [2016, 2018, 2020, 2022],
      )
      assert.equal(
        pair.reduce((n, s) => n + s.events, 0),
        m.validationEvents,
      )
    }
  }
  assert.ok(m.withoutSurface.beta[0].every((v) => v === 0))
  assert.ok(m.withoutSurface.beta[1].slice(11).every((v) => v === 0))
  assert.ok(m.shape[0].beta[0].some((v) => v !== 0))
})
test('the globe reproduces every density comparison on the full catalog and the Kamchatka subset', async (t) => {
  t.mock.method(globalThis, 'fetch', async (path) => new Response(asset(path.split('/').pop())))
  const nodes = JSON.parse(asset('model.json')).nodes
  prepare(nodes)
  const trial = await loadTrial(parseCatalog(read('data/catalog.csv').toString(), nodes))
  for (const q of ['density', 'density-fixed', 'density-activity', 'density-depth', 'activity']) {
    const { geometry: a, history: b, scores: s } = comparison(trial, q)
    let gained = 0,
      lost = 0,
      gain = 0
    for (const e of trial.events) {
      const i = a.layer.cells.index(e.lat, e.lon)
      gain += Math.log(a.probability[i] / b.probability[i])
      if (a.rank[i] <= s.selected && b.rank[i] > s.selected) gained++
      if (a.rank[i] > s.selected && b.rank[i] <= s.selected) lost++
    }
    assert.deepEqual([gained, lost], [s.geometryOnly, s.historyOnly])
    assert.ok(Math.abs(gain / s.events - s.gain) < 1e-10)
    assert.equal(localScores(trial, q).events, 707)
  }
  assert.match(densityTraining(trial), /69,830/)
  assert.match(densityScores(trial), /Depth stats/)
  assert.match(densityDetail(trial, 64841), /3,667/)
})

test('the Amorgós example uses one forecast for all 27 events and recovers the log ratio', async (t) => {
  t.mock.method(globalThis, 'fetch', async (path) => new Response(asset(path.split('/').pop())))
  const nodes = JSON.parse(asset('model.json')).nodes
  prepare(nodes)
  const trial = await loadTrial(parseCatalog(read('data/catalog.csv').toString(), nodes))
  const { density, constant } = trial.maps
  const i = 58440
  const events = trial.events.filter((e) => density.layer.cells.index(e.lat, e.lon) === i)
  assert.equal(events.length, 27)
  assert.ok(events.some((e) => e.id === 'us7000patf'))
  assert.deepEqual([density.rank[i], constant.rank[i]], [3894, 3619])
  const terms = Array.from(trial.effects.subarray(5 * i, 5 * i + 5))
  assert.ok(terms[1] < -0.16)
  assert.ok(
    Math.abs(terms.reduce((a, b) => a + b, 0) - Math.log(density.probability[i] / constant.probability[i])) <
      1e-6,
  )
  assert.deepEqual(
    [localScores(trial, 'density-fixed').hits, localScores(trial, 'density-fixed').historyHits],
    [685, 681],
  )
})
