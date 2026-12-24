// Small SVG charts. Every chart has a text table behind it, a hover readout,
// and one axis. Colors: orange marks the model under test, cyan the
// reference, violet a third series. Validated for color vision deficiency on
// the dark surface.
export const ink = { main: '#e06a30', other: '#22a0b8', third: '#8a5cf0', quiet: '#5c6a7c' }

export interface Row {
  label: string
  value: number
  interval?: [number, number]
  /** Short text for the readout, such as a sample size. */
  note?: string
  color?: string
  hollow?: boolean
}
const esc = (s: string) => s.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]!)
// A value that rounds to zero carries no sign.
const write = (v: number, digits: number, plus: string) => {
  const text = Math.abs(v).toFixed(digits)
  return (Number(text) === 0 ? '' : v < 0 ? '−' : plus) + text
}
export const signed = (v: number, digits = 3) => write(v, digits, '+')
export const plain = (v: number, digits = 2) => write(v, digits, '')

/** Round tick values covering a range. */
export function ticks(low: number, high: number, want = 5) {
  const raw = (high - low) / want
  const unit = 10 ** Math.floor(Math.log10(raw))
  const step = [1, 2, 2.5, 5, 10].map((k) => k * unit).find((s) => s >= raw)!
  const out: number[] = []
  for (let v = Math.ceil(low / step - 1e-9) * step; v <= high + step * 1e-9; v += step) out.push(Math.abs(v) < step * 1e-9 ? 0 : v)
  return out
}
const digitsFor = (t: number[]) => Math.max(0, Math.min(4, -Math.floor(Math.log10(Math.abs(t[1] - t[0])) + 1e-9) + (/[25]5?$/.test(String(+(t[1] - t[0]).toPrecision(2))) && Math.abs(t[1] - t[0]) < 1 && String(+(t[1] - t[0]).toPrecision(2)).endsWith('25') ? 1 : 0)))

function table(head: string[], rows: string[][]) {
  return `<details class="numbers"><summary>Numbers</summary><div class="scroll"><table><thead><tr>${head.map((h) => `<th scope="col">${esc(h)}</th>`).join('')}</tr></thead><tbody>${rows.map((r) => `<tr>${r.map((c, i) => (i ? `<td>${esc(c)}</td>` : `<th scope="row">${esc(c)}</th>`)).join('')}</tr>`).join('')}</tbody></table></div></details>`
}
function frame(title: string, note: string, body: string, extra = '') {
  return `<figure class="chart"><figcaption><b>${esc(title)}</b><span>${note}</span></figcaption>${body}${extra}</figure>`
}

/** Point estimates with intervals along one axis, usually about zero. */
export function intervals(o: { title: string; note: string; unit: string; rows: Row[]; digits?: number; range?: [number, number]; better?: string; signs?: boolean }) {
  const { rows, digits = 3, signs = true } = o
  const ends = rows.flatMap((r) => [r.value, ...(r.interval ?? [])])
  let [low, high] = o.range ?? [Math.min(0, ...ends), Math.max(0, ...ends)]
  if (!o.range) {
    const pad = (high - low || 1) * 0.06
    low -= low < 0 ? pad : 0
    high += high > 0 ? pad : 0
  }
  const at = (v: number) => (100 * (Math.min(high, Math.max(low, v)) - low)) / (high - low)
  const marks = ticks(low, high, 4),
    d = digitsFor(marks)
  const show = (v: number) => (signs ? signed(v, digits) : plain(v, digits))
  const body = `<div class="intervals" role="list">${rows
    .map((r) => {
      const range = r.interval ? `${show(r.interval[0])} to ${show(r.interval[1])}` : ''
      const color = r.color ?? ink.main
      return `<div class="line" role="listitem" tabindex="0" data-tip="${esc(`${r.label}: ${show(r.value)} ${o.unit}${range ? `, 95% range ${range}` : ''}${r.note ? ` · ${r.note}` : ''}`)}">
        <span>${esc(r.label)}${r.note ? `<small>${esc(r.note)}</small>` : ''}</span>
        <div class="rail">${marks.map((m) => `<i class="tick${m === 0 ? ' zero' : ''}" style="left:${at(m)}%"></i>`).join('')}
          ${r.interval ? `<i class="reach" style="left:${at(r.interval[0])}%;width:${at(r.interval[1]) - at(r.interval[0])}%;background:${color}"></i>` : ''}
          <i class="dot${r.hollow ? ' hollow' : ''}" style="left:${at(r.value)}%;--c:${color}"></i></div>
        <output>${show(r.value)}</output></div>`
    })
    .join('')}
    <div class="line axis" aria-hidden="true"><span>${o.better ? esc(o.better) : ''}</span><div class="rail">${marks.map((m) => `<em style="left:${at(m)}%">${m === 0 ? '0' : signs ? signed(m, d) : plain(m, d)}</em>`).join('')}</div><output></output></div></div>`
  return frame(o.title, o.note, body, table(['', o.unit, '95% low', '95% high', 'Detail'], rows.map((r) => [r.label, show(r.value), r.interval ? show(r.interval[0]) : '', r.interval ? show(r.interval[1]) : '', r.note ?? ''])))
}

export interface Series {
  name: string
  color: string
  values: (number | null)[]
}
/** Lines or paired columns over an ordered axis. */
export function plot(o: { title: string; note: string; x: string[]; series: Series[]; format: (v: number) => string; kind?: 'line' | 'bar'; range?: [number, number]; every?: number; label?: string }) {
  const [w, h, left, bottom, top] = [640, 238, 46, 34, 12]
  const all = o.series.flatMap((s) => s.values.filter((v): v is number => v !== null))
  let [low, high] = o.range ?? [Math.min(0, ...all), Math.max(0, ...all)]
  if (!o.range) [low, high] = [low * 1.08, high * 1.08]
  const n = o.x.length,
    slot = (w - left - 8) / n
  const X = (i: number) => left + slot * (i + 0.5)
  const Y = (v: number) => top + ((h - top - bottom) * (high - v)) / (high - low)
  const grid = ticks(low, high, 4)
    .map((v) => `<line x1="${left}" x2="${w - 8}" y1="${Y(v)}" y2="${Y(v)}" class="${v === 0 ? 'zero' : 'grid'}"/><text x="${left - 7}" y="${Y(v) + 4}" text-anchor="end">${o.format(v)}</text>`)
    .join('')
  const every = o.every ?? Math.ceil(n / 9)
  const labels = o.x.map((x, i) => (i % every ? '' : `<text x="${X(i)}" y="${h - 7}" text-anchor="middle">${esc(x)}</text>`)).join('')
  const k = o.series.length
  const thick = Math.min(22, (slot * 0.74 - 2 * (k - 1)) / k)
  const marks = o.series
    .map((s, j) => {
      if (o.kind === 'bar')
        return s.values
          .map((v, i) => {
            if (v === null) return ''
            const x = X(i) - (k * thick + 2 * (k - 1)) / 2 + j * (thick + 2)
            const [a, b] = [Y(Math.max(0, v)), Y(Math.min(0, v))]
            const r = Math.min(4, thick / 2, b - a)
            const shape = v >= 0 ? `M${x} ${b}V${a + r}q0 ${-r} ${r} ${-r}h${thick - 2 * r}q${r} 0 ${r} ${r}V${b}z` : `M${x} ${a}V${b - r}q0 ${r} ${r} ${r}h${thick - 2 * r}q${r} 0 ${r} ${-r}V${a}z`
            return `<path class="${v >= 0 ? 'up' : 'down'}" style="--i:${i}" d="${shape}" fill="${s.color}"/>`
          })
          .join('')
      let pen = false
      const d = s.values.map((v, i) => (v === null ? ((pen = false), '') : `${pen ? 'L' : ((pen = true), 'M')}${X(i).toFixed(1)} ${Y(v).toFixed(1)}`)).join('')
      return `<path class="ink" pathLength="1" d="${d}" fill="none" stroke="${s.color}" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"/>`
    })
    .join('')
  const hits = o.x
    .map((x, i) => `<rect x="${X(i) - slot / 2}" y="${top}" width="${slot}" height="${h - top - bottom}" class="hit" data-tip="${esc(x + ' · ' + o.series.map((s) => (k > 1 ? s.name + ' ' : '') + (s.values[i] === null ? 'no value' : o.format(s.values[i]!))).join(' · '))}"/>`)
    .join('')
  const legend = k > 1 ? `<div class="legend-row">${o.series.map((s) => `<span class="key" style="--c:${s.color}">${esc(s.name)}</span>`).join('')}</div>` : ''
  return frame(
    o.title,
    o.note,
    `${legend}<svg viewBox="0 0 ${w} ${h}" role="img" aria-label="${esc(o.label ?? o.title)}">${grid}${marks}${labels}${hits}</svg>`,
    table(['', ...o.series.map((s) => s.name)], o.x.map((x, i) => [x, ...o.series.map((s) => (s.values[i] === null ? '' : o.format(s.values[i]!)))])),
  )
}

/** One shared readout for hover, touch and keyboard focus. */
export function readouts(host: HTMLElement) {
  const tip = document.createElement('div')
  tip.className = 'glass chart-tip'
  tip.hidden = true
  tip.setAttribute('role', 'status')
  host.append(tip)
  const show = (target: Element, x: number, y: number) => {
    const text = target.closest('[data-tip]')?.getAttribute('data-tip')
    tip.hidden = !text
    if (!text) return
    tip.textContent = text
    tip.style.left = Math.max(8, Math.min(innerWidth - tip.offsetWidth - 8, x + 14)) + 'px'
    tip.style.top = Math.max(8, y - tip.offsetHeight - 14) + 'px'
  }
  host.addEventListener('pointermove', (e) => show(e.target as Element, e.clientX, e.clientY))
  host.addEventListener('pointerdown', (e) => show(e.target as Element, e.clientX, e.clientY))
  host.addEventListener('pointerleave', () => (tip.hidden = true))
  host.addEventListener('scroll', () => (tip.hidden = true), { passive: true })
  host.addEventListener('focusin', (e) => {
    const r = (e.target as Element).getBoundingClientRect()
    if ((e.target as Element).matches('[data-tip]')) show(e.target as Element, r.left + r.width / 2, r.top)
  })
  host.addEventListener('focusout', () => (tip.hidden = true))
}
