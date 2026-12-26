import assert from 'node:assert/strict'
import test from 'node:test'
import { readFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { correction, signals, explain } from '../src/discovery.ts'
import { loadTrial, comparison } from '../src/footprint.ts'
import { parseCatalog, prepare } from '../src/catalog.ts'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const asset = (name) => read('public/data/' + name)
const study = (name) => JSON.parse(asset(name + '.json'))
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const m = study('discovery-model')
const score = study('discovery-score')
const bytes = asset('discovery.bin')
const width = score.againstHistory.cells * 4
const close = (a, b) => assert.ok(Math.abs(a - b) < 1e-5, a + ' vs ' + b)

test('3D configuration comes from earlier forecasts with complete, matching windows', () => {
  assert.deepEqual([m.trainingThrough, m.validationThrough, m.issue, m.through], [2015, 2023, 2024, 2025])
  assert.deepEqual(
    m.windows.map((w) => w.issue),
    Array.from({ length: 15 }, (_, i) => 1996 + 2 * i),
  )
  assert.equal(m.windows.at(-1).trainingTargets, 0)
  assert.ok(m.windows.slice(0, -1).every((w) => w.trainingTargets > 0))
  assert.equal(m.candidates.length, 24)
  const best = m.candidates[m.selected]
  for (const c of m.candidates) {
    assert.ok(best.hits > c.hits || (best.hits === c.hits && best.gain >= c.gain))
    assert.deepEqual(
      c.windows.map((w) => w.issue),
      [2016, 2018, 2020, 2022],
    )
    for (const w of c.windows)
      assert.equal(w.events, m.windows.find((e) => e.issue === w.issue).trainingTargets)
    for (const k of ['history', 'hits', 'events'])
      assert.equal(
        c[k],
        c.windows.reduce((sum, w) => sum + w[k], 0),
      )
    assert.equal(c.history, best.history)
  }
  assert.ok(m.geometry.creases.length > 0)
  const volume = study('discovery-volume')
  assert.equal(volume.fit.events, m.windows.at(-1).depths)
  assert.equal(volume.patches.length, m.windows.at(-1).components)
  assert.ok(volume.patches.some((p) => p.coef.slice(3).some((c) => c !== 0)))
  for (const p of volume.patches) {
    assert.ok(Math.abs(p.origin[0]) <= 90 && Math.abs(p.origin[1]) <= 180)
    assert.ok(p.n <= best.design.capacity && p.n > 0 && p.sigma >= 3)
    close(p.weight, p.n / volume.fit.events)
  }
})

test('score binds the map, shapes and input features to the same replay and unchanged history', () => {
  for (const [file, hash] of [
    ['discovery.bin', score.mapsSha256],
    ['discovery-volume.json', score.volumeSha256],
    ['discovery-model.json', score.modelSha256],
    ['discovery-features.bin', score.featuresSha256],
  ])
    assert.equal(sha(asset(file)), hash)
  const old = asset('footprint.bin')
  assert.ok(bytes.subarray(width, width * 2).equals(old.subarray(width)))
  const p = bytes.subarray(0, width)
  const control = bytes.subarray(width * 2)
  const history = old.subarray(width)
  for (const [a, b, k] of [
    [p, history, 'againstHistory'],
    [p, old.subarray(0, width), 'againstOriginal'],
    [p, control, 'againstConstantDepth'],
    [control, history, 'constantAgainstHistory'],
  ]) {
    const s = score[k]
    assert.equal(sha(Buffer.concat([a, b])), s.mapSha256)
    assert.equal(sha(read('data/catalog.csv')), s.catalogSha256)
    assert.equal(s.hits - s.historyHits, s.geometryOnly - s.historyOnly)
    const [l, h] = s.bootstrap.hitRateInterval
    const delta = (s.hits - s.historyHits) / s.events
    assert.ok(l <= delta && h >= delta)
  }
})

test('all four question pairs agree with the catalog, including changed events and all probability ratios', async (t) => {
  t.mock.method(globalThis, 'fetch', async (path) => new Response(asset(path.split('/').pop())))
  const nodes = study('model').nodes
  prepare(nodes)
  const events = parseCatalog(read('data/catalog.csv').toString(), nodes)
  const trial = await loadTrial(events)
  for (const q of ['history', 'original', 'depth', 'first']) {
    const { geometry: g, history: h, scores: s } = comparison(trial, q)
    let gained = 0,
      lost = 0,
      gain = 0
    for (const e of trial.events) {
      const a = g.layer.outcomes.get(e),
        b = h.layer.outcomes.get(e)
      if (a && !b) gained++
      if (b && !a) lost++
      const i = g.layer.cells.index(e.lat, e.lon)
      gain += Math.log(g.probability[i] / h.probability[i])
    }
    assert.equal(gained, s.geometryOnly)
    assert.equal(lost, s.historyOnly)
    close(gain / s.events, s.gain)
  }
  const { trained, history } = trial.maps
  const { features, normalizer } = trial.signal
  for (let i = 0; i < score.againstHistory.cells; i += 83) {
    const x = features(i)
    const total = explain(m, x, normalizer).reduce((sum, e) => sum + e.term, 0)
    close(total, correction(m, x) - normalizer)
    close(total, Math.log(trained.probability[i] / history.probability[i]))
  }
  assert.throws(() => signals(m, new ArrayBuffer(0), history.probability, trained.probability))
})

test('an interaction is divided equally between symmetric features', () => {
  const geometry = {
    mean: [0, 0, 0, 0, 0],
    deviation: [1, 1, 1, 1, 1],
    tilt: [0, 0, 0, 0, 0],
    bias: 0,
    creases: [
      {
        axes: [
          [0, 1],
          [1, 1],
        ],
        bias: -1,
        weight: 2,
      },
    ],
  }
  const x = [1, 1, 0, 0, 0]
  const effects = explain({ geometry, candidates: [{ strength: 1 }], selected: 0 }, x, 0)
  effects.forEach(({ term }, i) => close(term, i < 2 ? 1 : 0))
})

test('post hoc hit and log score attribution reconstruct every difference from history', () => {
  const audit = study('footprint-attribution')
  const old = study('footprint-score')
  assert.equal(audit.mapSha256, old.mapSha256)
  assert.equal(audit.catalogSha256, old.catalogSha256)
  assert.equal(audit.table.length, 16)
  assert.equal(audit.originalHits, old.hits)
  assert.equal(audit.meanGeometryHits, audit.table[0].hits)
  assert.equal(audit.historyHits, old.historyHits)
  close(
    audit.effects.reduce((s, c) => s + c.hits, audit.meanGeometryHits),
    old.hits,
  )
  close(
    audit.effects.reduce((s, c) => s + c.gain, audit.table[0].gain),
    old.gain,
  )
})
