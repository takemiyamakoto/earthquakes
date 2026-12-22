import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { analyze, calendar, fit, generate, grid, pair, spatialTerms } from '../scripts/occurrence.mjs'
import { months, parseCatalog, prepare, rad, route } from '../src/catalog.ts'

const read = (path) => readFileSync(new URL('../' + path, import.meta.url), 'utf8')
const empty = () => ({ own: new Uint32Array(months), neighbors: new Uint32Array(months) })
const close = (a, b, eps = 1e-7) => assert.ok(Math.abs(a - b) < eps, a + ' != ' + b)

test('grid centers round trip at the poles and neighborhoods wrap across the date line', () => {
  const { cells, index } = grid()
  for (const [i, c] of cells.entries()) {
    const [x, y, z] = c.point
    assert.equal(index(Math.asin(z) / rad, Math.atan2(y, x) / rad), i)
  }
  assert.equal(index(90, -180), index(90, 180))
  assert.equal(index(-90, -180), 0)
  const series = calendar([
    { lat: 0, lon: -179.8, month: 0 },
    { lat: 0, lon: 179.8, month: 1 },
  ])
  const left = series[index(0, -179.8)]
  assert.equal(left.own[0], 1)
  assert.equal(left.neighbors[0], 0)
  assert.equal(left.neighbors[1], 1)
  assert.equal(series[index(0, 0)].neighbors[1], 0)
})

test('timing uses only prior counts, with day exposure for both months including leap years', () => {
  const jan2024 = 108
  const c = empty()
  c.field = { support: true, curvature: 0.001, distance: 100 }
  c.own[71] = 3
  c.neighbors[71] = 7
  c.own[72] = 100
  c.own[jan2024 - 1] = 1
  const terms = spatialTerms(c, 'both')
  assert.deepEqual(terms, [Math.log1p(3), Math.log1p(7), 1, Math.log1p(1), Math.exp(-1)])
  const sample = pair(c, jan2024, terms)
  close(sample[0].offset - sample[1].offset, Math.log(31 / 29))
  close(sample[0].x[0], Math.log(2))
  assert.ok(sample[1].x.every((v) => v === 0))
  c.own.fill(20, jan2024)
  c.neighbors.fill(100, jan2024)
  assert.deepEqual(spatialTerms(c, 'both'), terms)
  assert.deepEqual(
    pair(c, jan2024, terms).map((r) => r.x),
    sample.map((r) => r.x),
  )
  assert.equal(pair(c, jan2024 + 2, terms)[0].x[0], Math.log1p(20))
})

test('penalized logistic fit solves its score equation and retains empty alternatives', () => {
  const [b] = fit([
    [
      { x: [1], n: 10, offset: 0 },
      { x: [0], n: 0, offset: 0 },
    ],
  ])
  close(b, 10 / (1 + Math.exp(b)), 1e-6)
})

test('synthetic spatial and timing effects separate from calibration and occupancy weights', () => {
  // Identical training histories. In calibration and test, there are more
  // events in the first month near the crossing, with both cells always active.
  const cells = [
    { ...empty(), point: 0 },
    { ...empty(), point: 1 },
  ]
  for (const c of cells) c.own.fill(2)
  for (let m = 72; m < months; m += 2) {
    cells[0].own[m] = 8
    cells[1].own[m] = 1
  }
  const field = (i) => ({ support: true, curvature: 0, distance: i ? Infinity : 0 })
  const counts = Array.from({ length: 24 }, (_, i) => (i % 2 === 0 ? 9 : 4))
  const report = analyze(cells, counts, 48, field)
  for (const key of ['spatial', 'temporal']) {
    close(report[key].curvature.gain, 0)
    assert.ok(report[key].crossing.gain > 0)
    assert.ok(report[key].both.occupied_gain < 0)
  }
  close(report.spatial.baseline, -Math.log(2))
  assert.equal(report.near_events, 120)
  cells[1].own[108] += 100
  counts[0] += 100
  const changed = analyze(cells, counts, 48, field)
  assert.deepEqual(changed.coefficients, report.coefficients)
  assert.ok(changed.spatial.both.gain < report.spatial.both.gain)
})

test('both geometry snapshots have only pre-2021 membership and no scoring rows', () => {
  const early = JSON.parse(read('public/data/early.json'))
  const events = parseCatalog(read('data/catalog.csv'), []).filter((e) => e.time < '2021-01-01')
  assert.equal(early.test_start, '2021-01-01')
  for (const [nodes, rows] of [
    [early.nodes, events],
    [early.nodes_no_ten, events.filter((e) => e.depth !== 10)],
  ]) {
    const levels = prepare(nodes)
    const members = new Map(levels.flat().map((f) => [f, 0]))
    for (const event of rows) {
      for (const f of route(event.point, nodes)) members.set(f, members.get(f) + 1)
    }
    for (const level of levels) {
      assert.equal(
        level.reduce((n, f) => n + f.train, 0),
        rows.length,
      )
      for (const f of level) {
        assert.equal(f.test.n, 0)
        assert.equal(f.train, members.get(f))
        assert.equal(
          f.surface.sheets.reduce((n, s) => n + s.n, 0),
          f.train,
        )
      }
      if (nodes === early.nodes_no_ten) assert.ok(level.every((f) => f.at_ten === 0))
    }
  }
})

test('rebuilding the occurrence study reproduces both exported experiments', () => {
  const out = generate()
  const stored = JSON.parse(read('public/data/occurrence.json'))
  // Different JS engines may round the last few digits differently.
  function compare(a, b) {
    if (typeof a === 'number') return close(a, b, 1e-6)
    if (typeof a !== 'object') return assert.equal(a, b)
    assert.deepEqual(Object.keys(a), Object.keys(b))
    for (const [key, value] of Object.entries(a)) compare(value, b[key])
  }
  compare(out, stored)
  assert.equal(out.events, out.yearly[0].events + out.yearly[1].events)
  assert.equal(
    out.occupied,
    out.monthly.reduce((n, m) => n + m.cells, 0),
  )
  const early = JSON.parse(read('public/data/early.json'))
  for (const run of [out, out.sensitivity]) {
    const nodes = run === out ? early.nodes : early.nodes_no_ten
    prepare(nodes)
    const test = parseCatalog(read('data/catalog.csv'), nodes).filter((e) => e.month >= 108)
    assert.equal(
      run.groups.reduce((n, g) => n + g.n, 0),
      out.events,
    )
    for (const g of run.groups) {
      const local = test.filter((e) => e.branch[2].id === g.group)
      assert.equal(g.n, local.length)
      assert.equal(g.last_six, local.filter((e) => e.month >= 126).length)
    }
    for (const key of ['spatial', 'temporal']) {
      close(run.groups.reduce((s, g) => s + g[key], 0) / out.events, run[key].both.gain)
      for (const v of ['both', 'curvature', 'crossing']) {
        const result = run[key][v]
        close(
          result.gain,
          result.monthly.reduce((s, g, i) => s + g * out.monthly[i].events, 0) / out.events,
        )
      }
    }
  }
})
