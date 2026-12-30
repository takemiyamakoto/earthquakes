// Display a single source's proposed shape. The selected cell only filters
// the explanation, after the entire forecast has been issued.
import { day } from './feed.ts'
import { firstIssue } from './learning.ts'
import type { LearningEvent } from './learning-data.ts'
import type { Cells } from './outlook.ts'
import type { Fit } from './subsurface.ts'
import { forecast, predict, prepare, quiet, type ResponseArm, type ResponseModel } from './response.ts'

export function responseView(
  cells: Cells,
  base: Float64Array,
  fit: Fit,
  history: LearningEvent[],
  events: LearningEvent[],
  end: number,
  model: ResponseModel,
) {
  if (model.through !== 2023 || fit.fit.years[1] !== 2023) throw Error('Expected a through-2023 model')
  const data = prepare(cells, base, fit, history, events, firstIssue, end)

  function make(arm: ResponseArm) {
    const weights = model.models[arm === 'frozen' ? 'response' : arm]
    const trial = forecast(data, weights, arm)
    function view(time: number, requested?: number) {
      const { p, leader, active, background } = trial.run(time)
      const t = (time - firstIssue) / day
      const cell = requested !== undefined && data.days[t].observed.includes(requested) ? requested : undefined
      let strongest = cell === undefined ? leader : -1
      let peak = 0
      // Rank sources by the unnormalized mass they assigned to this cell.
      // The background and the full map are identical for every selection.
      if (cell !== undefined) {
        for (const j of data.days[t].active) {
          const s = data.sources[j]
          const k = s.ids.indexOf(cell)
          if (k < 0) continue
          const v = predict(s, weights, arm)
          const u = t - s.from
          const mass = v.k[k] * (v.fast * s.fast[u] + v.slow * s.slow[u])
          if (mass <= peak) continue
          strongest = j
          peak = mass
        }
      }
      const s = data.sources[strongest]
      const geometry = {
        rates: new Float64Array(fit.patches.length),
        theta: new Float64Array(6 * fit.patches.length),
      }
      const strength = s ? predict(s, weights, arm).strength : 0
      if (strength)
        for (const { j, theta } of data.cloud.source(s.i).steps)
          for (let k = 0; k < 6; k++) geometry.theta[6 * j + k] = strength * theta[k]
      const share = cell === undefined ? undefined : (peak * background) / (quiet * p[cell])
      return { p, geometry, detail: { source: s?.e ?? null, strength, cell, share, active, background } }
    }
    return { view, map: trial.map }
  }
  return {
    response: make('response'),
    plain: make('plain'),
    frozen: make('frozen'),
    isotropic: make('isotropic'),
    activity: data.days.map((d) => d.active.length),
  }
}
