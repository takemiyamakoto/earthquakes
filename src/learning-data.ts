// Input for the experimental learner only. The live models and their
// registered tests never consume this cache. All times here are UTC ms.
import { address, day, fields, reports } from './feed.ts'

export interface LearningEvent {
  id: string
  time: number
  lat: number
  lon: number
  mag: number
}

export interface ArchiveState {
  events: LearningEvent[]
  /** Exclusive upper bound, always a UTC midnight. */
  end: number
  status: 'checking' | 'online' | 'offline' | 'paused'
  /** Last successful remote check, zero for the bundled archive. */
  checked: number
}

const start = Date.UTC(2026, 0, 1)
export const endOfArchive = Date.UTC(2026, 11, 22)
const overlap = endOfArchive - 2 * day
// The 2027 catalog is reserved. This is deliberately independent of the clock.
export const limit = Date.UTC(2027, 0, 1)
const key = 'seismic-atlas.learning.2026.v1'
const through = () => Math.min(limit, Math.floor(Date.now() / day) * day)

function validate(events: LearningEvent[], from: number, end: number, count: number) {
  if (!Number.isInteger(count) || count <= 0 || count >= 20_000 || events.length !== count)
    throw Error('Incomplete earthquake catalog')
  const seen = new Set<string>()
  for (const { id, time, lat, lon, mag } of events) {
    if (
      typeof id !== 'string' ||
      !/^[a-zA-Z0-9_.:-]{1,128}$/.test(id) ||
      seen.has(id) ||
      !Number.isSafeInteger(time) ||
      time < from ||
      time >= end ||
      !Number.isFinite(lat) ||
      Math.abs(lat) > 90 ||
      !Number.isFinite(lon) ||
      Math.abs(lon) > 180 ||
      !Number.isFinite(mag) ||
      mag < 4.8
    )
      throw Error('Invalid earthquake record')
    seen.add(id)
  }
  return events.sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
}

function parse(csv: string, from: number, end: number, count: number) {
  // reports() intentionally skips malformed rows in the live ticker. Here
  // every row must be present before a learner can advance to another day.
  const [head, ...lines] = csv.trim().split(/\r?\n/)
  const names = fields(head)
  const numeric = ['latitude', 'longitude', 'mag'].map((k) => names.indexOf(k))
  const time = names.indexOf('time')
  if (lines.length !== count || new Set(names).size !== names.length) throw Error('Incomplete catalog')
  for (const line of lines) {
    const row = fields(line)
    if (
      row.length !== names.length ||
      numeric.some((i) => !row[i]?.trim()) ||
      !/^2026-\d\d-\d\dT\d\d:\d\d:\d\d(\.\d{1,3})?Z$/.test(row[time]) ||
      new Date(row[time]).toISOString().slice(0, 19) !== row[time].slice(0, 19)
    )
      throw Error('Invalid earthquake row')
  }
  const events = reports(csv).map(({ id, time, lat, lon, mag }) => ({
    id,
    time: Math.round(time * day),
    lat,
    lon,
    mag,
  }))
  return validate(events, from, end, count)
}

interface Tail {
  events: LearningEvent[]
  count: number
  checked: number
  end: number
}

function cached(): Tail | undefined {
  try {
    const raw = localStorage.getItem(key)
    if (!raw) return
    const { events, count, checked, end }: Tail = JSON.parse(raw)
    if (
      !Number.isSafeInteger(end) ||
      end % day ||
      end < endOfArchive ||
      end > through() ||
      !Number.isSafeInteger(checked) ||
      checked < end ||
      checked > Date.now()
    )
      return
    const rows = events.map(({ id, time, lat, lon, mag }) => ({ id, time, lat, lon, mag }))
    return { events: validate(rows, overlap, end, count), checked, count, end }
  } catch {
    // A disabled storage API or an incomplete entry leaves the archive intact.
    return
  }
}

async function fetchTail(end: number, signal: AbortSignal): Promise<Tail> {
  if (end < endOfArchive || end > through() || end % day) throw Error('Invalid update window')
  const url = new URL(address(new Date(overlap).toISOString(), 4.8))
  // ComCat includes the end instant. Exclude today's reports even at midnight.
  url.searchParams.set('endtime', new Date(end - 1).toISOString())
  const size = new URL(url)
  size.pathname = size.pathname.replace(/query$/, 'count')
  size.searchParams.delete('format')
  size.searchParams.delete('orderby')
  const get = async (u: URL) => {
    const r = await fetch(u.href, { signal, cache: 'no-store' })
    if (r.status !== 200) throw Error('USGS catalog unavailable')
    return r.text()
  }
  // The count is independent of CSV decoding. A truncated response or a
  // catalog change between requests leaves the previous snapshot in use.
  const [csv, n] = await Promise.all([get(url), get(size)])
  const count = Number(n.trim())
  const events = parse(csv, overlap, end, count)
  if (end > through()) throw Error('Clock changed during update')
  return { events, count, end, checked: Date.now() }
}

/** Replace the whole overlap, including deleted and revised reports. The
 * replay can rebuild from the same sorted sequence after a browser restart. */
export function observeArchive(csv: string, callback: (state: ArchiveState) => void) {
  const bundled = parse(csv, start, endOfArchive, 3367) // research/protocol.lock.json
  const prefix = bundled.filter((e) => e.time < overlap)
  const initial = Math.min(endOfArchive, through())
  let state: ArchiveState = {
    events: bundled.filter((e) => e.time < initial),
    end: initial,
    checked: 0,
    status: 'checking',
  }
  function install(tail: Tail) {
    const ids = new Set(tail.events.map((e) => e.id))
    const events = [...prefix.filter((e) => !ids.has(e.id)), ...tail.events]
    const same =
      events.length === state.events.length &&
      events.every((e, i) => {
        const old = state.events[i]
        return (
          e.id === old.id &&
          e.time === old.time &&
          e.lat === old.lat &&
          e.lon === old.lon &&
          e.mag === old.mag
        )
      })
    state = { ...state, events: same ? state.events : events, end: tail.end, checked: tail.checked }
  }

  const prior = cached()
  if (prior) install(prior)
  let stopped = false
  let timer = 0
  let active: AbortController | undefined

  function show(status: ArchiveState['status']) {
    state = { ...state, status }
    callback(state)
  }
  function schedule() {
    clearTimeout(timer)
    if (stopped || document.hidden || state.status === 'paused') return
    const next = state.status === 'offline' ? 5 * 60_000 : 60 * 60_000
    timer = window.setTimeout(refresh, Math.min(next, day - (Date.now() % day)))
  }
  async function refresh() {
    if (stopped || active) return
    clearTimeout(timer)
    const end = through()
    if (end < endOfArchive) {
      state = { ...state, events: bundled.filter((e) => e.time < end), end, checked: 0 }
      show('offline')
      schedule()
      return
    }
    if (end < state.end) {
      // A clock correction cannot make a previously cached day observable early.
      state = { ...state, events: state.events.filter((e) => e.time < end), end, checked: 0 }
    }
    active = new AbortController()
    show('checking')
    let tail: Tail | undefined
    try {
      tail = await fetchTail(end, AbortSignal.any([active.signal, AbortSignal.timeout(20_000)]))
    } catch {
      // Failed or malformed updates must never be interpreted as quiet days.
    }
    active = undefined
    if (stopped) return
    // A second tab may have caught up across midnight during this request.
    const shared = cached()
    if (shared && shared.end > (tail?.end ?? state.end)) install(shared)
    else if (tail) {
      install(tail)
      try {
        localStorage.setItem(key, JSON.stringify(tail))
      } catch {
        // The in-memory replay still works without browser storage.
      }
    }
    show(state.end === limit ? 'paused' : !tail ? 'offline' : 'online')
    if (through() > Math.max(end, state.end) && !document.hidden) void refresh()
    else schedule()
  }
  const visibility = () => {
    clearTimeout(timer)
    if (!document.hidden && state.status !== 'paused') void refresh()
  }
  document.addEventListener('visibilitychange', visibility)
  if (state.end === limit) show('paused')
  else if (document.hidden) show('checking')
  else void refresh()
  return {
    retry: () => void refresh(),
    stop() {
      stopped = true
      document.removeEventListener('visibilitychange', visibility)
      clearTimeout(timer)
      active?.abort()
    },
  }
}
