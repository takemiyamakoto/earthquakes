import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { parseCatalog, prepare } from '../src/catalog.ts'
import { comparison, loadTrial } from '../src/footprint.ts'
import { Cells } from '../src/outlook.ts'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const asset = (file) => read('public/data/' + file)
const study = (name) => JSON.parse(asset(name + '.json'))
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const close = (a, b, e = 1e-10) => assert.ok(Math.abs(a - b) < e, `${a} differs from ${b}`)
const model = study('direct-model')
const previous = study('discovery-model')
const scores = study('direct-score')
const direct = asset('direct.bin')
const discovery = asset('discovery.bin')
const catalog = read('data/catalog.csv')
const n = new Cells(model.bands).n
const width = n * 4
const trained = direct.subarray(0, width)
const pairs = [
  ['direct', 'againstHistory', discovery.subarray(width, 2 * width)],
  ['fixed', 'againstConstantDepth', direct.subarray(width, 2 * width)],
  ['prior-depth', 'againstPreviousDepth', discovery.subarray(2 * width)],
  ['earlier', 'againstPrevious', discovery.subarray(0, width)],
  ['shape', 'againstInitial', direct.subarray(2 * width)],
]

test('both branches stop at the first maximum of the pooled pre-2024 validation objective', () => {
  assert.deepEqual(
    [model.trainingFrom, model.trainingThrough, model.validationThrough, model.issue, model.through],
    [2000, 2015, 2023, 2024, 2025],
  )
  assert.deepEqual([model.bands, model.area, model.minimum], [240, 0.05, 4.8])
  const validation = previous.windows.filter((w) => w.issue > model.trainingThrough && w.issue < model.issue)
  assert.deepEqual(
    validation.map((w) => w.issue),
    [2016, 2018, 2020, 2022],
  )
  assert.equal(previous.windows.at(-1).trainingTargets, 0)
  for (const { trace, steps, rule } of [model.geometry, model.constantDepth]) {
    assert.deepEqual(
      trace.map((row) => row.step),
      Array.from({ length: 17 }, (_, i) => i),
    )
    const best = Math.max(...trace.map((row) => row.validation.objective))
    assert.equal(
      steps,
      trace.findIndex((row) => row.validation.objective === best),
    )
    for (const { trainingObjective, validation: pooled, windows } of trace) {
      assert.ok(Number.isFinite(trainingObjective))
      assert.deepEqual(
        windows.map((w) => w.events),
        validation.map((w) => w.trainingTargets),
      )
      assert.deepEqual(
        windows.map((w) => w.history),
        model.geometry.trace[0].windows.map((w) => w.history),
      )
      for (const k of ['events', 'hits', 'history'])
        assert.equal(
          pooled[k],
          windows.reduce((s, w) => s + w[k], 0),
        )
      for (const k of ['objective', 'gain'])
        close(pooled[k], windows.reduce((s, w) => s + w.events * w[k], 0) / pooled.events)
    }
    assert.equal(rule.weights.length, model.outputs.length)
    assert.equal(rule.intercept.length, model.outputs.length)
    assert.ok(rule.intercept.every(Number.isFinite))
    for (const weights of rule.weights) {
      assert.equal(weights.length, model.features.length)
      assert.ok(weights.every(Number.isFinite))
    }
  }
})

test('the learned volume retains the original patch frames and updates the shape within its declared bounds', () => {
  const seed = study('discovery-volume')
  const volume = study('direct-volume')
  assert.deepEqual(previous.candidates[previous.selected].design, { capacity: 96, along: 1 })
  assert.deepEqual(volume.fit, seed.fit)
  assert.deepEqual(volume.fit, { years: [1973, 2023], events: model.eligible })
  assert.equal(volume.patches.length, model.components)
  assert.equal(volume.patches.length, seed.patches.length)
  assert.equal(model.bounds.length, 10)
  assert.equal(model.outputs.length, 10)

  const largest = new Array(9).fill(0)
  const masses = []
  for (const [i, p] of volume.patches.entries()) {
    const before = seed.patches[i]
    assert.equal(p.n, before.n)
    for (let j = 0; j < 3; j++) {
      close(p.origin[j], before.origin[j])
      for (let k = 0; k < 3; k++) close(p.axes[j][k], before.axes[j][k])
    }
    // Undo the standardized quadratic basis of direct.rs. Its two square
    // terms are centered, so they both contribute to the intercept.
    const [a, b] = before.spread
    const [c, u, v, uu, uv, vv] = p.coef.map((value, k) => (value - before.coef[k]) / before.sigma)
    const shifts = [
      Math.log(p.spread[0] / a),
      Math.log(p.spread[1] / b),
      Math.log(p.sigma / before.sigma),
      c + uu * a * a + vv * b * b,
      u * a,
      v * b,
      uu * a * a,
      uv * a * b,
      vv * b * b,
    ]
    shifts.forEach((shift, k) => {
      assert.ok(Math.abs(shift) <= model.bounds[k] + 1e-10)
      largest[k] = Math.max(largest[k], Math.abs(shift))
    })
    assert.ok(p.weight > 0)
    masses.push(Math.log(p.weight / before.weight))
  }
  assert.ok(largest.slice(0, 3).some((v) => v > 1e-6))
  assert.ok(largest.slice(6).some((v) => v > 1e-6))
  // Normalizing all updated weights adds the same constant to every log ratio.
  assert.ok(Math.max(...masses) - Math.min(...masses) <= 2 * model.bounds[9] + 1e-10)
  close(
    volume.patches.reduce((s, p) => s + p.weight, 0),
    1,
  )
})

test('map, model, volume and all five map pairs are bound to the scored bytes', () => {
  assert.equal(sha(direct), scores.mapsSha256)
  assert.equal(sha(asset('direct-model.json')), scores.modelSha256)
  assert.equal(sha(asset('direct-volume.json')), scores.volumeSha256)
  assert.equal(sha(discovery), study('discovery-score').mapsSha256)
  assert.equal(direct.length, 3 * width)
  assert.equal(discovery.length, 3 * width)
  assert.ok(!trained.equals(direct.subarray(2 * width)))
  for (const [, key, other] of pairs) {
    const s = scores[key]
    assert.equal(sha(Buffer.concat([trained, other])), s.mapSha256)
    assert.equal(sha(catalog), s.catalogSha256)
    assert.deepEqual(
      [s.cells, s.selected, s.bands, s.area],
      [n, Math.ceil(model.area * n), model.bands, model.area],
    )
    assert.equal(s.hits - s.historyHits, s.geometryOnly - s.historyOnly)
    const [low, high] = s.bootstrap.hitRateInterval
    assert.ok(low >= -1 && low <= high && high <= 1)
  }
})

test('the browser loads the exact five map pairs and reproduces every hit count and paired gain', async (t) => {
  t.mock.method(globalThis, 'fetch', async (path) => new Response(asset(path.split('/').pop())))
  const nodes = study('model').nodes
  prepare(nodes)
  const trial = await loadTrial(parseCatalog(catalog.toString(), nodes))
  assert.equal(trial.initialVolume.patches.length, model.components)
  for (const [i, seed] of trial.volume.patches.entries()) {
    assert.deepEqual(trial.initialVolume.patches[i], { ...seed, weight: trial.directVolume.patches[i].weight })
  }
  assert.ok(trial.events.every((e) => e.time >= '2024' && e.time < '2026' && e.mag >= 4.8))
  for (const [question, key, other] of pairs) {
    const { geometry: g, history: h, scores: s } = comparison(trial, question)
    assert.deepEqual(s, scores[key])
    assert.equal(trial.events.length, s.events)
    for (const [result, bytes] of [
      [g, trained],
      [h, other],
    ]) {
      assert.equal(result.probability.length, n)
      for (let i = 0; i < n; i++) assert.equal(result.probability[i], bytes.readFloatLE(i * 4))
    }
    let hits = 0,
      historyHits = 0,
      gained = 0,
      lost = 0,
      total = 0
    for (const e of trial.events) {
      const a = g.layer.outcomes.get(e),
        b = h.layer.outcomes.get(e)
      const i = g.layer.cells.index(e.lat, e.lon)
      assert.equal(a, g.rank[i] <= s.selected)
      assert.equal(b, h.rank[i] <= s.selected)
      if (a) hits++
      if (b) historyHits++
      if (a && !b) gained++
      if (b && !a) lost++
      total += Math.log(g.probability[i] / h.probability[i])
    }
    assert.deepEqual([hits, historyHits, gained, lost], [s.hits, s.historyHits, s.geometryOnly, s.historyOnly])
    close(total / trial.events.length, s.gain)
  }
})

test('validation ablation holds the learned weights fixed and reproduces the selected fit', () => {
  const v = study('direct-validation')
  assert.deepEqual([v.trainingThrough, v.validationThrough, v.steps], [2015, 2023, model.geometry.steps])
  const { trace } = model.geometry
  assert.deepEqual(
    v.checks.map((c) => c.samples),
    [model.samples, 8 * model.samples],
  )
  for (const { samples, initial, massOnly, fitted } of v.checks) {
    for (const row of [initial, massOnly, fitted]) {
      assert.equal(row.events, trace[0].validation.events)
      assert.equal(row.history, trace[0].validation.history)
      assert.ok(Number.isFinite(row.gain) && Number.isFinite(row.objective))
    }
    if (samples === model.samples) {
      assert.deepEqual(initial, trace[0].validation)
      assert.deepEqual(fitted, trace[v.steps].validation)
      assert.equal(fitted.hits - massOnly.hits, 86)
    }
  }
})
