// Same feature order, clipping and rectifiers as discovery.rs and fold.rs.
// The inputs are sampled from a fixed 3D mixture. Nothing depends on the
// occurrence or depth of the event being inspected.
interface Surface {
  mean: number[]
  deviation: number[]
  bias: number
  tilt: number[]
  creases: { axes: [number, number][]; bias: number; weight: number }[]
}
interface Period {
  issue: number
  events: number
  hits: number
  history: number
}
export interface Candidate extends Omit<Period, 'issue'> {
  design: { capacity: number; along: number }
  strength: number
  gain: number
  windows: Period[]
}
export interface Discovery {
  geometry: Surface
  selected: number
  candidates: Candidate[]
  windows: { issue: number; depths: number; components: number; trainingTargets: number }[]
}
export const channels = ['3D density', 'Local contrast', 'Deep fraction', 'Dip', 'Curvature']
const d = channels.length
export function correction(m: Discovery, x: number[]) {
  const s = m.geometry
  const z = x.map((v, k) => Math.min(4, Math.max(-4, (v - s.mean[k]) / s.deviation[k])))
  const plane = s.tilt.reduce((sum, v, k) => sum + v * z[k], 0)
  const folds = s.creases.reduce(
    (sum, c) =>
      sum +
      c.weight *
        Math.max(
          0,
          c.axes.reduce((v, [k, a]) => v + a * z[k], c.bias),
        ),
    0,
  )
  return m.candidates[m.selected].strength * Math.min(3, Math.max(-3, s.bias + plane + folds))
}

export function signals(m: Discovery, buffer: ArrayBuffer, history: Float32Array, forecast: Float32Array) {
  if (buffer.byteLength !== history.length * d * 4 || forecast.length !== history.length)
    throw new Error('Wrong input grid')
  const view = new DataView(buffer)
  const features = (cell: number) =>
    Array.from({ length: d }, (_, k) => view.getFloat32(4 * (cell * d + k), true))
  const q = Float64Array.from(history, (p, i) => p * Math.exp(correction(m, features(i))))
  const total = q.reduce((a, b) => a + b, 0)
  if (!q.every((p, i) => Math.abs(p / total / forecast[i] - 1) < 1e-4))
    throw new Error('3D inputs disagree with forecast')
  return { features, normalizer: Math.log(total) }
}

// Exact Shapley allocation of the log correction over all 32 subsets.
// Missing features take their training means. The normalization and intercept
// form a separate global offset. This explains model arithmetic only.
export function explain(m: Discovery, x: number[], normalizer: number) {
  const base = m.geometry.mean
  const value = Array.from({ length: 1 << d }, (_, mask) =>
    correction(
      m,
      x.map((v, j) => (mask & (1 << j) ? v : base[j])),
    ),
  )
  const weights = [1 / 5, 1 / 20, 1 / 30, 1 / 20, 1 / 5]
  const effects = channels.map((name, k) => {
    let term = 0
    for (let mask = 0; mask < 1 << d; mask++) {
      if (mask & (1 << k)) continue
      let n = 0
      for (let b = mask; b; b &= b - 1) n++
      term += (value[mask | (1 << k)] - value[mask]) * weights[n]
    }
    return { name, term }
  })
  effects.push({ name: 'Global offset', term: value[0] - normalizer })
  return effects
}
