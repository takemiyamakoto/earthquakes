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
import { calibration, scoreMap } from './clean-geometry.ts'
import { small } from './novel-small.ts'
import type { LearningEvent } from './learning-data.ts'
import type { Cells } from './outlook.ts'
import type { Fit } from './subsurface.ts'

import type { CleanInput } from './clean-replay.ts'
import { adjustedMaps, type Adjustment } from './clean-lift.ts'

import { encoder, interval, transport, type SupportModel } from './support.ts'
import { shiftMap, adapt, type Shift } from './support-shift.ts'
import { maps, weights } from './support-maps.ts'

export function supportReplay(
  cells: Cells,
  base: Float64Array,
  fit: Fit,
  catalog: LearningEvent[],
  model: NovelModel & { coupled: Rule },
  bytes: ArrayBuffer,
  prior: ArrayBuffer,
  { rule, reporting }: CleanInput,
  adjustment: Adjustment,
  support: { rule: SupportModel & { shift: { final: Shift | null } }; history: ArrayBuffer },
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
  if (
    adjustment.through !== 2023 ||
    adjustment.count !== rule.count ||
    [adjustment.model, adjustment.fixed].some((b) => b.length !== 12 || !b.every(Number.isFinite))
  )
    throw Error('Invalid calibration')
  const b = support.rule
  if (
    b.through !== 2023 ||
    b.count !== rule.count ||
    !weights(b.fixed)
      .subarray(20)
      .every((x) => x === 0)
  )
    throw Error('Invalid support rule')
  weights(b.model)
  const prev = new Float32Array(reporting),
    hist = new Float32Array(support.history)
  const basis = calibration(cells, fit, prev, start.background)
  const advance = transport(cells, fit, reports, start.background, hist, prev)
  const encode = encoder(basis, hist, { base: rule.fixed, interaction: adjustment.fixed })
  let factors: Float64Array[] | undefined
  let last = -1,
    old = -1,
    state: ReturnType<typeof advance>,
    dirs: ReturnType<typeof basis.period>
  function snapshot(time: number, fixed = false) {
    if (!Number.isSafeInteger(time) || time < firstIssue || time >= end || time % day)
      throw RangeError('Expected a daily 2024–25 issue')
    const f = start.frame((time - firstIssue) / day)
    const step = Math.floor(f.t / interval),
      block = Math.floor(f.t / stride)
    const since = firstIssue + step * interval * day
    if (step !== last) {
      state = advance(since)
      last = step
    }
    if (block !== old) {
      dirs = basis.period(f.directions.slice(2).map((v) => v.theta))
      old = block
    }
    const columns = dirs,
      current = state
    const joint = issue(f, model.coupled, true, true)
    const result = maps(joint, (i, p, x) => encode(i, p, columns, current, x), b)
    if (b.shift.final) {
      const row = new Float64Array(36)
      factors ??= shiftMap(
        prev,
        (i) => {
          encode(i, 1 / cells.n, columns, current, row)
          return row[12]
        },
        b.shift.final,
      )
      adapt(result, factors)
    }
    const { full, off, refitted, staticUpdate, unsigned } = result
    const geometry = displacement(current.dirs, fixed ? Array(12).fill(0) : b.model.signed)
    const peak = fit.patches.reduce((v, p, i) => Math.max(v, movement(p, geometry.theta, i)), 0)
    let smaller = 0
    for (const e of extra) if (e.time >= time - 90 * day && e.time < time) smaller++
    function previous() {
      const calibrated = adjustedMaps(basis, columns, joint, rule, adjustment)
      return {
        original: scoreMap(basis, columns, joint, rule.model),
        originalFixed: scoreMap(basis, columns, joint, rule.fixed),
        calibrated: calibrated.full,
        calibratedFixed: calibrated.refitted,
      }
    }
    return {
      p: fixed ? off : full,
      other: fixed ? full : off,
      checks: () => ({ refitted, staticUpdate, unsigned }),
      previous,
      geometry,
      peak,
      since,
      smaller,
      seen: new Set(f.seen),
    }
  }
  return { snapshot }
}
