import assert from 'node:assert/strict'
import { existsSync } from 'node:fs'
import { test } from 'node:test'
import { errors, summarize, windowTotals } from '../scripts/warp-prior.mjs'

test('each issue contributes its filtered target count times every cell probability', () => {
  const days = [
    { t: 0, obs: [0, 2], p: Float64Array.of(0.25, 0.25, 0.5) },
    { t: 730, obs: [2], p: Float64Array.of(0, 0.75, 0.25) },
  ]
  assert.deepEqual(windowTotals(2016, 3, days), Float64Array.of(1, 0.5, 0, 1.25, 2, 1.25))
  assert.throws(() => windowTotals(2018, 3, days), /issue day/)
  assert.throws(() => windowTotals(2016, 3, days.toReversed()), /issue day/)
})

test('malformed probabilities and target cells are rejected before pooling', () => {
  const sum = (p, obs = [0]) => windowTotals(2018, 2, [{ t: 1, obs, p }])
  assert.throws(() => sum([0.5, 0.4]), /Unnormalized/)
  assert.throws(() => sum([0.5, NaN]), /probability/)
  assert.throws(() => sum([0.5, -0.1]), /probability/)
  assert.throws(() => sum([0.5, 0.5], [2]), /target cell/)
  assert.throws(() => sum([0, 1]), /target cell/)
  assert.throws(() => windowTotals(2024, 2, []))
})

test('12-year and four-year totals stop before the issue and shift by a full two-year window', () => {
  const windows = new Map()
  for (let j = 0; j <= 7; j++)
    windows.set(2004 + j * 2, Float64Array.of(j, j + 0.25, 10 - j, 9.75 - j))
  assert.deepEqual(summarize(2016, 2, windows), Float32Array.of(15, 16.5, 9, 9.5, 45, 43.5, 11, 10.5))
  assert.deepEqual(summarize(2018, 2, windows), Float32Array.of(21, 22.5, 11, 11.5, 39, 37.5, 9, 8.5))
  windows.delete(2012)
  assert.throws(() => summarize(2016, 2, windows), /Missing window starting 2012/)
  for (const y of [2014, 2017, '2018', 2026]) assert.throws(() => errors(y), RangeError)
})

const years = [2016, 2018, 2020, 2022, 2024]
const ready = years.every(y => existsSync('.cache/footprint/warp/errors-' + y + '.bin'))
test('cached priors conserve exposure and match earlier filtered target counts',
  { skip: !ready && 'requires node scripts/warp-prior.mjs' }, () => {
    const totals = {}
    for (const y of years) {
      const x = errors(y)
      assert(x instanceof Float32Array)
      assert.equal(x.length, 4 * 73336)
      const sum = totals[y] = [0, 0, 0, 0]
      for (let j = 0; j < x.length; j += 4) {
        assert(Number.isInteger(x[j]) && Number.isInteger(x[j + 2]))
        assert(x[j] >= x[j + 2] && x[j + 1] >= x[j + 3])
        for (let k = 0; k < 4; k++) sum[k] += x[j + k]
      }
      assert(Math.abs(sum[0] - sum[1]) < 0.001)
      assert(Math.abs(sum[2] - sum[3]) < 0.001)
    }
    assert.equal(totals[2016][0], 19650)
    assert.equal(totals[2020][2], 2653 + 2365)
    assert.equal(totals[2022][2], 2365 + 2357)
    assert.equal(totals[2024][2], 2357 + 2482)
  })
