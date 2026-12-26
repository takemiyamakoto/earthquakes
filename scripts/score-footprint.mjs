// Run only after both spatial probability maps and the selected area are fixed.
//     node scripts/score-footprint.mjs
// This exploratory comparison conditions on how many earthquakes occurred.
// It scores where each fell, without estimating their timing or total count.
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { wrap } from '../src/catalog.ts'
import { Cells } from '../src/outlook.ts'

const digest = (bytes) => createHash('sha256').update(bytes).digest('hex')

/** Decode the stored float32 values as issued, with no refitting or rescaling. */
function distribution(view, offset, n, selected) {
  const p = Float64Array.from({ length: n }, (_, i) => view.getFloat32(4 * (offset + i), true))
  if (!p.every((v) => v > 0 && Number.isFinite(v)) || Math.abs(p.reduce((a, b) => a + b, 0) - 1) > 1e-6)
    throw new Error('Expected a positive normalized probability map')
  const order = Array.from(p.keys()).sort((a, b) => p[b] - p[a] || a - b)
  const mask = new Uint8Array(n)
  let mass = 0
  for (let j = 0; j < selected; j++) {
    mask[order[j]] = 1
    mass += p[order[j]]
  }
  return { p, mask, mass }
}

// Five degrees in each direction, by UTC calendar quarter. The longitude
// seam is at 180°, and the last latitude band includes the north pole.
export function blockIndex(lat, lon, month) {
  const i = Math.min(35, Math.floor((lat + 90) / 5))
  const j = Math.floor((wrap(lon) + 180) / 5)
  return (Math.floor(month / 3) * 36 + i) * 72 + j
}

function observations(csv, cells, geometry, history) {
  const [header, ...lines] = csv.toString().trimEnd().split(/\r?\n/)
  if (header !== 'id,time,latitude,longitude,depth,mag,place') throw new Error('Unexpected catalog format')
  const rows = []
  for (const line of lines) {
    // Check the year before reading any measurements. Only the canonical
    // 2015–2025 snapshot is opened, never the live feed or reserved files.
    const start = line.indexOf(',') + 1
    const year = Number(line.slice(start, start + 4))
    if (year !== 2024 && year !== 2025) continue
    const [time, a, b, d, m] = line.slice(start).split(',', 5)
    const lat = Number(a),
      lon = Number(b),
      depth = Number(d),
      mag = Number(m)
    if (
      !a ||
      !b ||
      !d ||
      !m ||
      !(Math.abs(lat) <= 90 && Math.abs(lon) <= 180 && depth >= 0 && depth <= 700 && Number.isFinite(mag)) ||
      new Date(time).toISOString() !== time
    )
      throw new Error('Invalid observation in the scoring window')
    if (mag < 4.8) continue
    const month = (year - 2024) * 12 + Number(time.slice(5, 7)) - 1
    const cell = cells.index(lat, lon)
    rows.push({
      time,
      year,
      month,
      depth,
      cell,
      block: blockIndex(lat, lon, month),
      hit: geometry.mask[cell],
      historyHit: history.mask[cell],
      gain: Math.log(geometry.p[cell] / history.p[cell]),
    })
  }
  if (!rows.length) throw new Error('No M4.8+ events in the scoring window')
  return rows.sort((a, b) => a.time.localeCompare(b.time))
}

function summary(rows, selected) {
  const used = new Set(),
    historyUsed = new Set()
  let hits = 0,
    historyHits = 0,
    geometryOnly = 0,
    historyOnly = 0,
    gain = 0
  for (const row of rows) {
    if (row.hit) used.add(row.cell)
    if (row.historyHit) historyUsed.add(row.cell)
    hits += row.hit
    historyHits += row.historyHit
    if (row.hit && !row.historyHit) geometryOnly++
    if (!row.hit && row.historyHit) historyOnly++
    gain += row.gain
  }
  return {
    events: rows.length,
    hits,
    misses: rows.length - hits,
    empty: selected - used.size,
    historyHits,
    historyEmpty: selected - historyUsed.size,
    geometryOnly,
    historyOnly,
    gain: rows.length ? gain / rows.length : null,
  }
}

/** Resample paired sums and counts over the entire space-time grid, including
 * empty blocks. Each draw is event-weighted, just like the reported score. */
function bootstrap(rows, pairedHits) {
  const draws = 2000,
    blocks = 36 * 72 * 8,
    seed = 2024
  const gains = new Float64Array(blocks),
    counts = new Uint32Array(blocks)
  const changes = new Float64Array(blocks)
  for (const { block, gain, hit, historyHit } of rows) {
    changes[block] += hit - historyHit
    gains[block] += gain
    counts[block]++
  }
  let state = seed
  const means = new Float64Array(draws),
    differences = new Float64Array(draws)
  for (let d = 0; d < draws;) {
    let sum = 0,
      delta = 0,
      n = 0
    for (let i = 0; i < blocks; i++) {
      state = (state * 16807) % 2147483647
      const j = Math.floor((state / 2147483647) * blocks)
      delta += changes[j]
      sum += gains[j]
      n += counts[j]
    }
    // A draw with no events has no conditional score.
    if (n) {
      differences[d] = delta / n
      means[d++] = sum / n
    }
  }
  means.sort()
  const interval = [0.025, 0.975].map((q) => means[Math.round(q * (draws - 1))])
  const result = { draws, seed, blocks, degrees: 5, months: 3, interval }
  if (pairedHits) {
    differences.sort()
    result.hitRateInterval = [0.025, 0.975].map((q) => differences[Math.round(q * (draws - 1))])
  }
  return result
}

export function scoreFootprint({ bands, area }, bytes, csv, pairedHits = false) {
  if (!Number.isInteger(bands) || bands < 1 || !(area > 0 && area <= 1)) throw new Error('Invalid grid or area')
  const cells = new Cells(bands)
  if (bytes.byteLength !== 8 * cells.n) throw new Error('Expected two float32 maps on the specified grid')
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength)
  const selected = Math.ceil(area * cells.n)
  const geometry = distribution(view, 0, cells.n, selected)
  const history = distribution(view, cells.n, cells.n, selected)
  const rows = observations(csv, cells, geometry, history)
  const seen = new Set()
  const first = rows.filter(({ cell, month }) => {
    const key = month * cells.n + cell
    if (seen.has(key)) return false
    seen.add(key)
    return true
  })
  return {
    bands,
    area,
    cells: cells.n,
    selected,
    mass: geometry.mass,
    historyMass: history.mass,
    ...summary(rows, selected),
    years: Object.fromEntries(
      [2024, 2025].map((year) => [
        year,
        summary(
          rows.filter((r) => r.year === year),
          selected,
        ),
      ]),
    ),
    firstPerMonth: summary(first, selected),
    withoutTen: summary(
      rows.filter((r) => r.depth !== 10),
      selected,
    ),
    bootstrap: bootstrap(rows, pairedHits),
    catalogSha256: digest(csv),
    mapSha256: digest(bytes),
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const at = (path) => new URL('../' + path, import.meta.url)
  const model = JSON.parse(readFileSync(at('public/data/footprint-model.json'), 'utf8'))
  const scores = scoreFootprint(
    model,
    readFileSync(at('public/data/footprint.bin')),
    readFileSync(at('data/catalog.csv')),
  )
  writeFileSync(at('public/data/footprint-score.json'), JSON.stringify(scores, null, 2) + '\n')
}
