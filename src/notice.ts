// The notice on the main page: places with high odds of an M5+ earthquake in
// the next 7 days. It repeats the Forecast page and adds how such odds fared.
// Call them odds. Nothing here can warn of an earthquake.
import { count, rad, R, xyz } from './catalog.ts'
import { $ } from './globe.ts'
import { circle, percent, type Raised, type Past } from './odds.ts'
import type { Answer, Ask } from './odds-worker.ts'
import type { Overlay } from './overlays.ts'
import type { News } from './realtime.ts'

const minute = 60_000
/** Work the odds out again this often, or after a new M5+ earthquake. */
const refresh = 60 * minute
const retry = 10 * minute
/** Older odds than this are not this week's. */
const stale = 3 * 60 * minute

export interface State {
  list: Raised[]
  record?: Past
  /** When the odds were worked out, or 0. */
  at: number
  failed: boolean
}
/** The latest M5+ earthquake that USGS lists. A new one changes the odds. */
const latest = (news: Pick<News, 'list'>) => news.list.find((e) => e.mag >= 5)?.id
export interface Try {
  at: number
  latest?: string
}
/** Whether to work the odds out again, given the last try. */
export function due(last: Try, failed: boolean, news: Pick<News, 'online' | 'list'>, now: number) {
  if (!news.online) return false
  if (failed) return now - last.at >= retry
  return latest(news) !== last.latest || now - last.at >= refresh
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
export function outlines(list: Raised[]): Overlay {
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
export function notice(ask: Ask, pick: (place: Raised) => void, changed: (list: Raised[]) => void) {
  let state: State = { list: [], at: 0, failed: false }
  let last: Try = { at: 0 },
    waiting = false,
    worker: Worker | undefined
  const open = (on: boolean) => {
    $('notice').classList.toggle('open', on)
    $('notice-short').setAttribute('aria-expanded', String(on))
  }
  $('notice-short').onclick = () => open(!$('notice').classList.contains('open'))

  function render() {
    const says = words(state, Date.now())
    const list = says?.kind === 'some' ? state.list : []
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
    changed(list)
  }
  function start() {
    const w = new Worker(new URL('./odds-worker.ts', import.meta.url), { type: 'module' })
    w.onmessage = ({ data }: MessageEvent<Answer>) => {
      waiting = false
      if ('error' in data) {
        console.warn(data.error)
        state = { ...state, failed: true }
      } else state = { ...data, failed: false }
      render()
    }
    w.onerror = (e) => {
      console.warn(e.message)
      waiting = false
      state = { ...state, failed: true }
      render()
    }
    return w
  }
  return {
    close: () => open(false),
    /** Called about once a minute, whenever USGS has answered or failed to. */
    check(news: Pick<News, 'online' | 'list'>) {
      const now = Date.now()
      if (!waiting && due(last, state.failed, news, now)) {
        waiting = true
        last = { at: now, latest: latest(news) }
        worker ??= start()
        worker.postMessage(ask)
      } else if (!news.online) state = { ...state, failed: true }
      if (!waiting) render()
    },
  }
}
