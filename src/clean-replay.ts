// Issue one map conditional on the first M4.8+ report per cell per UTC
// month having a reported depth other than 10 km. No observed depths in
// the test period enter this module, including earlier days' depths.
import { firstIssue } from './learning.ts'
import { day } from './feed.ts'
import { movement } from './deform.ts'
import { prepare } from './response.ts'
import { design, issue, stride, type Rule, type NovelModel } from './novel.ts'
import { end } from './novel-replay.ts'
import { displacement } from './novel-geometry.ts'
import { calibration, scoreMap, type CleanRule } from './clean-geometry.ts'
import { small } from './novel-small.ts'
import type { LearningEvent } from './learning-data.ts'
import type { Cells } from './outlook.ts'
import type { Fit } from './subsurface.ts'

export interface CleanModel {
  through: number
  count: number
  model: CleanRule
  fixed: CleanRule
  reportingOnly: CleanRule
}
export type CleanInput = { rule: CleanModel; reporting: ArrayBuffer }

export function cleanReplay(
  cells: Cells,
  base: Float64Array,
  fit: Fit,
  catalog: LearningEvent[],
  model: NovelModel & { coupled: Rule },
  bytes: ArrayBuffer,
  prior: ArrayBuffer,
  { rule, reporting }: CleanInput,
) {
  const counts = Float64Array.from(new Uint8Array(prior))
  if (
    fit.fit.years[1] !== 2023 ||
    model.through !== 2023 ||
    rule.through !== 2023 ||
    counts.length !== cells.n * 2 ||
    counts.some((v) => v > 144) ||
    !model.coupled
  )
    throw Error('Invalid first-event model')
  for (const arm of [rule.model, rule.fixed, rule.reportingOnly]) {
    if ([arm.level, arm.shape].some((v) => v.length !== 12 || !v.every(Number.isFinite)))
      throw Error('Invalid first-event parameters')
  }
  const history = catalog.filter((e) => e.time < firstIssue)
  const events = catalog.filter((e) => e.time >= firstIssue && e.time < end)
  const data = prepare(cells, base, fit, history, events, firstIssue, end)
  const extra = small(bytes)
  const reports = [...history.filter((e) => e.time >= firstIssue - 365 * day), ...events, ...extra].sort(
    (a, b) => a.time - b.time || (a.id < b.id ? -1 : 1),
  )
  const start = design(cells, fit, data, counts, reports, model.response)
  let muted: ReturnType<typeof design> | undefined
  const basis = calibration(cells, fit, new Float32Array(reporting), start.background)
  let last = -1,
    dirs: ReturnType<typeof basis.period>
  function snapshot(time: number, fixed = false) {
    if (!Number.isSafeInteger(time) || time < firstIssue || time >= end || time % day)
      throw RangeError('Expected a daily 2024–25 issue')
    const f = start.frame((time - firstIssue) / day)
    const step = Math.floor(f.t / stride)
    if (last !== step) {
      dirs = basis.period(f.directions.slice(2).map((v) => v.theta))
      last = step
    }
    const columns = dirs
    const joint = issue(f, model.coupled, true, true)
    const full = scoreMap(basis, columns, joint, rule.model)
    const off = scoreMap(basis, columns, joint, rule.model, true)
    const geometry = displacement(columns, fixed ? Array(12).fill(0) : rule.model.shape)
    const peak = fit.patches.reduce((v, p, i) => Math.max(v, movement(p, geometry.theta, i)), 0)
    const since = firstIssue + step * stride * day
    let smaller = 0
    for (const e of extra) if (e.time >= time - 90 * day && e.time < time) smaller++
    function checks() {
      muted ??= design(cells, fit, data, counts, reports, model.response, true)
      const priorOnly = { ...rule.model, shape: rule.model.shape.map((v, j) => (j < 6 ? v : 0)) }
      return {
        reportingOnly: scoreMap(basis, columns, joint, rule.reportingOnly),
        refitted: scoreMap(basis, columns, joint, rule.fixed),
        staticUpdate: scoreMap(basis, columns, joint, priorOnly),
        largeOnly: issue(muted.frame(f.t), model.rules.largeOnly, false, true),
        jointOff: joint,
        joint: issue(f, model.coupled, false, true),
        two: issue(f, model.rules.novel, false, true),
        twoOff: issue(f, model.rules.novel, true, true),
      }
    }
    return {
      p: fixed ? off : full,
      other: fixed ? full : off,
      geometry,
      peak,
      since,
      smaller,
      seen: new Set(f.seen),
      checks,
    }
  }
  return { snapshot }
}
