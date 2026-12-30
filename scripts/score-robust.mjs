// Freeze the maps, training sources and scoring rules before reading any outcomes.
//     node scripts/score-robust.mjs --freeze
//     node scripts/score-robust.mjs
import { createHash } from 'node:crypto'
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { isDeepStrictEqual } from 'node:util'
import { R, dot, wrap, xyz } from '../src/catalog.ts'
import { Cells } from '../src/outlook.ts'
import { scoreFootprint } from './score-footprint.mjs'

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex')
// Keep each quick score on one line alongside the other maps for that sample.
const json = (value) => JSON.stringify(value, null, 2)
  .replace(/\{\n\s+"hits": \[[^{}]*\}/g, (row) => JSON.stringify(JSON.parse(row))) + '\n'
const areas = [0.02, 0.04, 0.05, 0.06, 0.1]
const primary = areas.indexOf(0.05)
const shuffles = Array.from({ length: 9 }, (_, i) => 'shuffle' + (i + 1))
const order = ['real', 'history', 'fixed', ...shuffles]
const bands = 240

function manifest(root, model, maps) {
  const read = (file) => readFileSync(join(root, file))
  function rust(crate) {
    const dir = 'research/' + crate + '/src/'
    const files = readdirSync(join(root, dir), { recursive: true })
      .filter((file) => file.endsWith('.rs'))
      .sort()
    if (!files.length) throw new Error('Missing training sources in ' + dir)
    return files.map((file) => dir + file)
  }
  const files = [
    ...rust('robust'),
    'research/robust/Cargo.toml',
    'research/robust/Cargo.lock',
    ...rust('patches'),
    ...['geo', 'data', 'grid'].map((name) => 'research/atlas/src/' + name + '.rs'),
    ...['main', 'discovery', 'direct', 'layers'].map((name) => 'research/footprint/src/' + name + '.rs'),
    'research/outlook/src/fold.rs',
    'scripts/setup-makoto.sh',
    'scripts/score-robust.mjs',
    'scripts/score-footprint.mjs',
    'src/outlook.ts',
    'src/catalog.ts',
  ]
  return {
    modelSha256: sha(model),
    mapsSha256: sha(maps),
    designSha256: sha(read('research/robust/design.json')),
    sourceSha256: Object.fromEntries(files.map((file) => [file, sha(read(file))])),
  }
}

function decode(bytes, name) {
  const p = Float64Array.from({ length: bytes.length / 4 }, (_, i) => bytes.readFloatLE(4 * i))
  if (!p.every((v) => v > 0 && Number.isFinite(v)) || Math.abs(p.reduce((a, b) => a + b, 0) - 1) > 1e-6)
    throw new Error('Expected a positive normalized map for ' + name)
  return { bytes, p }
}

// The earlier activity-only map is an extra benchmark, outside the matched pair.
function previousActivity(root, width) {
  const read = (file) => readFileSync(join(root, 'research/footprint/network', file))
  const lock = JSON.parse(read('network-lock.json'))
  const model = read('network-model.json')
  const maps = read('network.bin')
  const settings = JSON.parse(model)
  if (
    sha(model) !== lock.modelSha256 ||
    sha(maps) !== lock.mapsSha256 ||
    settings.bands !== bands ||
    !isDeepStrictEqual(settings.order, ['trained', 'fixed', 'local', 'activity', 'incremental', 'history']) ||
    maps.length !== width * settings.order.length
  )
    throw new Error('Unmatched earlier activity forecast')
  return decode(maps.subarray(3 * width, 4 * width), 'activity')
}

export function evaluationRows(catalog, grid) {
  const [header, ...lines] = catalog.toString().trimEnd().split(/\r?\n/)
  if (header !== 'id,time,latitude,longitude,depth,mag,place') throw new Error('Unexpected catalog format')
  const rows = []
  for (const line of lines) {
    const start = line.indexOf(',') + 1
    const year = Number(line.slice(start, start + 4))
    if (![2023, 2024, 2025].includes(year)) continue
    const [time, a, b, d, m] = line.slice(start).split(',', 5)
    const lat = Number(a),
      lon = Number(b),
      depth = Number(d),
      mag = Number(m)
    if (
      !a || !b || !d || !m ||
      !(Math.abs(lat) <= 90 && Math.abs(lon) <= 180 && depth >= 0 && depth <= 700 && Number.isFinite(mag)) ||
      new Date(time).toISOString() !== time
    )
      throw new Error('Invalid observation in the scoring or warmup window')
    if (mag < 4.8) continue
    const cell = grid.index(lat, lon)
    rows.push({
      time: Date.parse(time),
      year,
      month: time.slice(0, 7),
      cell,
      sector: Math.floor((wrap(grid.lon[cell]) + 180) / 60),
      depth,
      point: xyz(lat, lon),
    })
  }
  rows.sort((a, b) => a.time - b.time)
  // Compare epicenters on the sphere, including predecessors exactly 100 km
  // or 30 days away. Simultaneous events never exclude one another.
  const limit = Math.cos(100 / R)
  const span = 30 * 86400000
  const seen = new Set()
  let first = 0
  for (const row of rows) {
    if (row.year < 2024) continue
    while (rows[first].time < row.time - span) first++
    row.independent = true
    for (let i = first; rows[i].time < row.time; i++) {
      if (dot(rows[i].point, row.point) >= limit) {
        row.independent = false
        break
      }
    }
    const key = row.month + '/' + row.cell
    row.first = !seen.has(key)
    seen.add(key)
  }
  return rows.filter((row) => row.year >= 2024)
}

// Match scoreFootprint's low-index tie break at every area. Compute the
// paired log ratios directly so each comparison uses the same observations.
function quickScores(rows, maps, selected) {
  const forecasts = Object.entries(maps).map(([name, { p }]) => {
    const cells = Array.from(p.keys()).sort((a, b) => p[b] - p[a] || a - b)
    const rank = new Uint32Array(p.length)
    cells.forEach((cell, i) => { rank[cell] = i })
    return { name, p, rank }
  })
  function summarize(sample) {
    const events = sample.length
    const scores = {}
    for (const { name, p, rank } of forecasts) {
      const hits = areas.map(() => 0)
      let gain = 0, realGain = 0
      for (const { cell } of sample) {
        for (let j = 0; j < selected.length; j++) if (rank[cell] < selected[j]) hits[j]++
        gain += Math.log(p[cell] / maps.history.p[cell])
        realGain += Math.log(maps.real.p[cell] / p[cell])
      }
      scores[name] = { hits, gain: events ? gain / events : null, realGain: events ? realGain / events : null }
    }
    return { events, maps: scores }
  }
  return {
    pooled: summarize(rows),
    years: Object.fromEntries([2024, 2025].map((year) => [year, summarize(rows.filter((r) => r.year === year))])),
    firstPerMonth: summarize(rows.filter((r) => r.first)),
    withoutTen: summarize(rows.filter((r) => r.depth !== 10)),
    independent: summarize(rows.filter((r) => r.independent)),
    omitSector: Array.from({ length: 6 }, (_, i) => summarize(rows.filter((r) => r.sector !== i))),
  }
}

// Only the two new matched controls decide the primary result. Sequence
// thinning, prior activity and shuffled depths are secondary checks.
export function consistencyChecks(quick) {
  const { pooled, years, firstPerMonth, withoutTen, omitSector } = quick
  const required = { pooled, ...years, firstPerMonth, withoutTen }
  omitSector.forEach((sample, i) => { required['omitSector' + i] = sample })
  const consistency = {}
  for (const name of ['history', 'fixed', ...shuffles, 'activity']) {
    const pooledAreaWins = pooled.maps.real.hits.filter((hits, i) => hits > pooled.maps[name].hits[i]).length
    const failed = []
    for (const [label, { maps }] of Object.entries(required)) {
      if (!(maps[name].realGain > 0 && maps.real.hits[primary] > maps[name].hits[primary])) failed.push(label)
    }
    consistency[name] = { pooledAreaWins, failed, pass: pooledAreaWins >= 4 && failed.length === 0 }
  }
  return { consistentWin: consistency.history.pass && consistency.fixed.pass, consistency }
}

function shuffleSummary(maps) {
  function stats(values, real) {
    values.sort((a, b) => a - b)
    return {
      min: values[0],
      median: values[4],
      max: values[8],
      beatenByReal: values.filter((v) => v < real).length,
      tiedWithReal: values.filter((v) => v === real).length,
    }
  }
  return {
    count: shuffles.length,
    hits: stats(shuffles.map((name) => maps[name].hits[primary]), maps.real.hits[primary]),
    gain: stats(shuffles.map((name) => maps[name].gain), maps.real.gain),
  }
}

export function replayRobust(root, freeze = false) {
  const out = (file) => join(root, 'research/robust/results', file)
  const model = readFileSync(out('model.json'))
  const bytes = readFileSync(out('maps.bin'))
  const hashes = manifest(root, model, bytes)
  if (!freeze && !isDeepStrictEqual(JSON.parse(readFileSync(out('lock.json'))), hashes))
    throw new Error('Robust forecast, design or code changed since the freeze')

  const settings = JSON.parse(model)
  const expected = {
    bands, areas, order, issue: 2024, through: 2025, minimum: 4.8,
    trainingThrough: 2015, validationThrough: 2023, targetsAtIssue: 0,
  }
  for (const [key, value] of Object.entries(expected))
    if (!isDeepStrictEqual(settings[key], value)) throw new Error('Unexpected robust model ' + key)
  const grid = new Cells(bands)
  const width = 4 * grid.n
  if (bytes.length !== order.length * width) throw new Error('Incomplete robust maps')
  const maps = Object.fromEntries(order.map((name, i) => [
    name, decode(bytes.subarray(width * i, width * (i + 1)), name),
  ]))
  if (freeze) {
    writeFileSync(out('lock.json'), json(hashes), { flag: 'wx' })
    return
  }

  maps.activity = previousActivity(root, width)
  const published = JSON.parse(readFileSync(join(root, 'public/data/footprint-score.json')))
  const catalog = readFileSync(join(root, 'data/catalog.csv'))
  const catalogSha256 = sha(catalog)
  if (catalogSha256 !== published.catalogSha256) throw new Error('Unmatched evaluation catalog')

  const selected = areas.map((area) => Math.ceil(area * grid.n))
  const quick = quickScores(evaluationRows(catalog, grid), maps, selected)
  const compare = (reference) =>
    scoreFootprint({ bands, area: areas[primary] }, Buffer.concat([maps.real.bytes, reference.bytes]), catalog, true)
  const score = {
    ...hashes,
    catalogSha256,
    activitySha256: sha(maps.activity.bytes),
    areas,
    selected,
    ...consistencyChecks(quick),
    shuffles: shuffleSummary(quick.pooled.maps),
    againstHistory: compare(maps.history),
    againstConstantDepth: compare(maps.fixed),
    againstActivity: compare(maps.activity),
    quick,
  }
  writeFileSync(out('score.json'), json(score))
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const args = process.argv.slice(2)
  if (args.length > 1 || (args.length && args[0] !== '--freeze'))
    throw new Error('Usage: node scripts/score-robust.mjs [--freeze]')
  replayRobust(fileURLToPath(new URL('../', import.meta.url)), args[0] === '--freeze')
}
