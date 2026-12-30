// Estimate only on archived prefixes. Neither the daily evaluation catalog
// nor its event dates, locations or outcomes are inputs to the optimizer.
import { execFileSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { years, prefix, digest, files } from './response-prepare.mjs'
import { forecast, predict, quiet, width, descriptors, footprintFeatures } from '../src/response.ts'
import { mask } from '../src/learning.ts'
import { day } from '../src/feed.ts'
const folder = '.cache/footprint/response/'
const heads = ['fast', 'slow', 'spatial', 'shape']
const arms = ['response', 'plain', 'isotropic']
const iterations = 12
const record = (keys, f) => Object.fromEntries(keys.map((k) => [k, f(k)]))
export const initial = () => record(heads, () => Array(width + 1).fill(0))
const clip = (z, m) => Math.max(-m, Math.min(m, z))

// Systematically sample the same cumulative weight intervals used by
// curved_patches::regress. Limit serialization to the learner's 4,000 rows.
class Rows {
  constructor(n, ridge) {
    this.x = new Float64Array(n * width)
    this.y = new Float64Array(n)
    this.w = new Float64Array(n)
    this.n = 0
    this.ridge = ridge
    this.total = 0
  }
  push(x, g, h) {
    if (!(h > 1e-13)) return
    this.x.set(x, this.n * width)
    this.y[this.n] = clip(g / h, 5)
    this.w[this.n++] = h
    this.total += h
  }
  job() {
    const x = [],
      y = [],
      w = []
    let edge = 0
    assert(this.total > 0 && this.n <= this.w.length)
    for (let i = 0; i < this.n; i++) {
      edge += this.w[i]
      while (x.length < 4000 && edge >= ((x.length + 0.5) * this.total) / 4000) {
        x.push(Array.from(this.x.subarray(i * width, (i + 1) * width)))
        y.push(this.y[i])
        w.push(1)
      }
    }
    return { x, y, w, ridge: this.ridge }
  }
}

// Gradient of conditional log likelihood plus a local count score.
// The latter weights the Poisson derivative by a nonnegative function
// of the predicted intensity. Its expectation vanishes at the true rate.
export function scoreSlope(rate, y, total, cut) {
  const s = rate / (rate + cut)
  const weight = 0.15 + 2.5 * (4 * s * (1 - s)) ** 2
  const actual = ((1 + weight) * y) / rate
  const expected = total + weight
  return [actual - expected, 0.5 * (actual + expected)]
}

export function pass(data, b, arm, phase, stride = 3) {
  const { background, sources, days } = data
  const n = background.length
  const cut = background.toSorted()[n - Math.ceil(n * 0.05)]
  const f = sources.map((s) => ({
    ...predict(s, b, arm),
    a: 0,
    b: 0,
    c: 0,
    d: 0,
    g: new Float64Array(s.ids.length),
    h: new Float64Array(s.ids.length),
  }))
  const rate = new Float64Array(n),
    counts = new Uint32Array(n),
    ids = new Uint32Array(n)
  const g = rate.slice(),
    h = rate.slice()
  let log = 0,
    events = 0
  for (let t = phase; t < days.length - 1; t += stride) {
    const { active, observed } = days[t]
    let m = 0,
      z = quiet
    for (const j of active) {
      const s = sources[j],
        v = f[j],
        u = t - s.from
      const r = s.fast[u] * v.fast + s.slow[u] * v.slow
      z += r
      for (let k = 0; k < s.ids.length; k++) {
        const i = s.ids[k]
        if (!rate[i]) {
          ids[m++] = i
          rate[i] = background[i]
        }
        rate[i] += r * v.k[k]
      }
    }
    for (const i of observed) {
      counts[i]++
      log += Math.log((rate[i] || background[i]) / z)
    }
    events += observed.length
    // Inactive cells have zero derivative for every source. Their full
    // background mass enters z, including days with no events.
    for (let l = 0; l < m; l++) {
      const i = ids[l]
      const [a, c] = scoreSlope(rate[i], counts[i], observed.length / z, cut)
      g[i] = a
      h[i] = c
      rate[i] = 0
    }
    for (const i of observed) counts[i] = 0
    for (const j of active) {
      const s = sources[j],
        v = f[j],
        u = t - s.from
      const fast = s.fast[u] * v.fast,
        slow = s.slow[u] * v.slow
      let grad = 0,
        curve = 0
      for (let k = 0; k < s.ids.length; k++) {
        const i = s.ids[k],
          a = g[i] * v.k[k],
          c = h[i] * v.k[k]
        grad += a
        curve += c
        v.g[k] += a * (fast + slow)
        v.h[k] += c * (fast + slow)
      }
      v.a += grad * fast
      v.b += grad * slow
      v.c += curve * fast
      v.d += curve * slow
    }
  }
  return { f, log, events }
}

function step(train, b, arm, iter) {
  const n = train.reduce((x, d) => x + d.sources.length, 0)
  const rows = {
    fast: new Rows(n, 0.09),
    slow: new Rows(n, 0.12),
    shape: new Rows(n, 0.16),
    spatial: new Rows(
      train.reduce((x, d) => x + d.sources.reduce((t, s) => t + s.ids.length, 0), 0),
      0.04,
    ),
  }
  let log = 0,
    events = 0
  for (const data of train) {
    const r = pass(data, b, arm, iter % 3)
    log += r.log
    events += r.events
    const center = new Float64Array(width),
      x = new Float64Array(width)
    for (let j = 0; j < data.sources.length; j++) {
      const s = data.sources[j],
        v = r.f[j]
      rows.fast.push(v.x, v.a, v.c)
      rows.slow.push(v.x, v.b, v.d)
      if (!(v.c + v.d > 0)) continue
      // The spatial softmax preserves source mass. Subtract the mean
      // feature under that source's current kernel before projecting.
      center.fill(0)
      let bend = 0,
        gg = 0,
        hh = 0
      const dim = arm === 'isotropic' ? 9 : width
      for (let k = 0; k < s.ids.length; k++) {
        bend += s.bend[k] * v.k[k]
        for (let l = 0; l < dim; l++) center[l] += v.k[k] * s.spatial[k * width + l]
      }
      for (let k = 0; k < s.ids.length; k++) {
        const h = 0.5 * (v.h[k] + (v.c + v.d) * v.k[k])
        const grad = v.g[k] - (v.a + v.b) * v.k[k]
        for (let l = 0; l < dim; l++) x[l] = s.spatial[k * width + l] - center[l]
        rows.spatial.push(x, grad, h)
        const dx = (s.bend[k] - bend) * (1 - v.strength * v.strength)
        gg += grad * dx
        hh += h * dx * dx
      }
      if (arm === 'response') rows.shape.push(v.x, gg, hh)
    }
  }
  const keys = arm === 'response' ? heads : heads.slice(0, 3)
  const jobs = keys.map((k) => rows[k].job())
  const delta = JSON.parse(
    execFileSync('research/response/target/release/response', [], { input: JSON.stringify(jobs) }),
  )
  const next = initial()
  keys.forEach((k, i) => {
    const lr = (k === 'shape' ? 0.19 : k === 'spatial' ? 0.34 : 0.52) / Math.sqrt(1 + iter * 0.09)
    next[k] = b[k].map((v, j) =>
      k === 'spatial' && !j ? 0 : clip(0.98 * v + lr * clip(delta[i][j], 1.5), 3),
    )
  })
  return { next, log: log / events }
}
function validate(valid, b, arm) {
  return valid.map((data) => {
    const trial = forecast(data, b, arm)
    let log = 0,
      hits = 0,
      events = 0
    for (let t = 0; t < data.days.length - 1; t++) {
      const y = data.days[t].observed
      if (!y.length) continue
      const p = trial.map(data.start + t * day),
        area = mask(p)
      for (const i of y) {
        events++
        hits += area[i]
        log += Math.log(p[i])
      }
    }
    return { year: new Date(data.start).getUTCFullYear(), events, hits, log: log / events }
  })
}
const sources = [
  ...files,
  'scripts/train-response.mjs',
  'research/response/Cargo.toml',
  'research/response/Cargo.lock',
  'research/response/src/main.rs',
  'research/patches/src/regress.rs',
  'scripts/setup-makoto.sh',
  'research/robust/design.json',
]
const sourceHashes = () => record(sources, digest)
const out = 'public/data/response-model.json'
function fit(arm) {
  const code = sourceHashes()
  const pin = execFileSync('git', ['-C', '.deps/makoto', 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim()
  assert(readFileSync('scripts/setup-makoto.sh', 'utf8').includes('rev=' + pin))
  const all = years.map(prefix),
    early = all.slice(0, 6)
  const trainingFiles = Object.assign({}, ...all.map((d) => d.digests))
  const refit = (folds) => {
    let b = initial()
    for (let i = 0; i < iterations; i++) {
      const { next, log } = step(folds, b, arm, i)
      b = next
      console.log(
        arm,
        folds.length,
        i + 1,
        log.toFixed(5),
        b.fast[0].toFixed(3),
        b.slow[0].toFixed(3),
        b.shape[0].toFixed(3),
        new Date().toISOString(),
      )
    }
    return b
  }
  const earlyFit = refit(early)
  const validation = validate(all.slice(6), earlyFit, arm)
  console.log('validation', validation)
  const weights = refit(all)
  assert.deepEqual(code, sourceHashes())
  writeFileSync(
    folder + arm + '.json',
    JSON.stringify({ code, pin, trainingFiles, validation, earlyFit, weights }),
  )
}
function freeze() {
  const parts = record(arms, (k) => JSON.parse(readFileSync(folder + k + '.json')))
  const { code, pin, trainingFiles } = parts.response
  for (const part of Object.values(parts)) {
    assert.deepEqual(part.code, sourceHashes())
    assert.deepEqual(part.trainingFiles, trainingFiles)
    assert.equal(part.pin, pin)
  }
  const model = {
    through: 2023,
    training: years,
    targets: years.map((y) => prefix(y).days.reduce((s, d) => s + d.observed.length, 0)),
    validationThrough: 2015,
    iterations,
    quiet,
    pin,
    code,
    trainingFiles,
    descriptors,
    footprintFeatures,
    validation: record(arms, (k) => parts[k].validation),
    early: record(arms, (k) => parts[k].earlyFit),
    models: record(arms, (k) => parts[k].weights),
  }
  const json = JSON.stringify(model, null, 2) + '\n'
  if (process.argv.includes('--check')) assert.equal(json, readFileSync(out, 'utf8'))
  else writeFileSync(out, json, { flag: 'wx' })
}
if (import.meta.main) {
  const k = process.argv[2]
  if (k === 'freeze') freeze()
  else if (arms.includes(k)) fit(k)
  else throw Error('Expected response, plain, isotropic or freeze')
}
