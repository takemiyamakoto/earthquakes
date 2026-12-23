// The Live card beside the globe: what USGS recorded in the past 24 hours.
import { count } from './catalog.ts'
import { $ } from './globe.ts'
import type { Live } from './pulses.ts'
import { ago, minute, type News } from './realtime.ts'

const day = 24 * 60 * minute
const [width, height] = [254, 54]
/** Higher magnitudes stand taller, from M2 on the baseline to M8 at the top. */
export const tall = (mag: number) => Math.max(3, Math.min(1, (mag - 2) / 6) * (height - 8))
/** Pixels from the left edge, which is 24 hours ago. */
export const across = (age: number) => 3 + (width - 6) * (1 - age / day)

/** One stem per earthquake, like the trace on a drum recorder. */
export function drum(list: Live[], clock: number) {
  const stems = [...list]
    .sort((a, b) => a.mag - b.mag)
    .map((e) => {
      const x = across(clock - e.time).toFixed(1),
        y = height - tall(e.mag)
      return `<g class="${e.mag >= 4.5 ? 'big' : ''}"><path d="M${x} ${height}V${y.toFixed(1)}"/>${e.mag >= 4.5 ? `<circle cx="${x}" cy="${y.toFixed(1)}" r="${e.mag >= 6 ? 4 : 2.6}"/>` : ''}</g>`
    })
  const hours = [6, 12, 18].map((h) => `<path class="hour" d="M${across(h * 60 * minute).toFixed(1)} 0V${height}"/>`)
  return hours.join('') + stems.join('') + `<path class="base" d="M0 ${height}H${width}"/>`
}
const text = (tag: string, words: string) => {
  const el = document.createElement(tag)
  el.textContent = words
  return el
}

export function card(pick: (e: Live) => void, retry: () => void) {
  let news: News | undefined
  let today: Live[] = []
  let rows: { e: Live; age: HTMLElement }[] = []
  const chart = $('now-drum')
  const open = (on: boolean) => {
    $('now').classList.toggle('open', on)
    $('now-latest').setAttribute('aria-expanded', String(on))
  }
  $('now-latest').onclick = () => open(!$('now').classList.contains('open'))
  const near = (e: PointerEvent) => {
    const box = chart.getBoundingClientRect()
    const x = ((e.clientX - box.left) / box.width) * width
    return today.reduce<Live | undefined>((a, b) => {
      const far = (q: Live) => Math.abs(across(Date.now() - q.time) - x) - q.mag / 4
      return !a || far(b) < far(a) ? b : a
    }, undefined)
  }
  chart.onpointermove = (e) => {
    const quake = near(e)
    if (quake) $('now-axis').textContent = `M${quake.mag.toFixed(1)} · ${ago(Date.now() - quake.time)} · ${quake.place}`
  }
  const axis = () => $('now-axis').replaceChildren(text('span', '24 h ago'), text('span', 'Now'))
  chart.onpointerleave = axis
  chart.onclick = (e) => {
    const quake = near(e as PointerEvent)
    if (quake) pick(quake)
  }
  axis()

  /** Ages and the 24-hour window move on even when USGS has nothing new. */
  function tick() {
    if (!news?.at) return
    const clock = Date.now()
    today = news.list.filter((e) => clock - e.time < day)
    $('now-count').textContent = count(today.length)
    const top = today.reduce<Live | undefined>((a, b) => (a && a.mag >= b.mag ? a : b), undefined)
    $('now-top').textContent = top ? `The largest was M${top.mag.toFixed(1)}, ${top.place}.` : ''
    $('now-drum').innerHTML = drum(today, clock)
    for (const { e, age } of rows) age.textContent = ago(clock - e.time).replace(' ago', '')
    const latest = news.list[0]
    if (latest) $('now-latest').querySelector('span')!.textContent = `M${latest.mag.toFixed(1)} · ${ago(clock - latest.time)}`
  }
  setInterval(tick, 10_000)

  return {
    close: () => open(false),
    update(next: News) {
      news = next
      const status = $('now-status')
      $('now').classList.toggle('off', !next.online)
      $('now').classList.toggle('empty', !next.at)
      if (next.online) status.textContent = 'First reports from USGS, every minute.'
      else {
        const again = text('button', 'Try again') as HTMLButtonElement
        again.onclick = retry
        const since = next.at ? ` This is from ${new Date(next.at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}.` : ' The 2015–2025 catalog still works.'
        status.replaceChildren(`USGS did not answer.${since} `, again)
        if (!next.at) $('now-latest').querySelector('span')!.textContent = 'Offline'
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
      tick()
    },
  }
}
