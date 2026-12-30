import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { parseCatalog } from '../src/catalog.ts'
import { Cells } from '../src/outlook.ts'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const asset = (file) => read('public/data/' + file)
const study = (name) => JSON.parse(asset(name + '.json'))
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const close = (a, b, e = 1e-10) => assert.ok(Math.abs(a - b) < e, `${a} differs from ${b}`)
const model = study('trust-model')
const scores = study('trust-score')
const catalog = read('data/catalog.csv')
const maps = asset('trust.bin')
const factors = asset('trust-factors.bin')
const direct = asset('direct.bin')
const discovery = asset('discovery.bin')
const cells = new Cells(model.bands)
const n = cells.n
const width = n * 4
const selected = Math.ceil(n * model.area)
const forecast = maps.subarray(0, width)
const coefficients = maps.subarray(2 * width)
const others = {
  againstHistory: discovery.subarray(width, 2 * width),
  againstConstantDepth: maps.subarray(width, 2 * width),
  againstDirect: direct.subarray(0, width),
  againstDirectDepth: direct.subarray(width, 2 * width),
  againstPreviousDepth: discovery.subarray(2 * width),
  againstPrevious: discovery.subarray(0, width),
}

test('both gates use rolling two-year forecasts fitted only through the preceding year', () => {
  assert.deepEqual(
    [model.trainingFrom, model.trainingThrough, model.validationThrough, model.issue, model.through],
    [2002, 2015, 2023, 2024, 2025],
  )
  assert.deepEqual([model.bands, model.area, model.minimum], [240, 0.05, 4.8])
  const earlier = study('direct-model')
  const { windows } = study('discovery-model')
  assert.equal(earlier.trainingFrom + 2, model.trainingFrom)
  assert.equal(windows.at(-1).issue, model.issue)
  assert.equal(windows.at(-1).trainingTargets, 0)
  for (const branch of ['geometry', 'constantDepth']) {
    const { pairs, directSteps } = model[branch]
    assert.equal(directSteps, earlier[branch].steps)
    assert.equal(pairs.length, 11)
    for (const [i, { issue, fittedThrough, events }] of pairs.entries()) {
      assert.equal(issue, model.trainingFrom + 2 * i)
      assert.equal(fittedThrough, issue - 1)
      assert.ok(issue + 1 < model.issue && events > 0)
      assert.equal(events, windows.find((w) => w.issue === issue).trainingTargets)
    }
  }
})

test('each gate stops at the first peak in pooled 2016–23 validation gain plus hit-rate change', () => {
  for (const { gate, pairs, steps, trace, constants } of [model.geometry, model.constantDepth]) {
    assert.ok(Number.isFinite(gate.bias))
    assert.equal(gate.weights.length, model.features.length)
    assert.ok(gate.weights.every(Number.isFinite))
    const validation = pairs.filter((p) => p.issue > model.trainingThrough)
    assert.deepEqual(
      validation.map((p) => p.issue),
      [2016, 2018, 2020, 2022],
    )
    assert.deepEqual(
      trace.map((row) => row.step),
      Array.from({ length: 41 }, (_, i) => i),
    )
    const peak = Math.max(...trace.map((row) => row.validation.score))
    assert.equal(
      steps,
      trace.findIndex((row) => row.validation.score === peak),
    )
    for (const { windows, validation: pooled } of trace) {
      assert.deepEqual(
        windows.map((w) => w.events),
        validation.map((p) => p.events),
      )
      for (const [i, w] of windows.entries()) {
        assert.equal(w.history, model.geometry.trace[0].windows[i].history)
        assert.equal(w.direct, trace[0].windows[i].direct)
        close(w.score, w.gain + (w.hits - w.history) / w.events)
      }
      for (const key of ['events', 'hits', 'history', 'direct'])
        assert.equal(
          pooled[key],
          windows.reduce((sum, w) => sum + w[key], 0),
        )
      for (const key of ['gain', 'score'])
        close(pooled[key], windows.reduce((sum, w) => sum + w.events * w[key], 0) / pooled.events)
    }
    assert.deepEqual(
      constants.map((row) => row.trust),
      [0, 0.25, 0.5, 0.75, 1],
    )
    assert.equal(constants[0].validation.hits, trace[0].validation.history)
    assert.deepEqual(constants[2].validation, trace[0].validation)
    assert.equal(constants[4].validation.hits, trace[0].validation.direct)
  }
})

test('the scored model, factors, weights, catalog and all six map pairs match the published bytes', () => {
  assert.equal(maps.length, 3 * width)
  assert.equal(factors.length, 7 * width)
  assert.equal(sha(maps), scores.mapsSha256)
  assert.equal(sha(coefficients), scores.trustSha256)
  assert.equal(sha(factors), scores.factorsSha256)
  assert.equal(sha(asset('trust-model.json')), scores.modelSha256)
  assert.equal(sha(catalog), scores.catalogSha256)
  assert.equal(sha(direct), study('direct-score').mapsSha256)
  assert.equal(sha(discovery), study('discovery-score').mapsSha256)
  for (const [key, other] of Object.entries(others)) {
    const s = scores[key]
    assert.equal(sha(Buffer.concat([forecast, other])), s.mapSha256)
    assert.equal(s.catalogSha256, scores.catalogSha256)
    assert.deepEqual([s.cells, s.selected, s.bands, s.area], [n, selected, model.bands, model.area])
    assert.equal(s.hits - s.historyHits, s.geometryOnly - s.historyOnly)
    const { draws, blocks, months, degrees, seed, hitRateInterval } = s.bootstrap
    assert.deepEqual([draws, blocks, months, degrees, seed], [2000, 20736, 3, 5, 2024])
    const [low, high] = hitRateInterval
    assert.ok(low >= -1 && low <= high && high <= 1)
  }
})

test('the six logit terms recover each 3D weight and both normalized forecasts replay exactly', () => {
  assert.deepEqual(model.ends, [4, 8, 12, 16, 22, 26])
  assert.equal(model.features.length, model.ends.at(-1))
  assert.equal(model.groups.length, model.ends.length)
  for (let i = 0; i < n; i++) {
    let logit = model.geometry.gate.bias
    for (let j = 0; j < 6; j++) {
      const term = factors.readFloatLE(4 * (6 * i + j))
      assert.ok(Number.isFinite(term))
      logit += term
    }
    close(1 / (1 + Math.exp(-logit)), coefficients.readFloatLE(4 * i), 1e-6)
  }
  // Replay the rounded weights for both gates, including the separately trained 30 km control.
  for (const [base, weights, result] of [
    [others.againstDirect, coefficients, forecast],
    [others.againstDirectDepth, factors.subarray(6 * width), others.againstConstantDepth],
  ]) {
    const raw = new Float64Array(n)
    let total = 0
    for (let i = 0; i < n; i++) {
      const h = others.againstHistory.readFloatLE(4 * i)
      const d = base.readFloatLE(4 * i)
      const weight = weights.readFloatLE(4 * i)
      assert.ok(weight >= 0 && weight <= 1)
      raw[i] = h * (d / h) ** weight
      total += raw[i]
    }
    for (let i = 0; i < n; i++) {
      const p = result.readFloatLE(4 * i)
      assert.ok(p > 0 && Number.isFinite(p))
      assert.equal(p, Math.fround(raw[i] / total), `cell ${i}`)
    }
  }
})

function ranked(bytes) {
  const p = Array.from({ length: n }, (_, i) => bytes.readFloatLE(4 * i))
  const order = Array.from(p.keys()).sort((i, j) => p[j] - p[i] || i - j)
  return { p, top: new Set(order.slice(0, selected)) }
}

test('trust bands and the three 2025 Q3 Kamchatka blocks reproduce the paired catalog diagnostics', () => {
  const { bands, kamchatka, remaining } = scores.diagnostics
  const targets = parseCatalog(catalog.toString(), [])
    .filter((e) => e.mag >= 4.8 && e.time >= '2024' && e.time < '2026')
    .map(({ lat, lon, time }) => ({ lat, lon, time, i: cells.index(lat, lon) }))
  const weights = Array.from({ length: n }, (_, i) => coefficients.readFloatLE(4 * i))
  const left = ranked(forecast)
  const core = ['againstHistory', 'againstDirect', 'againstConstantDepth']
  const regional = [...core, 'againstDirectDepth', 'againstPreviousDepth']
  const right = Object.fromEntries(regional.map((key) => [key, ranked(others[key])]))

  function check(row, events, keys) {
    assert.equal(row.events, events.length)
    assert.equal(row.hits, events.filter(({ i }) => left.top.has(i)).length)
    close(row.meanTrust, events.reduce((sum, { i }) => sum + weights[i], 0) / events.length)
    for (const key of keys) {
      const { top, p } = right[key]
      const detail = row[key]
      assert.equal(detail.historyHits, events.filter(({ i }) => top.has(i)).length)
      assert.equal(detail.geometryOnly, events.filter(({ i }) => left.top.has(i) && !top.has(i)).length)
      assert.equal(detail.historyOnly, events.filter(({ i }) => top.has(i) && !left.top.has(i)).length)
      assert.equal(detail.difference, row.hits - detail.historyHits)
      const nats = events.reduce((sum, { i }) => sum + Math.log(left.p[i]) - Math.log(p[i]), 0)
      close(detail.nats, nats)
      close(detail.gain, nats / events.length)
    }
  }

  assert.equal(bands.length, 5)
  for (const [b, row] of bands.entries()) {
    assert.deepEqual([row.low, row.high], [b / 5, (b + 1) / 5])
    const contains = (w) => w >= row.low && (w < row.high || (b === 4 && w === 1))
    assert.equal(row.cells, weights.filter(contains).length)
    check(
      row,
      targets.filter(({ i }) => contains(weights[i])),
      core,
    )
  }

  assert.deepEqual([kamchatka.year, kamchatka.quarter], [2025, 3])
  assert.deepEqual(
    kamchatka.blocks.map(({ south, west }) => [south, west]),
    [
      [50, 155],
      [50, 160],
      [45, 155],
    ],
  )
  // Use recorded epicenters to assign events to the 5° blocks.
  const inside = new Set()
  for (const block of kamchatka.blocks) {
    const events = targets.filter(
      ({ time, lat, lon }) =>
        time >= '2025-07' &&
        time < '2025-10' &&
        lat >= block.south &&
        lat < block.south + 5 &&
        lon >= block.west &&
        lon < block.west + 5,
    )
    check(block, events, regional)
    for (const e of events) inside.add(e)
  }
  check(kamchatka, [...inside], regional)
  check(
    remaining,
    targets.filter((e) => !inside.has(e)),
    regional,
  )
  for (const key of regional) {
    const s = scores[key]
    assert.equal(s.events, targets.length)
    assert.equal(s.hits, kamchatka.hits + remaining.hits)
    for (const k of ['historyHits', 'geometryOnly', 'historyOnly'])
      assert.equal(s[k], kamchatka[key][k] + remaining[key][k])
    close(s.gain, (kamchatka[key].nats + remaining[key].nats) / s.events)
  }
})
