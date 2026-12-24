// The live forecast: where, when and how large, as chances. source.ts fetches
// recent earthquakes and applies a model fitted beforehand by research/outlook.
import { around, busiest, change, circle, date, label, odds, percent, wait } from './ahead.ts'
import type { Ahead } from './ahead.worker.ts'
import { xyz, type Quake, type XYZ } from './catalog.ts'
import { ramp } from './curvature-map.ts'
import { experiment } from './experiment.ts'
import { day, type Report } from './feed.ts'
import { roll } from './motion.ts'
import { arrivals, chance, type Outlook } from './outlook.ts'
import type { Overlay } from './overlays.ts'
import { Sparks, type Raised } from './signals.ts'
import { source } from './source.ts'

const esc = (s: string) => s.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]!)
/** What the first-week design is and what is not known about it. */
const trial = `<b>Experimental.</b> This design also learns from earthquakes down to M4.0. On corrected records of 2014–2025 it gave what happened 20% more probability than the live forecast at 24 hours, 11% at 7 days and 7% at 30. In 2026 it was 10%, 8% and 2%. A live feed reports small earthquakes late, so expect less here. How much less has not been measured. A test on 2027 is under way. <a href="https://github.com/takemiyamakoto/earthquakes/blob/master/docs/soon.md">How it was made</a>`
const spans: Record<number, string> = { 1: '24 hours', 7: '7 days', 30: '30 days' }

export interface Scene {
  fill?: Overlay
  marks: Overlay[]
  /** Listed places, drawn as numbered circles that can be picked. */
  raised?: Raised[]
  picked?: number
  raisedColor?: string
  sparks?: Sparks
}
export interface Stage {
  show: (scene: Scene) => void
  go: (view: { lat: number; lon: number; zoom: number }) => void
  /** Fly to a recorded earthquake and mark it. */
  visit: (e: Report) => void
}

export async function live(host: HTMLElement, events: Quake[], recentUrl: string, stage: Stage) {
  const feed = await source(events, recentUrl)
  const { model, cells } = feed
  const state = { days: 1, magnitude: 5, picked: -1 /* a cell */, design: 'live' as 'live' | 'first' }
  let ahead: Ahead | undefined

  host.innerHTML = `
    <div class="live-panels"><section class="glass live-main" aria-label="Forecast">
      <h1>Where earthquakes are most likely next</h1>
      <p class="live-status" role="status"></p>
      <div class="segmented" role="group" aria-label="Forecast design"><button data-design="live">Live forecast</button><button data-design="first">First-week design</button></div>
      <p class="live-design" role="status" hidden></p>
      <div class="segmented" role="group" aria-label="Time window">${model.horizons.map((h) => `<button data-days="${h.days}">${spans[h.days]}</button>`).join('')}</div>
      <div class="segmented" role="group" aria-label="Minimum size">${[5, 6, 7].map((m) => `<button data-mag="${m}">M${m}+</button>`).join('')}</div>
      <div class="live-world">
        <div class="gauge"><svg viewBox="0 0 96 96" aria-hidden="true"><circle cx="48" cy="48" r="42" pathLength="100"/><circle class="arc" cx="48" cy="48" r="42" pathLength="100"/></svg><strong></strong></div>
        <span>Working out the odds…</span>
      </div>
      <h2>Highest chances <span>within ${circle} km</span></h2>
      <ol class="live-spots"></ol>
      <p class="live-care"><b>These are odds, not warnings.</b> Nobody can name the time, place and size of the next earthquake. Large ones often strike where the chance looks low. Follow your local authorities for safety. <a href="#findings/outlook">How well does it work?</a></p>
    </section>
    <section class="glass live-side" aria-label="Recent earthquakes">
      <h2>Largest in 7 days</h2>
      <ol class="live-recent"></ol>
      <h2>Last week's forecast</h2>
      <p class="live-review">Checking it against what USGS recorded…</p>
    </section></div>
    <div class="live-key"><div></div><span>Lower</span><span>Higher chance</span><p></p></div>`
  host.style.setProperty('--ramp', `linear-gradient(90deg, ${[0, 64, 128, 192, 255].map((i) => `rgb(${ramp[i].map(Math.round).join(' ')})`).join(', ')})`)
  const part = (name: string) => host.querySelector<HTMLElement>('.' + name)!

  function shade(f: Outlook): Overlay {
    const list = busiest(f, 0.9)
    part('live-key').querySelector('p')!.textContent =
      `Shading holds 90% of expected earthquakes on ${(100 * (list.length / cells.n)).toFixed(0)}% of Earth. ${matchMedia('(prefers-reduced-motion: reduce)').matches ? '' : 'Flickers are random draws from the forecast, not earthquakes. '}Green marks are the past 7 days as recorded. White rings are older, up to 30 days.`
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
    // Green marks already show the past week, unless USGS did not answer.
    const since = feed.online ? 7 : 0
    const list = feed.known
      .filter((e) => e.time > feed.now - 30 && e.time <= feed.now - since && e.mag >= 5)
      .map((e) => ({ p: xyz(e.lat, e.lon), mag: e.mag, age: feed.now - e.time }))
    return ({ ctx, X, Y, front, r }) => {
      ctx.save()
      for (const { p, mag, age } of list) {
        if (!front(p)) continue
        ctx.globalAlpha = age < 7 ? 0.8 : 0.42
        ctx.lineWidth = 1.3
        ctx.strokeStyle = '#ffffff'
        ctx.beginPath()
        ctx.arc(X(p), Y(p), (2.5 + 2.2 * (mag - 5) ** 1.3) * Math.min(2, Math.sqrt(r / 320)), 0, 2 * Math.PI)
        ctx.stroke()
      }
      ctx.restore()
    }
  }
  let scene: Scene = { marks: [] }

  function draw(grow = false) {
    if (!ahead) return
    const { outlook: f, spots } = ahead
    const share = feed.larger(state.magnitude)
    const bunch = feed.bunch(state.days)
    const all = f.rate.reduce((a, b) => a + b, 0)
    const total = all * share
    const calm = f.usual.reduce((a, b) => a + b, 0)
    const pace = arrivals(all, calm, share, bunch)
    host.querySelectorAll<HTMLButtonElement>('[data-days]').forEach((b) => b.setAttribute('aria-pressed', String(+b.dataset.days! === state.days)))
    host.querySelectorAll<HTMLButtonElement>('[data-mag]').forEach((b) => b.setAttribute('aria-pressed', String(+b.dataset.mag! === state.magnitude)))
    const span = spans[state.days]
    const world = part('live-world')
    const p = chance(pace)
    world.style.setProperty('--p', (100 * p).toFixed(2))
    roll(world.querySelector('strong')!, p, (v) => percent(v).replace('over ', '>').replace('under ', '<'))
    world.querySelector('div + span')!.textContent = `chance of an M${state.magnitude}+ somewhere on Earth in the next ${span}. We expect ${total < 0.1 ? total.toFixed(2) : total < 10 ? total.toFixed(1) : Math.round(total)}. At this pace, half of all waits for the next one are under ${wait((Math.LN2 * state.days) / pace)}.${ahead.largest ? ` The largest is as likely as not to top M${ahead.largest.toFixed(1)}.` : ''}`
    // Bunching weighs less on large sizes, so the order depends on the size.
    const list = spots.map((s) => ({ s, p: odds(s, share, bunch), name: label(s, feed.known) })).sort((a, b) => b.p.now - a.p.now)
    const top = list[0].p.now
    // Redrawing the list would drop keyboard focus, so follow the same place.
    const focused = part('live-spots').contains(document.activeElement) ? Number((document.activeElement as HTMLElement).dataset.cell) : -1
    part('live-spots').classList.toggle('grow', grow)
    part('live-spots').innerHTML = list
      .map(({ s, p, name }, i) => {
        const on = s.cell === state.picked
        return `<li><button data-cell="${s.cell}" aria-pressed="${on}"><i>${i + 1}</i><b>${esc(name)}</b><strong>${percent(p.now)}</strong><span class="bar" style="--p:${(p.now / top).toFixed(3)};--q:${(p.quiet / top).toFixed(3)}"></span><small>${change(p.quiet, s.expected / s.usual)}</small><small class="about">${esc(around(s, feed.known, feed.now))}</small></button></li>`
      })
      .join('')
    host.querySelectorAll<HTMLButtonElement>('[data-cell]').forEach((b) => (b.onclick = () => pick(+b.dataset.cell!)))
    if (focused >= 0) host.querySelector<HTMLElement>(`[data-cell="${focused}"]`)?.focus({ preventScroll: true })
    scene = {
      ...scene,
      raisedColor: '#ff844b',
      picked: state.picked,
      raised: list.map(({ s, p, name }, i) => ({ cell: s.cell, point: xyz(s.lat, s.lon), rank: i + 1, name, chance: percent(p.now), size: `M${state.magnitude}+ in ${span}`, ratio: s.expected / s.usual })),
    }
    stage.show(scene)
  }
  function pick(cell: number) {
    state.picked = state.picked === cell ? -1 : cell
    const spot = ahead?.spots.find((s) => s.cell === state.picked)
    if (spot) stage.go({ lat: spot.lat, lon: spot.lon, zoom: 2.6 })
    draw()
  }
  /** Whatever answers for the chosen design. Both take the same questions. */
  const design = async () => (state.design === 'live' ? feed : experiment(feed))
  function explain(trouble = '') {
    host.querySelectorAll<HTMLButtonElement>('[data-design]').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.design === state.design)))
    const box = part('live-design')
    box.hidden = state.design === 'live' && !trouble
    box.innerHTML = trouble || trial
  }
  /** Take the numbers of one design away before the other's arrive. */
  function clear() {
    ahead = undefined
    scene = { marks: [], raised: [] }
    stage.show(scene)
    const world = part('live-world')
    world.querySelector('strong')!.textContent = ''
    world.querySelector('div + span')!.textContent = state.design === 'live' ? 'Working out the odds…' : 'Loading a few megabytes and working out the odds. This can take several seconds.'
    part('live-spots').replaceChildren()
  }
  // A later choice wins when answers overlap.
  let turn = 0
  async function choose() {
    const mine = ++turn
    host.querySelectorAll<HTMLButtonElement>('[data-days]').forEach((b) => b.setAttribute('aria-pressed', String(+b.dataset.days! === state.days)))
    // Numbers of another window fade. A note in their place stays readable.
    host.classList.toggle('working', !!ahead)
    let next: Ahead
    try {
      next = await (await design()).at(state.days)
    } catch (error) {
      if (mine !== turn || state.design === 'live') throw error
      console.warn(error)
      // Say so, and go back to the forecast that needs no small earthquakes.
      state.design = 'live'
      clear()
      explain('The first-week design could not load. It needs earthquakes down to M4.0 from USGS and a few megabytes of data. This is the live forecast.')
      return choose()
    }
    if (mine !== turn) return
    host.classList.remove('working')
    ahead = next
    scene = { fill: shade(next.outlook), marks: [rings()], sparks: new Sparks(next.outlook.rate, cells) }
    draw(true)
  }
  async function recent() {
    const { known, now, online } = feed
    const list = known
      .filter((e) => e.time > now - 7 && e.time <= now && e.mag >= 5)
      .sort((a, b) => b.mag - a.mag || b.time - a.time)
      .slice(0, 5)
    part('live-recent').innerHTML =
      list
        .map((e, i) => `<li><button data-event="${i}" title="Show it on the globe"><b>M${e.mag.toFixed(1)}</b><span>${esc(e.place || 'Unnamed place')}</span><small>${online ? wait(now - e.time) + ' ago' : date(e.time)}</small></button></li>`)
        .join('') || '<li>None of M5 or larger.</li>'
    host.querySelectorAll<HTMLButtonElement>('[data-event]').forEach((b) => (b.onclick = () => stage.visit(list[+b.dataset.event!])))
    const asked = state.design
    const r = await (await design()).review(7)
    if (now !== feed.now || asked !== state.design) return
    part('live-review').innerHTML = `Seven days earlier this model expected <b>${Math.round(r.expected)}</b> earthquakes of M5+. USGS recorded <b>${r.recorded}</b>, with <b>${r.inside}</b> inside the shaded ${(100 * r.area).toFixed(0)}% of Earth.`
  }
  function status() {
    const at = new Date(feed.now * day)
    const box = part('live-status')
    box.classList.toggle('off', feed.online === false)
    if (feed.online) box.innerHTML = `<i class="beacon"></i>Live from USGS. Updated ${at.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}.`
    else if (feed.online === false) box.innerHTML = `USGS did not answer. This is the forecast as of ${date(feed.now)}. <button>Try again</button>`
    else box.textContent = 'Getting recent earthquakes from USGS…'
    box.querySelector('button')?.addEventListener('click', () => feed.update())
  }
  async function renew() {
    status()
    // Another size keeps the picked place, but new data may move it.
    if (!ahead?.spots.some((s) => s.cell === state.picked)) state.picked = -1
    await choose()
    recent().catch(console.error)
  }
  host.querySelectorAll<HTMLButtonElement>('[data-days]').forEach(
    (b) =>
      (b.onclick = () => {
        state.days = +b.dataset.days!
        state.picked = -1
        choose().catch(console.error)
      }),
  )
  host.querySelectorAll<HTMLButtonElement>('[data-design]').forEach(
    (b) =>
      (b.onclick = () => {
        if (state.design === b.dataset.design) return
        state.design = b.dataset.design as typeof state.design
        state.picked = -1
        explain()
        clear()
        part('live-review').textContent = 'Checking it against what USGS recorded…'
        choose()
          .then(recent)
          .catch(console.error)
      }),
  )
  explain()
  host.querySelectorAll<HTMLButtonElement>('[data-mag]').forEach(
    (b) =>
      (b.onclick = () => {
        state.magnitude = +b.dataset.mag!
        draw(true)
      }),
  )
  let active = true
  feed.listen(() => {
    if (active) renew().catch(console.error)
  })
  await renew()
  return {
    pick,
    start() {
      if (active) return
      active = true
      stage.show(scene)
      renew().catch(console.error)
    },
    stop() {
      active = false
    },
  }
}
