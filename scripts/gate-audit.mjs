// Post-replay attribution only. The locked gate engine supplies every map.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import { readFileSync, writeFileSync } from 'node:fs'
import { hash } from './clean-lock.mjs'
import { inputs, totals, paired } from './score-clean.mjs'
import { engine } from './score-gate.mjs'
import { json, verify } from './gate-lock.mjs'
import { margins, normalization } from './rolling-audit.mjs'
import { split } from './motion-audit.mjs'
import { day } from '../src/feed.ts'
import { firstIssue, mask } from '../src/learning.ts'
import { end } from '../src/novel-replay.ts'
import { contrast } from '../src/clean-geometry.ts'
import { boundary, clamp } from '../src/gate-policy.ts'

const source = 'public/data/gate-score.json',
  lock = 'public/data/gate-lock.json',
  policy = json('public/data/gate-model.json').model
const original = json(source),
  jobs = 4,
  days = (end - firstIssue) / day,
  selected = 3667
const count = (a, f) => a.filter(f).length
const sum = (a, f) => a.reduce((s, r) => s + f(r), 0)
const close = (a, b) => assert(Math.abs(a - b) < 1e-10, [a, b].join(' vs '))
const components = [0, 1, 2]
const cut = (p, m) => m.reduce((v, a, i) => (a ? Math.min(v, p[i]) : v), Infinity)
const gain = (r) => r.log.gate - r.log.off

// The window is defined by the earlier support-off map, *before* the
// new level correction. The base measure for log attribution is the
// recalibrated movement-off map, *after* the level correction.
export function projectedChanges(q, cutoff, off, projection, trust) {
  const effects = new Float64Array(3 * q.length),
    weight = new Float64Array(q.length)
  const expected = [0, 0, 0]
  for (let i = 0; i < q.length; i++) {
    if (!q[i]) {
      assert.equal(off[i], 0)
      continue
    }
    const w = boundary(Math.min(q[i] / cutoff, cutoff / q[i]))
    if (!w) continue
    weight[i] = w
    for (let k = 0; k < 3; k++) {
      const j = 3 * i + k
      effects[j] = projection[j] * trust[i] * w
      expected[k] += off[i] * effects[j]
    }
  }
  return { effects, weight, expected }
}

function chunk(job) {
  verify()
  assert.equal(hash(lock), original.lock)
  assert(policy.receive.every((x) => x === 1) && policy.boundary === false)
  assert(Number.isInteger(job) && job >= 0 && job < jobs)
  const replay = engine(),
    { cells, catalog, fit } = inputs()
  const grid = contrast(cells, fit)
  const history = new Float32Array(Uint8Array.from(readFileSync('public/data/support-prior.bin')).buffer)
  const trust = Float64Array.from(grid.mass, (_, i) => {
    const n = Math.expm1(history[12 * i]) + Math.expm1(history[12 * i + 1])
    return Math.sqrt((0.15 + n) / (2 + n))
  })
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
    changes = {}
  let last, projection
  for (let d = Math.floor((days * job) / jobs); d < Math.floor((days * (job + 1)) / jobs); d++) {
    const time = firstIssue + d * day,
      f = replay.snapshot(time)
    const maps = { gate: f.p, off: f.other, ...f.ablations() }
    const area = {}
    for (const [k, p] of Object.entries(maps)) {
      const a = (area[k] = mask(p))
      if (k === 'gate') continue
      changes[k] ??= 0
      let n = 0
      for (let i = 0; i < cells.n; i++) {
        n += a[i]
        if (a[i] && !area.gate[i]) changes[k]++
      }
      assert.equal(n, selected)
    }
    const targets = []
    for (const e of daily.get(d) ?? []) {
      const i = cells.index(e.lat, e.lon)
      if (f.seen.has(i)) continue
      f.seen.add(i)
      if (!ten.has(e.id)) targets.push({ ...e, cell: i })
    }
    if (!targets.length) continue
    const { supportOff: q } = f.previous()
    if (last !== f.since) {
      projection = grid.project(f.geometry.theta).projected
      last = f.since
    }
    const { expected, effects, weight } = projectedChanges(q, cut(q, mask(q)), maps.off, projection, trust)
    const info = split(maps.gate, maps.off, grid.mass)
    close(
      sum(expected, (x) => x),
      info.expected,
    )
    const priorShift = Math.log(normalization(maps.historical, maps.off, grid.mass))
    const cutP = cut(maps.gate, area.gate),
      cutQ = cut(maps.off, area.off)
    for (const { id, cell: i, mag, lat, lon } of targets) {
      const hit = {},
        log = {}
      for (const [k, p] of Object.entries(maps)) {
        hit[k] = area[k][i]
        log[k] = Math.log(p[i])
      }
      const {
        staticRank: offRank,
        rollingRank: rank,
        ...m
      } = margins(maps.gate, maps.off, i, Math.exp(info.common), cutP, cutQ)
      assert.equal(rank <= selected, !!hit.gate)
      assert.equal(offRank <= selected, !!hit.off)
      const parts = Array.from(effects.subarray(3 * i, 3 * i + 3))
      close(clamp(sum(parts, (x) => x)), m.local)
      const historical = log.historical - log.off - priorShift
      rows.push({
        id,
        issue: new Date(time).toISOString().slice(0, 10),
        cell: i,
        mag,
        lat,
        lon,
        hit,
        log,
        offRank,
        rank,
        ...m,
        window: weight[i],
        supported: !!grid.mass[i],
        parts,
        expected,
        info,
        historical,
      })
    }
  }
  return { rows, changes }
}

// Average raw log-intensity changes at actual targets and under the
// movement-off distribution. Their difference minus KL gives mean gain.
export function summarize(rows) {
  if (!rows.length) return { events: 0 }
  const mean = (f) => sum(rows, f) / rows.length
  const observed = components.map((k) => mean((r) => r.parts[k]))
  const expected = components.map((k) => mean((r) => r.expected[k]))
  const excess = components.map((k) => observed[k] - expected[k])
  const cost = mean((r) => r.info.cost)
  close(sum(excess, (x) => x) - cost, mean(gain))
  const historical = mean((r) => r.log.historical - r.log.off)
  return {
    events: rows.length,
    hits: sum(rows, (r) => r.hit.gate),
    up: count(rows, (r) => r.rank < r.offRank),
    down: count(rows, (r) => r.rank > r.offRank),
    unsupported: count(rows, (r) => !r.supported),
    outsideWindow: count(rows, (r) => r.window === 0),
    partialWindow: count(rows, (r) => r.window > 0 && r.window < 1),
    fullWindow: count(rows, (r) => r.window === 1),
    raised: count(rows, (r) => r.local > 1e-12),
    lowered: count(rows, (r) => r.local < -1e-12),
    localOnlyFlips: count(rows, (r) => r.localRank <= selected !== !!r.hit.off),
    peersOnlyFlips: count(rows, (r) => r.peersRank <= selected !== !!r.hit.off),
    minAbsBefore: Math.min(...rows.map((r) => Math.abs(r.before))),
    minAbsAfter: Math.min(...rows.map((r) => Math.abs(r.after))),
    local: mean((r) => r.local),
    normalization: mean((r) => r.info.common),
    historicalLocal: mean((r) => r.historical),
    weeklyLocal: mean((r) => r.local - r.historical),
    observed,
    expected,
    excess,
    cost,
    historical,
    weekly: mean((r) => r.log.gate - r.log.historical),
    unweighted: mean((r) => r.log.unweighted - r.log.off),
    patchOnly: mean((r) => r.log.patchOnly - r.log.off),
    log: mean(gain),
    total: sum(rows, gain),
  }
}
async function main(check) {
  const chunks = await Promise.all(
    Array.from({ length: jobs }, async (_, j) => {
      const { stdout } = await promisify(execFile)(process.execPath, [process.argv[1], 'chunk', String(j)], {
        maxBuffer: 5e6,
      })
      return JSON.parse(stdout)
    }),
  )
  const rows = chunks.flatMap((v) => v.rows),
    scores = totals(rows)
  const pairs = rows.map((r) => ({
    issue: r.issue,
    hit: { ...r.hit, clean: r.hit.gate },
    log: { ...r.log, clean: r.log.gate },
  }))
  assert.equal(scores.events, original.scores.events)
  const changes = {},
    comparisons = {}
  for (const k of Object.keys(rows[0].hit)) {
    assert.deepEqual(scores[k], original.scores[k])
    if (k === 'gate') continue
    changes[k] = sum(chunks, (c) => c.changes[k])
    comparisons[k] = paired(pairs, k)
    assert.equal(changes[k], original.changes[k])
    assert.deepEqual(comparisons[k], original.comparisons[k])
  }
  const hits = rows.filter((r) => r.hit.off),
    misses = rows.filter((r) => !r.hit.off)
  const near = rows.filter((r) => r.offRank > selected - 100 && r.offRank <= selected + 100)
  const years = {},
    examples = new Set([
      ...near,
      ...rows.filter(
        (r) => r.localRank <= selected !== !!r.hit.off || r.peersRank <= selected !== !!r.hit.off,
      ),
    ])
  examples.add(hits.toSorted((a, b) => b.rank - a.rank)[0])
  examples.add(misses.toSorted((a, b) => a.rank - b.rank)[0])
  for (const [year, a] of Map.groupBy(rows, (r) => r.issue.slice(0, 4))) {
    const ordered = a.toSorted((x, y) => gain(x) - gain(y))
    examples.add(ordered[0])
    examples.add(ordered.at(-1))
    years[year] = {
      all: summarize(a),
      hits: summarize(a.filter((r) => r.hit.off)),
      misses: summarize(a.filter((r) => !r.hit.off)),
    }
  }
  const result = {
    hashes: Object.fromEntries(
      [
        source,
        lock,
        'scripts/gate-audit.mjs',
        'scripts/motion-audit.mjs',
        'scripts/rolling-audit.mjs',
        'scripts/clean-audit.mjs',
      ].map((f) => [f, hash(f)]),
    ),
    days,
    selected,
    scores,
    changes,
    comparisons,
    all: summarize(rows),
    hits: summarize(hits),
    misses: summarize(misses),
    inside: summarize(near.filter((r) => r.hit.off)),
    outside: summarize(near.filter((r) => !r.hit.off)),
    years,
    months: Array.from(
      Map.groupBy(rows, (r) => r.issue.slice(0, 7)),
      ([month, a]) => ({ month, events: a.length, total: sum(a, gain) }),
    ),
    examples: [...examples].map(({ info, expected, hit, log, ...r }) => ({ ...r, gain: log.gate - log.off })),
  }
  verify()
  const file = 'public/data/gate-audit.json',
    body = JSON.stringify(result, null, 2) + '\n'
  if (check) assert.equal(readFileSync(file, 'utf8'), body)
  else writeFileSync(file, body, { flag: 'wx' })
  console.table(scores)
}
if (import.meta.main) {
  if (process.argv[2] === 'chunk') process.stdout.write(JSON.stringify(chunk(Number(process.argv[3]))))
  else await main(process.argv.includes('--check'))
}
