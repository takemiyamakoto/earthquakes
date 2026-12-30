// Shared daily browser and offline scorer. Start from the archived
// movement-off forecast. No replay depths are needed to issue these maps.
import { supportReplay } from './support-replay.ts'
import { firstIssue } from './learning.ts'
import { end } from './novel-replay.ts'
import { quiet } from './response.ts'
import { day } from './feed.ts'
import { movement } from './deform.ts'
import { small } from './novel-small.ts'
import { activity, gatedField, gatedShape } from './gate-field.ts'
import { predictors } from './gate-features.ts'
import { gateMaps, type Rule } from './gate-maps.ts'
import { validatePolicy } from './gate-policy.ts'

export type GateModel = { model: Rule }
type GateInput = { rule: GateModel; quality: ArrayBuffer }
export function gateReplay(...args: [...Parameters<typeof supportReplay>, GateInput]) {
  const [cells, base, fit, catalog, model, bytes, prior, clean, adjustment, support, input] = args
  const b = input.rule.model,
    quality = new Float32Array(input.quality)
  if (
    b.through !== 2023 ||
    b.count !== 9857 ||
    quality.length !== 12 * cells.n ||
    !quality.every(Number.isFinite)
  )
    throw Error('Invalid gated 3D inputs')
  validatePolicy(b)
  const old = supportReplay(cells, base, fit, catalog, model, bytes, prior, clean, adjustment, support)
  const reports = [
    ...catalog.filter((e) => e.time >= firstIssue - 365 * day && e.time < end),
    ...small(bytes),
  ].sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
  const total = base.reduce((s, x) => s + x, 0)
  const background = Float64Array.from(base, (x) => (quiet * x) / total)
  const history = new Float32Array(support.history),
    reporting = new Float32Array(clean.reporting)
  const state = gatedField(
    cells,
    fit,
    reports,
    background,
    history,
    reporting,
    support.rule.model.signed,
    firstIssue,
  )
  const recent = activity(cells, reports, firstIssue, end)
  function snapshot(time: number, fixed = false) {
    const before = old.snapshot(time),
      q = before.other
    const { motions, features, since } = state(time)
    const signals = recent((time - firstIssue) / day)
    const row = (i: number, x: Float64Array) =>
      predictors(i, q[i], quality, signals, reporting, history, features, x)
    const { full, off, open, patchOnly, historical } = gateMaps(q, row, b)
    function ablations() {
      const unweighted = gateMaps(q, row, { ...b, gate: Array(12).fill(1) }).full
      return { open, patchOnly, historical, unweighted }
    }
    const geometry = gatedShape(motions, fixed ? Array(12).fill(0) : b.gate)
    const peak = fit.patches.reduce((v, p, i) => Math.max(v, movement(p, geometry.theta, i)), 0)
    return {
      p: fixed ? off : full,
      other: fixed ? full : off,
      geometry,
      peak,
      since,
      smaller: before.smaller,
      seen: before.seen,
      ablations,
      previous: () => ({ ...before.previous(), support: before.p, supportOff: q }),
    }
  }
  return { snapshot }
}
