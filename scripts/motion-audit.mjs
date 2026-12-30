// Retrospective attribution of the locked support replay. Neither
// coefficients nor cutoffs are chosen here. Empty eligible cells count.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { promisify } from 'node:util'
import { hash } from './clean-lock.mjs'
import { inputs, totals, paired } from './score-clean.mjs'
import { engine } from './score-support.mjs'
import { json, verify } from './support-lock.mjs'
import { margins, normalization } from './rolling-audit.mjs'
import { position } from './clean-audit.mjs'
import { day } from '../src/feed.ts'
import { firstIssue, mask } from '../src/learning.ts'
import { end } from '../src/novel-replay.ts'
import { contrast } from '../src/clean-geometry.ts'

const source = 'public/data/support-score.json',
  lock = 'public/data/support-lock.json'
const original = json(source)
const days = (end - firstIssue) / day,
  selected = 3667,
  jobs = 4
const count = (rows, f) => rows.filter(f).length
const sum = (rows, f) => rows.reduce((s, r) => s + f(r), 0)
const close = (x, y) => assert(Math.abs(x - y) < 1e-10, [x, y].join(' vs '))
const paths = {
  all: ['off', 'support'],
  evidence: ['off', 'unsigned'],
  signed: ['unsigned', 'support'],
  historical: ['off', 'staticUpdate'],
  weekly: ['staticUpdate', 'support'],
}

// Decompose the normalized gain g = log(p/q). The mean gain under the
// reference map q is -KL(q||p). Thus observing positive local changes
// helps only insofar as they exceed the change already expected under q.
export function split(p, q, mass) {
  const common = Math.log(normalization(p, q, mass))
  let cost = 0,
    reverse = 0
  for (let i = 0; i < p.length; i++) {
    if (!q[i]) {
      assert.equal(p[i], 0)
      continue
    }
    const g = Math.log(p[i] / q[i])
    cost -= q[i] * g
    reverse += p[i] * g
  }
  assert(cost >= -1e-11 && reverse >= -1e-11)
  return { common, cost, reverse, expected: -cost - common }
}

function run(job) {
  verify()
  assert.equal(hash(lock), original.lock)
  assert(Number.isInteger(job) && job >= 0 && job < jobs)
  const replay = engine()
  const { cells, catalog, fit } = inputs()
  const grid = contrast(cells, fit)
  const history = new Float32Array(Uint8Array.from(readFileSync('public/data/support-prior.bin')).buffer)
  const ten = new Set(
    readFileSync('data/catalog.csv', 'utf8')
      .trim()
      .split(/\r?\n/)
      .slice(1)
      .filter((r) => +r.split(',', 5)[4] === 10)
      .map((r) => r.split(',', 1)[0]),
  )
  const events = catalog
    .filter((e) => e.time >= firstIssue && e.time < end)
    .sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
  const daily = Map.groupBy(events, (e) => Math.floor((e.time - firstIssue) / day))
  const rows = [],
    changes = { off: 0, unsigned: 0, staticUpdate: 0 }
  let last, projected
  for (let t = Math.floor((days * job) / jobs); t < Math.floor((days * (job + 1)) / jobs); t++) {
    const time = firstIssue + t * day
    const f = replay.snapshot(time)
    const { staticUpdate, unsigned } = f.checks()
    const maps = { support: f.p, off: f.other, unsigned, staticUpdate }
    const area = {},
      cut = {}
    for (const [k, p] of Object.entries(maps)) {
      area[k] = mask(p)
      cut[k] = Infinity
      let n = 0
      for (let i = 0; i < cells.n; i++)
        if (area[k][i]) {
          n++
          cut[k] = Math.min(cut[k], p[i])
          if (k !== 'support' && !area.support[i]) changes[k]++
        }
      assert.equal(n, selected)
    }
    if (!daily.has(t)) continue
    const info = {}
    for (const [k, [a, b]] of Object.entries(paths)) info[k] = split(maps[b], maps[a], grid.mass)
    if (last !== f.since) {
      projected = grid.project(f.geometry.theta).projected
      last = f.since
    }
    for (const { id, lat, lon, mag } of daily.get(t)) {
      const i = cells.index(lat, lon)
      if (f.seen.has(i)) continue
      f.seen.add(i)
      if (ten.has(id)) continue
      const hit = {},
        log = {},
        rank = {}
      for (const [k, p] of Object.entries(maps)) {
        hit[k] = area[k][i]
        log[k] = Math.log(p[i])
      }
      const m = margins(maps.support, maps.off, i, Math.exp(info.all.common), cut.support, cut.off)
      rank.support = m.rollingRank
      rank.off = m.staticRank
      for (const k of ['staticUpdate', 'unsigned']) rank[k] = position(maps[k], i)
      for (const k of Object.keys(maps)) assert.equal(rank[k] <= selected, !!hit[k])
      // Project the fitted displacement separately from the log ratios.
      // The recipient cell's trust factor is applied after the projection.
      const n = Math.expm1(history[12 * i]) + Math.expm1(history[12 * i + 1])
      const trust = Math.sqrt((0.15 + n) / (2 + n))
      const components = Array.from(projected.subarray(3 * i, 3 * i + 3), (v) => trust * v)
      const signed = log.support - log.unsigned - info.signed.common
      const residual = signed - sum(components, (x) => x)
      rows.push({
        id,
        issue: new Date(time).toISOString().slice(0, 10),
        cell: i,
        lat,
        lon,
        mag,
        hit,
        log,
        rank,
        info,
        components,
        residual,
        supported: !!grid.mass[i],
        before: m.before,
        after: m.after,
        local: m.local,
        threshold: m.threshold,
        localRank: m.localRank,
        peersRank: m.peersRank,
      })
    }
  }
  return { rows, changes }
}

export function attribution(rows, k) {
  const [a, b] = paths[k]
  const gain = (r) => r.log[b] - r.log[a]
  const local = (r) => gain(r) - r.info[k].common
  const mean = (f) => sum(rows, f) / rows.length
  const expected = mean((r) => r.info[k].expected)
  const alignment = mean(local) - expected
  const cost = mean((r) => r.info[k].cost)
  close(alignment - cost, mean(gain))
  return {
    gained: count(rows, (r) => r.hit[b] > r.hit[a]),
    lost: count(rows, (r) => r.hit[b] < r.hit[a]),
    positive: count(rows, (r) => gain(r) > 0),
    negative: count(rows, (r) => gain(r) < 0),
    increase: sum(rows, (r) => Math.max(0, gain(r))),
    decrease: sum(rows, (r) => Math.min(0, gain(r))),
    local: mean(local),
    normalization: mean((r) => r.info[k].common),
    expected,
    alignment,
    cost,
    reverseCost: mean((r) => r.info[k].reverse),
    log: mean(gain),
    total: sum(rows, gain),
  }
}
const links = (rows) => Object.fromEntries(Object.keys(paths).map((k) => [k, attribution(rows, k)]))
function summary(rows) {
  if (!rows.length) return { events: 0 }
  const mean = (f) => sum(rows, f) / rows.length
  return {
    events: rows.length,
    hits: sum(rows, (r) => r.hit.support),
    unsupported: count(rows, (r) => !r.supported),
    up: count(rows, (r) => r.rank.support < r.rank.off),
    down: count(rows, (r) => r.rank.support > r.rank.off),
    localUp: count(rows, (r) => r.local > 1e-12),
    localDown: count(rows, (r) => r.local < -1e-12),
    localOnlyFlips: count(rows, (r) => r.localRank <= selected !== !!r.hit.off),
    peersOnlyFlips: count(rows, (r) => r.peersRank <= selected !== !!r.hit.off),
    minAbsBefore: Math.min(...rows.map((r) => Math.abs(r.before))),
    minAbsAfter: Math.min(...rows.map((r) => Math.abs(r.after))),
    components: [0, 1, 2].map((i) => mean((r) => r.components[i])),
    maxResidual: Math.max(...rows.map((r) => Math.abs(r.residual))),
    overall: attribution(rows, 'all'),
    signed: attribution(rows, 'signed'),
  }
}

async function main(check) {
  const parts = await Promise.all(
    Array.from({ length: jobs }, async (_, k) => {
      const { stdout } = await promisify(execFile)(process.execPath, [process.argv[1], 'chunk', String(k)], {
        maxBuffer: 6e6,
      })
      return JSON.parse(stdout)
    }),
  )
  const rows = parts.flatMap((p) => p.rows),
    scores = totals(rows)
  assert.equal(scores.events, original.scores.events)
  const comparisons = {},
    changes = {}
  const pairs = rows.map((r) => ({
    issue: r.issue,
    hit: { ...r.hit, clean: r.hit.support },
    log: { ...r.log, clean: r.log.support },
  }))
  for (const k of Object.keys(rows[0].hit)) {
    assert.deepEqual(scores[k], original.scores[k])
    if (k === 'support') continue
    comparisons[k] = paired(pairs, k)
    assert.deepEqual(comparisons[k], original.comparisons[k])
    changes[k] = sum(parts, (p) => p.changes[k])
    assert.equal(changes[k], original.changes[k])
  }
  const hits = rows.filter((r) => r.hit.off),
    misses = rows.filter((r) => !r.hit.off)
  const months = Array.from(
    Map.groupBy(rows, (r) => r.issue.slice(0, 7)),
    ([month, a]) => ({
      month,
      events: a.length,
      log: sum(a, (r) => r.log.support - r.log.off) / a.length,
      signed: sum(a, (r) => r.log.support - r.log.unsigned) / a.length,
    }),
  )
  assert.equal(months.length, 24)
  const examples = new Set([
    hits.toSorted((a, b) => a.before - b.before)[0],
    hits.toSorted((a, b) => a.after - b.after)[0],
    misses.toSorted((a, b) => b.before - a.before)[0],
    misses.toSorted((a, b) => b.after - a.after)[0],
    ...rows.filter(
      (r) => r.id === original.azerbaijan.id || Object.values(r.hit).some((h) => h !== r.hit.off),
    ),
  ])
  const result = {
    hashes: Object.fromEntries(
      [source, lock, 'scripts/motion-audit.mjs', 'scripts/rolling-audit.mjs', 'scripts/clean-audit.mjs'].map(
        (p) => [p, hash(p)],
      ),
    ),
    days,
    selected,
    scores,
    comparisons,
    changes,
    paths,
    links: links(rows),
    months,
    all: summary(rows),
    hits: summary(hits),
    misses: summary(misses),
    inside: summary(hits.filter((r) => r.rank.off > selected - 100)),
    outside: summary(misses.filter((r) => r.rank.off <= selected + 100)),
    years: Object.fromEntries(
      [2024, 2025].map((y) => [y, links(rows.filter((r) => r.issue.startsWith(String(y))))]),
    ),
    examples: [...examples].map(({ info, hit, log, components, residual, supported, ...r }) => ({
      ...r,
      gain: log.support - log.off,
      evidence: log.unsigned - log.off - info.evidence.common,
      signed: log.support - log.unsigned - info.signed.common,
    })),
  }
  verify()
  const file = 'public/data/motion-audit.json',
    body = JSON.stringify(result, null, 2) + '\n'
  if (check) assert.equal(readFileSync(file, 'utf8'), body)
  else writeFileSync(file, body, { flag: 'wx' })
  console.table(result.links)
}
if (import.meta.main) {
  if (process.argv[2] === 'chunk') process.stdout.write(JSON.stringify(run(Number(process.argv[3]))))
  else await main(process.argv.includes('--check'))
}
