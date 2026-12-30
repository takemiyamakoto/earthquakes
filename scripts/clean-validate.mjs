// Development only: 2016–23 with update coefficients from 2004–15.
import { readFileSync, writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { plans } from './train-clean.mjs'
import { dir } from './clean-prefix.mjs'
import { windowData } from './clean-sample.mjs'
import { mask } from '../src/learning.ts'
import { scoreMap } from '../src/clean-geometry.ts'
const windows = [2016, 2018, 2020, 2022]
const json = (path) => JSON.parse(readFileSync(dir + path + '.json'))
const keys = Object.keys(plans)
const rules = () => Object.fromEntries(keys.map((k) => [k, json('early-' + k)]))
const methods = ['base', ...keys.flatMap((k) => [k, k + 'Off', k + 'Fixed'])]
const empty = () => Object.fromEntries(methods.map((k) => [k, { events: 0, hits: 0, log: 0 }]))
function check(year) {
  assert(windows.includes(year))
  const fits = rules()
  const { daysUsed, basis, period } = windowData(year, 'early')
  const scores = empty()
  let last = -1,
    dirs
  for (const { k, obs, p, t } of daysUsed) {
    if (k !== last) {
      last = k
      dirs = period(k)
    }
    function compare(name, map) {
      const selected = mask(map)
      const s = scores[name]
      for (const i of obs) {
        s.events++
        s.hits += selected[i]
        s.log += Math.log(map[i])
      }
    }
    compare('base', p)
    for (const name of keys) {
      const { model, fixed } = fits[name]
      compare(name, scoreMap(basis, dirs, p, model))
      compare(name + 'Off', scoreMap(basis, dirs, p, model, true))
      compare(name + 'Fixed', scoreMap(basis, dirs, p, fixed))
    }
    if (t % 200 === 0) console.log('validation', year, t, new Date().toISOString())
  }
  writeFileSync(dir + 'validation-' + year + '.json', JSON.stringify({ year, fits, scores }))
}
export function pool() {
  const total = empty()
  const years = {}
  for (const y of windows) {
    const { fits, scores } = json('validation-' + y)
    assert.deepEqual(fits, rules())
    for (const k of methods) {
      const row = scores[k]
      for (const field of ['hits', 'log', 'events']) total[k][field] += row[field]
      row.log /= row.events
    }
    years[y] = scores
  }
  for (const k of methods) {
    assert.equal(total[k].events, 9857)
    total[k].log /= total[k].events
  }
  const passes = keys.filter((k) =>
    ['base', k + 'Off', k + 'Fixed'].every(
      (name) => total[k].hits > total[name].hits && total[k].log > total[name].log,
    ),
  )
  const objective = (k) => total[k].log + (5 * total[k].hits) / total[k].events
  const pick = (passes.length ? [...passes] : [...keys]).sort((a, b) => objective(b) - objective(a))[0]
  return { years, total, passes, pick, fits: rules() }
}
if (import.meta.main) {
  if (process.argv[2] === 'pool') {
    const { total, pick, passes } = pool()
    console.table(total)
    console.log({ pick, passes })
  } else check(+process.argv[2])
}
