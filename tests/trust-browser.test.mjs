import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { loadTrial, localScores, comparison } from '../src/footprint.ts'
import { inKamchatka, trustDetail } from '../src/trust.ts'
import { prepare, parseCatalog } from '../src/catalog.ts'

const read = (p) => readFileSync(new URL('../' + p, import.meta.url))
const asset = (name) => read('public/data/' + name)

test('the case filter uses epicenters, civil quarters and half-open edges, independent of depth', () => {
  const inside = (lat, lon, time = '2025-07-01', depth = 10) => inKamchatka({ lat, lon, time, depth })
  assert.ok(inside(45, 155) && inside(50, 160) && inside(54, 164.9, '2025-09-30', 600))
  assert.ok(!inside(45, 160) && !inside(55, 159) && !inside(54, 165))
  assert.ok(!inside(50, 155, '2025-10-01') && !inside(50, 155, '2025-06-30'))
})

test('all six global comparisons and the isolated case use the issued maps and the correct explanation', async (t) => {
  t.mock.method(globalThis, 'fetch', async (path) => new Response(asset(path.split('/').pop())))
  const nodes = JSON.parse(asset('model.json')).nodes
  prepare(nodes)
  const trial = await loadTrial(parseCatalog(read('data/catalog.csv').toString(), nodes))
  const k = trial.trust.scores.diagnostics.kamchatka
  for (const [question, key] of [
    ['trust', 'againstHistory'],
    ['control', 'againstConstantDepth'],
    ['ungated', 'againstDirect'],
    ['direct-depth', 'againstDirectDepth'],
    ['old-depth', 'againstPreviousDepth'],
    ['old-search', 'againstPrevious'],
  ]) {
    const { geometry: a, history: b, scores } = comparison(trial, question)
    assert.equal(scores, trial.trust.scores[key])
    let gain = 0,
      gained = 0,
      lost = 0
    for (const e of trial.events) {
      const i = a.layer.cells.index(e.lat, e.lon)
      gain += Math.log(a.probability[i] / b.probability[i])
      const delta = a.layer.selected[i] - b.layer.selected[i]
      if (delta === 1) gained++
      if (delta === -1) lost++
    }
    assert.deepEqual([gained, lost], [scores.geometryOnly, scores.historyOnly])
    assert.ok(Math.abs(gain / trial.events.length - scores.gain) < 1e-10)
    const s = localScores(trial, question)
    assert.equal(s.events, 707)
    assert.equal(s.hits, k.hits)
    if (k[key]) {
      assert.equal(s.historyHits, k[key].historyHits)
      assert.ok(Math.abs(s.gain - k[key].gain) < 1e-10)
    }
  }
  const a = trial.maps.adaptive
  const dropped = trial.events.filter(
    (e) => inKamchatka(e) && !a.layer.outcomes.get(e) && trial.maps.direct.layer.outcomes.get(e),
  )
  assert.equal(dropped.length, 13)
  assert.deepEqual([...new Set(dropped.map((e) => a.layer.cells.index(e.lat, e.lon)))], [64841])
  assert.equal(a.rank[64841], 3915)
  assert.equal(trial.maps.direct.rank[64841], 3537)
  assert.match(trustDetail(trial, 64841), /19.9%/)
  const c = trial.trust.analysis.byCell[0]
  assert.equal(c.id, 65448)
  assert.equal(c.events, 69)
  assert.ok(
    Math.abs(
      Object.values(trial.trust.analysis.shapeNats).reduce((x, y) => x + y, 0) -
        trial.trust.analysis.all.directMinusNats.initial,
    ) < 1e-5,
  )
})
