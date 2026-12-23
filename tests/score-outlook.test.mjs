import './css.mjs'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
const { contrasts, fine, months, pool, random, reliability, resample, spans, tally, wide } = await import('../scripts/score_outlook.mjs')
const close = (a, b, e = 1e-9) => assert(Math.abs(a - b) < e, `${a} is not ${b}`)
const read = (path) => JSON.parse(readFileSync(new URL('../' + path, import.meta.url), 'utf8'))
const sum = (v) => v.reduce((a, b) => a + b, 0)

test('block sums add up to the difference in Poisson log score', () => {
  const next = random(1)
  const make = () => Float64Array.from({ length: 60 }, () => 0.01 + next())
  const rates = { etas: make(), folded: make(), flat: make() },
    steady = make()
  const struck = [3, 3, 17, 59]
  const out = contrasts.map(() => new Float64Array(6))
  tally(rates, steady, struck, (i) => Math.floor(i / 10), out)
  const score = (r) => sum(struck.map((i) => Math.log(r[i]))) - sum(r)
  close(sum(out[0]), score(rates.folded) - score(rates.etas))
  close(sum(out[1]), score(rates.folded) - score(rates.flat))
  close(sum(out[2]), score(rates.etas) - score(steady))
  // A block without earthquakes still pays for what the forecast expected there.
  const [i, j] = [20, 30]
  close(out[0][2], sum(rates.etas.slice(i, j)) - sum(rates.folded.slice(i, j)))
  // Contrasts without a second forecast stay empty.
  const none = contrasts.map(() => new Float64Array(6))
  tally({ etas: rates.etas, folded: rates.folded }, steady, struck, () => 0, none)
  assert.equal(sum(none[1]), 0)
})

test('sums join into larger areas and quarters without losing anything', () => {
  const next = random(2)
  const sums = Float64Array.from({ length: fine.n * months }, () => next() - 0.4)
  const blocks = pool(sums)
  assert.equal(blocks.length, 4 * wide.n)
  close(sum(blocks), sum(sums))
  // Tokyo's block in the second quarter holds its cells from April to June.
  const place = wide.index(35.7, 139.7)
  const inside = [...fine.lat.keys()].filter((i) => wide.index(fine.lat[i], fine.lon[i]) === place)
  assert(inside.length > 1)
  close(blocks[wide.n + place], sum([3, 4, 5].flatMap((month) => inside.map((i) => sums[month * fine.n + i]))))
  // Every block has some area, so none is empty by construction.
  assert.equal(new Set([...fine.lat.keys()].map((i) => wide.index(fine.lat[i], fine.lon[i]))).size, wide.n)
})

test('ranges are repeatable, widen when gains cluster and include the expected-count part', () => {
  const next = random(5)
  const [gains, counts] = [Array.from({ length: 400 }, () => next() - 0.3), new Array(400).fill(1)]
  const a = resample(gains, counts, 2000)
  assert.deepEqual(a, resample(gains, counts, 2000))
  assert(a.interval[0] < a.gain && a.gain < a.interval[1] && a.n === 400)
  const pool = (v) => Array.from({ length: 20 }, (_, k) => sum(v.slice(20 * k, 20 * k + 20)))
  const sorted = [...gains].sort((x, y) => x - y)
  const b = resample(pool(sorted), pool(counts), 2000)
  close(a.gain, b.gain)
  assert(b.interval[1] - b.interval[0] > 2 * (a.interval[1] - a.interval[0]))
  // Expecting too much in quiet blocks alone lowers the gain and its range.
  const c = resample([...gains, ...new Array(100).fill(-1)], [...counts, ...new Array(100).fill(0)], 2000)
  close(c.gain, a.gain - 100 / 400)
  assert(c.interval[1] < a.interval[1])
})

test('stated chances are binned with what came true', () => {
  const [low, high] = [{ expected: 0.05, usual: 0.05 }, { expected: 3, usual: 3 }]
  const bins = reliability([{ ...low, came: 0 }, { ...low, came: 1 }, { ...high, came: 1 }], 2)
  assert.deepEqual(bins.map((b) => [b.n, b.observed]), [[2, 0.5], [1, 1]])
  close(bins[1].forecast, 1 - Math.exp(-3))
})

test('the 2026 rehearsal reproduces the published replay', () => {
  const { about, years } = read('public/data/outlook-years.json')
  const replay = read('public/data/outlook-replay.json')
  assert.match(about, /not evidence/)
  assert.deepEqual(years.map((y) => y.year), Array.from({ length: 27 }, (_, k) => 2000 + k))
  const { horizons } = years.at(-1)
  assert.deepEqual(horizons.map((h) => h.days), spans)
  for (const [k, h] of horizons.entries()) {
    const old = replay.horizons[k]
    const gain = (added, reference) => h.contrasts.find((c) => c.added === added && c.reference === reference).gain
    assert.deepEqual([h.issues, h.events, h.bunch, h.large.recorded], [old.issues, old.events, old.bunch, old.large.recorded])
    close(gain('folded', 'etas'), old.gain_over_etas)
    close(gain('folded', 'etas') + gain('etas', 'steady'), old.gain_over_steady)
    close(h.expected, old.expected)
    close(h.expected_etas, old.expected_etas, 1e-8)
    h.reliability.forEach((b, i) => close(b.forecast, old.reliability[i].forecast) ?? close(b.observed, old.reliability[i].observed))
  }
  assert.deepEqual(horizons.map((h) => +h.contrasts[0].gain.toFixed(3)), [0.083, 0.064, 0.058])
})

test('the flat surface has no creases and saw the same data as the live model', () => {
  const [flat, live] = [read('research/outlook-flat-2027.json'), read('public/data/outlook-model.json')]
  assert.equal(flat.surface.creases.length, 0)
  assert.deepEqual([flat.trained_through, flat.events, flat.days], [live.trained_through, live.events, 1])
  assert.deepEqual(flat.surface.columns, live.horizons[0].surface.columns)
})
