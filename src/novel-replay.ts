import { firstIssue } from './learning.ts'
import { day } from './feed.ts'
import { movement } from './deform.ts'
import { prepare } from './response.ts'
import { design, issue, shape, stride, type Rule, type NovelModel } from './novel.ts'
import { small } from './novel-small.ts'
import type { LearningEvent } from './learning-data.ts'
import type { Cells } from './outlook.ts'
import type { Fit } from './subsurface.ts'

export const end = Date.UTC(2026, 0)
export function novelReplay(
  cells: Cells, base: Float64Array, fit: Fit, catalog: LearningEvent[], model: NovelModel,
  bytes: ArrayBuffer, prior: ArrayBuffer,
) {
  const counts = Float64Array.from(new Uint8Array(prior))
  if (model.through !== 2023 || fit.fit.years[1] !== 2023 || counts.length !== cells.n * 2 ||
      counts.some(v => v > 144)) throw Error('Invalid field archive')
  const history = catalog.filter(e => e.time < firstIssue)
  const events = catalog.filter(e => e.time >= firstIssue && e.time < end)
  const data = prepare(cells, base, fit, history, events, firstIssue, end)
  const extra = small(bytes)
  const reports = [...history.filter(e => e.time >= firstIssue - 365 * day), ...events, ...extra]
    .sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
  const start = design(cells, fit, data, counts, reports, model.response)
  let muted: ReturnType<typeof design> | undefined
  const { novel, largeOnly } = model.rules
  const { coupled } = model as NovelModel & { coupled: Rule }

  function frame(time: number) {
    if (!Number.isSafeInteger(time) || time < firstIssue || time >= end || time % day)
      throw RangeError('Expected a UTC issue in 2024–25')
    return start.frame((time - firstIssue) / day)
  }
  function snapshot(time: number, arm: 'novel' | 'still') {
    const f = frame(time)
    const fixed = arm === 'still'
    const geometry = shape(f, novel)
    if (fixed) geometry.theta.fill(0)
    const peak = fit.patches.reduce((v, p, i) => Math.max(v, movement(p, geometry.theta, i)), 0)
    const since = firstIssue + Math.floor(f.t / stride) * stride * day
    let smaller = 0
    for (const e of extra) if (e.time >= time - 90 * day && e.time < time) smaller++
    return {
      p: issue(f, novel, fixed), other: issue(f, novel, !fixed), geometry, since, smaller, peak,
      seen: new Set(f.seen),
    }
  }
  function maps(time: number) {
    const f = frame(time)
    muted ??= design(cells, fit, data, counts, reports, model.response, true)
    return {
      novel: issue(f, novel),
      still: issue(f, novel, true),
      coupled: issue(f, coupled),
      largeOnly: issue(muted.frame(f.t), largeOnly),
    }
  }
  return { snapshot, maps }
}
