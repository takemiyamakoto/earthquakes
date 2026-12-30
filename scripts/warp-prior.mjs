// Historical residual inputs for the warp experiment. Each two-year
// window contributes its earlier fixed forecast and filtered target IDs.
// Store the counts separately so the learner can choose its shrinkage.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { day } from '../src/feed.ts'
import { Cells } from '../src/outlook.ts'

const folder = '.cache/footprint/warp/'
const n = new Cells(240).n
const file = year => folder + 'errors-' + year + '.bin'
function checkYear(year) {
  if (!Number.isInteger(year) || year < 2016 || year > 2024 || year % 2)
    throw new RangeError('Expected an even issue year from 2016 through 2024')
}

export function windowTotals(year, size, daysUsed) {
  assert(Number.isInteger(year) && !(year % 2) && year >= 2004 && year <= 2022)
  const days = (Date.UTC(year + 2, 0) - Date.UTC(year, 0)) / day
  const out = new Float64Array(2 * size)
  let previous = -1
  for (const { t, obs, p } of daysUsed) {
    assert(Number.isInteger(t) && t > previous && t < days, 'Invalid issue day')
    previous = t
    assert.equal(p.length, size)
    for (const i of obs) {
      assert(Number.isInteger(i) && i >= 0 && i < size && p[i] > 0, 'Invalid target cell')
      out[2 * i]++
    }
    let mass = 0
    for (let i = 0; i < size; i++) {
      const q = p[i]
      if (!(q >= 0 && q <= 1)) throw Error('Invalid cell probability')
      mass += q
      out[2 * i + 1] += obs.length * q
    }
    assert(Math.abs(mass - 1) < 1e-9, 'Unnormalized issue map')
  }
  return out
}

// Cell-major columns are 12-year observed and expected, then the same
// pair for the last four years. Both periods exclude the issue year.
export function summarize(year, size, windows) {
  checkYear(year)
  const out = new Float64Array(4 * size)
  for (let start = year - 12; start < year; start += 2) {
    const pair = windows.get(start)
    assert.equal(pair?.length, 2 * size, 'Missing window starting ' + start)
    for (let i = 0; i < size; i++) {
      out[4 * i] += pair[2 * i]
      out[4 * i + 1] += pair[2 * i + 1]
      if (start >= year - 4) {
        out[4 * i + 2] += pair[2 * i]
        out[4 * i + 3] += pair[2 * i + 1]
      }
    }
  }
  return Float32Array.from(out)
}

export function errors(year) {
  checkYear(year)
  const bytes = readFileSync(file(year))
  assert.equal(bytes.length, 4 * n * Float32Array.BYTES_PER_ELEMENT, 'Invalid error table size')
  const out = new Float32Array(Uint8Array.from(bytes).buffer)
  assert(out.every(v => Number.isFinite(v) && v >= 0), 'Invalid historical counts')
  return out
}

if (import.meta.main) {
  // Loading the prepared catalogs is required only for regeneration.
  const { cached } = await import('./clean-prefix.mjs')
  const check = process.argv.includes('--check')
  if (!check) mkdirSync(folder, { recursive: true })
  const windows = new Map()
  for (let start = 2004; start <= 2022; start += 2) {
    windows.set(start, windowTotals(start, n, cached(start, 'early').daysUsed))
    const year = start + 2
    if (year < 2016) continue
    const bytes = Buffer.from(summarize(year, n, windows).buffer)
    if (check) assert(bytes.equals(readFileSync(file(year))), 'Changed prior ' + year)
    else writeFileSync(file(year), bytes)
    console.log(file(year), bytes.length, createHash('sha256').update(bytes).digest('hex'))
  }
}
