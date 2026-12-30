// Retrospective uncertainty for a comparison already present in the lock.
// Leave the selected candidate and its official verdict intact.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import { hash } from './clean-lock.mjs'
import { totals, paired } from './score-clean.mjs'
import { controls } from './novel-controls.mjs'
import { verdict } from './score-warp.mjs'
import { root, json, store, verify } from './warp-lock.mjs'

async function readPart(i) {
  if (process.argv.includes('--chunks')) return json('.cache/footprint/warp/chunk-' + i + '.json')
  const { stdout } = await promisify(execFile)(
    process.execPath,
    ['scripts/score-warp.mjs', 'chunk', String(i)],
    { maxBuffer: 8e6 },
  )
  return JSON.parse(stdout)
}
export function compare(parts) {
  verify()
  const data = json(root + 'score.json')
  assert.equal(data.lock, hash(root + 'lock.json'))
  const all = parts.flatMap((p) => p.rows)
  assert.deepEqual(
    all.map((r) => r.id),
    controls()
      .filter((r) => r.first)
      .map((r) => r.id),
  )
  const rows = all.filter((r) => !r.ten)
  assert.deepEqual(totals(all), data.allFirst)
  assert.deepEqual(totals(rows), data.scores)
  for (const [year, scores] of Object.entries(data.years))
    assert.deepEqual(totals(rows.filter((r) => r.issue.startsWith(year))), scores)
  const pairs = (key) =>
    rows.map((r) => ({
      issue: r.issue,
      hit: { ...r.hit, clean: r.hit[key] },
      log: { ...r.log, clean: r.log[key] },
    }))
  const selected = pairs('warp')
  for (const [k, v] of Object.entries(data.comparisons)) {
    assert.deepEqual(paired(selected, k), v)
    assert.equal(
      parts.reduce((n, p) => n + p.changes[k], 0),
      data.changes[k],
    )
  }
  const key = 'withoutErrors',
    lean = pairs(key)
  const comparisons = {},
    switches = {}
  const { withoutErrors, warp, events, ...others } = data.scores
  for (const k of ['off', 'warp', 'gate', 'historical', 'originalFixed']) {
    comparisons[k] = paired(lean, k)
    switches[k] = rows
      .filter((r) => r.hit[key] !== r.hit[k])
      .map(({ issue, id, cell, lat, lon, mag, hit, ranks, log }) => ({
        issue,
        id,
        cell,
        lat,
        lon,
        mag,
        change: hit[key] ? 'gained' : 'lost',
        rank: ranks[key],
        otherRank: ranks[k],
        logRatio: log[key] - log[k],
      }))
    assert.equal(comparisons[k].gained + comparisons[k].lost, switches[k].length)
  }
  return {
    score: hash(root + 'score.json'),
    candidate: key,
    note: 'Exploratory. This comparison was scored in the locked replay. Its lead was identified after inspection. The selected rule remains warp.',
    verdict: verdict({ events, warp: withoutErrors, selected: warp, ...others }, data.previous),
    comparisons,
    switches,
  }
}
if (import.meta.main) {
  const result = compare(await Promise.all(Array.from({ length: 5 }, (_, i) => readPart(i))))
  store('comparison.json', JSON.stringify(result, null, 2) + '\n', process.argv.includes('--check'))
  console.log(result.verdict, result.comparisons)
}
