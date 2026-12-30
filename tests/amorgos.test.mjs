import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { parseCatalog } from '../src/catalog.ts'
import { Cells } from '../src/outlook.ts'

const read = (name) => readFileSync(new URL('../' + name, import.meta.url))
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
const study = JSON.parse(read('public/data/amorgos.json'))
const modelBytes = read('public/data/density-model.json')
const model = JSON.parse(modelBytes)
const grid = new Cells(model.bands)
const maps = read('public/data/density.bin')
const effects = read('public/data/density-effects.bin')
const catalog = read('data/catalog.csv')
const { cell, selected, terms } = study
const near = (v, w, tol = 1e-9) => assert(Math.abs(v - w) < tol, v + ' differs from ' + w)
const total = (rows, f) => rows.reduce((s, r) => s + f(r), 0)

test('Amorgós ranks and thresholds match the five original maps', () => {
  const lock = JSON.parse(read('public/data/density-lock.json'))
  assert.equal(study.sources.modelSha256, lock.modelSha256)
  assert.equal(study.sources.mapsSha256, lock.mapsSha256)
  assert.equal(sha(modelBytes), lock.modelSha256)
  assert.equal(sha(maps), lock.mapsSha256)
  assert.equal(sha(effects), study.sources.effectsSha256)
  assert.equal(sha(catalog), study.sources.catalogSha256)
  assert.equal(JSON.parse(read('data/footprint-history.meta.json')).sha256, study.sources.historySha256)
  assert.equal(cell, grid.index(study.lat, study.lon))
  assert.equal(selected, Math.ceil(model.area * grid.n))
  for (const [j, name] of model.order.entries()) {
    const p = Float32Array.from({ length: grid.n }, (_, i) => maps.readFloatLE(4 * (j * grid.n + i)))
    const row = study.maps[name]
    const rank = 1 + p.reduce((n, v, i) => n + Number(v > p[cell] || (v === p[cell] && i < cell)), 0)
    assert.equal(row.rank, rank)
    assert.equal(row.selected, rank <= selected)
    near(row.probability, p[cell], 1e-14)
    near(row.cutoff, p.sort()[grid.n - selected], 1e-14)
    near(row.ratio, row.probability / row.cutoff)
  }
})

test('shared depth support and the feature-level split reproduce the Rust contributions', () => {
  const { before, support, offsets } = study
  assert.deepEqual(
    [before.from, before.through, before.events, before.eligible, before.deep],
    [1973, 2023, 55, 38, 18],
  )
  assert.deepEqual([before.months, before.years, before.large], [49, 31, 2])
  assert(before.largeEvents.every((e) => e.time < '2024' && e.mag >= model.minimum))
  near(support.share, support.eligible / (support.all + 3))
  const eligibility = terms.find((t) => t.name === 'eligible share')
  assert.equal(eligibility.x, eligibility.y)
  assert.equal(eligibility.x, support.share)
  assert.equal(eligibility.inputs, 0)
  assert.equal(terms.length, 32)
  const [a, b, c] = [...model.shape, model.withoutSurface].map((s) => s.beta.flat())
  for (const [i, t] of terms.entries()) {
    assert.equal(t.name, model.features.slice(2).flat()[i])
    near(t.trained, a[i] * t.x)
    near(t.fixed, b[i] * t.y)
    near(t.depthOnly, i >= 16 && i < 27 ? c[i] * t.x : 0)
    near(t.delta, t.trained - t.fixed)
    near(t.delta, t.inputs + t.coefficients)
    near(t.inputs, ((t.x - t.y) * (a[i] + b[i])) / 2)
  }
  assert.equal(terms.toSorted((x, y) => x.delta - y.delta)[0].name, 'log thickness')
  for (const key of ['trained', 'fixed', 'depthOnly']) {
    const { raw, clipping, normalization } = offsets[key]
    near(
      raw,
      total(terms, (t) => t[key]),
    )
    near(
      raw + clipping + normalization,
      Math.log(study.maps[key].probability / study.maps.activity.probability),
    )
  }
  const groups = ['projection', 'shape', 'activity', 'depth'].map((g) =>
    total(terms, (t) => (t.group === g ? t.delta : 0)),
  )
  groups.push(
    offsets.trained.clipping -
      offsets.fixed.clipping +
      offsets.trained.normalization -
      offsets.fixed.normalization,
  )
  groups.forEach((value, i) => near(value, effects.readFloatLE(4 * (cell * 5 + i)), 3e-7))
})

test('the February concentration and global sensitivities use the same event catalog and rankings', () => {
  const events = parseCatalog(catalog.toString(), []).filter(
    (e) => e.time >= '2024' && e.time < '2026' && e.mag >= model.minimum,
  )
  const inCell = events
    .filter((e) => grid.index(e.lat, e.lon) === cell)
    .sort((a, b) => a.time.localeCompare(b.time))
  const r = study.replay
  assert.deepEqual(
    r.ids,
    inCell.map((e) => e.id),
  )
  assert.equal(r.first.id, 'us7000patf')
  assert.equal(r.last.id, 'us7000pyx9')
  assert.equal(r.february, inCell.filter((e) => e.time.startsWith('2025-02')).length)
  assert.equal(r.exactTen, inCell.filter((e) => e.depth === 10).length)
  assert.deepEqual([r.events, r.activeMonths, r.february, r.exactTen], [27, 2, 26, 23])
  near(r.februaryHours, (Date.parse(r.februaryLast.time) - Date.parse(r.first.time)) / 3600000, 1e-7)
  near(r.februaryDiameterKm, 30.4409, 1e-4)
  assert.equal(
    total(Object.values(r.daily), (v) => v),
    r.events,
  )
  const scores = JSON.parse(read('public/data/density-score.json'))
  near(study.intervals.fixed.interval[0], scores.againstConstantDepth.bootstrap.interval[0])
  const original = study.sensitivity.all
  for (const [key, n] of Object.entries({ all: 27, omit: 0, once: 1, perMonth: 2 })) {
    const result = study.sensitivity[key]
    assert.equal(result.events, events.length - inCell.length + n)
    for (const [name, v] of Object.entries(result.vs)) {
      const expected = original.vs[name]
      const lost = inCell.length - n
      assert.equal(
        v.hits,
        expected.hits - lost * (Number(study.maps.trained.selected) - Number(study.maps[name].selected)),
      )
      near(
        v.gain * result.events,
        expected.gain * events.length -
          lost * Math.log(study.maps.trained.probability / study.maps[name].probability),
        1e-7,
      )
    }
  }
  assert.deepEqual(
    ['all', 'omit', 'once', 'perMonth'].map((k) => study.sensitivity[k].vs.fixed.hits),
    [-29, -2, -3, -4],
  )
})
