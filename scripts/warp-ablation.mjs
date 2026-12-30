// Retrospective development diagnostic. Does not participate in model choice.
import assert from 'node:assert/strict'
import { anchor } from './warp-prefix.mjs'
import { design } from './warp-design.mjs'
import { root, json, verify } from './warp-lock.mjs'
import { maps } from '../src/warp-maps.ts'
import { mask } from '../src/learning.ts'

verify()
const { validation: v } = json(root + 'model.json')
const rule = v.candidates[v.pick]
assert.equal(rule.through, 2021)
const { days } = anchor('early', 2022)
const field = design(2022)
const lean = { ...rule, weights: [0, 0, ...rule.weights.slice(2)] }
const result = {
  full: { hits: 0, n: 0, log: 0 },
  historical: { hits: 0, n: 0, log: 0 },
}
for (const row of days) {
  const both = maps(row.q, field(row.t), lean, row.cut)
  for (const [k, p] of Object.entries(both)) {
    const s = result[k]
    const top = mask(p)
    for (const j of row.obs) {
      s.n++
      s.hits += top[j]
      s.log += Math.log(p[j])
    }
  }
}
for (const s of Object.values(result)) {
  assert.equal(s.n, v.scores[v.pick].full.n)
  s.log /= s.n
}
console.table({ ...v.scores[v.pick], ten: result.full, six: result.historical })
