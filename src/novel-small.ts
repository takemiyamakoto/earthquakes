// The browser receives no identifiers or depths from the smaller ComCat events.
// Each 20-byte little-endian row has UTC milliseconds, latitude, longitude and magnitude.
import type { LearningEvent } from './learning-data.ts'

export const smallStride = 20
export function small(bytes: ArrayBuffer): LearningEvent[] {
  if (bytes.byteLength !== 39168 * smallStride) throw Error('Incomplete small earthquake archive')
  const view = new DataView(bytes)
  const events: LearningEvent[] = []
  const end = Date.UTC(2026, 0)
  let prior = Date.UTC(2023, 0) - 1
  for (let i = 0; i < view.byteLength; i += smallStride) {
    const time = view.getFloat64(i, true)
    const lat = view.getFloat32(i + 8, true)
    const lon = view.getFloat32(i + 12, true)
    const mag = view.getFloat32(i + 16, true)
    if (
      !Number.isSafeInteger(time) ||
      time <= prior ||
      time >= end ||
      !(Math.abs(lat) <= 90 && Math.abs(lon) <= 180 && mag >= 4 && mag < 4.8)
    ) throw Error('Invalid small earthquake record')
    events.push({ id: 'small:' + time, time, lat, lon, mag })
    prior = time
  }
  return events
}
