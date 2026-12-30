// Metadata from the same pinned ComCat slices as footprint_history.py.
// Build each January prefix before reading the following year's rows.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { fields } from '../src/feed.ts'
import { Cells } from '../src/outlook.ts'

const dir = '.cache/footprint/conditional/'
const manifest = 'data/footprint-history.meta.json'
const hash = (bytes) => createHash('sha256').update(bytes).digest('hex')
const numeric = ['nst', 'gap', 'dmin', 'rms', 'depthError', 'horizontalError', 'magNst']
export const columns = [...numeric, 'hasDepthError', 'smallLow', 'smallShare', 'largeNonTen', 'smallNonTen']
const width = columns.length
const nonnegative = (s) => (s !== '' && Number.isFinite(+s) && +s >= 0 ? +s : undefined)

// Honor ComCat's inclusive endpoints and the dedicated 2023 Q4 file.
// Never fall back to a larger archive containing the following year.
function* readYear(meta, year) {
  assert(Number.isInteger(year) && year >= 1992 && year < 2024)
  const used = new Set()
  for (let q = 1; q <= 4; q++) {
    const name = 'm40_' + year + 'q' + q + '.csv'
    let path = '.cache/footprint/raw/' + name
    if (!existsSync(path) && name !== 'm40_2023q4.csv')
      path = '.cache/sources/' + (year < 2015 ? 'comcat_small/' : 'comcat_full/') + name
    const bytes = readFileSync(path)
    assert.equal(hash(bytes), meta.files[name].sha256, path)
    const rows = bytes.toString().trimEnd().split(/\r?\n/)
    const header = fields(rows.shift())
    const indices = ['time', 'id', 'type', 'latitude', 'longitude', 'mag', 'depth', ...numeric].map((k) =>
      header.indexOf(k),
    )
    assert(indices.every((i) => i >= 0))
    const start = Date.UTC(year, 3 * (q - 1)),
      end = Date.UTC(year, 3 * q)
    for (const line of rows) {
      const values = fields(line)
      assert.equal(values.length, header.length)
      const [time, id, type, lat, lon, mag, depth, ...quality] = indices.map((i) => values[i])
      const t = Date.parse(time)
      if (t === end) continue
      assert(
        t >= start && t < end && id && type === 'earthquake' && Math.abs(+lat) <= 90 && Math.abs(+lon) <= 180,
      )
      if (+mag < 4 || used.has(id)) continue
      assert(Number.isFinite(+mag))
      used.add(id)
      yield {
        time,
        id,
        lat: +lat,
        lon: +lon,
        mag: +mag,
        depth: nonnegative(depth),
        quality: quality.map(nonnegative),
      }
    }
  }
  assert.equal(used.size, meta.annual_counts[year])
}

function stats() {
  let n = 0,
    sum = 0,
    sq = 0
  return {
    add(v) {
      if (v === undefined) return
      n++
      sum += v
      sq += v * v
    },
    score(v, coverage) {
      // Sparse fields can describe just a single reporting agency in old
      // snapshots. Leave such strata neutral rather than extrapolating.
      if (v === undefined || (coverage && (n < 20 || n < 0.1 * coverage))) return 0
      const mean = sum / n
      const sd = Math.max(coverage ? 0.05 : 0.25, Math.sqrt(Math.max(0, sq / n - mean * mean)))
      return Math.max(-3, Math.min(3, (v - mean) / sd))
    },
  }
}

// First per cell, UTC month and magnitude band, including reports at 10 km.
// Standardize inside a single historical year so future metadata availability
// cannot affect an earlier map. Depth is never part of location routing.
export function annual(cells, year, rows) {
  assert(Number.isInteger(year) && year >= 1992 && year < 2024)
  const first = new Map()
  for (const e of rows) {
    if (e.time.slice(0, 4) !== String(year) || e.mag < 4) continue
    const cell = cells.index(e.lat, e.lon),
      month = +e.time.slice(5, 7)
    const key = 24 * cell + 2 * (month - 1) + Number(e.mag < 4.8)
    const prev = first.get(key)
    if (!prev || e.time < prev.e.time || (e.time === prev.e.time && e.id < prev.e.id))
      first.set(key, { cell, month, e })
  }
  const groups = Array.from({ length: 5 }, () => ({ n: 0, features: Array.from({ length: 8 }, stats) }))
  const fractions = Array.from({ length: 4 }, stats)
  const selected = []
  for (const { cell, month, e } of first.values()) {
    const large = e.mag >= 4.8,
      depth = e.depth
    const valid = Number.isFinite(depth) && depth >= 0 && depth <= 700
    const group = groups[e.mag < 4.4 ? 0 : !large ? 1 : e.mag < 5.2 ? 2 : e.mag < 5.6 ? 3 : 4]
    const x = numeric.map((_, k) => {
      const v = e.quality[k]
      if (!Number.isFinite(v) || v < 0) return undefined
      return k === 1 ? v / 180 : Math.log1p(v)
    })
    x.push(
      Number(x[4] !== undefined),
      large ? undefined : Number(e.mag < 4.4),
      Number(!large),
      large && valid ? Number(depth !== 10) : undefined,
      !large && valid ? Number(depth !== 10) : undefined,
    )
    group.n++
    group.features.forEach((v, k) => v.add(x[k]))
    fractions.forEach((v, k) => v.add(x[k + 8]))
    selected.push({ cell, month, group, x })
  }
  const result = new Map()
  for (const { cell, month, group, x } of selected) {
    let a = result.get(cell)
    if (!a) result.set(cell, (a = new Float64Array(2 * width)))
    const w = 2 ** (-(12.5 - month) / 36)
    for (let k = 0; k < width; k++) {
      if (x[k] === undefined) continue
      const score =
        k < 8 ? group.features[k].score(x[k], k === 7 ? 0 : group.n) : fractions[k - 8].score(x[k], 0)
      a[k] += w * score
      a[width + k] += w
    }
  }
  return result
}

export function quality(cells, year, past) {
  assert(Number.isInteger(year) && year >= 2004 && year <= 2024 && year % 2 === 0)
  const pooled = new Map()
  for (let y = year - 12; y < year; y++) {
    const w = 2 ** (-(year - y - 1) / 3)
    for (const [i, values] of past.get(y)) {
      let a = pooled.get(i)
      if (!a) pooled.set(i, (a = new Float64Array(2 * width)))
      for (let k = 0; k < a.length; k++) a[k] += w * values[k]
    }
  }
  // Great-circle distances in kilometers. Give the exact cell an extra
  // unit of weight, then shrink toward four neutral observations.
  const sums = new Float64Array(cells.n * 2 * width)
  for (const [i, values] of pooled) {
    cells.near(cells.lat[i], cells.lon[i], 300, (j, _x, _y, km) => {
      const w = i === j ? 2 : Math.exp(-0.5 * (km / 100) ** 2)
      for (let k = 0; k < values.length; k++) sums[2 * width * j + k] += w * values[k]
    })
  }
  const out = new Float32Array(cells.n * width)
  for (let i = 0; i < cells.n; i++)
    for (let k = 0; k < width; k++) {
      const j = 2 * width * i + k
      out[width * i + k] = sums[j] / (4 + sums[j + width])
    }
  assert(out.every(Number.isFinite))
  return out
}

if (import.meta.main) {
  const meta = JSON.parse(readFileSync(manifest))
  assert.equal(meta.period_utc[1], '2023-12-31T23:59:59.999Z')
  const cells = new Cells(240),
    past = new Map()
  assert.equal(cells.n, 73336)
  if (process.argv[2] !== '--check') mkdirSync(dir, { recursive: true })
  for (let year = 1992; year < 2024; year++) {
    past.set(year, annual(cells, year, readYear(meta, year)))
    const y = year + 1
    if (y < 2004 || y % 2) continue
    const out = quality(cells, y, past),
      bytes = Buffer.from(out.buffer)
    const file = dir + 'quality-' + y + '.bin'
    if (process.argv[2] === '--check') assert.equal(hash(readFileSync(file)), hash(bytes), file)
    else writeFileSync(file, bytes)
    console.log(y, bytes.length, hash(bytes), process.uptime().toFixed(2) + 's')
    past.delete(y - 12)
    past.delete(y - 11)
  }
}
