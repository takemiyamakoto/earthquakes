// Project the twelve possible movements once per week. Reuse each
// prefix's fitted geometry for both its development and refit baselines.
import { readFileSync, writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { serialize, deserialize } from 'node:v8'
import { Cells } from '../src/outlook.ts'
import { day } from '../src/feed.ts'
import { warpField, width, stationary } from '../src/warp-field.ts'
import { prior } from './clean-prior.mjs'
import { prehistory } from './support-prior.mjs'
import { errors } from './warp-prior.mjs'
import { loadPrefix } from './response-inputs.mjs'
import { earlier, hashes } from './novel-prepare.mjs'
import { dir, years } from './warp-prefix.mjs'
const file = (y) => dir + 'field' + y + '.dat'
const coverage = (y) => '.cache/footprint/conditional/quality-' + y + '.bin'
const signature = (y) =>
  hashes([
    'src/warp-field.ts',
    'scripts/warp-design.mjs',
    'scripts/warp-prior.mjs',
    coverage(y),
    dir + 'errors-' + y + '.bin',
    'public/data/gate-lock.json',
  ])
function build(y) {
  assert(years.includes(y))
  const cells = new Cells(240),
    start = Date.UTC(y, 0),
    end = Date.UTC(y + 2, 0)
  const { fit } = loadPrefix(y)
  const reports = earlier().filter((e) => e.time >= start - 91 * day && e.time < end)
  const quality = new Float32Array(Uint8Array.from(readFileSync(coverage(y))).buffer)
  const frame = warpField(cells, fit, reports, start, {
    history: prehistory(y),
    reporting: prior(y, cells),
    quality,
    errors: errors(y),
  })
  const weeks = []
  for (let time = start; time < end; time += 7 * day) {
    const { modes } = frame(time)
    const keep = modes.slice(time === start ? 0 : stationary).map((m) => m.projection)
    weeks.push(keep)
  }
  writeFileSync(file(y), serialize({ signature: signature(y), weeks }))
  console.log('weekly projections', y, weeks.length)
}
export function design(y) {
  const { weeks, signature: s } = deserialize(readFileSync(file(y)))
  assert.deepEqual(signature(y), s)
  const base = weeks[0].slice(0, stationary)
  return (t) => {
    const k = Math.floor(t / 7)
    const columns = k === 0 ? weeks[0] : [...base, ...weeks[k]]
    assert.equal(columns.length, width)
    return columns
  }
}
if (import.meta.main) build(Number(process.argv[2]))
