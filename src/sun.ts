// Where the Sun stands overhead, for the line between day and night.
import { rad, wrap, xyz } from './catalog.ts'

/** Low-precision solar position from the Astronomical Almanac, good to about
 * 0.01° this century. Takes milliseconds since 1970. */
export function overhead(time: number) {
  const n = time / 86_400_000 + 2440587.5 - 2451545
  const g = (357.528 + 0.9856003 * n) * rad
  const ecliptic = (280.46 + 0.9856474 * n + 1.915 * Math.sin(g) + 0.02 * Math.sin(2 * g)) * rad
  const tilt = (23.439 - 4e-7 * n) * rad
  const ascension = Math.atan2(Math.cos(tilt) * Math.sin(ecliptic), Math.cos(ecliptic)) / rad
  const sidereal = 280.46061837 + 360.98564736629 * n
  return { lat: Math.asin(Math.sin(tilt) * Math.sin(ecliptic)) / rad, lon: wrap(ascension - sidereal) }
}
export const sunlight = (time: number) => {
  const { lat, lon } = overhead(time)
  return xyz(lat, lon)
}
