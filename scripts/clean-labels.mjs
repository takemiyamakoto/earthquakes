// Training labels only. Use the identical target archive and tie order as
// response.prepare, with reported depth retained here solely for filtering.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { existsSync, readFileSync } from 'node:fs'
import { Cells } from '../src/outlook.ts'

const root = new URL('../.cache/footprint/', import.meta.url)
const file = new URL('geometry.csv', root)
const model = JSON.parse(readFileSync(new URL('../public/data/response-model.json', import.meta.url)))
export const labelsSha256 = model.trainingFiles['geometry.csv']
let catalog

function archive() {
  const source = existsSync(file) ? file : new URL('residual-run/.cache/footprint/geometry.csv', root)
  const bytes = readFileSync(source)
  assert.equal(createHash('sha256').update(bytes).digest('hex'), labelsSha256, 'Changed training targets')
  const [header, ...lines] = bytes.toString().trim().split(/\r?\n/)
  assert.equal(header, 'id,time,latitude,longitude,depth,mag')
  assert.equal(lines.length, 97910)
  const cells = new Cells(240)
  const ids = new Set()
  const rows = []
  for (const line of lines) {
    const [id, date, y, x, km, magnitude] = line.split(',')
    const time = Date.parse(date)
    assert(time >= Date.UTC(1990, 0) && time < Date.UTC(2024, 0))
    assert(id && !ids.has(id))
    ids.add(id)
    if (time < Date.UTC(2004, 0)) continue
    const lat = +y,
      lon = +x,
      depth = +km,
      mag = +magnitude
    assert(y && x && Math.abs(lat) <= 90 && Math.abs(lon) <= 180)
    assert(km && depth >= 0 && depth <= 700 && Number.isFinite(mag) && mag >= 4.8)
    rows.push({ time, id, lat, lon, mag, cell: cells.index(lat, lon), depth, ten: depth === 10 })
  }
  assert.equal(rows.length, 65251)
  return rows.sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
}

export function labels(year) {
  if (!Number.isInteger(year) || year < 2004 || year > 2022 || year % 2)
    throw new RangeError('Expected an even training year from 2004 to 2022')
  catalog ??= archive()
  const start = Date.UTC(year, 0),
    end = Date.UTC(year + 2, 0)
  const seen = new Set(),
    seenNonTen = new Set()
  let month
  const result = []
  for (const row of catalog) {
    if (row.time < start || row.time >= end) continue
    const now = new Date(row.time).toISOString().slice(0, 7)
    if (month !== now) {
      seen.clear()
      seenNonTen.clear()
      month = now
    }
    // Primary: first && !ten. Also retain the reverse filter order for
    // sensitivity, where a later event can replace a 10 km first report.
    const first = !seen.has(row.cell)
    const firstNonTen = !row.ten && !seenNonTen.has(row.cell)
    seen.add(row.cell)
    if (!row.ten) seenNonTen.add(row.cell)
    result.push({ ...row, first, firstNonTen })
  }
  assert.equal(result.length, model.targets[model.training.indexOf(year)])
  return result
}
