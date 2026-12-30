import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { anchor, dir } from './warp-prefix.mjs'
import { design } from './warp-design.mjs'
import { rules } from './train-warp.mjs'
import { mask } from '../src/learning.ts'
import { maps } from '../src/warp-maps.ts'

const file = (i) => dir + 'validation-' + i + '.json'
function run(i) {
  const { days, scores: reference } = anchor('early', 2022)
  const field = design(2022),
    b = rules('early')[i]
  assert.equal(b.through, 2021)
  const scores = {}
  for (const row of days) {
    const result = maps(row.q, field(row.t), b, row.cut)
    for (const [key, p] of Object.entries(result)) {
      const top = mask(p),
        s = (scores[key] ??= { hits: 0, n: 0, log: 0 })
      for (const j of row.obs) {
        s.n++
        s.hits += top[j]
        s.log += Math.log(p[j])
      }
    }
  }
  for (const s of Object.values(scores)) {
    assert.equal(s.n, 2482)
    s.log /= s.n
  }
  writeFileSync(file(i), JSON.stringify({ b, scores, reference }))
  console.log(i, b.tail, b.emphasis, scores.full, scores.historical)
}
export function choice() {
  const candidates = rules('early')
  const previous = JSON.parse(readFileSync('public/data/gate-model.json')).validation
  const ref = previous.scores[previous.pick]
  const scores = candidates.map((b, i) => {
    const row = JSON.parse(readFileSync(file(i)))
    assert.deepEqual(row.b, b)
    for (const k of ['off', 'full']) assert.deepEqual(row.reference[k], ref[k])
    return row.scores
  })
  const pass = (s, base) => base.every((c) => s.full.hits > c.hits && s.full.log > c.log)
  const earlier = (s) => pass(s, [...Object.values(ref), ...Object.values(previous.previous)])
  const strict = (s) => earlier(s) && pass(s, [s.historical])
  const merit = (s) => s.full.log + (5 * s.full.hits) / s.full.n
  const [pick] = scores
    .map((_, i) => i)
    .sort(
      (a, b) =>
        Number(strict(scores[b])) - Number(strict(scores[a])) ||
        Number(earlier(scores[b])) - Number(earlier(scores[a])) ||
        merit(scores[b]) - merit(scores[a]),
    )
  return { candidates, reference: ref, scores, pick, strict: strict(scores[pick]) }
}
if (import.meta.main) {
  if (process.argv[2] === 'pool') {
    const { scores, pick, strict } = choice()
    console.log(scores[pick], { pick, strict })
  } else run(Number(process.argv[2]))
}
