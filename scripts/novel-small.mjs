// Only the earlier history table and eight raw, pinned ComCat quarters.
// Deliberately bypass the depth and magnitude filters in scripts/small.py.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { fields } from '../src/feed.ts'
import { small, smallStride } from '../src/novel-small.ts'

const path = (name) => new URL('../' + name, import.meta.url)
const read = (name) => readFileSync(path(name))
const json = (name) => JSON.parse(read(name))
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')

function records(text, year) {
  const [head, ...rows] = text.trim().split(/\r?\n/)
  const columns = fields(head)
  const [id, time, lat, lon, mag, type] = ['id', 'time', 'latitude', 'longitude', 'mag', 'type'].map((k) =>
    columns.indexOf(k),
  )
  assert([id, time, lat, lon, mag].every((i) => i >= 0))
  if (year) assert.equal(time, 0)
  if (year >= 2024) assert(type >= 0)
  const events = []
  for (const row of rows) {
    if (year && !row.startsWith(year + '-')) continue
    const v = fields(row)
    if (type >= 0 && v[type] !== 'earthquake') continue
    assert([id, time, lat, lon, mag].every((i) => v[i]?.length))
    const e = { id: v[id], time: Date.parse(v[time]), lat: +v[lat], lon: +v[lon], mag: +v[mag] }
    assert(Number.isSafeInteger(e.time) && Number.isFinite(e.mag))
    events.push(e)
  }
  return events
}

export function select(catalog, candidates) {
  const ids = new Set(catalog.map((e) => e.id))
  const times = new Set(catalog.map((e) => e.time))
  return candidates.filter((e) => {
    if (e.mag < 4 || e.mag >= 4.8 || ids.has(e.id) || times.has(e.time)) return false
    ids.add(e.id)
    return true
  }).sort((a, b) => a.time - b.time)
}

function pack(check) {
  const inputsSha256 = {}
  function source(name, expected, year) {
    const bytes = read(name)
    inputsSha256[name] = sha(bytes)
    assert.equal(inputsSha256[name], expected, name)
    return records(bytes.toString(), year)
  }
  const catalog = source('data/catalog.csv', json('data/catalog.meta.json').sha256)
  const earlier = json('data/footprint-history.meta.json')
  const candidates = source('.cache/footprint/history.csv', earlier.sha256, 2023)
  const ledger = json('data/sources.json').comcat_full
  for (const year of [2024, 2025]) {
    for (let q = 1; q <= 4; q++) {
      const file = 'm40_' + year + 'q' + q + '.csv'
      candidates.push(...source('.cache/sources/comcat_full/' + file, ledger.files[file].sha256, year))
    }
  }
  const events = select(catalog, candidates)
  const bytes = new ArrayBuffer(events.length * smallStride)
  const view = new DataView(bytes)
  const annual = {}
  for (const [j, e] of events.entries()) {
    const i = j * smallStride
    const year = new Date(e.time).getUTCFullYear()
    annual[year] = (annual[year] ?? 0) + 1
    view.setFloat64(i, e.time, true)
    view.setFloat32(i + 8, e.lat, true)
    view.setFloat32(i + 12, e.lon, true)
    view.setFloat32(i + 16, e.mag, true)
  }
  const decoded = small(bytes)
  const record = {
    source: ledger.citation,
    license: ledger.license,
    selection: '2023 prefix from the M4+ history table and 2024–25 from eight original ComCat quarters. Keep earthquakes with 4.0 ≤ M < 4.8, one row per ID. Exclude IDs and exact UTC timestamps in the M4.8+ catalog. No depth filter.',
    layout: 'Little endian, UTC milliseconds as Float64, then latitude, longitude and magnitude as Float32.',
    events: decoded.length,
    annual,
    first: new Date(decoded[0].time).toISOString(),
    last: new Date(decoded.at(-1).time).toISOString(),
    inputsSha256,
    sha256: sha(new Uint8Array(bytes)),
  }
  const binary = 'public/data/novel-small.bin'
  const metadata = 'public/data/novel-small.json'
  const body = JSON.stringify(record, null, 2) + '\n'
  if (check) {
    assert.equal(sha(read(binary)), record.sha256, binary)
    assert.equal(read(metadata).toString(), body, metadata)
  } else {
    writeFileSync(path(binary), new Uint8Array(bytes))
    writeFileSync(path(metadata), body)
  }
  console.log(annual, record.sha256)
}

if (import.meta.main) pack(process.argv[2] === '--check')
