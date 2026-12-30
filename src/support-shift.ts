// The recent catalog can have a different depth-reporting regime. Let
// the calibration depend on its interaction with fitted volume support.
// All fields are static for the entire two-year forecast window.
export function shiftFeatures(prior: Float32Array, i: number, support: number, x: Float64Array) {
  const j = 10 * i,
    weak = 1 - support
  const a = prior[j] + prior[j + 1] + prior[j + 2]
  const b = prior[j + 4] + prior[j + 5] + prior[j + 6]
  const large = prior[j + 3],
    small = prior[j + 7]
  x[0] = support
  x[1] = a
  x[2] = b
  x[3] = large
  x[4] = small
  x[5] = weak * large
  x[6] = weak * small
  x[7] = weak * a
  x[8] = weak * b
  x[9] = prior[j + 1]
  x[10] = prior[j + 5]
  x[11] = Math.min(0, small + large)
}
export type Shift = { model: number[]; fixed: number[] }
export function shiftMap(prior: Float32Array, features: (i: number) => number, shift: Shift) {
  const n = prior.length / 10
  const x = new Float64Array(12)
  return [shift.model, shift.fixed].map((b) => {
    if (b.length !== 12 || !b.every(Number.isFinite)) throw Error('Invalid reporting calibration')
    return Float64Array.from({ length: n }, (_, i) => {
      shiftFeatures(prior, i, features(i), x)
      let v = 0
      for (let j = 0; j < 12; j++) v += b[j] * x[j]
      return Math.exp(Math.max(-2, Math.min(2, v)))
    })
  })
}

export function adapt<T extends Record<string, Float64Array>>(maps: T, calibration: Float64Array[]) {
  for (const [key, p] of Object.entries(maps)) {
    const c = calibration[Number(key === 'refitted')]
    let sum = 0
    for (let i = 0; i < p.length; i++) sum += p[i] *= c[i]
    if (!(sum > 0 && Number.isFinite(sum))) throw Error('Invalid shift normalization')
    for (let i = 0; i < p.length; i++) p[i] /= sum
  }
  return maps
}
