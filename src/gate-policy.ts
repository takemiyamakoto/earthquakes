// A patch may affect many receivers. The receiver step only attenuates
// the projected log-rate correction and never changes the displayed fit.
export interface Policy {
  level: number[]
  gate: number[]
  receive: number[]
  tilt: number
}
export const clamp = (s: number) => Math.max(-3, Math.min(3, s))
export function context(near: number, activity: number, h: number, r: number) {
  // Separate positive and negative corrections and agreement across time.
  const zone = near >= 0.45 ? 0 : activity >= 0.1 ? 1 : 2
  return 4 * zone + 2 * Number(h * r > 0) + Number(h + r > 0)
}
export function validatePolicy(b: Policy) {
  if (
    b.level.length !== 24 ||
    !b.level.every(Number.isFinite) ||
    [b.gate, b.receive].some((w) => w.length !== 12 || !w.every((v) => v >= 0 && v <= 1))
  )
    throw Error('Invalid gate policy')
}

// Concentrate displacement where a rank change can affect coverage.
// Outside one log unit, retain the calibrated map exactly before normalization.
export const boundary = (near: number) => Math.max(0, Math.min(1, (1 + Math.log(near)) / 0.55))
