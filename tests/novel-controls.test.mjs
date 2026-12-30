import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { dailyNames, eligible, names, priorCells, staticNames } from '../scripts/novel-controls.mjs'
import { Cells } from '../src/outlook.ts'

test('the novelty controls cover all archived daily models and six distinct static references', () => {
  const old = JSON.parse(readFileSync(new URL('../public/data/response-score.json', import.meta.url)))
  assert.equal(new Set(names).size, 17)
  assert.deepEqual(names, [...dailyNames, ...staticNames])
  for (const sample of ['all', 'first', 'withoutTen'])
    assert.deepEqual(dailyNames, Object.keys(old.replay[sample]).filter((k) => k !== 'events'))
  for (const k of staticNames) assert(old.static.models[k === 'stableMuted' ? 'muted' : k])
  assert.equal(old.replay.first.events, 4175)
  assert.equal(old.replay.all.events, 6382)
  assert.equal(old.replay.withoutTen.events, 3406)
})

test('monthly eligibility is frozen before the entire UTC batch and resets across quiet days', () => {
  const before = priorCells()
  const firstDay = before(Date.UTC(2024, 0, 28), [7, 7, 12])
  assert.deepEqual(firstDay, new Set())
  assert.deepEqual(before(Date.UTC(2024, 0, 30), [8, 7, 8]), new Set([7, 12]))
  assert.deepEqual(before(Date.UTC(2024, 0, 31), [5]), new Set([7, 8, 12]))
  assert.deepEqual(before(Date.UTC(2024, 1, 3), [7, 12]), new Set())
  assert.deepEqual(firstDay, new Set())
  assert.throws(() => before(Date.UTC(2024, 1, 3), []))
  assert.throws(() => before(Date.UTC(2024, 1, 4, 1), []))
  assert.throws(() => before(Date.UTC(2024, 0, 29), []))
})

test('eligible maps keep 3,667 places, renormalize remaining mass and break ties by cell number', () => {
  const n = new Cells(240).n
  const p = new Float64Array(n).fill(1 / (n + 5))
  p[42] *= 5
  p[n - 1] *= 2
  const original = p.slice()
  const blocked = new Set([0, 1, 42, 100, 5888])
  const { selected, mass } = eligible(p, blocked)
  assert.deepEqual(p, original)
  assert.equal(selected.reduce((a, b) => a + b), 3667)
  assert.equal(selected[n - 1], 1)
  for (const i of blocked) assert.equal(selected[i], 0)
  assert.equal(selected[3669], 1)
  assert.equal(selected[3670], 0)
  assert(Math.abs(mass - (n - 4) / (n + 5)) < 1e-10)
  assert(Math.abs(p.reduce((s, x, i) => s + (blocked.has(i) ? 0 : x / mass), 0) - 1) < 1e-10)
  assert.throws(() => eligible(Float64Array.of(0.5, 0.5), new Set([0, 1])))
  assert.throws(() => eligible(Float64Array.of(0.5, NaN), new Set()))
  assert.throws(() => eligible(Float64Array.of(0.5, 0.5), new Set([-1])))
})
