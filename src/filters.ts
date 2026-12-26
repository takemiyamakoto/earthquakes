import { clamp, count, firstYear, months, type Quake } from './catalog.ts'
import { $ } from './globe.ts'
import { backtestColors } from './backtest-layer.ts'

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
  let classification: Map<Quake, boolean> | undefined
  const inside = new Uint32Array(months)
  let offset = 0
  let length = months
  let restore: string[] = []
  const inputs = [mag, low, high, start, end]
  const bins = new Array<number>(months)
  let speed = 1,
    timer = 0,
    cursor = 0
  function labels() {
    $('years').replaceChildren()
    for (let i = 0; i < length / 12; i++) {
      const span = document.createElement('span')
      span.textContent = String(firstYear + offset / 12 + i)
      $('years').append(span)
    }
  }
  labels()
  // Bars ease toward their counts, and the scale toward the tallest bar.
  const shown = new Array<number>(months).fill(0)
  let peak = 1,
    frame = 0,
    then = 0,
    over = -1
  const calm = matchMedia('(prefers-reduced-motion: reduce)')
  function ease(now: number) {
    frame = 0
    const k = calm.matches ? 1 : 1 - Math.exp(-Math.min(50, now - then) / 90)
    then = now
    const max = Math.max(...bins, 1)
    peak += (max - peak) * k
    let far = Math.abs(max - peak) > 0.3
    for (let i = 0; i < months; i++) {
      shown[i] += (bins[i] - shown[i]) * k
      if (Math.abs(bins[i] - shown[i]) > 0.3) far = true
    }
    if (!far) {
      peak = max
      bins.forEach((n, i) => (shown[i] = n))
    }
    draw()
    if (far) frame = requestAnimationFrame(ease)
  }
  function move() {
    if (frame) return
    then = performance.now()
    frame = requestAnimationFrame(ease)
  }
  function draw() {
    const w = canvas.clientWidth,
      h = canvas.clientHeight
    const dpr = Math.min(2, devicePixelRatio)
    canvas.width = w * dpr
    canvas.height = h * dpr
    const ctx = canvas.getContext('2d')!
    ctx.scale(dpr, dpr)
    const dx = w / length
    const a = (+start.value - offset) * dx,
      b = (+end.value - offset) * dx
    const wash = ctx.createLinearGradient(0, 0, 0, h)
    wash.addColorStop(0, '#ff824600')
    wash.addColorStop(1, '#ff824624')
    ctx.fillStyle = wash
    ctx.fillRect(a, 0, b - a, h)
    const lit = ctx.createLinearGradient(0, 0, 0, h)
    lit.addColorStop(0, '#ffc29a')
    lit.addColorStop(0.5, '#ff8a52')
    lit.addColorStop(1, '#b9512a')
    for (let i = offset; i < months; i++) {
      const height = (shown[i] * (h - 4)) / peak
      if (height < 0.3) continue
      ctx.fillStyle = i === over ? '#fff' : i >= +start.value && i < +end.value ? lit : '#333d4b'
      ctx.beginPath()
      ctx.roundRect((i - offset + 0.14) * dx, h - height, dx * 0.72, height, [
        Math.min(2, dx * 0.3),
        Math.min(2, dx * 0.3),
        0,
        0,
      ])
      if (classification && i !== over && i >= +start.value && i < +end.value && bins[i]) {
        const share = inside[i] / bins[i]
        const tone = ctx.createLinearGradient(0, h, 0, h - height)
        tone.addColorStop(share, backtestColors.hit)
        tone.addColorStop(share, backtestColors.miss)
        ctx.fillStyle = tone
      }
      ctx.fill()
    }
    ctx.strokeStyle = '#ffffff2e'
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.moveTo(0, h - 0.5)
    ctx.lineTo(w, h - 0.5)
    ctx.stroke()
    ctx.strokeStyle = '#ff965e'
    ctx.lineWidth = 2
    ctx.beginPath()
    ctx.moveTo(a, h - 1)
    ctx.lineTo(b, h - 1)
    ctx.stroke()
    if (!timer) return
    // A glowing edge marks the month being played.
    ctx.shadowColor = '#ff844b'
    ctx.shadowBlur = 12 * dpr
    ctx.strokeStyle = '#ffe0cd'
    ctx.beginPath()
    ctx.moveTo(b, 0)
    ctx.lineTo(b, h)
    ctx.stroke()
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
    inside.fill(0)
    const visible = events.filter((e) => {
      if (e.mag < +mag.value / 10 || e.depth < +low.value || e.depth > +high.value) return false
      bins[e.month]++
      if (classification?.get(e)) inside[e.month]++
      return e.month >= a && e.month < b
    })
    $('total').textContent = count(visible.length)
    $('total').parentElement!.lastChild!.textContent = visible.length === 1 ? ' earthquake' : ' earthquakes'
    move()
    update(visible)
  }
  function pause() {
    clearTimeout(timer)
    timer = 0
    move()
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
    const i = clamp(offset + Math.floor((x / rect.width) * length), offset, months - 1)
    label.textContent =
      month(i) +
      ' · ' +
      (classification
        ? count(inside[i]) + ' hits · ' + count(bins[i] - inside[i]) + ' misses'
        : count(bins[i]) + ' events')
    label.hidden = false
    if (over !== i) {
      over = i
      move()
    }
    label.style.left = clamp(x - label.offsetWidth / 2, 0, rect.width - label.offsetWidth) + 'px'
  }
  histogram.onpointerleave = () => {
    label.hidden = true
    over = -1
    move()
  }
  $('reset').onclick = () => {
    pause()
    for (const el of inputs) el.value = el === start ? String(offset) : el.defaultValue
    apply()
  }
  new ResizeObserver(draw).observe(canvas)
  apply()
  return {
    pause,
    outcomes(map: Map<Quake, boolean>) {
      classification = map
      apply()
    },
    // The forecast was issued once for two full calendar years. Zoom
    // the timeline to that window and restore the previous filters on exit.
    testing(on: boolean, list: Quake[]) {
      pause()
      classification = undefined
      if (on) restore = inputs.map((el) => el.value)
      offset = on ? (2024 - firstYear) * 12 : 0
      length = months - offset
      start.min = end.min = String(offset)
      inputs.forEach((el, i) => (el.value = on ? (el === start ? String(offset) : el.defaultValue) : restore[i]))
      events = list
      shown.fill(0)
      over = -1
      labels()
      apply()
    },
    scope(list: Quake[]) {
      events = list
      apply()
    },
  }
}
