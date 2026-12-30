// Historical evidence around each cell center. Thin each magnitude band
// to its first valid report in an origin cell and calendar month before
// weighting. Reporting rates include pinned reports. Fitted support never does.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { historySha256 } from './clean-prior.mjs'
import { createHash } from 'node:crypto'
import { Cells } from '../src/outlook.ts'

export const folder = '.cache/footprint/decisions/'
const isPinned = (z) => [5, 10, 33, 35].includes(z) || (z >= 100 && z % 50 === 0)
export function support(year, cells, rows) {
  assert(Number.isInteger(year) && year >= 2004 && year <= 2024 && !(year % 2))
  const n = cells.n,
    raw = new Float64Array(16 * n),
    last = new Int32Array(2 * n)
  let prev = -Infinity
  for (const { time, lat, lon, depth, mag } of rows) {
    if (
      time < Date.UTC(year - 12, 0) ||
      time >= Date.UTC(year, 0) ||
      mag < 4 ||
      !Number.isFinite(depth) ||
      depth < 0 ||
      depth > 700
    )
      continue
    assert(time >= prev && Math.abs(lat) <= 90 && Math.abs(lon) <= 180)
    prev = time
    const small = Number(mag < 4.8),
      key = 2 * cells.index(lat, lon) + small
    const d = new Date(time),
      month = 12 * d.getUTCFullYear() + d.getUTCMonth()
    if (last[key] === month) continue
    last[key] = month
    const age = 12 * year - month - 0.5,
      w = 2 ** (-age / 72),
      recent = 2 ** (-age / 18),
      valid = !isPinned(depth)
    cells.near(lat, lon, 300, (i, _x, _y, r) => {
      const k = 16 * i,
        fine = Math.exp(-0.5 * (r / 36) ** 2),
        broad = Math.exp(-0.5 * (r / 100) ** 2)
      const x = w * fine,
        y = w * broad,
        t = recent * broad
      if (valid) {
        raw[k + small] += x
        raw[k + 2 + small] += y
        if (depth >= 45) raw[k + 4] += x
        if (depth >= 25) raw[k + 5] += y
        if (mag < 4.5) raw[k + 6] += y
        raw[k + 7] += t
      }
      raw[k + 8 + small] += x
      raw[k + 10 + small] += y
      raw[k + 12] += t
      if (depth !== 10) {
        raw[k + 13] += x
        raw[k + 14] += y
        raw[k + 15] += t
      }
    })
  }
  const out = new Float32Array(12 * n)
  for (let i = 0; i < n; i++) {
    const k = 16 * i,
      j = 12 * i
    const narrow = raw[k] + raw[k + 1],
      wide = raw[k + 2] + raw[k + 3]
    const full = raw[k + 10] + raw[k + 11],
      nearby = raw[k + 8] + raw[k + 9]
    const fraction = (raw[k + 14] + 2) / (full + 4)
    out[j] = Math.log1p(raw[k])
    out[j + 1] = Math.log1p(raw[k + 1])
    out[j + 2] = Math.log1p(raw[k + 2])
    out[j + 3] = Math.log1p(raw[k + 3])
    out[j + 4] = (raw[k + 4] + 0.5) / (narrow + 1)
    out[j + 5] = (raw[k + 5] + 1) / (wide + 2)
    out[j + 6] = (raw[k + 6] + 1) / (wide + 2)
    out[j + 7] = Math.log((raw[k + 7] + 1) / (0.32 * wide + 1))
    out[j + 8] = Math.log((raw[k + 13] + 2 * fraction) / (nearby + 2) / fraction)
    out[j + 9] = Math.log((raw[k + 15] + 3 * fraction) / (raw[k + 12] + 3) / fraction)
    out[j + 10] = Math.log((wide + 2) / (full + 4))
    out[j + 11] = Math.log((raw[k + 11] + 2) / (raw[k + 10] + 2))
  }
  return out
}
export function prehistory(year) {
  const path = '.cache/footprint/history.csv'
  const bytes = readFileSync(path)
  assert.equal(createHash('sha256').update(bytes).digest('hex'), historySha256)
  function* rows() {
    for (const line of bytes.toString('utf8').split(/\r?\n/).slice(1)) {
      if (line < String(year - 12)) continue
      if (line >= String(year)) break
      const [date, y, x, z, m] = line.split(',')
      yield { time: Date.parse(date), lat: +y, lon: +x, depth: z === '' ? null : +z, mag: +m }
    }
  }
  return support(year, new Cells(240), rows())
}
