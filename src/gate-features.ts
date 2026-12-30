// First twelve columns describe reporting quality. Next twelve recalibrate
// activity and the depth-free probability. The final block controls motion.
export const dimensions = 36
export function predictors(
  i: number,
  p: number,
  quality: Float32Array,
  activity: Float64Array,
  prior: Float32Array,
  history: Float32Array,
  projection: Float64Array,
  x: Float64Array,
) {
  const n = prior.length / 10
  for (let j = 0; j < 12; j++) {
    x[j] = quality[12 * i + j]
    x[24 + j] = projection[12 * i + j]
  }
  for (let j = 0; j < 4; j++) x[12 + j] = Math.log1p(activity[j * n + i])
  const recent = x[12] + x[13],
    older = x[14] + x[15],
    k = 10 * i
  const rate = Math.max(-3, Math.min(3, Math.log(p * n) / 3))
  const depth = history[12 * i + 5]
  const reporting = prior[k] + prior[k + 1] + prior[k + 2] + prior[k + 4] + prior[k + 5] + prior[k + 6]
  x[16] = rate
  x[17] = Math.max(0, rate - 1)
  x[18] = rate * recent
  x[19] = rate * older
  x[20] = (recent + older) * depth
  x[21] = (recent + older) * reporting
  x[22] = Math.min(0, reporting)
  x[23] = reporting * depth
}
