import { clamp, count, firstYear, months, type Quake } from './catalog.ts'
import { $ } from './globe.ts'

const month = (n: number) =>
  new Date(Date.UTC(firstYear, n)).toLocaleString('en-US', {
    year: 'numeric',
    month: 'short',
    timeZone: 'UTC',
  })
const percent = (n: number) => 100 * n + '%'
const input = (id: string) => $<HTMLInputElement>(id)
export function filters(events: Quake[], update: (list: Quake[]) => void) {
  const low = input('shallow'),
    high = input('deep'),
    mag = input('mag'),
    start = input('from'),
    end = input('to')
  const histogram = document.querySelector<HTMLElement>('.histogram')!
  const label = $('month-label'),
    canvas = $<HTMLCanvasElement>('bars')
  const bins = new Array<number>(months)
  let speed = 1,
    timer = 0,
    cursor = 0
  for (let i = 0; i < months / 12; i++) {
    const span = document.createElement('span')
    span.textContent = String(firstYear + i)
    $('years').append(span)
  }
  function draw() {
    const w = canvas.clientWidth,
      h = canvas.clientHeight
    const dpr = Math.min(2, devicePixelRatio)
    canvas.width = w * dpr
    canvas.height = h * dpr
    const ctx = canvas.getContext('2d')!
    ctx.scale(dpr, dpr)
    const dx = w / months,
      max = Math.max(...bins, 1)
    const a = +start.value * dx,
      b = +end.value * dx
    ctx.fillStyle = '#ff824609'
    ctx.fillRect(a, 0, b - a, h)
    for (let i = 0; i < months; i++) {
      const height = (bins[i] * (h - 2)) / max
      ctx.fillStyle = i >= +start.value && i < +end.value ? '#ee8855' : '#394351'
      ctx.fillRect((i + 0.12) * dx, h - height, dx * 0.76, height)
    }
    ctx.strokeStyle = '#ff965e'
    ctx.lineWidth = 1.5
    ctx.strokeRect(a, 0.5, b - a, h - 1)
  }
  function apply() {
    const a = +start.value,
      b = +end.value
    const range =
      a === b - 1
        ? month(a)
        : a % 12 === 0 && b % 12 === 0
          ? a + 12 === b
            ? String(firstYear + a / 12)
            : firstYear + a / 12 + ' – ' + (firstYear - 1 + b / 12)
          : month(a) + ' – ' + month(b - 1)
    $('range').textContent = range
    $('range').classList.toggle('long', range.length > 13)
    start.setAttribute('aria-valuetext', month(a))
    end.setAttribute('aria-valuetext', month(b - 1))
    $('mag-out').textContent = '≥ ' + (+mag.value / 10).toFixed(1)
    mag.setAttribute('aria-valuetext', (+mag.value / 10).toFixed(1))
    $('depth-out').textContent = low.value + ' – ' + high.value + ' km'
    $('mag-track').style.setProperty('--left', percent((+mag.value - 48) / 40))
    $('depth-track').style.setProperty('--left', percent(+low.value / 700))
    $('depth-track').style.setProperty('--right', percent(+high.value / 700))
    bins.fill(0)
    const visible = events.filter((e) => {
      if (e.mag < +mag.value / 10 || e.depth < +low.value || e.depth > +high.value) return false
      bins[e.month]++
      return e.month >= a && e.month < b
    })
    $('total').textContent = count(visible.length)
    $('total').parentElement!.lastChild!.textContent =
      visible.length === 1 ? ' earthquake' : ' earthquakes'
    draw()
    update(visible)
  }
  function pause() {
    clearTimeout(timer)
    timer = 0
    $('play').classList.remove('playing')
    $('play').setAttribute('aria-label', 'Play timeline')
  }
  $('play').onclick = () => {
    if (timer) {
      pause()
      return
    }
    $('play').classList.add('playing')
    $('play').setAttribute('aria-label', 'Pause timeline')
    cursor = +end.value >= months ? +start.value : +end.value
    function tick() {
      end.value = String(++cursor)
      apply()
      if (cursor >= months) pause()
      else timer = window.setTimeout(tick, 200 / speed)
    }
    tick()
  }
  $('speed').onclick = () => {
    speed = speed === 4 ? 0.5 : speed * 2
    $('speed').textContent = speed + '×'
  }
  function bind(track: HTMLElement, left: HTMLInputElement, right?: HTMLInputElement) {
    const gap = Number(left.step) || 1
    left.oninput = () => {
      pause()
      if (right) left.value = String(Math.min(+left.value, +right.value - gap))
      apply()
    }
    if (right)
      right.oninput = () => {
        pause()
        right.value = String(Math.max(+right.value, +left.value + gap))
        apply()
      }
    track.onpointerdown = (e) => {
      if (e.target instanceof HTMLInputElement) return
      const box = track.getBoundingClientRect()
      const at = +left.min + ((e.clientX - box.left) / box.width) * (+left.max - +left.min)
      const closest = right && Math.abs(at - +right.value) < Math.abs(at - +left.value) ? right : left
      closest.value = String(at)
      closest.dispatchEvent(new Event('input'))
    }
  }
  bind($('mag-track'), mag)
  bind($('depth-track'), low, high)
  bind(histogram, start, end)
  histogram.onpointermove = (e) => {
    const rect = histogram.getBoundingClientRect()
    const x = e.clientX - rect.left
    const i = clamp(Math.floor((x / rect.width) * months), 0, months - 1)
    label.textContent = month(i) + ' · ' + count(bins[i]) + ' events'
    label.hidden = false
    label.style.left = clamp(x - label.offsetWidth / 2, 0, rect.width - label.offsetWidth) + 'px'
  }
  histogram.onpointerleave = () => (label.hidden = true)
  $('reset').onclick = () => {
    pause()
    for (const el of [mag, low, high, start, end]) el.value = el.defaultValue
    apply()
  }
  new ResizeObserver(draw).observe(canvas)
  apply()
  return pause
}
