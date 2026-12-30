import { type Coefficients, type SupportModel, width } from './support.ts'

export type Encode = (i: number, p: number, row: Float64Array) => number
const clip = (v: number) => Math.max(-4, Math.min(4, v))
export function weights(b: Coefficients) {
  if (b.linear.length !== 20 || b.evidence.length !== 4 || b.signed.length !== 12)
    throw Error('Wrong support coefficient count')
  const w = Float64Array.from([...b.linear, ...b.evidence, ...b.signed])
  if (!w.every(Number.isFinite)) throw Error('Invalid support coefficients')
  return w
}

export function maps(p: Float64Array, encode: Encode, rule: SupportModel) {
  const row = new Float64Array(width),
    b = weights(rule.model),
    fixed = weights(rule.fixed)
  const [full, off, refitted, staticUpdate, unsigned] = Array.from(
    { length: 5 },
    () => new Float64Array(p.length),
  )
  const totals = new Float64Array(5)
  for (let i = 0; i < p.length; i++) {
    if (!p[i]) continue
    const base = p[i] * Math.exp(encode(i, p[i], row))
    let level = 0,
      refit = 0
    for (let j = 0; j < 20; j++) {
      level += row[j] * b[j]
      refit += row[j] * fixed[j]
    }
    const old = level + row[20] * b[20] + row[21] * b[21]
    const both = old + row[22] * b[22] + row[23] * b[23]
    let v = both,
      h = old
    for (let j = 24; j < 36; j++) {
      v += row[j] * b[j]
      if (j < 30) h += row[j] * b[j]
    }
    totals[0] += full[i] = base * Math.exp(clip(v))
    totals[1] += off[i] = base * Math.exp(clip(level))
    totals[2] += refitted[i] = base * Math.exp(clip(refit))
    totals[3] += staticUpdate[i] = base * Math.exp(clip(h))
    totals[4] += unsigned[i] = base * Math.exp(clip(both))
  }
  for (const [j, a] of [full, off, refitted, staticUpdate, unsigned].entries()) {
    const z = totals[j]
    if (!(z > 0 && Number.isFinite(z))) throw Error('Invalid map normalization')
    for (let i = 0; i < a.length; i++) a[i] /= z
  }
  return { full, off, refitted, staticUpdate, unsigned }
}
