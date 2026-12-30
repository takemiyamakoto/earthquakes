// Retrospective attribution only. Recreate the previous joint forecast and
// its no-movement control. Neither reported depth nor group labels go into it.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { day, reports } from '../src/feed.ts'
import { firstIssue, mask } from '../src/learning.ts'
import { field } from '../src/novel-geometry.ts'
import { end, novelReplay } from '../src/novel-replay.ts'
import { Cells } from '../src/outlook.ts'
import { verify } from './novel-lock.mjs'
import { report } from './novel-report.mjs'

const read = (file) => readFileSync(new URL('../' + file, import.meta.url))
const json = (name) => JSON.parse(read('public/data/novel-' + name + '.json'))
const binary = (name) => Uint8Array.from(read('public/data/novel-' + name + '.bin')).buffer
const sha = (file) => createHash('sha256').update(read(file)).digest('hex')
const iso = (time) => new Date(time).toISOString().slice(0, 10)
const sum = (rows, f) => rows.reduce((s, r) => s + f(r), 0)
const gain = (r) => r.log.novel - r.log.still

// Insert one cell at a counterfactual intensity, holding all its competitors
// unchanged. The comparison is invariant to a common scaling of intensities.
export function position(p, i, value = p[i]) {
  let rank = 1
  for (let j = 0; j < p.length; j++) if (j !== i && (p[j] > value || (p[j] === value && j < i))) rank++
  return rank
}

function map(p, seen) {
  const area = mask(p)
  let cut = Infinity,
    mass = 0
  for (let i = 0; i < p.length; i++) {
    if (area[i] && p[i] < cut) cut = p[i]
    if (!seen.has(i)) mass += p[i]
  }
  function event(i, first) {
    const rank = position(p, i)
    const log = Math.log(p[i])
    if (!first) return { rank, log }
    assert(!seen.has(i))
    let eligible = rank
    for (const j of seen) if (p[j] > p[i] || (p[j] === p[i] && j < i)) eligible--
    return { rank, log, eligible, conditional: Math.log(p[i] / mass) }
  }
  return { cut, mass, event }
}

export function summarize(rows, limit) {
  assert(rows.length)
  const mean = (f) => sum(rows, f) / rows.length
  const total = sum(rows, gain)
  const result = {
    events: rows.length,
    hits: sum(rows, (r) => r.hit.novel),
    fixedHits: sum(rows, (r) => r.hit.still),
    gained: sum(rows, (r) => r.hit.novel > r.hit.still),
    lost: sum(rows, (r) => r.hit.novel < r.hit.still),
    nearInside: sum(rows, (r) => r.rank > limit - 100 && r.rank <= limit),
    nearOutside: sum(rows, (r) => r.rank > limit && r.rank <= limit + 100),
    log: mean((r) => r.log.novel),
    fixedLog: mean((r) => r.log.still),
    total,
    change: total / rows.length,
    local: mean((r) => gain(r) - r.normalization),
    normalization: mean((r) => r.normalization),
  }
  if (rows.every((r) => r.first)) {
    result.eligible = {
      hits: sum(rows, (r) => r.hitFirst.novel),
      fixedHits: sum(rows, (r) => r.hitFirst.still),
      gained: sum(rows, (r) => r.hitFirst.novel > r.hitFirst.still),
      lost: sum(rows, (r) => r.hitFirst.novel < r.hitFirst.still),
      conditional: mean((r) => r.logFirst.novel - r.logFirst.still),
      mass: mean((r) => r.mass),
    }
    assert(Math.abs(result.eligible.conditional + result.eligible.mass - result.change) < 1e-12)
  }
  return result
}

function concentration(rows) {
  const blocks = Map.groupBy(rows, (r) => iso(r.time).slice(0, 7))
  return Array.from(blocks, ([month, events]) => ({
    month,
    first: events.length,
    change: sum(events, gain),
    mass: sum(events, (r) => r.mass),
    withoutTen: sum(
      events.filter((r) => !r.ten),
      gain,
    ),
  }))
}

function run() {
  verify()
  const legacy = json('paired'),
    score = json('score')
  assert.equal(legacy.primary, sha('public/data/novel-score.json'))
  for (const [file, hash] of Object.entries(score.hashes)) assert.equal(hash, sha(file), file)
  const cells = new Cells(240)
  const selected = Math.ceil(cells.n * 0.05)
  const raw = read('public/data/frontier.bin')
  const base = Float64Array.from({ length: cells.n }, (_, i) => raw.readFloatLE(4 * (3 * cells.n + i)))
  const csv = read('data/catalog.csv').toString()
  const ten = new Set(
    csv
      .trim()
      .split(/\r?\n/)
      .slice(1)
      .filter((row) => +row.split(',', 6)[4] === 10)
      .map((row) => row.split(',', 1)[0]),
  )
  const catalog = reports(csv).map(({ id, time, lat, lon, mag }) => ({
    id,
    time: Math.round(time * day),
    lat,
    lon,
    mag,
  }))
  assert(catalog.every((e) => e.time < end))
  const events = catalog
    .filter((e) => e.time >= firstIssue)
    .sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
  const batches = Map.groupBy(events, (e) => Math.floor(e.time / day) * day)
  const model = json('model')
  const fit = JSON.parse(read('public/data/discovery-volume.json'))
  const joint = novelReplay(
    cells,
    base,
    fit,
    catalog,
    { ...model, rules: { ...model.rules, novel: model.coupled } },
    binary('small'),
    binary('prior'),
  )
  // At a zero-mass cell all twelve shape covariates are identically zero.
  // Its ratio of probabilities is therefore the ratio of the two partition
  // functions. Check every such cell on each day as an independent guard.
  const support = field(cells, fit).mass
  const anchor = support.indexOf(0)
  assert(anchor !== -1)
  const rows = [],
    flips = []
  for (const [time, batch] of batches) {
    const { p, other, seen } = joint.snapshot(time, 'novel')
    const moving = map(p, seen),
      fixed = map(other, seen)
    const ratio = p[anchor] / other[anchor]
    for (let i = 0; i < support.length; i++)
      if (!support[i]) assert(Math.abs(p[i] / other[i] - ratio) < 1e-12)
    const normalization = Math.log(ratio)
    const mass = Math.log(moving.mass / fixed.mass)
    const occupied = new Set(seen)
    for (const e of batch) {
      const cell = cells.index(e.lat, e.lon)
      const first = !occupied.has(cell)
      occupied.add(cell)
      const a = moving.event(cell, first),
        b = fixed.event(cell, first)
      const hit = { novel: +(a.rank <= selected), still: +(b.rank <= selected) }
      const log = { novel: a.log, still: b.log }
      const row = {
        id: e.id,
        time: e.time,
        cell,
        first,
        ten: ten.has(e.id),
        rank: b.rank,
        hit,
        log,
        normalization,
        mass,
      }
      if (first) {
        row.logFirst = { novel: a.conditional, still: b.conditional }
        row.hitFirst = { novel: +(a.eligible <= selected), still: +(b.eligible <= selected) }
      }
      rows.push(row)
      if (hit.novel === hit.still) continue
      const local = gain(row) - normalization
      const cutoff = Math.log(moving.cut / fixed.cut) - normalization
      const localRank = position(other, cell, p[cell] / ratio)
      const peersRank = position(p, cell, other[cell] * ratio)
      flips.push({
        issue: iso(time),
        id: e.id,
        cell,
        first,
        ten: row.ten,
        fixedRank: b.rank,
        rank: a.rank,
        localRank,
        peersRank,
        local,
        cutoff,
        normalization,
      })
    }
    if (import.meta.main && rows.length % 500 < batch.length) console.log(iso(time), rows.length)
  }
  const check = report(rows)
  for (const key of ['first', 'all', 'withoutTen', 'eligible']) assert.deepEqual(check[key], legacy[key])
  assert.deepEqual(
    flips.map((e) => e.id),
    legacy.flips.map((e) => e.id),
  )
  const first = rows.filter((r) => r.first)
  const clean = first.filter((r) => !r.ten)
  const repeat = rows.filter((r) => !r.first)
  const samples = {
    all: rows,
    first,
    repeat,
    ten: rows.filter((r) => r.ten),
    withoutTen: rows.filter((r) => !r.ten),
    firstTen: first.filter((r) => r.ten),
    firstWithoutTen: clean,
    repeatTen: repeat.filter((r) => r.ten),
    repeatWithoutTen: repeat.filter((r) => !r.ten),
  }
  const intervals = report(clean)
  const hashes = Object.fromEntries(
    [
      'scripts/clean-audit.mjs',
      'public/data/novel-paired.json',
      'public/data/novel-score.json',
      'public/data/novel-lock.json',
    ].map((file) => [file, sha(file)]),
  )
  return {
    note: 'Retrospective joint shape attribution, moving minus fixed. First in cell per UTC month before exact 10 km exclusion. Logs are nats per event except total and monthly sums.',
    hashes,
    selected,
    groups: Object.fromEntries(Object.entries(samples).map(([k, v]) => [k, summarize(v, selected)])),
    firstWithoutTenRanges: {
      unchanged: intervals.all.comparisons.still,
      eligible: intervals.eligible.comparisons.still,
    },
    flips,
    months: concentration(first),
  }
}

if (import.meta.main) {
  const result = run()
  const text = JSON.stringify(result, null, 2) + '\n'
  const file = 'public/data/clean-audit.json'
  if (process.argv[2] === '--check') assert.equal(read(file).toString(), text)
  else writeFileSync(file, text, { flag: 'wx' })
  console.table(result.groups)
  console.table(result.flips)
}
