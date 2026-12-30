// Post-replay diagnostics. The published paired counts bound the search.
// No parameters, labels, forecasts or ranks change in the original study.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { position } from './clean-audit.mjs'
import { hash, verify } from './clean-lock.mjs'
import { inputs } from './score-clean.mjs'
import { day } from '../src/feed.ts'
import { mask, firstIssue } from '../src/learning.ts'
import { calibration } from '../src/clean-geometry.ts'
import { cleanReplay } from '../src/clean-replay.ts'
import { scale } from '../src/novel-geometry.ts'
import { end } from '../src/novel-replay.ts'

const source = 'public/data/clean-score.json'
const original = JSON.parse(readFileSync(source))
const arms = ['off', 'refitted', 'staticUpdate']
const cut = (p) => mask(p).reduce((v, a, i) => (a ? Math.min(v, p[i]) : v), 1)
const dot = (x, b, j = 0) => b.reduce((s, v, k) => s + x[j + k] * v, 0)
const clip = (x) => Math.max(-5, Math.min(5, x))
const date = (t) => new Date(t).toISOString().slice(0, 10)

function run() {
  verify()
  assert.equal(hash('public/data/clean-lock.json'), original.lock)
  const { cells, base, fit, catalog, model, small, prior, clean } = inputs()
  const trial = cleanReplay(cells, base, fit, catalog, model, small, prior, clean)
  const basis = calibration(cells, fit, new Float32Array(clean.reporting), base)
  const ten = new Set(
    readFileSync('data/catalog.csv', 'utf8')
      .trim()
      .split(/\r?\n/)
      .slice(1)
      .filter((r) => +r.split(',', 5)[4] === 10)
      .map((r) => r.split(',', 1)[0]),
  )
  const seen = new Set(),
    rows = []
  for (const e of catalog
    .filter((e) => e.time >= firstIssue && e.time < end)
    .sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))) {
    const cell = cells.index(e.lat, e.lon),
      key = date(e.time).slice(0, 7) + '/' + cell
    if (seen.has(key)) continue
    seen.add(key)
    if (!ten.has(e.id)) rows.push({ ...e, cell })
  }
  assert.equal(rows.length, original.scores.events)
  const out = {
    hashes: Object.fromEntries(
      [source, 'public/data/clean-lock.json', 'scripts/clean-switches.mjs', 'scripts/clean-audit.mjs'].map(
        (p) => [p, hash(p)],
      ),
    ),
    off: [],
    refitted: [],
    staticUpdate: [],
  }
  function remaining(k) {
    const { gained, lost } = original.comparisons[k]
    return gained + lost - out[k].length
  }
  // Off dates are in the main score file. Search all other pairs in UTC
  // order until every gain and every loss published for that arm is found.
  for (const [t, batch] of Map.groupBy(rows, (r) => Math.floor(r.time / day) * day)) {
    const issue = date(t)
    if (
      !remaining('refitted') &&
      !remaining('staticUpdate') &&
      !original.flips.some((e) => e.issue === issue)
    )
      continue
    const { p, other, geometry, checks } = trial.snapshot(t)
    const { jointOff, refitted, staticUpdate } = checks()
    const maps = { off: other, refitted, staticUpdate }
    for (const { id, cell: i, lat, lon, mag } of batch) {
      const rank = position(p, i)
      const ranks = Object.fromEntries(arms.map((k) => [k, position(maps[k], i)]))
      const hit = rank <= original.selected
      for (const k of arms) {
        if (ranks[k] <= original.selected === hit) continue
        // Reproject the combined fitted displacement in a single slot.
        // The first two slots still give the historical-only component.
        const columns = basis.period([geometry.theta, new Float64Array(geometry.theta.length)])
        function differences(cell) {
          const x = new Float64Array(24)
          basis.features(cell, jointOff[cell], columns, x)
          const rule = clean.rule.model,
            fixed = clean.rule.fixed
          const level = dot(x, rule.level)
          const shape = (x[18] + x[19] + x[20]) / scale
          const historical = dot(x, rule.shape.slice(0, 6), 12)
          const full = clip(level + shape)
          const raw = {
            off: clip(level),
            refitted: clip(dot(x, fixed.level)),
            staticUpdate: clip(level + historical),
          }
          return {
            local: full - raw[k],
            level: raw.off - raw.refitted,
            historical: raw.staticUpdate - raw.off,
            rolling: full - raw.staticUpdate,
            clipped: full !== level + shape,
          }
        }
        const local = differences(i),
          q = maps[k]
        const logRatio = Math.log(p[i]) - Math.log(q[i])
        const logCut = Math.log(cut(p) / cut(q))
        const normalization = logRatio - local.local
        const j = p.findIndex((v, j) => v > 0 && j !== i)
        assert(Math.abs(Math.log(p[j] / q[j]) - differences(j).local - normalization) < 1e-10)
        const localRank = position(q, i, q[i] * Math.exp(local.local))
        const peersRank = position(p, i, p[i] * Math.exp(-local.local))
        out[k].push({
          id,
          issue,
          cell: i,
          lat,
          lon,
          mag,
          rank,
          otherRank: ranks[k],
          change: hit ? 'gained' : 'lost',
          logRatio,
          logCut,
          localRank,
          peersRank,
          ranks,
          normalization,
          ...local,
        })
      }
    }
  }
  for (const k of arms)
    for (const side of ['gained', 'lost'])
      assert.equal(out[k].filter((e) => e.change === side).length, original.comparisons[k][side])
  for (const [i, e] of original.flips.entries())
    for (const key of Object.keys(e)) assert.equal(out.off[i][key], e[key])
  return out
}

const result = run()
const text = JSON.stringify(result, null, 2) + '\n'
const file = 'public/data/clean-switches.json'
if (process.argv[2] === '--check') assert.equal(readFileSync(file, 'utf8'), text)
else writeFileSync(file, text, { flag: 'wx' })
console.log(text)
