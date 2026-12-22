import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { frame, months, parseCatalog, predict, prepare, route, xyz } from '../src/catalog.ts'
import { depth } from '../src/manifolds.ts'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url))
const close = (actual, expected, label) =>
  assert.ok(Math.abs(actual - expected) < 1e-8, `${label}: ${actual} != ${expected}`)

test('CSV parsing preserves quoted place names and UTC month endpoints', () => {
  const [first, last] = parseCatalog(
    [
      'id,time,latitude,longitude,depth,mag,place',
      'a,2015-01-01T00:00:00.000Z,1,-180,0,4.8,"Near ""Ōshima"", Japan"',
      'b,2025-12-31T23:59:59.999Z,2,180,650,5,Tonga',
      '',
    ].join('\n'),
    [],
  )
  assert.equal(first.place, 'Near "Ōshima", Japan')
  assert.equal(first.month, 0)
  assert.equal(last.place, 'Tonga')
  assert.equal(last.month, months - 1)
})

test('routing and tangent coordinates cross the date line', () => {
  const near = { center: [0, 179.5], children: [] }
  const nodes = [near, { center: [0, -170], children: [] }]
  prepare(nodes)
  const p = xyz(0, -179.5)
  assert.equal(route(p, nodes)[0], near)
  const { project, unproject } = frame(near)
  const [east, north] = project(p)
  close(east, (6371 * Math.PI) / 180, 'one degree east, km')
  close(north, 0, 'latitude unchanged')
  unproject(east, north).forEach((v, i) => close(v, p[i], 'round trip'))
})

test('plane evaluation rounds halves away from zero, truncates and clips like Rust', () => {
  const feature = { plane: { weights: [4, -2], bias: 101, divisor: 2 } }
  assert.equal(predict(feature, -1.5, 0.5), 4.5)
  assert.equal(predict(feature, -100, 0), 0)
  assert.equal(predict(feature, 4000, 0), 700)
})

const raw = read('data/catalog.csv')
const manifest = JSON.parse(read('data/catalog.meta.json'))
const model = JSON.parse(read('public/data/model.json'))

test('catalog bytes match both the manifest and the fitted model', () => {
  const digest = createHash('sha256').update(raw).digest('hex')
  assert.equal(digest, manifest.sha256, 'stale catalog manifest')
  assert.equal(digest, model.catalog, 'stale fit, run npm run fit')
})

// Rust chooses the upper median of training depths quantized to 0.1 km.
function median(train) {
  const values = train.map((e) => Math.round(e.depth * 10)).sort((a, b) => a - b)
  return values[Math.floor(values.length / 2)] / 10
}

test('browser routes and depth errors reproduce the Rust fit at every level', () => {
  const levels = prepare(model.nodes)
  const events = parseCatalog(raw.toString('utf8'), model.nodes)
  const training = (e) => e.time < model.test_start
  const train = events.filter(training)
  const held = events.filter((e) => !training(e))
  assert.equal(events.length, manifest.events)
  assert.equal(train.length, model.train)
  assert.equal(held.length, model.test)
  const global = median(train)
  close(
    held.reduce((s, e) => s + Math.abs(e.depth - global), 0) / held.length,
    model.global_mae,
    'global median MAE',
  )

  assert.equal(levels.length, model.levels.length)
  const members = new Map(levels.flat().map((node) => [node, []]))
  for (const event of events) {
    assert.ok(event.depth >= 0 && event.depth <= 700, event.id)
    assert.ok(event.month >= 0 && event.month < months, event.id)
    assert.equal(event.branch.length, levels.length, event.id)
    for (const node of event.branch) members.get(node).push(event)
  }
  for (const [i, nodes] of levels.entries()) {
    const level = model.levels[i]
    assert.equal(nodes.length, level.count)
    assert.equal(level.test.n, held.length)
    let total = 0,
      curve = 0,
      baseline = 0,
      eligible = 0,
      original = 0,
      curveRefit = 0,
      curveOriginal = 0,
      refit = 0
    for (const node of nodes) {
      const label = `level ${i}, node ${node.id}`
      const group = members.get(node)
      const before = group.filter(training)
      const after = group.filter((e) => !training(e))
      assert.equal(before.length, node.train, label)
      assert.equal(before.filter((e) => e.depth === 10).length, node.at_ten, label)
      assert.equal(after.length, node.test.n, label)
      const { pooled, sheets } = node.surface
      assert.ok(sheets.length === 1 || sheets.length === 2, label)
      assert.equal(
        sheets.reduce((sum, sheet) => sum + sheet.n, 0),
        before.length,
        label,
      )
      if (sheets.length === 1) assert.deepEqual(sheets[0].coef, pooled, label)
      for (const sheet of sheets) {
        assert.equal(sheet.coef.length, 6, label)
        assert.ok([...sheet.coef, ...sheet.center, ...sheet.spread].every(Number.isFinite), label)
        assert.ok(sheet.spread[0] >= sheet.spread[1] && sheet.spread[1] >= 0, label)
      }
      const { project } = frame(node)
      const centerDepth = median(before)
      assert.equal(!!node.without_ten, before.length - node.at_ten >= model.min_train)
      assert.equal(!!node.curve_without_ten, !!node.without_ten)
      const alt = { ...node, plane: node.without_ten }
      let planeError = 0,
        curveError = 0,
        medianError = 0
      for (const e of after) {
        const xy = project(e.point)
        const error = Math.abs(e.depth - predict(node, ...xy))
        planeError += error
        // The observed depth cannot select the best of two candidate sheets.
        const estimate = Math.max(0, Math.min(700, depth(pooled, ...xy)))
        curveError += Math.abs(e.depth - estimate)
        medianError += Math.abs(e.depth - centerDepth)
        // The sensitivity refit needs 40 training examples after excluding 10 km.
        if (alt.plane && e.depth !== 10) {
          eligible++
          curveOriginal += Math.abs(e.depth - estimate)
          curveRefit += Math.abs(
            e.depth - Math.max(0, Math.min(700, depth(node.curve_without_ten, ...xy))),
          )
          original += error
          refit += Math.abs(e.depth - predict(alt, ...xy))
        }
      }
      close(planeError / Math.max(after.length, 1), node.test.plane, label + ' plane MAE')
      close(curveError / Math.max(after.length, 1), node.test.curve, label + ' curve MAE')
      close(medianError / Math.max(after.length, 1), node.test.median, label + ' median MAE')
      total += planeError
      curve += curveError
      baseline += medianError
    }
    close(total / held.length, level.test.plane, 'pooled plane MAE')
    close(curve / held.length, level.test.curve, 'pooled curve MAE')
    close(baseline / held.length, level.test.median, 'pooled median MAE')
    assert.equal(eligible, level.sensitivity.n)
    close(curveOriginal / Math.max(eligible, 1), level.sensitivity.curve_original, 'matched curve MAE')
    close(curveRefit / Math.max(eligible, 1), level.sensitivity.curve_refit, 'refit curve MAE')
    close(refit / Math.max(eligible, 1), level.sensitivity.refit, 'sensitivity refit MAE')
    close(original / Math.max(eligible, 1), level.sensitivity.original, 'sensitivity subset MAE')
  }
})
