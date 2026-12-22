// Two conditional questions. Where did an event fall? Within the same location
// and two-month period, which month? See docs/occurrence.md for interpretation.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import {
  R,
  dot,
  firstYear,
  months,
  parseCatalog,
  prepare,
  rad,
  route,
  wrap,
  xyz,
} from '../src/catalog.ts'
import { featuresAt } from '../src/manifolds.ts'

const calibration = (2021 - firstYear) * 12
const holdout = (2024 - firstYear) * 12
const nearKm = 100
const neighborKm = 200
const sum = (xs) => xs.reduce((a, b) => a + b, 0)
const round = (x) => Number(x.toFixed(9))
const variants = ['baseline', 'curvature', 'crossing', 'both']

// Area in a latitude band is proportional to the difference in sin(latitude).
// Allocate an integer number of cells per ring, then move the ring boundaries
// to make every cell exactly equal in spherical area. The poles are included.
export function grid(bands = 160) {
  const widths = Array.from({ length: bands }, (_, i) =>
    Math.round(2 * bands * Math.sin((Math.PI * (i + 0.5)) / bands)),
  )
  const size = sum(widths)
  const cells = [],
    rings = []
  for (const width of widths) {
    const start = cells.length
    const lat = Math.asin((2 * start + width) / size - 1) / rad
    rings.push({ lat, start, width })
    for (let j = 0; j < width; j++) {
      const point = xyz(lat, (360 * (j + 0.5)) / width - 180)
      cells.push({ point, lat, own: new Uint32Array(months), neighbors: new Uint32Array(months) })
    }
  }
  function index(lat, lon) {
    const y = Math.min(size - 1, Math.floor((size * (1 + Math.sin(lat * rad))) / 2))
    const ring = rings.find((r) => r.start + r.width > y)
    const col = Math.floor(((wrap(lon) + 180) * ring.width) / 360)
    return ring.start + Math.min(ring.width - 1, col)
  }
  return { cells, rings, index }
}

export function calendar(events, bands) {
  return populate(events, grid(bands))
}

function populate(events, { cells, rings, index }) {
  for (const e of events) cells[index(e.lat, e.lon)].own[e.month]++
  const cutoff = Math.cos(neighborKm / R)
  for (const source of cells) {
    if (!source.own.some(Boolean)) continue
    for (const ring of rings) {
      if (Math.abs(source.lat - ring.lat) * rad > neighborKm / R) continue
      for (let i = ring.start; i < ring.start + ring.width; i++) {
        const target = cells[i]
        if (source === target || dot(source.point, target.point) < cutoff) continue
        for (let m = 0; m < months; m++) target.neighbors[m] += source.own[m]
      }
    }
  }
  return cells
}

// Each conditional choice set is a list of {x: covariates, n: observed count,
// offset: log exposure}. Log probabilities account for every alternative.
function logProb(rows, beta) {
  const logits = rows.map(({ x, offset }) => x.reduce((s, value, j) => s + beta[j] * value, offset))
  const max = logits.reduce((a, b) => Math.max(a, b))
  const norm = max + Math.log(logits.reduce((s, v) => s + Math.exp(v - max), 0))
  return logits.map((v) => v - norm)
}

// Ridge-regularized conditional log likelihood. The negative Hessian is
// the sum of count-weighted covariate covariance matrices, plus the identity.
function objective(groups, beta, derivatives) {
  let value = -0.5 * beta.reduce((s, x) => s + x * x, 0)
  const g = beta.map((x) => -x)
  const h = beta.map((_, j) => beta.map((_, k) => Number(j === k)))
  for (const rows of groups) {
    const logP = logProb(rows, beta)
    const total = rows.reduce((s, r) => s + r.n, 0)
    const avg = beta.map(() => 0)
    for (let i = 0; i < rows.length; i++) {
      const { x, n } = rows[i]
      value += n * logP[i]
      if (!derivatives) continue
      const p = Math.exp(logP[i])
      for (let j = 0; j < x.length; j++) {
        g[j] += (n - total * p) * x[j]
        avg[j] += p * x[j]
        for (let k = 0; k <= j; k++) h[j][k] += total * p * x[j] * x[k]
      }
    }
    if (derivatives)
      for (let j = 0; j < beta.length; j++) {
        for (let k = 0; k <= j; k++) h[j][k] -= total * avg[j] * avg[k]
      }
  }
  return { value, g, h }
}

// Solve H d = g by Cholesky factorization of the positive definite curvature.
function direction(h, g) {
  for (let i = 0; i < g.length; i++) {
    for (let j = 0; j <= i; j++) {
      for (let k = 0; k < j; k++) h[i][j] -= h[i][k] * h[j][k]
      h[i][j] = i === j ? Math.sqrt(h[i][j]) : h[i][j] / h[j][j]
    }
    for (let j = 0; j < i; j++) g[i] -= h[i][j] * g[j]
    g[i] /= h[i][i]
  }
  for (let i = g.length - 1; i >= 0; i--) {
    for (let j = i + 1; j < g.length; j++) g[i] -= h[j][i] * g[j]
    g[i] /= h[i][i]
  }
  return g
}

export function fit(groups) {
  let beta = groups[0][0].x.map(() => 0)
  for (let i = 0; i < 50; i++) {
    const { value, g, h } = objective(groups, beta, true)
    const step = direction(h, g)
    assert(step.every(Number.isFinite))
    if (step.every((x) => Math.abs(x) < 1e-7)) return beta
    let next, nextValue
    for (let scale = 1; scale >= 1e-10; scale /= 2) {
      next = beta.map((b, j) => b + scale * step[j])
      nextValue = objective(groups, next, false).value
      if (nextValue > value) break
    }
    if (nextValue <= value) return beta
    beta = next
  }
  throw new Error('Occurrence calibration did not converge')
}

export function spatialTerms(cell, variant) {
  const { own, neighbors, field } = cell
  const x = [
    Math.log1p(sum(own.subarray(0, calibration))),
    Math.log1p(sum(neighbors.subarray(0, calibration))),
    Number(field.support),
  ]
  if (variant === 'curvature' || variant === 'both') x.push(Math.log1p(1000 * field.curvature))
  if (variant === 'crossing' || variant === 'both') x.push(Math.exp(-field.distance / nearKm))
  return x
}

const days = (m) => new Date(Date.UTC(firstYear, m + 1, 0)).getUTCDate()

// All covariates freeze before the start of *both* months. Conditioning on
// a cell's count in each pair removes its static propensity from the odds.
export function pair(cell, m, terms) {
  const lag = [cell.own[m - 1], cell.neighbors[m - 1]].map(Math.log1p)
  const x = lag.flatMap((l) => [l, ...terms.map((v) => v * l)])
  return [
    { x, n: cell.own[m], offset: Math.log(days(m)) },
    { x: x.map(() => 0), n: cell.own[m + 1], offset: Math.log(days(m + 1)) },
  ]
}

function score(cells, variant) {
  const space = [],
    time = [],
    later = []
  for (const [cellId, cell] of cells.entries()) {
    const x = spatialTerms(cell, variant)
    space.push({ x, n: sum(cell.own.subarray(calibration, holdout)), offset: 0 })
    for (let m = calibration; m < months; m += 2) {
      // A pair with two empty months has exactly zero conditional log score.
      if (!cell.own[m] && !cell.own[m + 1]) continue
      const rows = pair(cell, m, x)
      if (m < holdout) time.push(rows)
      else later.push({ cellId, rows, index: m - holdout })
    }
  }
  const weights = fit([space])
  const timing = fit(time)
  const spatial = Array(months - holdout).fill(0)
  const temporal = Array(months - holdout).fill(0)
  const occupied = { spatial: 0, temporal: 0 }
  let nearProbability = 0
  const locations = logProb(space, weights)
  const times = new Map()
  locations.forEach((lp, i) => {
    if (cells[i].field.distance <= nearKm) nearProbability += Math.exp(lp)
    for (let j = 0; j < spatial.length; j++) {
      const n = cells[i].own[j + holdout]
      spatial[j] += n * lp
      if (n > 0) occupied.spatial += lp
    }
  })
  for (const { cellId, rows, index } of later) {
    logProb(rows, timing).forEach((lp, j) => {
      times.set(cellId * months + index + j, lp)
      temporal[index + j] += rows[j].n * lp
      if (rows[j].n > 0) occupied.temporal += lp
    })
  }
  return {
    spatial,
    temporal,
    occupied,
    nearProbability,
    locations,
    times,
    coefficients: { spatial: weights.map(round), temporal: timing.map(round) },
  }
}

// Resample the same test pairs for each model. This describes variation across
// 12 blocks; it cannot account for calibration or surface-fitting uncertainty.
function bootstrap(delta, counts) {
  let seed = 2024
  const draws = Array.from({ length: 2000 }, () => {
    let score = 0,
      total = 0
    for (let i = 0; i < counts.length; i += 2) {
      seed = (seed * 16807) % 2147483647
      const j = 2 * Math.floor(((seed / 2147483647) * counts.length) / 2)
      score += delta[j] + delta[j + 1]
      total += counts[j] + counts[j + 1]
    }
    return score / total
  }).sort((a, b) => a - b)
  return [round(draws[50]), round(draws[1949])]
}

function summarize(scores, counts, occupied, key) {
  const base = scores.baseline[key]
  const result = { baseline: round(sum(base) / sum(counts)) }
  for (const variant of variants.slice(1)) {
    const delta = scores[variant][key].map((v, i) => v - base[i])
    result[variant] = {
      gain: round(sum(delta) / sum(counts)),
      occupied_gain: round((scores[variant].occupied[key] - scores.baseline.occupied[key]) / occupied),
      yearly: [0, 12].map((i) => round(sum(delta.slice(i, i + 12)) / sum(counts.slice(i, i + 12)))),
      monthly: delta.map((v, i) => round(v / counts[i])),
      interval: bootstrap(delta, counts),
    }
  }
  return result
}

// Attribute log score differences by epicenter after fitting. A cell can
// straddle a group boundary, so allocate its events individually.
function breakdown(test, { baseline, both }) {
  const groups = new Map()
  for (const { cell, month, group } of test) {
    const key = cell * months + month - holdout
    const row = groups.get(group) ?? { group, n: 0, last_six: 0, spatial: 0, temporal: 0 }
    row.n++
    if (month >= months - 6) row.last_six++
    row.spatial += both.locations[cell] - baseline.locations[cell]
    row.temporal += both.times.get(key) - baseline.times.get(key)
    groups.set(group, row)
  }
  return Array.from(groups.values(), ({ group, n, last_six, spatial, temporal }) => ({
    group,
    n,
    last_six,
    spatial: round(spatial),
    temporal: round(temporal),
  })).sort((a, b) => a.group - b.group)
}

export function analyze(cells, counts, occupied, fieldAt, test = []) {
  let supported_events = 0,
    near_events = 0,
    supported_cells = 0,
    near_cells = 0
  const mapped = cells.map((cell) => {
    const field = fieldAt(cell.point)
    assert(Number.isFinite(field.curvature) && field.curvature >= 0 && field.distance >= 0)
    const n = sum(cell.own.subarray(holdout))
    if (field.support) {
      supported_events += n
      supported_cells++
    }
    if (field.distance <= nearKm) {
      near_events += n
      near_cells++
    }
    return { ...cell, field }
  })
  const scores = Object.fromEntries(variants.map((v) => [v, score(mapped, v)]))
  return {
    groups: breakdown(test, scores),
    supported_events,
    near_events,
    supported_cells,
    near_cells,
    baseline_near_events: round(scores.baseline.nearProbability * sum(counts)),
    joint_near_events: round(scores.both.nearProbability * sum(counts)),
    spatial: summarize(scores, counts, occupied, 'spatial'),
    temporal: summarize(scores, counts, occupied, 'temporal'),
    coefficients: Object.fromEntries(variants.map((v) => [v, scores[v].coefficients])),
  }
}

const digest = (bytes) => createHash('sha256').update(bytes).digest('hex')
const path = (file) => new URL('../' + file, import.meta.url)
export function generate() {
  const csv = readFileSync(path('data/catalog.csv'))
  const geometry = readFileSync(path('public/data/early.json'))
  const model = JSON.parse(geometry)
  const events = parseCatalog(csv.toString('utf8'), [])
  assert.equal(model.catalog, digest(csv))
  assert.equal(model.test_start, '2021-01-01')
  assert.equal(model.train, events.filter((e) => e.month < calibration).length)
  const layout = grid()
  const cells = populate(events, layout)
  const exposure = (start, n) => {
    let events = 0,
      occupied = 0
    for (const cell of cells) {
      const count = sum(cell.own.subarray(start, start + n))
      events += count
      if (count) occupied++
    }
    return { events, cells: occupied }
  }
  const monthly = Array.from({ length: months - holdout }, (_, m) => exposure(m + holdout, 1))
  const counts = monthly.map((m) => m.events)
  const occupied = sum(monthly.map((m) => m.cells))
  const exposureOnly = counts.map((n, i) => {
    const m = holdout + i
    const other = i % 2 === 0 ? m + 1 : m - 1
    return n * Math.log(days(m) / (days(m) + days(other)))
  })
  assert(counts.every((n) => n > 0))
  const evaluate = (nodes) => {
    const level = prepare(nodes)[2]
    const test = events
      .filter((e) => e.month >= holdout)
      .map((e) => ({
        cell: layout.index(e.lat, e.lon),
        month: e.month,
        group: route(e.point, nodes)[2].id,
      }))
    return analyze(cells, counts, occupied, (p) => featuresAt(level, p), test)
  }
  return {
    catalog: model.catalog,
    geometry: digest(geometry),
    period: { fit: [firstYear, 2020], calibration: [2021, 2023], test: [2024, 2025] },
    cells: cells.length,
    cell_km: round(Math.sqrt((4 * Math.PI * R * R) / cells.length)),
    near_km: nearKm,
    neighbors_km: neighborKm,
    events: sum(counts),
    occupied,
    exposure_only: round(sum(exposureOnly) / sum(counts)),
    monthly,
    yearly: [0, 12].map((i) => exposure(holdout + i, 12)),
    ...evaluate(model.nodes),
    sensitivity: evaluate(model.nodes_no_ten),
  }
}

if (import.meta.main) {
  const out = generate()
  writeFileSync(path('public/data/occurrence.json'), JSON.stringify(out, null, 2) + '\n')
  for (const k of ['spatial', 'temporal'])
    console.log(
      k,
      'gains (nats/event)',
      variants.slice(1).map((v) => [v, out[k][v].gain]),
    )
}
