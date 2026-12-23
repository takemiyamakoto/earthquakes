// Recent earthquakes straight from USGS. Depth is dropped on arrival: the
// 2027 test scores depths that nobody here may see before it runs.
import type { Shock } from './outlook.ts'

export interface Report extends Shock {
  id: string
  place: string
}
export const day = 86_400_000
export const days = (iso: string) => Date.parse(iso) / day

/** Split one CSV line, honoring quotes. */
export function fields(line: string) {
  const out: string[] = []
  let text = '',
    quoted = false
  for (let i = 0; i < line.length; i++) {
    const c = line[i]
    if (c === '"') {
      if (quoted && line[i + 1] === '"') text += line[++i]
      else quoted = !quoted
    } else if (c === ',' && !quoted) {
      out.push(text)
      text = ''
    } else text += c
  }
  return [...out, text]
}

/** Read any ComCat table with a header row. Rows without a size are skipped. */
export function reports(csv: string): Report[] {
  const [head, ...rows] = csv.trim().split(/\r?\n/)
  const name = fields(head)
  const at = (key: string) => name.indexOf(key)
  const [time, lat, lon, mag, id, place, type] = ['time', 'latitude', 'longitude', 'mag', 'id', 'place', 'type'].map(at)
  if ([time, lat, lon, mag].some((i) => i < 0)) throw new Error('Unexpected columns in the earthquake feed')
  return rows
    .map(fields)
    .filter((r) => r[mag] !== '' && r[mag] !== undefined && (type < 0 || r[type] === 'earthquake'))
    .map((r) => ({ time: days(r[time]), lat: +r[lat], lon: +r[lon], mag: +r[mag], id: r[id] ?? '', place: place < 0 ? '' : (r[place] ?? '') }))
    .filter((r) => [r.time, r.lat, r.lon, r.mag].every(Number.isFinite))
    .sort((a, b) => a.time - b.time)
}

export function address(from: string, minimum: number) {
  const query = new URLSearchParams({
    format: 'csv',
    starttime: from,
    minmagnitude: String(minimum),
    eventtype: 'earthquake',
    orderby: 'time-asc',
  })
  return 'https://earthquake.usgs.gov/fdsnws/event/1/query?' + query
}

/** Every M5+ earthquake since `from`, or an error if USGS does not answer. */
export async function latest(from: string, minimum: number, wait = 20_000) {
  const reply = await fetch(address(from, minimum), { signal: AbortSignal.timeout(wait) })
  if (!reply.ok) throw new Error('USGS answered ' + reply.status)
  return reports(await reply.text())
}

/** Turn "70 km W of Firuzabad, Iran" into "Firuzabad, Iran". */
export const near = (place: string) => place.replace(/^\s*\d+\s*km\s+[NSEW]+\s+of\s+/i, '').trim()
