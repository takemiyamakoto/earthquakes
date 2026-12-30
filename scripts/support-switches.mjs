// Post-replay attribution only. For two updates with identical level
// weights, cells outside the fitted volume isolate the normalizer ratio.
import assert from 'node:assert/strict'
import { hash } from './clean-lock.mjs'
import { root, json, store, verify } from './support-lock.mjs'
import { position } from './clean-audit.mjs'
import { engine } from './score-support.mjs'
import { Cells } from '../src/outlook.ts'
import { contrast } from '../src/clean-geometry.ts'
import { mask } from '../src/learning.ts'
const cut = (p) => mask(p).reduce((v, hit, i) => (hit ? Math.min(p[i], v) : v), Infinity)
function audit() {
  verify()
  const published = json(root + 'score.json'),
    replay = engine()
  assert.equal(published.lock, hash(root + 'lock.json'))
  const { mass } = contrast(new Cells(240), json('public/data/discovery-volume.json'))
  const cases = [published.azerbaijan, ...published.switches.refitted, ...published.switches.staticUpdate]
  const results = []
  for (const { issue, cell: i, id, lat, lon, mag } of cases) {
    const f = replay.snapshot(Date.parse(issue))
    const { staticUpdate, refitted, unsigned } = f.checks()
    const p = f.p
    const maps = { off: f.other, staticUpdate, unsigned }
    const comparison = {}
    for (const [name, q] of Object.entries(maps)) {
      const blank = mass.findIndex((x, j) => x === 0 && q[j] > 0)
      assert(blank >= 0)
      const normalizer = p[blank] / q[blank]
      for (let j = 0; j < p.length; j++)
        if (q[j] > 0 && !mass[j]) assert(Math.abs(p[j] / q[j] - normalizer) < 1e-10)
      const local = Math.log(p[i] / q[i] / normalizer),
        threshold = Math.log(cut(p) / cut(q) / normalizer)
      comparison[name] = {
        rank: position(q, i),
        probability: q[i],
        logProbabilityChange: Math.log(p[i] / q[i]),
        local,
        threshold,
        marginChange: local - threshold,
        changeCellOnly: position(q, i, p[i] / normalizer),
        changePeersOnly: position(p, i, q[i] * normalizer),
      }
    }
    const rank = position(p, i)
    const row = {
      issue,
      cell: i,
      id,
      lat,
      lon,
      mag,
      rank,
      probability: p[i],
      refitted: position(refitted, i),
      comparison,
    }
    if (id === published.azerbaijan.id) assert.equal(rank, published.azerbaijan.ranks.support)
    for (const key of ['refitted', 'staticUpdate']) {
      const scored = published.switches[key].find((e) => e.id === id)
      if (!scored) continue
      assert.equal(rank, scored.rank)
      assert.equal(key === 'refitted' ? row.refitted : comparison[key].rank, scored.otherRank)
    }
    results.push(row)
  }
  return { source: hash(root + 'score.json'), results }
}
if (import.meta.main) {
  const result = audit()
  store('switches.json', JSON.stringify(result, null, 2) + '\n', process.argv.includes('--check'))
  console.table(
    result.results.map((r) => ({
      issue: r.issue,
      rank: r.rank,
      refit: r.refitted,
      ...r.comparison.staticUpdate,
    })),
  )
}
