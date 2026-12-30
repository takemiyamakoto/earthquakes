import assert from 'node:assert/strict'
import { test } from 'node:test'
import { gateMaps } from '../src/gate-maps.ts'
import { context } from '../src/gate-policy.ts'

const zero = (n) => Array(n).fill(0)
const base = () => ({ gate: zero(12), receive: zero(12), level: zero(24), tilt: 0 })
const prior = Float64Array.of(0.5, 0.25, 0.125, 0.125, 0)
const close = (x, y) => assert(Math.abs(x - y) < 1e-12, x + ' differs from ' + y)
function row(i, x) {
  assert.notEqual(i, 4)
  x.fill(0)
  if (i === 1) {
    x[0] = 1
    x[24] = 0.4
    x[30] = -0.1
  }
}
test('probabilities use the projected motion only where both learned gates open', () => {
  const b = base()
  b.level[0] = 0.6
  b.gate[0] = 0.5
  b.gate[6] = 1
  b.receive[context(0.5, 0, 0.2, -0.1)] = 0.25
  const maps = gateMaps(prior, row, b)
  for (const p of Object.values(maps)) {
    close(
      p.reduce((s, v) => s + v),
      1,
    )
    assert.equal(p[4], 0)
  }
  const local = (p) => Math.log(p[1] / p[0] / (prior[1] / prior[0]))
  close(local(maps.off), 0.6)
  close(local(maps.open), 0.9)
  close(local(maps.patchOnly), 0.7)
  close(local(maps.full), 0.625)
  close(local(maps.historical), 0.65)
  for (const k of ['gate', 'receive']) {
    const z = gateMaps(prior, row, { ...b, [k]: zero(12) })
    assert.deepEqual(z.full, z.off)
    assert.deepEqual(z.off, maps.off)
  }
})
test('normalization preserves local log contrasts with clipping and deterministic ties', () => {
  const b = base()
  b.level[0] = 10
  b.gate[0] = b.gate[6] = 1
  b.receive.fill(1)
  const maps = gateMaps(prior, row, b)
  close(Math.log((2 * maps.off[1]) / maps.off[0]), 3)
  assert.deepEqual(maps.full, maps.patchOnly)
  assert.deepEqual(maps.full, maps.open)
  assert.equal(maps.full[2], maps.full[3])
  assert.throws(() => gateMaps(new Float64Array(3), row, b), /cutoff/)
  assert.throws(() => gateMaps(prior, row, { ...b, interior: [0] }), /interior/)
})

test('boundary gates leave high confidence cells alone and taper near the cutoff', () => {
  const b = { ...base(), boundary: false }
  b.gate.fill(1)
  b.level[0] = 0.2
  b.receive.fill(1)
  const p = Float64Array.of(0.4, 0.3, 0.2, 0.1, 0)
  const x = (i, u) => {
    u.fill(0)
    u[0] = 1
    u[24] = 1
  }
  const local = (a, i) => Math.log(a[i] / a[3] / (p[i] / p[3]))
  const a = gateMaps(p, x, b)
  close(local(a.full, 0), 1)
  close(local(a.full, 1), 1)
  close(local(a.full, 2), (1 - Math.log(2)) / 0.55)
  close(local(a.off, 0), 0)
  const c = gateMaps(p, x, { ...b, boundary: true })
  close(local(c.off, 0), -0.2)
  close(local(c.full, 0), 0.8)
})
