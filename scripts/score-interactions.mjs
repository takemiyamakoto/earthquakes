// Separate follow-up. It must clear the development gate before any replay.
import { readFileSync, writeFileSync } from 'node:fs'
import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import assert from 'node:assert/strict'
import { hash, verify } from './clean-lock.mjs'
import { inputs, paired, totals } from './score-clean.mjs'
import { controls, priorCells } from './novel-controls.mjs'
import { interactionReplay } from '../src/interaction-replay.ts'
import { day } from '../src/feed.ts'
import { firstIssue, mask } from '../src/learning.ts'
const root = 'public/data/calibrated-'
const json = (path) => JSON.parse(readFileSync(path))
function manifest() {
  verify()
  const files = [
    'public/data/clean-lock.json',
    'public/data/clean-score.json',
    'scripts/clean-interactions.mjs',
    'scripts/score-interactions.mjs',
    'src/clean-lift.ts',
    'src/interaction-replay.ts',
    root + 'model.json',
  ]
  const fit = json(root + 'model.json')
  assert(fit.through === 2023 && fit.count === 29507 && fit.validation.pass)
  const [first, ...checks] = fit.validation.results
  for (const c of [...checks, json('public/data/clean-model.json').validation.total.uniform])
    assert(first.hits > c.hits && first.log > c.log)
  return {
    note: 'Exploratory follow-up after seeing the initial clean replay. Same population and protocol. Add interactions fitted on earlier years. Compare with all original forecasts and additional matched controls. No selection on the replay.',
    hashes: Object.fromEntries(files.map((p) => [p, hash(p)])),
  }
}
export function check() {
  assert.deepEqual(manifest(), json(root + 'lock.json'))
}
const store = (name, body, validate) => {
  if (validate) assert.equal(readFileSync(root + name, 'utf8'), body)
  else writeFileSync(root + name, body, { flag: 'wx' })
}
function rank(p, i) {
  let r = 1
  for (let j = 0; j < p.length; j++) if (p[j] > p[i] || (p[j] === p[i] && j < i)) r++
  return r
}
function chunk(k) {
  check()
  const { cells, base, fit, catalog, model, small, prior, clean } = inputs()
  const engine = interactionReplay(
    cells,
    base,
    fit,
    catalog,
    model,
    small,
    prior,
    clean,
    json(root + 'model.json'),
  )
  const first = Map.groupBy(controls(), (r) => Math.floor((r.time - firstIssue) / day))
  const previous = priorCells()
  const output = [],
    switches = { off: [], refitted: [], staticUpdate: [], original: [], originalFixed: [] }
  for (let t = 0; t < Math.floor((731 * (k + 1)) / 4); t++) {
    const time = firstIssue + t * day
    const batch = first.get(t) ?? []
    const seen = previous(
      time,
      batch.map((r) => r.cell),
    )
    if (t < Math.floor((731 * k) / 4)) continue
    const f = engine.snapshot(time)
    assert.deepEqual(seen, f.seen)
    const maps = { clean: f.p, off: f.other, ...f.checks(), ...f.previous() }
    const areas = {}
    for (const [name, p] of Object.entries(maps)) {
      areas[name] = mask(p)
      assert.equal(
        areas[name].reduce((s, x) => s + x, 0),
        3667,
      )
      assert(Math.abs(p.reduce((s, x) => s + x, 0) - 1) < 1e-9)
      for (const i of seen) assert.equal(p[i], 0)
    }
    for (const r of batch)
      if (r.first) {
        const { cell: i, id, lat, lon, ten, mag } = r
        const issue = new Date(time).toISOString().slice(0, 10)
        const hit = {},
          log = {}
        for (const [name, p] of Object.entries(maps)) {
          hit[name] = areas[name][i]
          log[name] = Math.log(p[i])
          assert(Number.isFinite(log[name]))
          if (!ten && hit[name] !== hit.clean)
            switches[name].push({
              issue,
              id,
              lat,
              lon,
              cell: i,
              mag,
              change: hit.clean ? 'gained' : 'lost',
              rank: rank(f.p, i),
              otherRank: rank(p, i),
              logRatio: log.clean - log[name],
            })
        }
        output.push({ issue, id, ten, hit, log })
      }
  }
  return { output, switches }
}
async function score(validate) {
  check()
  const parts = await Promise.all(
    [0, 1, 2, 3].map(async (k) => {
      const { stdout } = await promisify(execFile)(process.execPath, [process.argv[1], 'chunk', String(k)], {
        maxBuffer: 4e6,
      })
      return JSON.parse(stdout)
    }),
  )
  const first = parts.flatMap((v) => v.output)
  assert.deepEqual(
    first.map((r) => r.id),
    controls()
      .filter((r) => r.first)
      .map((r) => r.id),
  )
  const targets = first.filter((r) => !r.ten)
  const scores = totals(targets)
  const previous = json('public/data/clean-score.json')
  assert.deepEqual(scores.original, previous.scores.clean)
  assert.deepEqual(scores.originalFixed, previous.scores.refitted)
  const comparisons = {},
    switches = {}
  for (const k of Object.keys(parts[0].switches)) {
    comparisons[k] = paired(targets, k)
    switches[k] = parts.flatMap((v) => v.switches[k])
    assert.equal(comparisons[k].gained + comparisons[k].lost, switches[k].length)
  }
  const pinned = new Set(
    readFileSync('data/catalog.csv', 'utf8')
      .trim()
      .split(/\r?\n/)
      .slice(1)
      .filter((row) => {
        const z = +row.split(',', 5)[4]
        return z === 5 || z === 10 || z === 33 || z === 35 || (z >= 100 && z % 50 === 0)
      })
      .map((row) => row.split(',', 1)[0]),
  )
  const result = {
    lock: hash(root + 'lock.json'),
    scores,
    comparisons,
    switches,
    years: Object.fromEntries(
      [2024, 2025].map((y) => [y, totals(targets.filter((r) => r.issue.startsWith(String(y))))]),
    ),
    unpinned: totals(targets.filter((r) => !pinned.has(r.id))),
    allFirst: totals(first),
  }
  check()
  store('score.json', JSON.stringify(result, null, 2) + '\n', validate)
  console.table(scores)
}
if (import.meta.main) {
  const key = process.argv[2],
    validate = process.argv.includes('--check')
  if (key === 'freeze') {
    store('model.json', readFileSync('.cache/footprint/clean/calibration.json', 'utf8'), validate)
    store('lock.json', JSON.stringify(manifest(), null, 2) + '\n', validate)
    console.log(hash(root + 'lock.json'))
  } else if (key === 'chunk') process.stdout.write(JSON.stringify(chunk(+process.argv[3])))
  else await score(validate)
}
