// The Live card beside the globe: what USGS recorded in the past week, and
// where the forecast is raised because of it.
import { change } from './ahead.ts'
import { count } from './catalog.ts'
import { $ } from './globe.ts'
import { calm, roll } from './motion.ts'
import type { Live } from './pulses.ts'
import { ago, minute, type News } from './realtime.ts'
import type { Raised } from './signals.ts'

const day = 24 * 60 * minute
export const week = 7 * day
const [width, height] = [254, 54]
/** Higher magnitudes stand taller, from M2 on the baseline to M8 at the top. */
export const tall = (mag: number) => Math.max(3, Math.min(1, (mag - 2) / 6) * (height - 8))
/** Pixels from the left edge, which is 7 days ago. */
export const across = (age: number) => 3 + (width - 6) * (1 - age / week)

/** One stem per earthquake, like the trace on a drum recorder. */
export function drum(list: Live[], clock: number) {
  const stems = [...list]
    .sort((a, b) => a.mag - b.mag)
    .map((e) => {
      const x = across(clock - e.time).toFixed(1),
        y = height - tall(e.mag)
      return `<g class="${e.mag >= 4.5 ? 'big' : ''}" style="--x:${(1 - (clock - e.time) / week).toFixed(3)}"><path d="M${x} ${height}V${y.toFixed(1)}"/>${e.mag >= 5.5 ? `<circle cx="${x}" cy="${y.toFixed(1)}" r="${e.mag >= 6.5 ? 4 : 2.6}"/>` : ''}</g>`
    })
  const days = [1, 2, 3, 4, 5, 6].map((d) => `<path class="hour" d="M${across(d * day).toFixed(1)} 0V${height}"/>`)
  return days.join('') + stems.join('') + `<path class="base" d="M0 ${height}H${width}"/>`
}
const text = (tag: string, words: string) => {
  const el = document.createElement(tag)
  el.textContent = words
  return el
}
/** Day and time during a replay, in UTC like the catalog. */
export const stamp = (clock: number) =>
  new Date(clock).toLocaleString('en-GB', { weekday: 'short', day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit', timeZone: 'UTC' }) + ' UTC'

export interface Place extends Raised {
  p: number
  quiet: number
  /** What was recorded nearby. */
  about: string
}
interface Hooks {
  pick: (e: Live) => void
  retry: () => void
  place: (e: Place) => void
}
export function card({ pick, retry, place }: Hooks) {
  let news: News | undefined
  let shown: Live[] = []
  let rows: { e: Live; age: HTMLElement }[] = []
  /** The clock of a replay, or undefined while the card is live. */
  let past: number | undefined
  const chart = $('now-drum')
  const open = (on: boolean) => {
    $('now').classList.toggle('open', on)
    $('now-latest').setAttribute('aria-expanded', String(on))
  }
  $('now-latest').onclick = () => open(!$('now').classList.contains('open'))
  function tab(name: 'odds' | 'latest') {
    $('now-odds').hidden = name !== 'odds'
    $('now-list').hidden = name !== 'latest'
    document.querySelectorAll<HTMLElement>('#now-tabs button').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.tab === name)))
  }
  document.querySelectorAll<HTMLElement>('#now-tabs button').forEach((b) => (b.onclick = () => tab(b.dataset.tab as 'odds')))
  const near = (e: PointerEvent) => {
    const box = chart.getBoundingClientRect()
    const x = ((e.clientX - box.left) / box.width) * width
    return shown.reduce<Live | undefined>((a, b) => {
      const far = (q: Live) => Math.abs(across(Date.now() - q.time) - x) - q.mag * 0.7
      return !a || far(b) < far(a) ? b : a
    }, undefined)
  }
  chart.onpointermove = (e) => {
    const quake = near(e)
    if (quake && past === undefined) $('now-axis').textContent = `M${quake.mag.toFixed(1)} · ${ago(Date.now() - quake.time)} · ${quake.place}`
  }
  const axis = () => $('now-axis').replaceChildren(text('span', '7 days ago'), text('span', 'Now'))
  chart.onpointerleave = () => {
    if (past === undefined) axis()
  }
  chart.onclick = (e) => {
    const quake = near(e as PointerEvent)
    if (quake) pick(quake)
  }
  axis()
  const cursor = document.createElementNS('http://www.w3.org/2000/svg', 'path')
  cursor.setAttribute('class', 'cursor')

  /** Count and name the largest of the 24 hours before `clock`. */
  function summary(clock: number) {
    const today = shown.filter((e) => e.time <= clock && clock - e.time < day)
    if (past === undefined) roll($('now-count'), today.length, (v) => count(Math.round(v)))
    else $('now-count').textContent = count(today.length)
    const top = today.reduce<Live | undefined>((a, b) => (a && a.mag >= b.mag ? a : b), undefined)
    $('now-top').textContent = top ? `Largest: M${top.mag.toFixed(1)}, ${top.place}.` : ''
  }
  let drawn = ''
  /** Ages and the week move on even when USGS has nothing new. */
  function tick() {
    if (!news?.at || past !== undefined) return
    const clock = Date.now()
    shown = news.list.filter((e) => clock - e.time < week)
    summary(clock)
    const marks = drum(shown, clock)
    if (marks !== drawn) chart.innerHTML = drawn = marks
    for (const { e, age } of rows) age.textContent = ago(clock - e.time).replace(' ago', '')
  }
  setInterval(tick, 10_000)

  let picked = -1
  let places: Place[] = []
  function mark(cell: number) {
    picked = cell
    for (const b of $('odds-list').querySelectorAll<HTMLElement>('button')) {
      const on = Number(b.dataset.cell) === cell
      b.setAttribute('aria-pressed', String(on))
      // Scroll the list alone. scrollIntoView would move the page on phones.
      if (on) $('odds-list').scrollTo({ top: b.parentElement!.offsetTop - $('odds-list').offsetTop - 8, behavior: calm.matches ? 'instant' : 'smooth' })
    }
  }

  return {
    close: () => open(false),
    /** Show the replay's clock, or return to live with undefined. */
    rewind(clock?: number) {
      const live = clock === undefined
      const starting = past === undefined && !live
      past = clock
      $('replay').setAttribute('aria-pressed', String(!live))
      $('replay').querySelector('span')!.textContent = live ? 'Replay week' : 'Stop'
      chart.classList.toggle('replaying', !live)
      if (live) {
        cursor.remove()
        axis()
        tick()
        return
      }
      if (starting) chart.append(cursor)
      const x = across(Date.now() - clock)
      cursor.setAttribute('d', `M${x.toFixed(1)} -3V${height}`)
      chart.style.setProperty('--at', (1 - (Date.now() - clock) / week).toFixed(4))
      $('now-axis').textContent = stamp(clock)
      summary(clock)
    },
    mark,
    /** List raised places, or say why there are none. */
    raised(list: Place[], note: string) {
      places = list
      const focused = document.activeElement?.closest<HTMLElement>('#odds-list button')?.dataset.cell
      $('odds-note').textContent = note
      $('odds-care').hidden = !list.length
      const top = Math.max(...list.map((e) => e.p))
      $('odds-list').replaceChildren(
        ...list.map((e) => {
          const row = document.createElement('li'),
            button = document.createElement('button'),
            bar = text('span', '')
          bar.className = 'bar'
          bar.style.setProperty('--p', String(e.p / top))
          bar.style.setProperty('--q', String(e.quiet / top))
          button.dataset.cell = String(e.cell)
          button.setAttribute('aria-pressed', String(e.cell === picked))
          const about = text('small', `${e.about}`)
          about.className = 'about'
          button.append(text('i', String(e.rank)), text('b', e.name), text('strong', e.chance), bar, text('small', change(e.quiet, e.ratio)), about)
          button.onclick = () => place(e)
          // A sideways phone may have room for only one row. Keep its
          // heading and chance visible even if expanded text needs scrolling.
          button.onfocus = () => requestAnimationFrame(() => {
            if (document.activeElement !== button || !button.matches(':focus-visible')) return
            const list = $('odds-list')
            const bounds = list.getBoundingClientRect()
            const item = button.getBoundingClientRect()
            if (item.top < bounds.top || item.bottom > bounds.bottom)
              list.scrollBy({ top: item.top - bounds.top, behavior: 'instant' })
          })
          row.append(button)
          return row
        }),
      )
      if (focused) $('odds-list').querySelector<HTMLElement>(`[data-cell="${CSS.escape(focused)}"]`)?.focus({ preventScroll: true })
    },
    get places() {
      return places
    },
    /** Open the list of raised places. */
    odds: () => tab('odds'),
    update(next: News) {
      news = next
      const status = $('now-status')
      $('now').classList.toggle('off', !next.online)
      $('now').classList.toggle('empty', !next.at)
      if (next.online) {
        status.textContent = 'Updated every minute. Outside the US, few events below M4.5 are listed.'
        $('now-latest').querySelector('span')!.textContent = 'Live & forecast'
      } else {
        const again = text('button', 'Try again') as HTMLButtonElement
        again.onclick = retry
        const since = next.at ? ` This is from ${new Date(next.at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}.` : ' The 2015–2025 catalog still works.'
        status.replaceChildren(`USGS did not answer.${since} `, again)
        if (!next.at) $('now-latest').querySelector('span')!.textContent = 'Forecast · Offline'
      }
      if (!next.at) return
      const isNew = new Set(next.added.map((e) => e.id))
      const focused = document.activeElement?.closest<HTMLElement>('#now-list button')?.dataset.id
      rows = []
      $('now-list').replaceChildren(
        ...next.list.slice(0, 12).map((e) => {
          const row = document.createElement('li'),
            button = document.createElement('button'),
            age = text('small', '')
          const size = text('b', e.mag.toFixed(1))
          size.style.setProperty('--size', String(Math.min(1, Math.max(0, (e.mag - 2.5) / 4.5))))
          button.dataset.id = e.id
          button.append(size, text('span', e.place), age)
          button.title = e.place
          button.onclick = () => pick(e)
          row.classList.toggle('new', isNew.has(e.id))
          row.append(button)
          rows.push({ e, age })
          return row
        }),
      )
      if (focused) $('now-list').querySelector<HTMLElement>(`[data-id="${CSS.escape(focused)}"]`)?.focus({ preventScroll: true })
      // Only sizable news interrupts a screen reader.
      const big = next.added.find((e) => e.mag >= 4.5)
      if (big) $('now-news').textContent = `New earthquake, M${big.mag.toFixed(1)}, ${big.place}`
      if (next.added.length) {
        $('now').classList.remove('jolt')
        void $('now').offsetWidth
        $('now').classList.add('jolt')
      }
      tick()
    },
  }
}

/** A banner for a sizable new earthquake. It leaves by itself. */
export function flash() {
  const box = $('flash')
  const [show, dismiss] = box.querySelectorAll('button')
  let timer = 0
  const close = () => {
    clearTimeout(timer)
    box.hidden = true
  }
  dismiss.onclick = close
  return (e: Live, pick: (e: Live) => void) => {
    close()
    box.querySelector('span')!.replaceChildren(text('b', `New M${e.mag.toFixed(1)}`), ` ${e.place}`)
    show.onclick = () => {
      close()
      pick(e)
    }
    box.hidden = false
    timer = window.setTimeout(close, 16_000)
    // Stay while someone is reading or about to press.
    box.onpointerenter = () => clearTimeout(timer)
    box.onpointerleave = () => (timer = window.setTimeout(close, 6_000))
  }
}
