// Earlier issues only. Cache the undeformed first-event exposure and the
// rolling directions. No fitting step consumes the 2024–25 catalog.
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { serialize, deserialize } from 'node:v8'
import assert from 'node:assert/strict'
import { years } from './response-prepare.mjs'
import { load } from './novel-validate.mjs'
import { build, hashes, inputs } from './novel-prepare.mjs'
import { labels } from './clean-labels.mjs'
import { issue, stride } from '../src/novel.ts'
import { day } from '../src/feed.ts'
export const dir = '.cache/footprint/clean/'
const hash = hashes([
  ...inputs,
  'scripts/clean-prefix.mjs',
  'scripts/clean-labels.mjs',
  'scripts/novel-validate.mjs',
])
const path = (year, key) => dir + key + year + '.cache'
function collect(year, key) {
  const targets = labels(year)
  const base = load(key, 'edge', 'novel')
  const { frame, days, background } = build(year, key)
  const daysUsed = [],
    turns = []
  const start = Date.UTC(year, 0)
  let cursor = 0
  for (let t = 0; t < days.length - 1; t++) {
    const outcomes = days[t].observed.map((i) => {
      const r = targets[cursor++]
      assert.equal(r.cell, i)
      assert.equal(((r.time - start) / day) | 0, t)
      return r
    })
    const obs = outcomes.filter((r) => r.first && !r.ten).map((r) => r.cell)
    if (!obs.length) continue
    const f = frame(t)
    const k = Math.floor(t / stride)
    turns[k] ??= f.directions.slice(2).map((d) => d.theta)
    for (const i of obs) assert(!f.seen.has(i))
    daysUsed.push({ t, k, obs, p: issue(f, base, true, true) })
    if (t % 200 === 0) console.log(year, t, new Date().toISOString())
  }
  assert.equal(cursor, targets.length)
  writeFileSync(path(year, key), serialize({ daysUsed, turns, background, base, hash }))
  console.log('cached', key, year, cursor, daysUsed.length, new Date().toISOString())
}
export function cached(year, key) {
  assert(years.includes(year) && ['early', 'models'].includes(key))
  const data = deserialize(readFileSync(path(year, key)))
  assert.deepEqual(data.hash, hash)
  assert.deepEqual(data.base, load(key, 'edge', 'novel'))
  return data
}
if (import.meta.main) {
  mkdirSync(dir, { recursive: true })
  const [key, ...windows] = process.argv.slice(2)
  assert(['early', 'models'].includes(key))
  for (const y of windows.length ? windows.map(Number) : years) collect(y, key)
}
