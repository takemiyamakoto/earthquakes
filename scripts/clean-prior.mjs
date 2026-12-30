// Historical reporting and shape support, available before each issue.
// The pinned archive is chronological with the event ID breaking ties.
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'

const source = new URL('../.cache/footprint/history.csv', import.meta.url)
const model = JSON.parse(readFileSync(new URL('../public/data/novel-model.json', import.meta.url)))
export const historySha256 = model.trainingHistory
let history

function* observations(year) {
  if (!history) {
    const bytes = readFileSync(source)
    assert.equal(createHash('sha256').update(bytes).digest('hex'), historySha256, 'Changed reporting archive')
    history = bytes.toString().trim().split(/\r?\n/)
    assert.equal(history.shift(), 'time,latitude,longitude,depth,mag,id')
  }
  const start = String(year - 12),
    stop = String(year)
  for (const line of history) {
    if (line < start) continue
    if (line >= stop) break
    const [date, y, x, z, m] = line.split(',')
    yield { time: Date.parse(date), lat: +y, lon: +x, depth: z === '' ? null : +z, mag: +m }
  }
}

// Grid-dependent bandwidth is avoided. The source and receiver are both
// cell centers and Cells.near uses great-circle distances in kilometers.
function smooth(cells, raw) {
  const region = new Float64Array(raw.length),
    local = new Float64Array(raw.length)
  const regionalKm = 260,
    localKm = 82
  for (let i = 0; i < cells.n; i++) {
    const source = 8 * i
    if (!raw[source] && !raw[source + 4]) continue
    cells.near(cells.lat[i], cells.lon[i], 3 * regionalKm, (j, _x, _y, r) => {
      const a = Math.exp(-0.5 * (r / regionalKm) ** 2)
      const b = r <= 3 * localKm ? Math.exp(-0.5 * (r / localKm) ** 2) : 0
      for (let k = 0; k < 8; k++) {
        region[8 * j + k] += a * raw[source + k]
        local[8 * j + k] += b * raw[source + k]
      }
    })
  }
  return { region, local }
}

const pinned = (z) => z === 5 || z === 10 || z === 33 || z === 35 || (z >= 100 && z % 50 === 0)
const fraction = (x, i, strength, base) => (x[i + 1] + strength * base) / (x[i] + strength)
const ratio = (p, q) => Math.max(-2.5, Math.min(2.5, Math.log(p / q)))

// Rows must be in time then ID order. Only historical reporting labels
// distinguish exact 10 km from the other valid depths. The more stringent
// pinned-depth filter applies to the two geometry occupancy counts.
export function priorFromRows(year, cells, rows) {
  if (!Number.isInteger(year) || year < 2004 || year > 2024 || year % 2)
    throw new RangeError('Expected an even issue year from 2004 to 2024')
  const start = Date.UTC(year - 12, 0),
    end = Date.UTC(year, 0)
  const out = new Float32Array(10 * cells.n)
  // Each group stores long total, long non-10, short total and short non-10.
  const raw = new Float64Array(8 * cells.n),
    global = new Float64Array(8)
  const first = new Int32Array(2 * cells.n),
    geometry = new Int32Array(2 * cells.n)
  let prev = -Infinity
  for (const e of rows) {
    if (e.time < start || e.time >= end || e.mag < 4) continue
    assert(Number.isSafeInteger(e.time) && e.time >= prev, 'Expected chronological historical reports')
    prev = e.time
    if (!Number.isFinite(e.depth) || e.depth < 0 || e.depth > 700) continue
    assert(Number.isFinite(e.mag) && Math.abs(e.lat) <= 90 && Math.abs(e.lon) <= 180)
    const i = cells.index(e.lat, e.lon),
      group = Number(e.mag < 4.8)
    const d = new Date(e.time),
      m = 12 * d.getUTCFullYear() + d.getUTCMonth()
    const key = 2 * i + group
    // A non-pinned report later in a month can still inform the geometry.
    if (!pinned(e.depth) && geometry[key] !== m) {
      out[10 * i + 8 + group]++
      geometry[key] = m
    }
    if (first[key] === m) continue
    first[key] = m
    const age = year * 12 - m - 0.5
    for (const offset of [0, 2]) {
      const w = 2 ** (-age / (offset === 0 ? 72 : 12))
      const j = 4 * group + offset
      raw[8 * i + j] += w
      global[j] += w
      if (e.depth !== 10) {
        raw[8 * i + j + 1] += w
        global[j + 1] += w
      }
    }
  }
  const { region, local } = smooth(cells, raw)
  for (let i = 0; i < cells.n; i++) {
    for (const group of [0, 1]) {
      const k = 8 * i + 4 * group,
        j = 10 * i + 4 * group
      // Hierarchical shrinkage uses effective first reports as pseudo-counts.
      const world = fraction(global, 4 * group, 2, 0.5)
      const broad = fraction(region, k, 12, world)
      const near = fraction(local, k, 5, broad)
      const own = fraction(raw, k, 3, near)
      const recentBroad = fraction(region, k + 2, 8, broad)
      const recentNear = fraction(local, k + 2, 4, near)
      out[j] = ratio(broad, world)
      out[j + 1] = ratio(near, broad)
      out[j + 2] = ratio(own, near)
      out[j + 3] = 0.5 * (ratio(recentBroad, broad) + ratio(recentNear, near))
    }
  }
  return out
}

export function prior(year, cells) {
  return priorFromRows(year, cells, observations(year))
}
