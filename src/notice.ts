// The notice on the main page: places with high odds of an M5+ earthquake in
// the next 7 days. It repeats the Forecast page and adds how such odds fared.
// Call them odds. Nothing here can warn of an earthquake.
import { circle, percent } from './ahead.ts'
import { count, rad, R, xyz } from './catalog.ts'
import { $ } from './globe.ts'
import { arrivals, chance, type Spot } from './outlook.ts'
import type { Overlay } from './overlays.ts'

const minute = 60_000
/** Older odds than this are not this week's. */
const stale = 3 * 60 * minute

/** A circle whose stated chance is high enough to name on the main page. */
export interface Named {
  name: string
  lat: number
  lon: number
  /** Chance of one or more M5+ earthquakes, now and at the quiet level. */
  chance: number
  usual: number
}
/** The circles at or above `limit`, highest first. Only M5+ has a record good
 * enough for this: chances of M6+ stated above a half came true too seldom. */
export function named(spots: Spot[], limit: number, bunch: number, name: (s: Spot) => string): Named[] {
  const odds = (expected: number, usual: number) => chance(arrivals(expected, usual, 1, bunch))
  return spots
    .map((s) => ({ name: name(s), lat: s.lat, lon: s.lon, chance: odds(s.expected, s.usual), usual: odds(s.usual, s.usual) }))
    .filter((s) => s.chance >= limit)
    .sort((a, b) => b.chance - a.chance)
}
/** What followed such places before, from scripts/notice.mjs. */
export interface Past {
  days: number
  limit: number
  from: number
  weeks: number
  weeks_named: number
  named: number
  /** How many had an M5+ within the week. */
  came: number
  /** How many had an M6+ in the month before. */
  followed: number
  /** Large earthquakes, and those inside a place named that week. */
  large: { magnitude: number; recorded: number; named: number }[]
}

export interface State {
  list: Named[]
  record?: Past
  /** When the odds were worked out, or 0. */
  at: number
  failed: boolean
}
/** Everything the card says. */
export function words({ list, record, at, failed }: State, now: number) {
  const old = !at || now - at > stale
  if (!record || old) return failed ? { kind: 'failed' as const, title: 'High odds this week', text: 'These could not be checked, because USGS did not answer.' } : undefined
  const big = record.large.find((l) => l.magnitude === 7)!
  const missed = `${count(big.recorded - big.named)} of ${count(big.recorded)}`
  if (!list.length)
    return {
      kind: 'none' as const,
      title: 'High odds this week',
      text: `No place reaches ${percent(record.limit)} for an M5+ within ${record.days} days. That is no sign of safety.`,
    }
  return {
    kind: 'some' as const,
    title: 'High odds this week',
    short: list.length === 1 ? 'High odds in 1 place' : `High odds in ${list.length} places`,
    lead: `Chance of an M5+ within ${circle} km in ${record.days} days.`,
    text: `Odds, not warnings. Since ${record.from}, ${count(record.came)} of ${count(record.named)} places like this had one within the week, nearly all in aftershock zones. But ${missed} earthquakes of M7+ struck elsewhere.`,
  }
}

/** Outlines of the named places on the globe. */
export function outlines(list: Named[]): Overlay {
  const turn = circle / R
  const rings = list.map(({ lat, lon }) => {
    const [x, y, z] = xyz(lat, lon)
    // Two directions at right angles to the center.
    const east = [-Math.sin(lon * rad), Math.cos(lon * rad), 0]
    const north = [y * 0 - z * east[1], z * east[0], x * east[1] - y * east[0]]
    return Array.from({ length: 49 }, (_, k) => {
      const a = (k * Math.PI) / 24
      const part = (i: number) => Math.cos(turn) * [x, y, z][i] + Math.sin(turn) * (Math.cos(a) * east[i] + Math.sin(a) * north[i])
      return [part(0), part(1), part(2)] as [number, number, number]
    })
  })
  return ({ ctx, X, Y, front }) => {
    ctx.save()
    ctx.strokeStyle = '#ff844b'
    ctx.lineWidth = 2
    for (const ring of rings) {
      ctx.beginPath()
      let down = false
      for (const p of ring) {
        if (!front(p)) down = false
        else if (down) ctx.lineTo(X(p), Y(p))
        else {
          ctx.moveTo(X(p), Y(p))
          down = true
        }
      }
      ctx.stroke()
    }
    ctx.restore()
  }
}

const text = (tag: string, content: string) => {
  const el = document.createElement(tag)
  el.textContent = content
  return el
}
export function notice(pick: (place: Named) => void) {
  let state: State = { list: [], at: 0, failed: false }
  const open = (on: boolean) => {
    $('notice').classList.toggle('open', on)
    $('notice-short').setAttribute('aria-expanded', String(on))
  }
  $('notice-short').onclick = () => open(!$('notice').classList.contains('open'))

  /** Returns the places on the card, which are the ones to mark. */
  function render(): Named[] {
    const says = words(state, Date.now())
    const list = says?.kind === 'some' ? state.list : []
    // An open notice hides Live on phones. Let it back when the list expires.
    if (!list.length) open(false)
    $('notice').hidden = !says
    if (says) {
      $('notice').dataset.kind = says.kind
      $('notice-title').textContent = says.title
      $('notice-short').querySelector('span')!.textContent = says.kind === 'some' ? says.short : says.title
      $('notice-lead').textContent = says.kind === 'some' ? says.lead : ''
      $('notice-text').textContent = says.text
      const focused = document.activeElement?.closest<HTMLElement>('#notice-list button')?.dataset.name
      $('notice-list').replaceChildren(
        ...list.map((place) => {
          const row = document.createElement('li'),
            button = document.createElement('button')
          button.dataset.name = place.name
          button.append(text('b', place.name), text('strong', percent(place.chance)), text('small', `Usually ${percent(place.usual)}`))
          button.onclick = () => pick(place)
          row.append(button)
          return row
        }),
      )
      if (focused) $('notice-list').querySelector<HTMLElement>(`[data-name="${CSS.escape(focused)}"]`)?.focus({ preventScroll: true })
    }
    return list
  }
  return {
    close: () => open(false),
    render,
    show(list: Named[], record: Past, at: number) {
      state = { list, record, at, failed: false }
      return render()
    },
    /** Keep the last answer while it is fresh enough. */
    failed() {
      state = { ...state, failed: true }
      return render()
    },
  }
}
