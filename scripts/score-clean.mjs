// Score the locked conditional rule, with identical area, information
// cutoff and first-event definition in all paired comparisons.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { Worker, workerData, isMainThread, parentPort } from 'node:worker_threads'
import { controls, priorCells } from './novel-controls.mjs'
import { staticClean, staticEligible } from './clean-static.mjs'
import { verify, hash } from './clean-lock.mjs'
import { day, reports } from '../src/feed.ts'
import { firstIssue, mask } from '../src/learning.ts'
import { Cells } from '../src/outlook.ts'
import { cleanReplay } from '../src/clean-replay.ts'

const read = (k) => readFileSync('public/data/' + k)
const json = (k) => JSON.parse(read(k + '.json'))
const bytes = (k) => Uint8Array.from(read(k + '.bin')).buffer
export function inputs() {
  const cells = new Cells(240)
  const raw = read('frontier.bin')
  const base = Float64Array.from({ length: cells.n }, (_, i) => raw.readFloatLE(4 * (3 * cells.n + i)))
  const catalog = reports(readFileSync('data/catalog.csv', 'utf8')).map(({ time, id, lat, lon, mag }) => ({
    id,
    time: Math.round(time * day),
    lat,
    lon,
    mag,
  }))
  return {
    cells,
    base,
    fit: json('discovery-volume'),
    catalog,
    model: json('novel-model'),
    small: bytes('novel-small'),
    prior: bytes('novel-prior'),
    clean: { rule: json('clean-model'), reporting: bytes('clean-prior') },
  }
}
function rank(p, i) {
  let r = 1
  for (let k = 0; k < p.length; k++) if (p[k] > p[i] || (p[k] === p[i] && k < i)) r++
  return r
}
function cut(p, a) {
  let v = 1
  for (let i = 0; i < p.length; i++) if (a[i] && p[i] < v) v = p[i]
  return v
}
function run({ from, to, rows }) {
  verify()
  const { cells, base, fit, catalog, model, small, prior, clean } = inputs()
  const forecast = cleanReplay(cells, base, fit, catalog, model, small, prior, clean)
  const byDay = Map.groupBy(rows, (e) => Math.floor((e.time - firstIssue) / day))
  const occupied = priorCells()
  const result = [],
    flips = []
  let changed = 0
  for (let d = 0; d < to; d++) {
    const time = firstIssue + d * day
    const batch = byDay.get(d) ?? []
    const previous = occupied(
      time,
      batch.map((e) => e.cell),
    )
    if (d < from) continue
    const { p, other, checks, seen } = forecast.snapshot(time)
    assert.deepEqual(seen, previous)
    const maps = { clean: p, off: other, ...checks() }
    const area = {}
    for (const [k, v] of Object.entries(maps)) {
      let z = 0
      for (let i = 0; i < v.length; i++) {
        assert(Number.isFinite(v[i]) && v[i] >= 0)
        z += v[i]
      }
      assert(Math.abs(z - 1) < 1e-9)
      for (const i of seen) assert.equal(v[i], 0)
      area[k] = mask(v)
      assert.equal(
        area[k].reduce((a, b) => a + b, 0),
        3667,
      )
    }
    for (let i = 0; i < cells.n; i++) if (area.clean[i] && !area.off[i]) changed++
    for (const r of batch) {
      if (!r.first) continue
      const { cell: i, lat, lon, mag, id, ten } = r
      const hit = { ...r.hitFirst },
        log = { ...r.logFirst }
      for (const [k, map] of Object.entries(maps)) {
        hit[k] = area[k][i]
        log[k] = Math.log(map[i])
        assert(Number.isFinite(log[k]))
      }
      const issue = new Date(time).toISOString().slice(0, 10)
      result.push({ id, issue, cell: i, ten, hit, log })
      if (!ten && hit.clean !== hit.off) {
        flips.push({
          id,
          issue,
          lat,
          lon,
          mag,
          cell: i,
          change: hit.clean ? 'gained' : 'lost',
          rank: rank(p, i),
          otherRank: rank(other, i),
          logRatio: log.clean - log.off,
          logCut: Math.log(cut(p, area.clean) / cut(other, area.off)),
        })
      }
    }
    if ((d - from) % 90 === 0) console.log('scored', d, new Date().toISOString())
  }
  return { result, changed, flips }
}
const sum = (rows, f) => rows.reduce((s, r) => s + f(r), 0)
export function totals(rows) {
  assert(rows.length > 0)
  const scores = { events: rows.length }
  for (const k of Object.keys(rows[0].hit)) {
    scores[k] = { hits: sum(rows, (r) => r.hit[k]), log: sum(rows, (r) => r.log[k]) / rows.length }
  }
  return scores
}
export function paired(rows, k) {
  const blocks = [...Map.groupBy(rows, (r) => r.issue.slice(0, 7)).values()].map((m) => [
    m.length,
    sum(m, (r) => r.hit.clean - r.hit[k]),
    sum(m, (r) => r.log.clean - r.log[k]),
  ])
  assert.equal(blocks.length, 24)
  const hits = [],
    log = []
  let seed = 1241
  for (let i = 0; i < 2000; i++) {
    let n = 0,
      h = 0,
      v = 0
    for (let j = 0; j < blocks.length; j++) {
      seed = (Math.imul(1664525, seed) + 1013904223) >>> 0
      const b = blocks[Math.floor((seed / 2 ** 32) * blocks.length)]
      n += b[0]
      h += b[1]
      v += b[2]
    }
    hits.push(h / n)
    log.push(v / n)
  }
  const interval = (a) => {
    a.sort((x, y) => x - y)
    return [a[50], a[1949]]
  }
  return {
    gained: rows.filter((r) => r.hit.clean > r.hit[k]).length,
    lost: rows.filter((r) => r.hit.clean < r.hit[k]).length,
    hitRate: interval(hits),
    log: interval(log),
  }
}
async function main() {
  verify()
  const rows = controls()
  const volume = 4
  const pieces = await Promise.all(
    Array.from(
      { length: volume },
      (_, i) =>
        new Promise((resolve, reject) => {
          const worker = new Worker(new URL(import.meta.url), {
            workerData: {
              rows,
              from: Math.floor((i * 731) / volume),
              to: Math.floor(((i + 1) * 731) / volume),
            },
          })
          worker.on('error', reject)
          worker.on('message', resolve)
          worker.on('exit', (code) => {
            if (code !== 0) reject(Error('Worker ' + code))
          })
        }),
    ),
  )
  const first = pieces.flatMap((p) => p.result)
  assert.deepEqual(
    first.map((e) => e.id),
    rows.filter((e) => e.first).map((e) => e.id),
  )
  const allFirst = totals(first)
  const published = json('novel-score').eligible.scores
  for (const [ours, theirs] of [
    ['joint', 'coupled'],
    ['two', 'novel'],
    ['twoOff', 'still'],
    ['largeOnly', 'largeOnly'],
    ['jointOff', 'still'],
  ]) {
    const expected = ours === 'jointOff' ? json('novel-paired').eligible.scores.still : published[theirs]
    assert.equal(allFirst[ours].hits, expected.hits)
    assert(Math.abs(allFirst[ours].log - expected.log) < 1e-9)
  }
  const targets = first.filter((r) => !r.ten)
  const scores = totals(targets)
  const comparisons = {}
  for (const k of Object.keys(targets[0].hit)) if (k !== 'clean') comparisons[k] = paired(targets, k)
  const flips = pieces.flatMap((p) => p.flips)
  assert.equal(flips.length, comparisons.off.gained + comparisons.off.lost)
  const years = Object.fromEntries(
    [2024, 2025].map((y) => [y, totals(targets.filter((r) => r.issue.startsWith(String(y))))]),
  )
  const catalog = readFileSync('data/catalog.csv', 'utf8').trim().split(/\r?\n/).slice(1)
  const pins = new Set(
    catalog
      .filter((row) => {
        const z = +row.split(',', 5)[4]
        return z === 5 || z === 10 || z === 33 || z === 35 || (z >= 100 && z % 50 === 0)
      })
      .map((row) => row.split(',', 1)[0]),
  )
  const output = {
    lock: hash('public/data/clean-lock.json'),
    events: rows.length,
    issues: 731,
    selected: 3667,
    changed: sum(pieces, (p) => p.changed),
    scores,
    comparisons,
    years,
    allFirst,
    unpinned: totals(targets.filter((r) => !pins.has(r.id))),
    flips,
    staticEligible: staticEligible(rows),
    staticOriginal: staticClean(rows),
  }
  verify()
  const body = JSON.stringify(output, null, 2) + '\n',
    file = 'public/data/clean-score.json'
  if (process.argv.includes('--check')) assert.equal(readFileSync(file, 'utf8'), body)
  else writeFileSync(file, body, { flag: 'wx' })
  console.table(scores)
}
if (!isMainThread) parentPort.postMessage(run(workerData))
else if (import.meta.main) await main()
