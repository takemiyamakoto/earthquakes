import { mask } from './learning.ts'
import { clamp, boundary, context, validatePolicy, type Policy } from './gate-policy.ts'

export type Rule = Policy & { through: number; count: number; interior?: number[]; boundary?: boolean }
export function gateMaps(q: Float64Array, row: (i: number, x: Float64Array) => void, b: Rule) {
  validatePolicy(b)
  if (b.interior && (b.interior.length !== 24 || !b.interior.every(Number.isFinite)))
    throw Error('Invalid interior')
  const n = q.length,
    fill = () => new Float64Array(n)
  const full = fill(),
    off = fill(),
    open = fill(),
    patchOnly = fill(),
    historical = fill()
  const selected = mask(q),
    x = new Float64Array(36)
  let cut = Infinity
  for (let i = 0; i < n; i++) if (selected[i]) cut = Math.min(cut, q[i])
  if (!(cut > 0 && Number.isFinite(cut))) throw Error('Invalid gate cutoff')
  for (let i = 0; i < n; i++) {
    if (q[i] === 0) continue
    row(i, x)
    const near = q[i] < cut ? q[i] / cut : cut / q[i]
    let l = 0,
      h = 0,
      r = 0,
      u = 0
    for (let j = 0; j < 24; j++) l += x[j] * b.level[j]
    if (b.interior) {
      let v = 0
      for (let j = 0; j < 24; j++) v += x[j] * b.interior[j]
      const alpha = Math.max(0, Math.min(1, (2 + Math.log(near)) / 1.4))
      l = v + alpha * (l - v)
    }
    for (let j = 0; j < 6; j++) h += x[24 + j] * b.gate[j]
    for (let j = 6; j < 12; j++) r += x[24 + j] * b.gate[j]
    for (let j = 0; j < 12; j++) u += x[24 + j]
    const a = x[12] + x[13] + x[14] + x[15]
    const window = b.boundary === undefined ? 1 : boundary(near)
    if (b.boundary) l *= 1 - window
    const base = (off[i] = q[i] * Math.exp(clamp(l)))
    full[i] = base * Math.exp(clamp(window * (h + r) * b.receive[context(near, a, h, r)]))
    historical[i] = base * Math.exp(clamp(window * h * b.receive[context(near, a, h, 0)]))
    patchOnly[i] = base * Math.exp(clamp(h + r))
    open[i] = base * Math.exp(clamp(u))
  }
  const result = { full, off, open, patchOnly, historical }
  for (const p of Object.values(result)) {
    let z = 0
    for (let i = 0; i < n; i++) z += p[i]
    if (!(z > 0 && Number.isFinite(z))) throw Error('Invalid gate total')
    for (let i = 0; i < n; i++) p[i] /= z
  }
  return result
}
