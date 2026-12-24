import './css.mjs'
import assert from 'node:assert/strict'
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import test from 'node:test'
const { contrasts, horizon, tally } = await import('../scripts/score_soon.mjs')
const { random } = await import('../scripts/score_outlook.mjs')
const { Cells, Forecaster } = await import('../src/outlook.ts')
const close = (a, b, e = 1e-9) => assert(Math.abs(a - b) < e, `${a} is not ${b}`)
const sum = (v) => v.reduce((a, b) => a + b, 0)
const pair = (c, added, reference) => c.find((v) => v.added === added && v.reference === reference)

test('sums add up to the difference in Poisson log score', () => {
  const next = random(1)
  const make = () => Float64Array.from({ length: 40 }, () => 0.01 + next())
  const rates = { new: make(), physics: make(), earlier: make(), folded: make(), etas: make() }
  const struck = [3, 3, 17, 39]
  const out = contrasts.map(() => new Float64Array(4))
  tally(rates, struck, Int32Array.from({ length: 40 }, (_, i) => Math.floor(i / 10)), out)
  const score = (r) => sum(struck.map((i) => Math.log(r[i]))) - sum(r)
  contrasts.forEach(([a, b], k) => close(sum(out[k]), score(rates[a]) - score(rates[b])))
})

test('the primary contrast sets the new design against the earlier one', () => {
  assert.deepEqual(contrasts[0], ['new', 'earlier'])
  assert.equal(new Set(contrasts.map((c) => c.join())).size, contrasts.length)
})

// A small Earth where both designs are known multiples of the live forecast.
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
const weeks = [0, 7, 14].map((k) => day0 + k)
/** Write a live model, the new design at `times` the live rates with physics at
 * the live rates, and the earlier design at `old` times them. */
function world([times, old], work, [about, other] = [{}, {}]) {
  const folder = mkdtempSync(join(tmpdir(), 'soon-'))
  try {
    const maps = new Uint8Array(new Cells(bands).n)
    writeFileSync(folder + '/outlook-model.json', JSON.stringify(model))
    writeFileSync(folder + '/outlook-maps.bin', maps)
    const live = new Forecaster(structuredClone(model), maps)
    for (const [name, k, more] of [['new', times, about], ['earlier', old, other]]) {
      const starts = more.starts ?? weeks
      const parts = starts.flatMap((s) => {
        const { rate } = live.at(s, events, 7)
        return [Float32Array.from(rate, (v) => k * v), Float32Array.from(rate)]
      })
      mkdirSync(`${folder}/${name}`)
      writeFileSync(`${folder}/${name}/7.bin`, Buffer.concat(parts.map((p) => Buffer.from(p.buffer))))
      // `listed` names more issues than the file holds, as after a crash.
      const { listed = starts, ...rest } = more
      writeFileSync(`${folder}/${name}/7.json`, JSON.stringify({ days: 7, cells: maps.length, through: day0 - 10, ...rest, starts: listed }))
    }
    return work(folder)
  } finally {
    rmSync(folder, { recursive: true })
  }
}
const score = (ratios, more, end = day0 + 21) =>
  world(ratios, (folder) => horizon(7, { fresh: folder + '/new', earlier: folder + '/earlier', live: folder, end, events, times: 100 }), more)

test('a forecast gains by the log of its ratio and pays for what it expects', () => {
  const same = score([1, 1])
  assert.deepEqual([same.days, same.issues, same.events], [7, 3, 4])
  same.contrasts.filter((c) => c.reference !== 'etas').forEach((c) => close(c.gain, 0, 1e-6))
  close(same.expected.new, same.expected.folded, 1e-3)
  close(same.expected.earlier, same.expected.folded, 1e-3)
  const more = score([1.2, 0.9])
  const { folded } = more.expected
  // Four earthquakes gain the log of the ratio each, and the forecast pays for
  // the difference in what is expected everywhere.
  const gain = (a, b) => Math.log(a / b) - ((a - b) * folded) / 4
  close(pair(more.contrasts, 'new', 'earlier').gain, gain(1.2, 0.9), 1e-4)
  close(pair(more.contrasts, 'new', 'folded').gain, gain(1.2, 1), 1e-4)
  close(pair(more.contrasts, 'new', 'physics').gain, gain(1.2, 1), 1e-4)
  close(pair(more.contrasts, 'physics', 'earlier').gain, gain(1, 0.9), 1e-4)
  close(pair(more.contrasts, 'earlier', 'folded').gain, gain(0.9, 1), 1e-4)
  assert.equal(pair(more.contrasts, 'new', 'earlier').n, 4)
  close(more.expected.earlier, 0.9 * folded, 1e-3)
  // Of these only one reaches M6, against a tenth of all that is expected.
  const large = pair(more.large.contrasts, 'new', 'earlier')
  assert.equal(large.n, 1)
  close(large.gain, Math.log(1.2 / 0.9) - 0.1 * 0.3 * folded, 1e-4)
})

test('forecasts that do not fit the window or each other stop the scorer', () => {
  assert.throws(() => score([1, 1], [{ through: day0 + 1 }, {}]), /does not fit/)
  assert.throws(() => score([1, 1], [{}, { through: day0 + 1 }]), /does not fit/)
  assert.throws(() => score([1, 1], [{ days: 1 }, {}]), /does not fit/)
  assert.throws(() => score([1, 1], [{}, { cells: 5 }]), /different cells/)
  assert.throws(() => score([1, 1], [{}, { starts: weeks.slice(0, 2) }]), /different times/)
  assert.throws(() => score([1, 1], [{}, { starts: weeks.map((s) => s + 1) }]), /different times/)
  assert.throws(() => score([1, 1], [{}, {}], day0 + 20), /past the window/)
  const four = [...weeks, day0 + 21]
  assert.throws(() => score([1, 1], [{ listed: four }, { starts: four }], day0 + 28), /incomplete/)
})
