import names from '../data/place-names.json' with { type: 'json' }
import { near } from './feed.ts'

const spellings: Record<string, string> = names
const missing = /[?\uFFFD]/

/** Some ComCat labels already contain question marks in place of letters.
 * Match the entire name and region, keeping the original distance and bearing. */
export function displayPlace(place: string) {
  if (!missing.test(place)) return place
  const name = near(place)
  const fixed = spellings[name.replaceAll('\uFFFD', '?')]
  if (fixed) return place.replace(name, fixed)

  // A distance from an unidentified town says nothing about the region's center.
  const region = name.split(',').slice(1).join(',').trim()
  return region && !missing.test(region) ? region : 'Unnamed place'
}
