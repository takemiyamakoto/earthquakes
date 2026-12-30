import { readFileSync, writeFileSync } from 'node:fs'
import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import assert from 'node:assert/strict'
import { prepare, folder } from './gate-data.mjs'
import { gateMaps } from '../src/gate-maps.ts'
import { mask } from '../src/learning.ts'

const read = (p) => JSON.parse(readFileSync(p))
export function rules(key) {
  const get = (k) => read(folder + key + '-' + k + '.json')
  const log = get(0),
    edge = get(16)
  const options = {
    log,
    edge,
    blend: { ...edge, interior: log.level },
    boundary: get('boundary'),
    protected: get('protected'),
  }
  for (const b of Object.values(options)) assert.equal(b.through, key === 'early' ? 2021 : 2023)
  return options
}
const file = folder + 'validation.json',
  chunks = 5
function part(chunk, names) {
  const candidates = rules('early'),
    { frame, daysUsed } = prepare('early', 2022)
  const result = {}
  function score(name, key, p, obs) {
    const selected = mask(p)
    const out = ((result[name] ??= {})[key] ??= [])
    for (const i of obs) out.push([selected[i], Math.log(p[i])])
  }
  for (const d of daysUsed) {
    if (Math.floor((d.t * chunks) / 730) !== chunk) continue
    const { q, row } = frame(d)
    score('reference', 'off', q, d.obs)
    for (const name of names) {
      const maps = gateMaps(q, row, candidates[name])
      for (const [k, p] of Object.entries(maps)) score(name, k, p, d.obs)
    }
  }
  return result
}
async function run() {
  const candidates = rules('early')
  const scores = {}
  const names = Object.keys(candidates)
  const parts = await Promise.all(
    Array.from({ length: chunks }, async (_, j) => {
      const { stdout } = await promisify(execFile)(
        process.execPath,
        [process.argv[1], 'chunk', String(j), ...names],
        { maxBuffer: 2e6 },
      )
      console.log('Validation block', j + 1)
      return JSON.parse(stdout)
    }),
  )
  function pool(name) {
    const out = {}
    for (const key of Object.keys(parts[0][name])) {
      const all = parts.flatMap((p) => p[name][key])
      assert.equal(all.length, 2482)
      out[key] = {
        hits: all.reduce((s, r) => s + r[0], 0),
        n: all.length,
        log: all.reduce((s, r) => s + r[1], 0) / all.length,
      }
    }
    return out
  }
  const reference = pool('reference')
  for (const name of names) scores[name] = pool(name)
  writeFileSync(file, JSON.stringify({ candidates, reference, scores }))
}
export function decision() {
  const { candidates, reference, scores } = read(file)
  assert.deepEqual(candidates, rules('early'))
  assert.deepEqual(Object.keys(candidates), Object.keys(scores))
  const previous = read('public/data/support-model.json').shift.results
  assert.equal(reference.off.hits, previous.off.hits)
  assert(Math.abs(reference.off.log - previous.off.log) < 1e-10, JSON.stringify(reference))
  const strict = ({ full, ...controls }) =>
    [...Object.values(previous), ...Object.values(controls)].every(
      (c) => c.hits < full.hits && c.log < full.log,
    )
  const merit = ({ full }) => full.log + (5 * full.hits) / full.n
  const [pick] = Object.keys(scores).sort(
    (a, b) => Number(strict(scores[b])) - Number(strict(scores[a])) || merit(scores[b]) - merit(scores[a]),
  )
  return { candidates, previous, scores, pick, strict: strict(scores[pick]) }
}
if (import.meta.main) {
  if (process.argv[2] === 'chunk')
    process.stdout.write(JSON.stringify(part(Number(process.argv[3]), process.argv.slice(4))))
  else {
    await run()
    const { scores, pick, strict } = decision()
    for (const [k, s] of Object.entries(scores)) {
      console.log(k)
      console.table(s)
    }
    console.log({ pick, strict })
  }
}
