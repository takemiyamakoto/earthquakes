import { readFileSync, writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { prefix } from './support-sample.mjs'
import { folder } from './support-prior.mjs'
import { maps } from '../src/support-maps.ts'
import { mask } from '../src/learning.ts'

const read = (name) => JSON.parse(readFileSync(folder + name + '.json'))
const years = [2016, 2018, 2020, 2022]
const fits = () => [read('early-0'), read('early-20')]
function run(year) {
  assert(years.includes(year))
  const { frame, daysUsed } = prefix('early', year)
  const rules = fits()
  const scores = rules.map(() => ({}))
  for (const { obs, p, t } of daysUsed) {
    const encode = frame(t)
    for (const [j, b] of rules.entries()) {
      const all = maps(p, encode, b)
      for (const [name, map] of Object.entries(all)) {
        const active = mask(map)
        const s = (scores[j][name] ??= { n: 0, hits: 0, log: 0 })
        for (const i of obs) {
          s.n++
          s.hits += active[i]
          s.log += Math.log(map[i])
        }
      }
    }
    if (t % 200 === 0) console.log(year, t, new Date().toISOString())
  }
  writeFileSync(folder + 'validation-' + year + '.json', JSON.stringify({ year, scores, rules }))
}
export function pool() {
  const rules = fits()
  const windows = years.map((y) => read('validation-' + y))
  const scores = rules.map((rule, i) => {
    const out = {}
    for (const w of windows) {
      assert.deepEqual(w.rules, rules)
      for (const [k, v] of Object.entries(w.scores[i])) {
        const s = (out[k] ??= { n: 0, hits: 0, log: 0 })
        for (const field of ['n', 'hits', 'log']) s[field] += v[field]
      }
    }
    for (const v of Object.values(out)) {
      assert.equal(v.n, 9857)
      v.log /= v.n
    }
    return { tilt: rule.tilt, ...out }
  })
  const previous = JSON.parse(readFileSync('public/data/calibrated-model.json')).validation.results[0]
  function pass(s) {
    return [previous, s.refitted, s.off, s.staticUpdate, s.unsigned].every(
      (c) => c.hits < s.full.hits && c.log < s.full.log,
    )
  }
  const merit = (s) => s.full.log + (5 * s.full.hits) / s.full.n
  const order = [...scores].sort((a, b) => Number(pass(b)) - Number(pass(a)) || merit(b) - merit(a))
  return {
    rules,
    scores,
    previous,
    pick: order[0].tilt,
    strict: pass(order[0]),
    windows: windows.map(({ year, scores }) => ({ year, scores })),
  }
}
if (import.meta.main) {
  if (process.argv[2] === 'pool') {
    const { scores, pick, strict } = pool()
    for (const s of scores) console.table(s)
    console.log({ pick, strict })
  } else run(+process.argv[2])
}
