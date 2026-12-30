// Makoto Learn fits each conditional Newton step. The first two blocks
// calibrate the fixed forecast. Freeze those before fitting movement.
import { execFileSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { trainYears, training, folder } from './gate-data.mjs'
import { compress } from './train-novel.mjs'
import { clamp, boundary, context, validatePolicy } from '../src/gate-policy.ts'
const vec = (n) => new Float64Array(n)
const bin = process.env.CLEAN_MAKOTO ?? 'research/response/target/release/response'
function regress(h, g) {
  const [b] = JSON.parse(execFileSync(bin, [], { input: JSON.stringify([compress(h, g)]) }))
  return b.slice(1)
}
// With a bounded step, fix outward-pointing coordinates at their
// respective boundaries and let the learner refit the free directions.
function solve(h, g, b, bounded) {
  const d = b.length,
    delta = vec(d)
  for (let pass = 0; pass < (d === 24 ? 3 : 2); pass++)
    for (let a = 0; a < d; a += 12) {
      const H = vec(144),
        r = vec(12),
        locked = new Uint8Array(12)
      for (let j = 0; j < 12; j++) {
        const k = a + j
        r[j] = g[k]
        for (let t = 0; t < d; t++) r[j] -= h[k * d + t] * delta[t]
        const fixed = bounded && ((b[k] + delta[k] <= 0 && r[j] <= 0) || (b[k] + delta[k] >= 1 && r[j] >= 0))
        if (fixed) {
          locked[j] = 1
          r[j] = 0
          H[13 * j] = 1
        } else for (let t = 0; t <= j; t++) if (t === j || !locked[t]) H[12 * j + t] = h[k * d + a + t]
      }
      const step = regress(H, r)
      for (let j = 0; j < 12; j++) {
        const k = a + j
        delta[k] += step[j]
        if (bounded) delta[k] = Math.min(1 - b[k], Math.max(-b[k], delta[k]))
      }
    }
  for (let j = 0; j < d; j++) {
    if (bounded) b[j] = Math.max(0, Math.min(1, b[j] + delta[j]))
    else b[j] += 0.85 * Math.min(0.8, Math.max(-0.8, delta[j]))
  }
}
function fit(blocks, tilt, stage, prior = 0) {
  const d = stage === 'level' ? 24 : 12,
    b = vec(d),
    mu = vec(d),
    weights = vec(1024)
  const active = stage !== 'level'
  const penalty = (active ? 0.00015 : 0.004) * (tilt ? 1.6 : 1)
  for (let it = 0; it < (active ? 2 : 3); it++) {
    const h = vec(d * d),
      g = vec(d)
    let sum = 0
    for (const { days, design: x, w, edge, offset } of blocks)
      for (let a = 0; a < days.length; a++) {
        const [start, n] = days[a],
          first = start + n,
          end = days[a + 1]?.[0] ?? w.length
        mu.fill(0)
        let z = 0,
          obs = 0
        for (let i = start; i < end; i++) {
          const mass = 1 + tilt * edge[i] ** 2
          const j = i * d
          if (i < first) {
            for (let k = 0; k < d; k++) g[k] += mass * x[j + k]
            obs += mass
          } else {
            let v = 0
            for (let k = 0; k < d; k++) v += b[k] * x[j + k]
            z += weights[i - first] = mass * w[i] * Math.exp(offset[i] + clamp(v))
          }
        }
        sum += obs
        for (let i = first; i < end; i++) {
          const prob = weights[i - first] / z,
            m = d * i
          for (let j = 0; j < d; j++) {
            const u = x[m + j] * prob
            if (!u) continue
            mu[j] += u
            const value = obs * u
            for (let k = 0; k <= j; k++) h[j * d + k] += value * x[m + k]
          }
        }
        for (let j = 0; j < d; j++) {
          g[j] -= obs * mu[j]
          for (let k = 0; k <= j; k++) h[j * d + k] -= obs * mu[j] * mu[k]
        }
      }
    for (let j = 0; j < d; j++) {
      g[j] = g[j] / sum - penalty * (b[j] - prior) - (active ? 0.00001 : 0)
      for (let k = 0; k <= j; k++) h[k * d + j] = h[j * d + k] = h[j * d + k] / sum + (j === k ? penalty : 0)
    }
    solve(h, g, b, active)
    assert(b.every(Number.isFinite))
  }
  return [...b]
}
function stage(blocks, field, level, gate) {
  for (const block of blocks) {
    const { x, w, edge } = block
    const d = field === 'level' ? 24 : 12
    const out = (block.design = new Float32Array(w.length * d))
    const base = (block.offset = vec(w.length))
    for (let i = 0; i < w.length; i++) {
      const p = 36 * i,
        k = d * i
      if (field === 'level') {
        for (let j = 0; j < 24; j++) out[k + j] = x[p + j]
        continue
      }
      let l = 0
      for (let j = 0; j < 24; j++) l += x[p + j] * level[j]
      base[i] = clamp(l)
      if (field === 'gate') {
        for (let j = 0; j < 12; j++) out[k + j] = x[p + 24 + j]
      } else {
        let h = 0,
          r = 0
        for (let j = 0; j < 6; j++) h += x[p + 24 + j] * gate[j]
        for (let j = 6; j < 12; j++) r += x[p + 24 + j] * gate[j]
        const a = x[p + 12] + x[p + 13] + x[p + 14] + x[p + 15]
        out[k + context(edge[i], a, h, r)] = h + r
      }
    }
  }
}
function trainBoundary(key) {
  assert(['early', 'models'].includes(key))
  const blocks = trainYears(key).map((y) => training(key, y))
  const read = (tilt) => JSON.parse(readFileSync(folder + key + '-' + tilt + '.json'))
  const edgeRule = read(16),
    interior = read(0).level
  // Separate a confidence correction from the decision about the last
  // selected cell. Borrow strength from the existing signed proposal.
  for (const protect of [false, true]) {
    for (const block of blocks) {
      const { x, w, edge } = block
      const out = (block.design = new Float32Array(12 * w.length))
      const base = (block.offset = vec(w.length))
      for (let i = 0; i < w.length; i++) {
        const m = 36 * i,
          window = boundary(edge[i])
        let l = 0,
          v = 0
        for (let j = 0; j < 24; j++) {
          l += x[m + j] * edgeRule.level[j]
          v += x[m + j] * interior[j]
        }
        const alpha = Math.max(0, Math.min(1, (2 + Math.log(edge[i])) / 1.4))
        base[i] = clamp((v + alpha * (l - v)) * (protect ? 1 - window : 1))
        for (let j = 0; j < 12; j++) out[12 * i + j] = window * x[m + 24 + j]
      }
    }
    const gate = fit(blocks, 16, 'gate', 1)
    const result = { ...edgeRule, interior, gate, receive: Array(12).fill(1), boundary: protect }
    validatePolicy(result)
    const name = protect ? 'protected' : 'boundary'
    console.log(key, name, gate)
    writeFileSync(folder + key + '-' + name + '.json', JSON.stringify(result))
  }
}
function train(key, tilt) {
  assert(['early', 'models'].includes(key) && [0, 16].includes(tilt))
  const blocks = trainYears(key).map((y) => training(key, y))
  const count = blocks.reduce((n, b) => n + b.days.reduce((s, d) => s + d[1], 0), 0)
  assert.equal(count, key === 'early' ? 7375 : 9857)
  stage(blocks, 'level')
  const level = fit(blocks, tilt, 'level')
  console.log(key, tilt, 'level', level.map((x) => x.toFixed(3)).join(' '))
  stage(blocks, 'gate', level)
  const gate = fit(blocks, tilt, 'gate')
  stage(blocks, 'receive', level, gate)
  const receive = fit(blocks, tilt, 'receive')
  const result = { through: key === 'early' ? 2021 : 2023, count, tilt, level, gate, receive }
  validatePolicy(result)
  console.log(key, tilt, 'gate', gate, 'receive', receive)
  writeFileSync(folder + key + '-' + tilt + '.json', JSON.stringify(result))
}
if (import.meta.main) {
  if (process.argv[3] === 'boundary') trainBoundary(process.argv[2])
  else train(process.argv[2], Number(process.argv[3]))
}
