// Build unmodified, movement-off anchor maps for pre-2024 origins only.
// Keep every cell. No approximation to the area cutoff is needed.
import assert from 'node:assert/strict'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { serialize, deserialize } from 'node:v8'
import { prepare } from './gate-data.mjs'
import { gateMaps } from '../src/gate-maps.ts'
import { mask } from '../src/learning.ts'
import { hashes } from './novel-prepare.mjs'
export const dir = '.cache/footprint/warp/'
export const years = [2016, 2018, 2020, 2022]
const source = 'public/data/gate-model.json'
const stamp = hashes([source, 'scripts/warp-prefix.mjs', 'public/data/gate-lock.json'])
const { validation, model } = JSON.parse(readFileSync(source))
const file = (key, y) => dir + key + y + '.dat'
export function anchor(key, y) {
  const r = deserialize(readFileSync(file(key, y)))
  assert.deepEqual([r.key, r.y, r.stamp], [key, y, stamp])
  return r
}
function run(key, y) {
  assert(years.includes(y) && ['early', 'models'].includes(key))
  mkdirSync(dir, { recursive: true })
  const b = key === 'early' ? validation.candidates[validation.pick] : model
  assert.equal(b.through, key === 'early' ? 2021 : 2023)
  const { daysUsed, frame } = prepare(key, y)
  const days = [],
    scores = { full: { n: 0, hits: 0, log: 0 }, off: { n: 0, hits: 0, log: 0 } }
  for (const d of daysUsed) {
    const { q, row } = frame(d)
    const maps = gateMaps(q, row, b)
    let cut = 1
    for (const name of ['off', 'full']) {
      const p = maps[name],
        inside = mask(p)
      if (name === 'off') for (let i = 0; i < p.length; i++) if (inside[i]) cut = Math.min(cut, p[i])
      for (const i of d.obs) {
        scores[name].n++
        scores[name].hits += inside[i]
        scores[name].log += Math.log(p[i])
      }
    }
    days.push({ t: d.t, obs: d.obs, q: maps.off, cut })
  }
  for (const k of ['full', 'off']) {
    const s = scores[k]
    s.log /= s.n
    if (key === 'early' && y === 2022) assert.deepEqual(s, validation.scores[validation.pick][k])
  }
  writeFileSync(file(key, y), serialize({ key, y, stamp, days, scores }))
  console.log('anchor', key, y, scores)
}
if (import.meta.main) run(process.argv[2], +process.argv[3])
