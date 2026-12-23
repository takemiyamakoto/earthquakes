// The live forecast: where, when and how large, as chances. The page fetches
// recent earthquakes and applies a model fitted beforehand by research/outlook.
import { count, xyz, type Quake, type XYZ } from './catalog.ts'
import { day, latest, near, reports, type Report } from './feed.ts'
import { ramp } from './curvature-map.ts'
import { get, type Overlay } from './overlays.ts'
import type { Live } from './pulses.ts'
import { arrivals, chance, Forecaster, hotspots, type Outlook, type OutlookModel, type Spot } from './outlook.ts'

const circle = 300
const refresh = 5 * 60_000
const esc = (s: string) => s.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]!)

/** Whole percents, with honest ends. */
export function percent(p: number) {
  if (p > 0.99) return 'over 99%'
  if (p >= 0.0995) return Math.round(100 * p) + '%'
  if (p >= 0.001) return (100 * p).toFixed(1) + '%'
  return 'under 0.1%'
}
export function wait(inDays: number) {
  if (inDays < 1 / 24) return Math.max(1, Math.round(inDays * 1440)) + ' minutes'
  if (inDays < 2) return plural(Math.round(inDays * 24), 'hour')
  if (inDays < 60) return plural(Math.round(inDays), 'day')
  if (inDays < 730) return plural(Math.round(inDays / 30.4), 'month')
  return plural(Math.round(inDays / 365.25), 'year')
}
const date = (time: number) => new Date(time * day).toLocaleDateString('en-US', { dateStyle: 'medium', timeZone: 'UTC' })
const plural = (n: number, unit: string) => count(n) + ' ' + unit + (n === 1 ? '' : 's')
const spans: Record<number, string> = { 1: '24 hours', 7: '7 days', 30: '30 days' }

/** Name a circle after the recorded earthquake closest to its center. */
export function label(spot: { lat: number; lon: number }, known: Report[]) {
  const c = xyz(spot.lat, spot.lon)
  let best = '',
    most = -2
  for (const e of known) {
    if (!e.place) continue
    const p = xyz(e.lat, e.lon)
    const d = p[0] * c[0] + p[1] * c[1] + p[2] * c[2]
    if (d > most) [best, most] = [e.place, d]
  }
  return near(best) || Math.abs(spot.lat).toFixed(1) + '°' + (spot.lat < 0 ? 'S' : 'N')
}

/** The busiest cells that together hold `part` of all expected events. */
export function busiest(f: Outlook, part: number) {
  const order = Array.from(f.rate.keys()).sort((a, b) => f.rate[b] - f.rate[a])
  const goal = part * f.rate.reduce((a, b) => a + b, 0)
  let sum = 0,
    n = 0
  while (sum < goal && n < order.length) sum += f.rate[order[n++]]
  return order.slice(0, n)
}

/** Ask USGS for the past month even where bundled records reach further.
 * Its copy has place names and later corrections. */
export const overlap = (end: number, now: number) => Math.min(end, now - 31)
export const join = (bundled: Report[], fresh: Report[], since: number) => [...bundled.filter((e) => e.time < since), ...fresh.filter((e) => e.time >= since)]

/** Compare a finished forecast with what was then recorded. */
export function review(forecaster: Forecaster, known: Report[], now: number, span: number) {
  const issue = now - span
  const f = forecaster.at(issue, known, span)
  const shaded = new Set(busiest(f, 0.9))
  const later = known.filter((e) => e.time >= issue && e.time < now && e.mag >= forecaster.model.minimum_magnitude)
  return {
    expected: f.rate.reduce((a, b) => a + b, 0),
    recorded: later.length,
    inside: later.filter((e) => shaded.has(forecaster.cells.index(e.lat, e.lon))).length,
    area: shaded.size / forecaster.cells.n,
  }
}

export interface Scene {
  fill?: Overlay
  marks: Overlay[]
  /** Earthquakes that pulse because they are less than a day old. */
  live?: Live[]
}
export interface Stage {
  show: (scene: Scene) => void
  go: (view: { lat: number; lon: number; zoom: number }) => void
}

export async function live(host: HTMLElement, events: Quake[], recentUrl: string, stage: Stage) {
  const [model, replay, bytes, year] = await Promise.all([
    get<OutlookModel>('outlook-model.json'),
    get<{ horizons: { days: number; bunch: number }[] }>('outlook-replay.json'),
    fetch('./data/outlook-maps.bin').then(async (r) => {
      if (!r.ok) throw new Error('outlook-maps.bin ' + r.status)
      return new Uint8Array(await r.arrayBuffer())
    }),
    fetch(recentUrl).then((r) => r.text()),
  ])
  const forecaster = new Forecaster(model, bytes)
  const { cells } = forecaster
  const bundled: Report[] = [
    ...events.map((e) => ({ time: Date.parse(e.time) / day, lat: e.lat, lon: e.lon, mag: e.mag, id: e.id, place: e.place })),
    ...reports(year),
  ]
  const end = Date.parse(model.trained_through) / day
  const state = { days: 1, magnitude: 5, picked: -1 /* a cell */ }
  let known = bundled,
    now = end,
    online: boolean | undefined
  const held = new Map<number, Outlook>()
  const forecast = (span: number) => {
    if (!held.has(span)) held.set(span, forecaster.at(now, known, span))
    return held.get(span)!
  }
  let spots: Spot[] = []

  host.innerHTML = `
    <div class="live-panels"><section class="glass live-main" aria-label="Forecast">
      <h1>Where earthquakes are most likely next</h1>
      <p class="live-status" role="status"></p>
      <div class="segmented" role="group" aria-label="Time window">${model.horizons.map((h) => `<button data-days="${h.days}">${spans[h.days]}</button>`).join('')}</div>
      <div class="segmented" role="group" aria-label="Minimum size">${[5, 6, 7].map((m) => `<button data-mag="${m}">M${m}+</button>`).join('')}</div>
      <div class="live-world"></div>
      <h2>Highest chances <span>within ${circle} km</span></h2>
      <ol class="live-spots"></ol>
      <p class="live-care"><b>These are odds, not warnings.</b> Nobody can name the time, place and size of the next earthquake. Large ones often strike where the chance looks low. Follow your local authorities for safety. <a href="#findings/outlook">How well does it work?</a></p>
    </section>
    <section class="glass live-side" aria-label="Recent earthquakes">
      <h2>Recorded in 7 days</h2>
      <ol class="live-recent"></ol>
      <h2>Last week's forecast</h2>
      <p class="live-review"></p>
    </section></div>
    <div class="live-key"><div></div><span>Lower</span><span>Higher chance</span><p></p></div>`
  host.style.setProperty('--ramp', `linear-gradient(90deg, ${[0, 64, 128, 192, 255].map((i) => `rgb(${ramp[i].map(Math.round).join(' ')})`).join(', ')})`)
  const part = (name: string) => host.querySelector<HTMLElement>('.' + name)!

  function shade(f: Outlook): Overlay {
    const list = busiest(f, 0.9)
    part('live-key').querySelector('p')!.textContent =
      `Shading holds 90% of expected earthquakes on ${(100 * (list.length / cells.n)).toFixed(0)}% of Earth. Rings are earthquakes from the past 30 days. Those from the past day pulse.`
    const [high, low] = [Math.log(f.rate[list[Math.min(list.length - 1, 20)]]), Math.log(f.rate[list[list.length - 1]])]
    const shapes = list.map((i) => {
      const ring = cells.rings.find((r) => i < r.start + r.width)!
      const w = 180 / ring.width
      const z = Math.sin((ring.lat * Math.PI) / 180)
      const edge = (k: number) => (Math.asin(Math.max(-1, Math.min(1, z + (k * ring.width) / cells.n))) * 180) / Math.PI
      const [a, b, l] = [edge(-1), edge(1), cells.lon[i]]
      const t = Math.max(0, Math.min(1, (Math.log(f.rate[i]) - low) / Math.max(1e-9, high - low)))
      return {
        corners: [xyz(a, l - w), xyz(a, l + w), xyz(b, l + w), xyz(b, l - w)] as XYZ[],
        color: `rgba(${ramp[Math.round(255 * t)].join(',')},${(0.25 + 0.6 * t).toFixed(2)})`,
      }
    })
    return ({ ctx, X, Y, front }) => {
      for (const { corners, color } of shapes) {
        if (!front(corners[0]) || !front(corners[2])) continue
        ctx.beginPath()
        for (const p of corners) ctx.lineTo(X(p), Y(p))
        ctx.closePath()
        ctx.fillStyle = color
        ctx.fill()
      }
    }
  }
  function rings(): Overlay {
    const list = known.filter((e) => e.time > now - 30 && e.time <= now && e.mag >= 5).map((e) => ({ p: xyz(e.lat, e.lon), mag: e.mag, age: now - e.time }))
    return ({ ctx, X, Y, front, r }) => {
      ctx.save()
      for (const { p, mag, age } of list) {
        if (!front(p)) continue
        ctx.globalAlpha = age < 1 ? 1 : age < 7 ? 0.75 : 0.35
        ctx.lineWidth = age < 1 ? 2.2 : 1.3
        ctx.strokeStyle = '#ffffff'
        ctx.beginPath()
        ctx.arc(X(p), Y(p), (2.5 + 2.2 * (mag - 5) ** 1.3) * Math.min(2, Math.sqrt(r / 320)), 0, 2 * Math.PI)
        ctx.stroke()
      }
      ctx.restore()
    }
  }
  function numbers(): Overlay {
    const list = spots.map((s, i) => ({ p: xyz(s.lat, s.lon), i }))
    return ({ ctx, X, Y, front }) => {
      ctx.save()
      ctx.font = '600 11px Geist'
      ctx.textAlign = 'center'
      ctx.textBaseline = 'middle'
      for (const { p, i } of [...list].reverse()) {
        if (!front(p)) continue
        const on = spots[i].cell === state.picked
        ctx.beginPath()
        ctx.arc(X(p), Y(p), on ? 12 : 9.5, 0, 2 * Math.PI)
        ctx.fillStyle = on ? '#ff844b' : '#0c121ce6'
        ctx.strokeStyle = on ? '#ffd2bb' : '#ff844b'
        ctx.lineWidth = 1.5
        ctx.fill()
        ctx.stroke()
        ctx.fillStyle = on ? '#130f0c' : '#ffffff'
        ctx.fillText(String(i + 1), X(p), Y(p) + 0.5)
      }
      ctx.restore()
    }
  }
  let scene: Scene = { marks: [] }
  let fill: Overlay | undefined, circles: Overlay

  function draw(grow = false) {
    const f = forecast(state.days)
    const share = forecaster.larger(state.magnitude)
    const all = f.rate.reduce((a, b) => a + b, 0)
    const total = all * share
    const calm = f.usual.reduce((a, b) => a + b, 0)
    const { bunch } = replay.horizons.find((h) => h.days === state.days)!
    const odds = (expected: number, usual: number) => chance(arrivals(expected, usual, share, bunch))
    const pace = arrivals(all, calm, share, bunch)
    const largest = forecaster.largest(all, calm, bunch)
    host.querySelectorAll<HTMLButtonElement>('[data-days]').forEach((b) => b.setAttribute('aria-pressed', String(+b.dataset.days! === state.days)))
    host.querySelectorAll<HTMLButtonElement>('[data-mag]').forEach((b) => b.setAttribute('aria-pressed', String(+b.dataset.mag! === state.magnitude)))
    const span = spans[state.days]
    part('live-world').innerHTML = `
      <strong>${percent(chance(pace))}</strong>
      <span>chance of an M${state.magnitude}+ somewhere on Earth in the next ${span}. We expect ${total < 0.1 ? total.toFixed(2) : total < 10 ? total.toFixed(1) : Math.round(total)}. At this pace, half of all waits for the next one are under ${wait((Math.LN2 * state.days) / pace)}.${largest ? ` The largest is as likely as not to top M${largest.toFixed(1)}.` : ''}</span>`
    // Bunching weighs less on large sizes, so the order depends on the size.
    spots.sort((a, b) => odds(b.expected, b.usual) - odds(a.expected, a.usual))
    const names = spots.map((s) => label(s, known))
    const top = odds(spots[0].expected, spots[0].usual)
    // Redrawing the list would drop keyboard focus, so follow the same place.
    const focused = part('live-spots').contains(document.activeElement) ? Number((document.activeElement as HTMLElement).dataset.cell) : -1
    part('live-spots').classList.toggle('grow', grow)
    part('live-spots').innerHTML = spots
      .map((s, i) => {
        const p = odds(s.expected, s.usual),
          usual = odds(s.usual, s.usual)
        const times = s.expected / s.usual
        return `<li><button data-spot="${i}" data-cell="${s.cell}" aria-pressed="${s.cell === state.picked}"><i>${i + 1}</i><b>${esc(names[i])}</b><strong>${percent(p)}</strong><span class="bar"><span style="width:${((100 * p) / top).toFixed(1)}%"></span></span><small>${times >= 1.5 ? `${times < 10 ? times.toFixed(1) : Math.round(times)}× its quiet level of ${percent(usual)}` : `Near its quiet level of ${percent(usual)}`}</small></button></li>`
      })
      .join('')
    host.querySelectorAll<HTMLButtonElement>('[data-spot]').forEach(
      (b) =>
        (b.onclick = () => {
          const { cell, lat, lon } = spots[+b.dataset.spot!]
          state.picked = state.picked === cell ? -1 : cell
          if (state.picked >= 0) stage.go({ lat, lon, zoom: 2.6 })
          draw()
        }),
    )
    if (focused >= 0) host.querySelector<HTMLElement>(`[data-cell="${focused}"]`)?.focus({ preventScroll: true })
    const live = known
      .filter((e) => online && e.time > now - 1 && e.time <= now && e.mag >= 5)
      .map((e) => ({ id: e.id, point: xyz(e.lat, e.lon), mag: e.mag, time: e.time * day, place: e.place }))
    scene = { fill, marks: [circles, numbers()], live }
    stage.show(scene)
  }
  function choose() {
    const f = forecast(state.days)
    spots = hotspots(cells, f, circle, 8)
    ;[fill, circles] = [shade(f), rings()]
    draw(true)
  }
  function recent() {
    const list = known.filter((e) => e.time > now - 7 && e.time <= now && e.mag >= 5)
    part('live-recent').innerHTML =
      [...list]
        .sort((a, b) => b.mag - a.mag || b.time - a.time)
        .slice(0, 5)
        .map((e) => `<li><b>M${e.mag.toFixed(1)}</b><span>${esc(e.place || 'Unnamed place')}</span><small>${online ? wait(now - e.time) + ' ago' : date(e.time)}</small></li>`)
        .join('') || '<li>None of M5 or larger.</li>'
    const r = review(forecaster, known, now, 7)
    part('live-review').textContent = `Seven days earlier this model expected ${Math.round(r.expected)} earthquakes of M5+. USGS recorded ${r.recorded}, with ${r.inside} inside the shaded ${(100 * r.area).toFixed(0)}% of Earth.`
  }
  function status() {
    const at = new Date(now * day)
    const box = part('live-status')
    box.classList.toggle('off', online === false)
    if (online)
      box.innerHTML = `<i></i>Live from USGS. Updated ${at.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}.`
    else if (online === false)
      box.innerHTML = `USGS did not answer. This is the forecast as of ${date(now)}. <button>Try again</button>`
    else box.textContent = 'Getting recent earthquakes from USGS…'
    box.querySelector('button')?.addEventListener('click', () => update())
  }
  let timer = 0
  async function update() {
    clearTimeout(timer)
    try {
      const time = Date.now() / day
      const since = overlap(end, time)
      const fresh = await latest(new Date(since * day).toISOString(), model.minimum_magnitude)
      known = join(bundled, fresh, since)
      now = time
      online = true
    } catch (error) {
      console.warn(error)
      // Never pass off an old catalog as today's. Keep the last good hour.
      if (!online || Date.now() / day - now > 1 / 24) online = false
    }
    held.clear()
    state.picked = -1
    status()
    choose()
    recent()
    if (active) timer = window.setTimeout(update, refresh)
  }
  host.querySelectorAll<HTMLButtonElement>('[data-days]').forEach(
    (b) =>
      (b.onclick = () => {
        state.days = +b.dataset.days!
        state.picked = -1
        choose()
      }),
  )
  host.querySelectorAll<HTMLButtonElement>('[data-mag]').forEach(
    (b) =>
      (b.onclick = () => {
        state.magnitude = +b.dataset.mag!
        draw(true)
      }),
  )
  let active = true
  status()
  await update()
  return {
    start() {
      if (active) return
      active = true
      stage.show(scene)
      update()
    },
    stop() {
      active = false
      clearTimeout(timer)
    },
  }
}
