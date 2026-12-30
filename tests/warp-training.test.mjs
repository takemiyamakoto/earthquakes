import assert from 'node:assert/strict'
import { test } from 'node:test'
import { existsSync } from 'node:fs'
import { windowWeight } from '../src/warp-maps.ts'
import { verify, json, root } from '../scripts/warp-lock.mjs'

// The frozen prefix builder verifies the local training cache on import.
// Keep the lock, browser and map tests available in source-only checkouts.
const cache = existsSync('.cache/footprint/history.csv')
const archived = cache ? test : test.skip
const close = (a, b, tol = 1e-10) => assert(Math.abs(a - b) < tol, a + ' differs from ' + b)
archived(
  'the joint update centers the area derivative over competitors and likelihood over probabilities',
  async () => {
    const { stats, accumulate } = await import('../scripts/warp-moments.mjs')
    const q = Float64Array.of(0.31, 0.28, 0.2, 0.12, 0.06, 0.03, 0),
      obs = [0, 2],
      cut = 0.21
    const columns = Array.from({ length: 12 }, (_, k) => q.map((_, i) => Math.sin(i + 3 * k)))
    const s = stats()
    accumulate(s, { q, cut, obs }, columns, 0)
    const v = Float64Array.from({ length: 12 }, (_, k) => k / 12 - 0.5)
    const x = q.map((p, i) =>
      p ? windowWeight(Math.log(p / cut), 0) * columns.reduce((a, col, j) => a + v[j] * col[i], 0) : 0,
    )
    const w = q.map((p) => (p ? Math.exp(-0.5 * (Math.log(p / cut) / 0.45) ** 2) : 0))
    const sum = (f) => q.reduce((a, p, i) => a + f(p, i), 0)
    const dot = (u) => v.reduce((s, a, j) => s + a * u[j], 0)
    const quad = (h) =>
      v.reduce(
        (s, a, j) => s + a * v.reduce((t, b, k) => t + h[Math.max(j, k) * 12 + Math.min(j, k)] * b, 0),
        0,
      )
    const mu = sum((p, i) => p * x[i]),
      a = sum((_, i) => w[i] * x[i]) / sum((_, i) => w[i])
    close(
      dot(s.rg),
      sum((p, i) => (Number(obs.includes(i)) - 2 * p) * w[i] * (x[i] - a)),
    )
    close(quad(s.rh), 2 * sum((p, i) => p * w[i] * (x[i] - a) ** 2))
    close(quad(s.h), 2 * sum((p, i) => p * (x[i] - mu) ** 2))
    const log = (t) =>
      obs.reduce((s, i) => s + x[i] * t, 0) - 2 * Math.log(sum((p, i) => p * Math.exp(t * x[i])))
    const eps = 1e-5
    close(dot(s.g), (log(eps) - log(-eps)) / (2 * eps), 1e-9)
  },
)
archived('a common score shift cannot buy either coverage or probability', async () => {
  const { stats, accumulate } = await import('../scripts/warp-moments.mjs')
  const s = stats(),
    q = Float64Array.of(0.28, 0.25, 0.24, 0.23)
  accumulate(
    s,
    { q, obs: [0, 2], cut: 0.25 },
    Array.from({ length: 12 }, () => q.map(() => 1)),
    0,
  )
  for (const v of [s.g, s.rg, s.h, s.rh]) for (const x of v) close(x, 0)
})
test('time windows, transfer and motion model are locked before the new replay', () => {
  verify()
  const { model, validation: v } = json(root + 'model.json')
  assert.deepEqual([model.through, model.n], [2023, 9857])
  const earlier = json('public/data/gate-model.json').validation
  assert.deepEqual(v.reference, earlier.scores[earlier.pick])
  for (const [i, c] of v.candidates.entries()) {
    assert.deepEqual([c.through, c.n], [2021, 7375])
    assert.equal(v.scores[i].full.n, 2482)
  }
  for (const b of [...v.candidates, model]) {
    if (b.folds) {
      const sum = (k) => b.folds.reduce((a, v) => a + v[k], 0)
      close(b.scale, Math.max(0, Math.min(1, sum('linear') / sum('quadratic'))))
      assert.equal(b.folds.length, b.through === 2021 ? 3 : 4)
    }
  }
  const previous = [...Object.values(v.reference), ...Object.values(earlier.previous)]
  const merit = (s) => s.full.log + (5 * s.full.hits) / s.full.n
  const grade = (s) => {
    if (previous.some((c) => s.full.hits <= c.hits || s.full.log <= c.log)) return 0
    return s.full.hits > s.historical.hits && s.full.log > s.historical.log ? 2 : 1
  }
  const [best] = v.scores.slice().sort((a, b) => grade(b) - grade(a) || merit(b) - merit(a))
  assert.equal(v.pick, v.scores.indexOf(best))
  assert.equal(v.strict, grade(best) === 2)
  assert.deepEqual([model.tail, model.emphasis], [v.candidates[v.pick].tail, v.candidates[v.pick].emphasis])
})
