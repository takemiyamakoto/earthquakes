// Pre-2024 diagnostic. From the repository root, after prepare-trust:
// node scripts/recurrence-check.mjs [directory containing rolling trust snapshots]
// A cell occupied twice in two years can mean recurrence or one sequence.
// The snapshots contain no time or identity within a pair to distinguish them.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'

const directory = process.argv[2] ?? '.cache/footprint/trust'
const n = 73336
const k = Math.ceil(0.05 * n)
const ridge = 100
const start = 2002
const validation = 2016
const end = 2022
const trainingRows = n * ((validation - start) / 2)
const rows = n * ((end - start) / 2 + 1)
const history = new Float64Array(rows)
const counts = new Float64Array(rows)
const features = ['bias', 'logDensity', 'squared', 'localContrast', 'activePairs', 'excess']
const geometry = ['direct', 'deformation', 'dominance', 'deep', 'dip', 'bend', 'directByDensity']
const maps = ['activity', 'flat', '3d']
const width = features.length + geometry.length
const design = Object.fromEntries(
  maps.map((name) => [name, new Float64Array(rows * (name === 'activity' ? features.length : width))]),
)
const sum = (x) => x.reduce((a, b) => a + b, 0)
const bound = (x) => Math.max(-3, Math.min(3, x))

// A cell and its eight nearest grid neighbors by ring and longitude.
// Match the nearest longitude when the adjacent ring has a different width.
function neighborhoods() {
  const rings = []
  let first = 0
  for (let r = 0; r < 240; r++) {
    const size = Math.round(480 * Math.sin((Math.PI * (r + 0.5)) / 240))
    rings.push({ first, size })
    first += size
  }
  assert.equal(first, n)
  const result = []
  for (const [r, ring] of rings.entries()) {
    for (let j = 0; j < ring.size; j++) {
      const ids = []
      for (const other of rings.slice(Math.max(0, r - 1), r + 2)) {
        const center = Math.floor(((j + 0.5) * other.size) / ring.size)
        for (const d of [-1, 0, 1]) ids.push(other.first + ((center + d + other.size) % other.size))
      }
      result.push(ids)
    }
  }
  return result
}

function snapshot(issue, kind) {
  assert(issue >= start && issue <= end && issue % 2 === 0)
  const s = JSON.parse(readFileSync(join(directory, issue + '-' + kind + '.json'), 'utf8'))
  assert.equal(s.issue, issue)
  assert.equal(s.fitted_through, issue - 1)
  assert.equal(s.fixed, kind === 'flat')
  for (const p of [s.history, s.geometry, s.initial]) {
    assert.equal(p.length, n)
    assert(p.every((v) => Number.isFinite(v) && v > 0))
    assert(Math.abs(sum(p) - 1) < 1e-6)
  }
  assert.equal(s.context.length, n)
  assert.equal(s.counts.length, n)
  assert(s.counts.every((y) => Number.isSafeInteger(y) && y >= 0))
  return s
}

function prepare() {
  const neighbors = neighborhoods()
  const active = new Float64Array(n)
  const excess = new Float64Array(n)
  for (let issue = start; issue <= end; issue += 2) {
    const flat = snapshot(issue, 'flat')
    const real = snapshot(issue, '3d')
    assert.deepEqual(real.history, flat.history)
    assert.deepEqual(real.counts, flat.counts)
    const pairs = (issue - start) / 2
    const offset = n * pairs
    const h = real.history
    history.set(h, offset)
    counts.set(real.counts, offset)
    for (let i = 0; i < n; i++) {
      const row = offset + i
      const local = neighbors[i].reduce((s, j) => s + h[j], 0) / neighbors[i].length
      const x = bound(Math.log(h[i] * n) / 3)
      // Two empty pairs of shrinkage. Only finished pairs inform recurrence.
      const base = [
        1,
        x,
        x * x,
        bound(Math.log(h[i] / local)),
        active[i] / (pairs + 2),
        bound(Math.log1p(excess[i] / (pairs + 2))),
      ]
      design.activity.set(base, row * features.length)
      for (const s of [flat, real]) {
        const d = bound(3 * Math.log(s.geometry[i] / h[i]))
        const shift = bound(8 * Math.log(s.geometry[i] / s.initial[i]))
        const c = s.context[i]
        const a = design[s.fixed ? 'flat' : '3d']
        a.set(base, row * width)
        a.set([d, shift, c[9], c[3], c[4], c[5], bound(d * x)], row * width + base.length)
      }
    }
    for (let i = 0; i < n; i++) {
      const y = real.counts[i]
      active[i] += Number(y > 0)
      excess[i] += Math.max(0, y - 1)
    }
  }
  assert.equal(sum(counts.subarray(0, trainingRows)), 45165)
  assert.equal(sum(counts.subarray(trainingRows)), 24665)
  for (const a of Object.values(design)) assert(a.every(Number.isFinite))
}

function linear(x, row, beta) {
  let z = 0
  const offset = row * beta.length
  for (let j = 0; j < beta.length; j++) z += beta[j] * x[offset + j]
  return z
}

// Positive definite information matrix, solved by Cholesky decomposition.
function solve(a, b) {
  for (let i = 0; i < b.length; i++) {
    for (let j = 0; j <= i; j++) {
      for (let l = 0; l < j; l++) a[i][j] -= a[i][l] * a[j][l]
      a[i][j] = i === j ? Math.sqrt(a[i][j]) : a[i][j] / a[j][j]
    }
    for (let j = 0; j < i; j++) b[i] -= a[i][j] * b[j]
    b[i] /= a[i][i]
  }
  for (let i = b.length - 1; i >= 0; i--) {
    for (let j = i + 1; j < b.length; j++) b[i] -= a[j][i] * b[j]
    b[i] /= a[i][i]
  }
  assert(b.every(Number.isFinite))
  return b
}

// Logistic occupancy on all cells. Conditional Poisson on excess counts in
// occupied cells. The likelihood sums over training rows with L2 on slopes.
function fit(x, excess) {
  const m = x.length / rows
  let beta = new Float64Array(m)
  const occupied = counts.subarray(0, trainingRows).filter((v) => v > 0)
  beta[0] = excess
    ? Math.log(sum(occupied) / occupied.length - 1)
    : Math.log(occupied.length / (trainingRows - occupied.length))
  function step(b, derivative) {
    let loss = 0
    const g = new Float64Array(m)
    const a = Array.from({ length: m }, () => new Float64Array(m))
    for (let j = 1; j < m; j++) {
      loss += 0.5 * ridge * b[j] ** 2
      a[j][j] = ridge
      g[j] = -ridge * b[j]
    }
    for (let r = 0; r < trainingRows; r++) {
      if (excess && !counts[r]) continue
      const y = excess ? counts[r] - 1 : Number(counts[r] > 0)
      const z = linear(x, r, b)
      const e = Math.exp(z)
      loss += (excess ? e : Math.log1p(e)) - y * z
      if (!derivative) continue
      const mean = excess ? e : e / (1 + e)
      const variance = excess ? e : mean * (1 - mean)
      for (let i = 0; i < m; i++) {
        const xi = x[r * m + i]
        g[i] += xi * (y - mean)
        for (let j = 0; j <= i; j++) a[i][j] += xi * variance * x[r * m + j]
      }
    }
    return { loss, direction: derivative && solve(a, g) }
  }
  for (let iter = 0; iter < 30; iter++) {
    const { loss, direction } = step(beta, true)
    if (Math.max(...direction.map(Math.abs)) < 1e-6) return beta
    let rate = 1
    while (rate > 1e-8) {
      const next = beta.map((v, j) => v + rate * direction[j])
      if (step(next, false).loss <= loss + 1e-8) {
        beta = next
        break
      }
      rate /= 2
    }
    assert(rate > 1e-8)
  }
  throw new Error('Regression failed to converge')
}

function evaluate(label, predict) {
  const periods = []
  for (let row = trainingRows; row < rows; row += n) {
    const q = history.subarray(row, row + n)
    const p = Float64Array.from(q, (_, i) => predict(row + i))
    assert(p.every((v) => v > 0 && Number.isFinite(v)))
    const ratio = sum(q) / sum(p)
    const order = Array.from(p.keys()).sort((a, b) => p[b] - p[a] || a - b)
    const scores = { issue: start + 2 * (row / n), events: 0, hits: 0, active: 0, activeHits: 0, logGain: 0 }
    for (const [rank, i] of order.entries()) {
      const y = counts[row + i]
      scores.events += y
      scores.active += Number(y > 0)
      scores.logGain += y * Math.log((ratio * p[i]) / q[i])
      if (rank < k) {
        scores.hits += y
        scores.activeHits += Number(y > 0)
      }
    }
    periods.push(scores)
  }
  const total = { issue: 'all' }
  for (const key of Object.keys(periods[0]).slice(1)) total[key] = sum(periods.map((s) => s[key]))
  return [...periods, total].map((s) => ({ model: label, ...s, logGain: +(s.logGain / s.events).toFixed(7) }))
}

prepare()
const results = evaluate('history', (i) => history[i])
for (const name of maps) {
  const x = design[name]
  const occupancy = fit(x, false)
  const extra = fit(x, true)
  results.push(
    ...evaluate(name, (r) => (1 + Math.exp(linear(x, r, extra))) / (1 + Math.exp(-linear(x, r, occupancy)))),
  )
}
console.table(results)
