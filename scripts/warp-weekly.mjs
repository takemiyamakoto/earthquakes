// Retrospective omission only. Reproduce the ten-direction browser map,
// then remove its weekly block, leaving exactly the same six historical
// directions in both arms. The twelve-direction historical control in
// warp-score.json retains the two error directions and cannot do this.
// Run with Node 24 from the project root. --check verifies saved bytes.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { promisify } from 'node:util'
import { hash } from './clean-lock.mjs'
import { inputs, totals, paired } from './score-clean.mjs'
import { root, json, store, verify } from './warp-lock.mjs'
import { day } from '../src/feed.ts'
import { firstIssue, mask } from '../src/learning.ts'
import { end } from '../src/novel-replay.ts'
import { stationary, width } from '../src/warp-field.ts'
import { warpReplay } from '../src/warp-replay.ts'

const jobs = 5,
  days = (end - firstIssue) / day,
  selected = 3667
const archived = json(root + 'score.json')
const bytes = (path) => Uint8Array.from(readFileSync('public/data/' + path + '.bin')).buffer
const arms = ['lean', 'historical', 'off']
function rank(p, i) {
  let r = 1
  for (let j = 0; j < p.length; j++) if (p[j] > p[i] || (p[j] === p[i] && j < i)) r++
  return r
}
function chunk(job) {
  verify()
  assert.equal(hash(root + 'lock.json'), archived.lock)
  assert(Number.isInteger(job) && job >= 0 && job < jobs)
  const { cells, base, fit, catalog, model, small, prior, clean } = inputs()
  const source = json(root + 'model.json')
  assert.equal(width, 12)
  assert.equal(stationary, 8)
  const rule = { ...source, model: { ...source.model, weights: [0, 0, ...source.model.weights.slice(2)] } }
  const replay = warpReplay(
    cells,
    base,
    fit,
    catalog,
    model,
    small,
    prior,
    clean,
    json('public/data/calibrated-model.json'),
    { rule: json('public/data/support-model.json'), history: bytes('support-prior') },
    { rule: json('public/data/gate-model.json'), quality: bytes('gate-quality') },
    { rule, errors: bytes('warp-prior') },
  )
  // First per UTC cell-month by origin time and ID, before the depth
  // exclusion. These labels never enter the three maps.
  const depth = new Map(
    readFileSync('data/catalog.csv', 'utf8')
      .trim()
      .split(/\r?\n/)
      .slice(1)
      .map((line) => {
        const [id, , , , z] = line.split(',', 5)
        return [id, +z]
      }),
  )
  const events = catalog
    .filter((e) => e.time >= firstIssue && e.time < end)
    .sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
  const daily = Map.groupBy(events, (e) => Math.floor((e.time - firstIssue) / day))
  const rows = [],
    changes = { historical: 0, off: 0 }
  for (let d = Math.floor((days * job) / jobs); d < Math.floor((days * (job + 1)) / jobs); d++) {
    const time = firstIssue + d * day,
      f = replay.snapshot(time)
    assert(f.since <= time && time - f.since < 7 * day)
    const { historical, withoutErrors } = f.checksForScore()
    const maps = { lean: f.p, historical, off: f.other },
      areas = {}
    // The locked scorer's error omission must be idempotent.
    assert.deepEqual(f.p, withoutErrors)
    for (const k of arms) {
      const p = maps[k],
        a = (areas[k] = mask(p))
      let n = 0,
        z = 0
      for (let i = 0; i < p.length; i++) {
        n += a[i]
        z += p[i]
        if (k !== 'lean' && areas.lean[i] && !a[i]) changes[k]++
      }
      assert.equal(n, selected)
      assert(Math.abs(z - 1) < 1e-9)
      for (const i of f.seen) assert.equal(p[i], 0)
    }
    for (const { id, lat, lon, mag } of daily.get(d) ?? []) {
      const i = cells.index(lat, lon)
      if (f.seen.has(i)) continue
      f.seen.add(i)
      const z = depth.get(id)
      assert(Number.isFinite(z))
      const hit = {},
        log = {},
        ranks = {}
      for (const k of arms) {
        hit[k] = areas[k][i]
        log[k] = Math.log(maps[k][i])
        assert(Number.isFinite(log[k]))
      }
      if (z !== 10 && arms.some((k) => hit.lean !== hit[k])) {
        for (const k of arms) {
          ranks[k] = rank(maps[k], i)
          assert.equal(ranks[k] <= selected, !!hit[k])
        }
      }
      const pinned = [5, 10, 33, 35].includes(z) || (z >= 100 && z % 50 === 0)
      rows.push({
        id,
        issue: new Date(time).toISOString().slice(0, 10),
        cell: i,
        lat,
        lon,
        mag,
        ten: z === 10,
        pinned,
        hit,
        log,
        ranks,
      })
    }
  }
  return { rows, changes }
}
function checked(rows, ref) {
  const result = totals(rows)
  assert.equal(result.events, ref.events)
  assert.deepEqual(result.lean, ref.withoutErrors)
  assert.deepEqual(result.off, ref.off)
  return result
}
function compare(rows, key, arm = 'lean') {
  const pairs = rows.map((r) => ({
    issue: r.issue,
    hit: { ...r.hit, clean: r.hit[arm] },
    log: { ...r.log, clean: r.log[arm] },
  }))
  return paired(pairs, key)
}
async function score(check) {
  verify()
  const parts = await Promise.all(
    Array.from({ length: jobs }, async (_, j) => {
      const { stdout } = await promisify(execFile)(process.execPath, [process.argv[1], 'chunk', String(j)], {
        maxBuffer: 4e6,
      })
      return JSON.parse(stdout)
    }),
  )
  const all = parts.flatMap((p) => p.rows),
    targets = all.filter((r) => !r.ten)
  const scores = checked(targets, archived.scores),
    changes = {},
    comparisons = {},
    switches = {}
  for (const k of ['historical', 'off']) {
    changes[k] = parts.reduce((s, v) => s + v.changes[k], 0)
    comparisons[k] = compare(targets, k)
    switches[k] = targets
      .filter((r) => r.hit.lean !== r.hit[k])
      .map(({ id, issue, cell, lat, lon, mag, hit, log, ranks }) => ({
        id,
        issue,
        cell,
        lat,
        lon,
        mag,
        change: hit.lean ? 'gained' : 'lost',
        rank: ranks.lean,
        otherRank: ranks[k],
        ranks,
        logRatio: log.lean - log[k],
      }))
    for (const change of ['gained', 'lost'])
      assert.equal(comparisons[k][change], switches[k].filter((s) => s.change === change).length)
    assert.equal(comparisons[k].gained - comparisons[k].lost, scores.lean.hits - scores[k].hits)
  }
  const sixVsOff = {
    ...compare(targets, 'off', 'historical'),
    switches: targets
      .filter((r) => r.hit.historical !== r.hit.off)
      .map(({ id, issue, cell, lat, lon, mag, hit, log, ranks }) => ({
        id, issue, cell, lat, lon, mag,
        change: hit.historical ? 'gained' : 'lost',
        rank: ranks.historical,
        otherRank: ranks.off,
        logRatio: log.historical - log.off,
      })),
  }
  assert.equal(sixVsOff.gained - sixVsOff.lost, scores.historical.hits - scores.off.hits)
  assert.equal(sixVsOff.gained + sixVsOff.lost, sixVsOff.switches.length)
  const output = {
    sixVsOff,
    hashes: Object.fromEntries(
      [root + 'lock.json', root + 'score.json', 'scripts/warp-weekly.mjs'].map((p) => [p, hash(p)]),
    ),
    note: 'Retrospective 2024–25 omission, no refit. Lean uses directions 3–12. Historical retains 3–8. Off removes all movement. Comparisons subtract the named arm from lean. The weekly effect is lean minus historical.',
    days,
    selected,
    scores,
    changes,
    comparisons,
    switches,
    years: Object.fromEntries(
      [2024, 2025].map((y) => [
        y,
        checked(
          targets.filter((r) => r.issue.startsWith(String(y))),
          archived.years[y],
        ),
      ]),
    ),
    unpinned: checked(
      targets.filter((r) => !r.pinned),
      archived.unpinned,
    ),
    allFirst: checked(all, archived.allFirst),
  }
  verify()
  store('weekly.json', JSON.stringify(output, null, 2) + '\n', check)
  console.table(scores)
  console.log(comparisons)
}
if (import.meta.main) {
  if (process.argv[2] === 'chunk') process.stdout.write(JSON.stringify(chunk(+process.argv[3])))
  else await score(process.argv.includes('--check'))
}
