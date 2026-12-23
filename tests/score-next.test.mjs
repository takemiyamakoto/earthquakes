import './css.mjs'
import assert from 'node:assert/strict'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import test from 'node:test'
const { contrasts, horizon, tally } = await import('../scripts/score_next.mjs')
const { random } = await import('../scripts/score_outlook.mjs')
const { Cells, Forecaster } = await import('../src/outlook.ts')
const close = (a, b, e = 1e-9) => assert(Math.abs(a - b) < e, `${a} is not ${b}`)
const sum = (v) => v.reduce((a, b) => a + b, 0)

test('sums add up to the difference in Poisson log score', () => {
  const next = random(1)
  const make = () => Float64Array.from({ length: 40 }, () => 0.01 + next())
  const rates = { new: make(), physics: make(), folded: make(), etas: make() }
  const struck = [3, 3, 17, 39]
  const out = contrasts.map(() => new Float64Array(4))
  tally(rates, struck, Int32Array.from({ length: 40 }, (_, i) => Math.floor(i / 10)), out)
  const score = (r) => sum(struck.map((i) => Math.log(r[i]))) - sum(r)
  contrasts.forEach(([a, b], k) => close(sum(out[k]), score(rates[a]) - score(rates[b])))
})

// A small Earth where the new forecast is a known multiple of the live one.
const bands = 60
const day0 = Date.parse('2027-01-01') / 864e5
const parameters = [Math.log(4), 0.2, 1.25, -5, -4, 2.3, 0.95, 0]
const surface = { columns: [0], mean: [0], deviation: [1], bias: 0, tilt: [0.1], creases: [] }
const model = {
  bands, minimum_magnitude: 5, memory_days: 3650, trained_through: '2026-12-22T00:00:00.000Z',
  features: ['triggered share', 'background', 'past month', 'past year', 'quiet time', 'largest recent', 'reach'],
  fixed: [1], ranges: [[0, 1]], horizons: [{ days: 7, parameters, surface }], sizes: [{ magnitude: 5, share: 1 }, { magnitude: 6, share: 0.1 }],
}
const events = [
  { time: day0 - 3, lat: 38, lon: 142, mag: 7 },
  { time: day0 + 1, lat: 38, lon: 142.5, mag: 5.4 },
  { time: day0 + 8.5, lat: -20, lon: -175, mag: 6.2 },
  { time: day0 + 9, lat: -20.5, lon: -175, mag: 5.1 },
  { time: day0 + 20.9, lat: 1, lon: 2, mag: 5 },
]
function world(times, work, about = {}) {
  const folder = mkdtempSync(join(tmpdir(), 'next-'))
  try {
    const maps = new Uint8Array(new Cells(bands).n)
    const starts = [0, 7, 14].map((k) => day0 + k)
    writeFileSync(folder + '/outlook-model.json', JSON.stringify(model))
    writeFileSync(folder + '/outlook-maps.bin', maps)
    const live = new Forecaster(structuredClone(model), maps)
    const parts = starts.flatMap((s) => {
      const { rate } = live.at(s, events, 7)
      return [Float32Array.from(rate, (v) => times * v), Float32Array.from(rate)]
    })
    writeFileSync(folder + '/7.bin', Buffer.concat(parts.map((p) => Buffer.from(p.buffer))))
    writeFileSync(folder + '/7.json', JSON.stringify({ days: 7, cells: maps.length, through: day0 - 10, starts, ...about }))
    return work(folder)
  } finally {
    rmSync(folder, { recursive: true })
  }
}
const score = (times, about, end = day0 + 21) => world(times, (folder) => horizon(7, { folder, live: folder, end, events, times: 100 }), about)

test('a forecast gains by the log of its ratio and pays for what it expects', () => {
  const same = score(1)
  assert.deepEqual([same.days, same.issues, same.events], [7, 3, 4])
  close(same.contrasts[0].gain, 0, 1e-6)
  close(same.expected.new, same.expected.folded, 1e-3)
  const more = score(1.2)
  // Four earthquakes gain ln 1.2 each, and a fifth more is expected everywhere.
  close(more.contrasts[0].gain, Math.log(1.2) - (0.2 * more.expected.folded) / 4, 1e-4)
  assert.deepEqual([more.contrasts[0].added, more.contrasts[0].reference, more.contrasts[0].n], ['new', 'folded', 4])
  // Of these only one reaches M6, against a tenth of all that is expected.
  const [large] = more.large.contrasts
  assert.equal(large.n, 1)
  close(large.gain, Math.log(1.2) - 0.02 * more.expected.folded, 1e-4)
})

test('forecasts that do not fit the window stop the scorer', () => {
  assert.throws(() => score(1, { through: day0 + 1 }), /does not fit/)
  assert.throws(() => score(1, { days: 1 }), /does not fit/)
  assert.throws(() => score(1, { cells: 5 }), /different cells/)
  assert.throws(() => score(1, {}, day0 + 20), /past the window/)
  assert.throws(() => score(1, { starts: [0, 7, 14, 21].map((k) => day0 + k) }, day0 + 28), /incomplete/)
})
