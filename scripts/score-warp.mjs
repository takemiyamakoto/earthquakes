// Compare the newly locked rule with earlier predictions on the exact
// same calendar days and IDs. The old paired() helper calls the candidate
// "clean" internally. All exported tables name it "warp".
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import { hash } from './clean-lock.mjs'
import { inputs, totals, paired } from './score-clean.mjs'
import { controls, priorCells } from './novel-controls.mjs'
import { root, json, store, verify } from './warp-lock.mjs'
import { firstIssue, mask } from '../src/learning.ts'
import { day } from '../src/feed.ts'
import { warpReplay } from '../src/warp-replay.ts'

export function engine() {
  const { cells, base, fit, catalog, model, small, prior, clean } = inputs()
  const rule = json('public/data/support-model.json')
  const history = Uint8Array.from(readFileSync('public/data/support-prior.bin')).buffer
  return warpReplay(
    cells,
    base,
    fit,
    catalog,
    model,
    small,
    prior,
    clean,
    json('public/data/calibrated-model.json'),
    { rule, history },
    {
      rule: json('public/data/gate-model.json'),
      quality: Uint8Array.from(readFileSync('public/data/gate-quality.bin')).buffer,
    },
    { rule: json(root + 'model.json'), errors: Uint8Array.from(readFileSync(root + 'prior.bin')).buffer },
  )
}
function rank(p, i) {
  let r = 1
  for (let j = 0; j < p.length; j++) if (p[j] > p[i] || (p[j] === p[i] && j < i)) r++
  return r
}
const cases = ['ak024vrx24o', 'us7000mcrx', 'us7000n8tu', 'us6000rmka', 'us7000pvt7']
const count = 5
function chunk(k) {
  verify()
  assert(Number.isInteger(k) && k >= 0 && k < count)
  const replay = engine()
  const batches = Map.groupBy(controls(), (r) => Math.floor((r.time - firstIssue) / day))
  const previous = priorCells(),
    rows = [],
    changes = {}
  for (let t = 0; t < Math.floor((731 * (k + 1)) / count); t++) {
    const time = firstIssue + t * day
    const batch = batches.get(t) ?? []
    const seen = previous(
      time,
      batch.map((r) => r.cell),
    )
    if (t < Math.floor((731 * k) / count)) continue
    const f = replay.snapshot(time)
    assert.deepEqual(f.seen, seen)
    assert(f.since <= time && time - f.since < 7 * day)
    const { gate, originalFixed } = f.previous()
    const maps = { warp: f.p, off: f.other, gate, originalFixed, ...f.checksForScore() }
    const cuts = {}
    const areas = {}
    for (const [name, p] of Object.entries(maps)) {
      areas[name] = mask(p)
      assert.equal(
        areas[name].reduce((s, x) => s + x, 0),
        3667,
      )
      assert(Math.abs(p.reduce((s, x) => s + x, 0) - 1) < 1e-9)
      for (const i of seen) assert.equal(p[i], 0)
      let cutoff = Infinity
      for (let j = 0; j < p.length; j++) if (areas[name][j]) cutoff = Math.min(cutoff, p[j])
      cuts[name] = Math.log(cutoff)
      if (name !== 'warp') {
        changes[name] ??= 0
        for (let j = 0; j < p.length; j++) if (areas.warp[j] && !areas[name][j]) changes[name]++
      }
    }
    for (const { first, cell: i, id, lat, lon, ten, mag } of batch) {
      if (!first) continue
      const issue = new Date(time).toISOString().slice(0, 10)
      const hit = {},
        log = {},
        ranks = {}
      for (const [name, p] of Object.entries(maps)) {
        hit[name] = areas[name][i]
        log[name] = Math.log(p[i])
        assert(Number.isFinite(log[name]))
      }
      if (
        !ten &&
        (Object.values(hit).some((x) => x !== hit.warp) ||
          cases.includes(id) ||
          !hit.off ||
          !hit.warp ||
          log.off - cuts.off < 0.15)
      ) {
        for (const [name, p] of Object.entries(maps)) ranks[name] = rank(p, i)
      }
      const trace = ten
        ? undefined
        : {
            before: log.off - cuts.off,
            after: log.warp - cuts.warp,
            logGain: log.warp - log.off,
            cutChange: cuts.warp - cuts.off,
          }
      rows.push({ id, issue, cell: i, lat, lon, mag, ten, hit, log, ranks, trace })
    }
  }
  return { rows, changes }
}
export function verdict(scores, previous) {
  const table = {}
  for (const [group, values] of Object.entries({ matched: scores, ...previous }))
    for (const [key, v] of Object.entries(values))
      if (key !== 'events' && (key !== 'warp' || group !== 'matched')) {
        assert(Number.isFinite(v.log) && Number.isInteger(v.hits))
        table[group + '.' + key] = v
      }
  const best = (field) => Object.entries(table).sort((a, b) => b[1][field] - a[1][field])[0]
  const hits = best('hits'),
    log = best('log')
  return { hits, log, strict: scores.warp.hits > hits[1].hits && scores.warp.log > log[1].log }
}
async function score(check) {
  verify()
  const parts = await Promise.all(
    Array.from({ length: count }, async (_, i) => {
      const { stdout } = await promisify(execFile)(process.execPath, [process.argv[1], 'chunk', String(i)], {
        maxBuffer: 8e6,
      })
      return JSON.parse(stdout)
    }),
  )
  const first = parts.flatMap((p) => p.rows)
  assert.deepEqual(
    first.map((r) => r.id),
    controls()
      .filter((r) => r.first)
      .map((r) => r.id),
  )
  const targets = first.filter((r) => !r.ten)
  assert.equal(targets.length, 2348)
  const scores = totals(targets)
  const { scores: gated, earlier, calibrated, archived, local } = json('public/data/gate-score.json')
  const previous = { gated, earlier, calibrated, archived, local }
  for (const k of ['gate', 'off', 'originalFixed']) assert.deepEqual(scores[k], gated[k])
  const pairs = targets.map((r) => ({
    issue: r.issue,
    hit: { ...r.hit, clean: r.hit.warp },
    log: { ...r.log, clean: r.log.warp },
  }))
  const comparisons = {},
    switches = {},
    changes = {}
  for (const k of Object.keys(parts[0].changes)) {
    comparisons[k] = paired(pairs, k)
    changes[k] = parts.reduce((s, v) => s + v.changes[k], 0)
    switches[k] = targets
      .filter((r) => r.hit.warp !== r.hit[k])
      .map(({ issue, id, cell, lat, lon, mag, hit, log, ranks }) => ({
        issue,
        id,
        cell,
        lat,
        lon,
        mag,
        change: hit.warp ? 'gained' : 'lost',
        rank: ranks.warp,
        otherRank: ranks[k],
        logRatio: log.warp - log[k],
      }))
    assert.equal(comparisons[k].gained + comparisons[k].lost, switches[k].length)
  }
  const pinned = new Set(
    readFileSync('data/catalog.csv', 'utf8')
      .trim()
      .split(/\r?\n/)
      .slice(1)
      .filter((line) => {
        const z = +line.split(',', 5)[4]
        return [5, 10, 33, 35].includes(z) || (z >= 100 && z % 50 === 0)
      })
      .map((r) => r.split(',', 1)[0]),
  )
  const result = {
    lock: hash(root + 'lock.json'),
    scores,
    verdict: verdict(scores, previous),
    previous,
    comparisons,
    changes,
    switches,
    examples: cases.map((id) => targets.find((e) => e.id === id)),
    nearest: targets
      .filter((e) => !e.hit.warp)
      .sort((a, b) => a.ranks.warp - b.ranks.warp)
      .slice(0, 8),
    boundary: targets.filter(
      (e) =>
        Math.abs(e.ranks.off - 3667) <= 100 ||
        Math.abs(e.ranks.warp - 3667) <= 100 ||
        e.hit.off !== e.hit.warp,
    ),
    years: Object.fromEntries(
      [2024, 2025].map((y) => [y, totals(targets.filter((r) => r.issue.startsWith(String(y))))]),
    ),
    unpinned: totals(targets.filter((r) => !pinned.has(r.id))),
    allFirst: totals(first),
  }
  assert.deepEqual(
    result.examples.map((e) => e.ranks.off),
    [3703, 3673, 3761, 3671, 4082],
  )
  assert.deepEqual(
    result.examples.map((e) => e.ranks.gate),
    [3695, 3741, 3824, 3678, 4346],
  )
  verify()
  store('score.json', JSON.stringify(result, null, 2) + '\n', check)
  console.table(scores)
  console.log(result.verdict)
}
if (import.meta.main) {
  if (process.argv[2] === 'chunk') process.stdout.write(JSON.stringify(chunk(+process.argv[3])))
  else await score(process.argv.includes('--check'))
}
