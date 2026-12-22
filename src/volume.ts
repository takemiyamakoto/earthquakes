import './volume.css'
import {
  band,
  clamp,
  colors,
  count,
  frame,
  levelNames,
  rad,
  slope,
  type Coefficients,
  type Feature,
  type Pair,
  type Quake,
  type XYZ,
} from './catalog.ts'
import { $ } from './globe.ts'
import {
  crossings,
  curvature,
  curvatureColors,
  depth,
  seamColor,
  sheetColors,
  supportXY,
} from './manifolds.ts'
import { ramp } from './curvature-map.ts'

type Mode = 'sheets' | 'curvature' | 'pooled' | 'plane' | 'events'
interface Spot {
  at: XYZ
  color: string
}
interface Face extends Spot {
  corners: XYZ[]
  bend: number
  tint: string
}

// Clip each quad at the depth limits. Clamping individual samples would
// create spurious shelves at 0 and 700 km and connect separated patches.
function clip(corners: XYZ[], limit: number, sign: number) {
  const out: XYZ[] = []
  let a = corners.at(-1)!
  for (const b of corners) {
    const inside = (b[2] - limit) * sign >= 0
    const wasInside = (a[2] - limit) * sign >= 0
    if (inside !== wasInside) {
      const t = (limit - a[2]) / (b[2] - a[2])
      out.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), limit])
    }
    if (inside) out.push(b)
    a = b
  }
  return out
}

function mesh(coef: Coefficients, xy: (u: number, v: number) => Pair, color: string): Face[] {
  // Map a square to the unit disk so every edge follows the support ellipse.
  const steps = 24
  const grid = Array.from({ length: steps + 1 }, (_, i) =>
    Array.from({ length: steps + 1 }, (_, j): XYZ => {
      const u = (2 * i) / steps - 1
      const v = (2 * j) / steps - 1
      const [x, y] = xy(u * Math.sqrt(1 - (v * v) / 2), v * Math.sqrt(1 - (u * u) / 2))
      return [x, y, depth(coef, x, y)]
    }),
  )
  const faces: Face[] = []
  for (let i = 0; i < steps; i++) {
    for (let j = 0; j < steps; j++) {
      const quad = [grid[i][j], grid[i][j + 1], grid[i + 1][j + 1], grid[i + 1][j]]
      const corners = clip(clip(quad, 0, 1), 700, -1)
      if (corners.length < 3) continue
      const at: XYZ = [0, 0, 0]
      for (const point of corners) {
        for (let k = 0; k < 3; k++) at[k] += point[k] / corners.length
      }
      faces.push({ at, corners, color, bend: curvature(coef, at[0], at[1]), tint: color })
    }
  }
  return faces
}

function comparisonMesh(f: Feature, pooled = false) {
  const {
    weights: [east, north],
    bias,
    divisor,
  } = f.plane
  const scale = 10 * divisor
  const [a, b, angle] = f.spread
  const c = Math.cos(angle)
  const s = Math.sin(angle)
  return mesh(
    pooled ? f.surface.pooled : [bias / scale, east / scale, north / scale, 0, 0, 0],
    (u, v) => [2 * (a * u * c - b * v * s), 2 * (a * u * s + b * v * c)],
    sheetColors[0],
  )
}

export function volume(f: Feature, level: number, events: Quake[]) {
  const { project } = frame(f)
  const points = events
    .filter((e) => e.branch[level] === f)
    .map((e): Spot => ({ at: [...project(e.point), e.depth], color: colors[band(e.depth)] }))
  const { sheets } = f.surface
  const traces = crossings(f)
  const surfaces = sheets.flatMap((sheet, i) =>
    mesh(sheet.coef, (u, v) => supportXY(sheet, u, v), sheetColors[i]),
  )
  const peak = Math.max(0, ...surfaces.map((face) => face.bend))
  for (const face of surfaces) {
    const rgb = ramp[peak ? Math.round(((ramp.length - 1) * face.bend) / peak) : 0]
    face.tint = 'rgb(' + rgb.join(',') + ')'
  }
  const plane = comparisonMesh(f)
  const pooled = sheets.length > 1 ? comparisonMesh(f, true) : []
  // Keep camera scale fixed across display modes. Focus may hide outlying
  // observations but always includes the fitted surfaces and crossing traces.
  const distance = ([x, y]: XYZ) => Math.hypot(x, y)
  const geometry = [...surfaces, ...plane, ...pooled]
    .flatMap((face) => face.corners)
    .concat(traces.flat())
  const meshRadius = Math.max(10, ...geometry.map(distance))
  const meshDepth = Math.max(10, ...geometry.map((p) => p[2]))
  const distances = points.map((p) => distance(p.at)).sort((a, b) => a - b)
  const fullRadius = Math.max(meshRadius, distances.at(-1) ?? 0)
  const focusRadius = Math.max(meshRadius, distances[Math.ceil(distances.length * 0.98) - 1] ?? 0)
  const canFocus = focusRadius < fullRadius * 0.85
  const modal = document.querySelector('dialog')!
  const single = sheets.length === 1
  const sheetLabel = single ? 'Surface' : 'Sheets'
  const keys = sheets
    .map((sheet, i) => {
      const label = single ? 'Sheet' : 'Sheet ' + (i + 1)
      return `<span style="color:${sheetColors[i]}">${label} · ${count(sheet.n)} fitted</span>`
    })
    .join('')
  const note = single
    ? 'The model selected one sheet for this group, so it has no crossings.'
    : traces.length
      ? 'Mint marks where both fitted sheets meet. Confirming a fault there would require independent evidence.'
      : 'No crossing met the overlap, depth and angle criteria for this group.'
  modal.classList.add('volume')
  $('contents').innerHTML = `
    <h2>${levelNames[level]} feature ${f.id} · ${count(points.length)} observations</h2>
    <div class="volume-header">
      <h1 id="title">Subsurface view</h1>
      <div class="segmented" role="group" aria-label="Geometry display">
        <button data-view="sheets" aria-pressed="true">${sheetLabel}</button>
        <button data-view="curvature" aria-pressed="false">Curvature</button>
        ${single ? '' : '<button data-view="pooled" aria-pressed="false">Pooled</button>'}
        <button data-view="plane" aria-pressed="false">Plane</button>
        <button data-view="events" aria-pressed="false">Dots</button>
      </div>
    </div>
    <div class="viewbox">
      <canvas id="volume" width="1400" height="904" tabindex="0" aria-label="3D depth plot. Drag or use arrow keys to rotate." aria-describedby="volume-note"></canvas>
      <div class="volume-key">
        <div id="sheet-key">${keys}</div>
        <div id="curve-key" hidden>${
          peak
            ? '0 <i style="background:linear-gradient(90deg,' +
              curvatureColors.join(',') +
              ')"></i> ' +
              Number((peak * 1000).toPrecision(3)) +
              ' / 1,000 km'
            : 'Zero curvature'
        }</div>
        <span id="plane-key" hidden>Fitted plane</span>
        <span id="trace-key" style="color:${seamColor}">Intersection</span>
        <div id="depth-scale"></div>
      </div>
    </div>
    <div class="volume-tools">
      <label><input id="show-events" type="checkbox" checked/> Events</label>
      <label ${canFocus ? '' : 'hidden'}><input type="checkbox" id="focus" checked/> Focus cluster</label>
      <label>Depth scale <select id="exag"><option value="1">1×</option><option value="2">2×</option><option value="5">5×</option><option value="10">10×</option></select></label>
      <button id="reset-3d">Reset view</button>
    </div>
    <p><strong id="in-view"></strong> Drag or use arrow keys to rotate.</p>
    <p id="volume-note" aria-live="polite"></p>`
  modal.showModal()
  modal.scrollTop = 0
  const canvas = $<HTMLCanvasElement>('volume')
  const ctx = canvas.getContext('2d')!
  const showEvents = $<HTMLInputElement>('show-events')
  const focus = $<HTMLInputElement>('focus')
  const exag = $<HTMLSelectElement>('exag')
  const origin = slope(f).angle + 0.45
  let yaw = origin,
    tilt = 0.35
  let mode: Mode = 'sheets'
  let objects: (Face | Spot)[] = []
  let radius = fullRadius
  let deepest = meshDepth
  let factor = 1

  function update() {
    const curved = mode === 'sheets' || mode === 'curvature'
    $('sheet-key').hidden = mode !== 'sheets'
    $('curve-key').hidden = mode !== 'curvature'
    $('trace-key').hidden = !traces.length || !curved
    $('plane-key').hidden = mode !== 'plane' && mode !== 'pooled'
    $('plane-key').textContent = mode === 'pooled' ? 'Pooled depth estimate' : 'Fitted plane'
    modal
      .querySelectorAll<HTMLButtonElement>('[data-view]')
      .forEach((button) => button.setAttribute('aria-pressed', String(button.dataset.view === mode)))
    showEvents.disabled = mode === 'events'
    if (showEvents.disabled) showEvents.checked = true
    radius = canFocus && focus.checked ? focusRadius : fullRadius
    const shown = points.filter((p) => distance(p.at) <= radius)
    deepest = Math.max(meshDepth, ...shown.map((p) => p.at[2]))
    factor = Number(exag.value)
    const faces = curved ? surfaces : mode === 'plane' ? plane : mode === 'pooled' ? pooled : []
    objects = showEvents.checked ? [...faces, ...shown] : [...faces]
    $('depth-scale').textContent = factor === 1 ? 'Equal scales' : factor + '× vertical'
    $('in-view').textContent = !points.length
      ? 'No events match the filters.'
      : !showEvents.checked
        ? 'Event dots hidden.'
        : count(shown.length) +
          ' of ' +
          count(points.length) +
          ' events within ' +
          Math.ceil(radius) +
          ' km.'
    $('volume-note').textContent =
      mode === 'pooled'
        ? 'This curve estimates depth from location alone. It uses every training event in the group, regardless of sheet assignment.'
        : mode === 'plane'
          ? 'The baseline plane uses one constant slope for this group.'
          : mode === 'events'
            ? 'Dots show reported locations, colored by depth.'
            : !faces.length
              ? 'The surface falls outside the displayed depth range.'
              : mode === 'curvature'
                ? 'Color shows the largest absolute principal curvature on each sheet. The scale uses the highest sampled value here. ' +
                  note
                : note
    draw()
  }

  function draw() {
    const compact = canvas.clientWidth < 510
    const height = compact ? 560 : 452
    if (canvas.height !== 2 * height) canvas.height = 2 * height
    ctx.setTransform(2, 0, 0, 2, 0, 0)
    ctx.clearRect(0, 0, 700, height)
    const c = Math.cos(yaw),
      s = Math.sin(yaw),
      up = Math.cos(tilt),
      down = Math.sin(tilt)
    const scale = Math.min(
      (compact ? 292 : 267) / radius,
      (height - (compact ? 180 : 118)) / (radius * 2 * down + deepest * up * factor),
    )
    const cx = compact ? 350 : 331,
      cy = height / 2
    function screen(x: number, y: number, z: number): Pair {
      return [
        cx + (x * c + y * s) * scale,
        cy + ((x * s - y * c) * down + (z - deepest / 2) * up * factor) * scale,
      ]
    }
    const front = ([x, y, z]: XYZ) => (x * s - y * c) * up - z * factor * down
    const font = compact ? 23 : 14
    ctx.beginPath()
    for (let i = -4; i <= 4; i++) {
      const d = (radius * i) / 4,
        l = Math.sqrt(Math.max(0, radius ** 2 - d ** 2))
      ctx.moveTo(...screen(d, -l, 0))
      ctx.lineTo(...screen(d, l, 0))
      ctx.moveTo(...screen(-l, d, 0))
      ctx.lineTo(...screen(l, d, 0))
    }
    ctx.lineWidth = 1
    ctx.strokeStyle = '#7293b052'
    ctx.stroke()
    ctx.beginPath()
    ctx.ellipse(...screen(0, 0, 0), radius * scale, radius * scale * down, 0, 0, 2 * Math.PI)
    ctx.stroke()
    ctx.fillStyle = '#b4c8da'
    ctx.font = font + 'px Plex'
    ctx.textAlign = 'center'
    for (const [i, name] of ['E', 'N', 'W', 'S'].entries()) {
      const angle = (Math.PI * i) / 2
      const [x, y] = screen(radius * Math.cos(angle), radius * Math.sin(angle), 0)
      ctx.fillText(
        name,
        x + Math.cos(angle - yaw) * font,
        y - Math.sin(angle - yaw) * font + font * 0.35,
      )
    }
    const top = screen(0, 0, 0)[1],
      bottom = screen(0, 0, deepest)[1]
    if (!compact && bottom - top > 45) {
      ctx.beginPath()
      ctx.moveTo(624, top)
      ctx.lineTo(616, top)
      ctx.lineTo(616, bottom)
      ctx.lineTo(624, bottom)
      ctx.strokeStyle = '#7293b08c'
      ctx.stroke()
      ctx.textAlign = 'left'
      ctx.fillText('0 km', 630, top + 4)
      ctx.fillText(Math.round(deepest) + ' km', 630, bottom + 4)
    }

    // Painter order makes nearer translucent faces veil distant observations.
    objects.sort((a, b) => front(a.at) - front(b.at))
    const heatmap = mode === 'curvature'
    ctx.lineJoin = 'round'
    for (const obj of objects) {
      ctx.beginPath()
      if ('corners' in obj) {
        for (const p of obj.corners) ctx.lineTo(...screen(...p))
        ctx.closePath()
        ctx.fillStyle = ctx.strokeStyle = heatmap ? obj.tint : obj.color
        ctx.globalAlpha = heatmap ? 0.76 : 0.13
        ctx.fill()
        ctx.globalAlpha = heatmap ? 0.57 : 0.39
        ctx.lineWidth = compact ? 1.6 : 1.1
        ctx.stroke()
      } else {
        ctx.globalAlpha = heatmap ? 0.34 : 0.82
        ctx.fillStyle = heatmap ? '#f4f8ff' : obj.color
        const r = points.length > 3000 ? 1.6 : 2.35
        ctx.arc(...screen(...obj.at), compact ? r * 1.45 : r, 0, Math.PI * 2)
        ctx.fill()
      }
    }
    ctx.globalAlpha = 1
    if (traces.length && (mode === 'sheets' || heatmap)) {
      // Draw each segment separately to preserve gaps between components.
      ctx.beginPath()
      for (const [a, b] of traces) {
        ctx.moveTo(...screen(...a))
        ctx.lineTo(...screen(...b))
      }
      ctx.lineCap = 'round'
      ctx.strokeStyle = '#08232ae0'
      ctx.lineWidth = compact ? 10 : 6
      ctx.stroke()
      ctx.lineWidth = compact ? 5.5 : 3
      ctx.strokeStyle = seamColor
      ctx.stroke()
      ctx.lineCap = 'butt'
    }
    const scaleStep = 10 ** Math.floor(Math.log10(radius / 2))
    const tick = scaleStep * Math.floor(radius / scaleStep / 2)
    ctx.lineWidth = 1.4
    ctx.strokeStyle = ctx.fillStyle = '#b4c8da'
    ctx.textAlign = 'left'
    ctx.beginPath()
    ctx.moveTo(18, height - 28)
    ctx.lineTo(18, height - 22)
    ctx.lineTo(18 + tick * scale, height - 22)
    ctx.lineTo(18 + tick * scale, height - 28)
    ctx.stroke()
    ctx.fillText(tick + ' km', 18, height - 34)
  }

  let pending = 0
  const rotate = (dx: number, dy: number) => {
    yaw += dx * rad
    tilt = clamp(tilt + dy * rad, 0, Math.PI / 2)
    if (!pending)
      pending = requestAnimationFrame(() => {
        pending = 0
        draw()
      })
  }
  canvas.onkeydown = (e) => {
    if (!['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(e.key)) return
    e.preventDefault()
    rotate(
      e.key === 'ArrowLeft' ? -8 : e.key === 'ArrowRight' ? 8 : 0,
      e.key === 'ArrowUp' ? 5 : e.key === 'ArrowDown' ? -5 : 0,
    )
  }
  let x = 0,
    y = 0
  canvas.onpointerdown = (e) => {
    canvas.setPointerCapture(e.pointerId)
    x = e.clientX
    y = e.clientY
  }
  canvas.onpointermove = (e) => {
    if (!canvas.hasPointerCapture(e.pointerId)) return
    rotate((x - e.clientX) * 0.45, (e.clientY - y) * 0.4)
    x = e.clientX
    y = e.clientY
  }
  $('reset-3d').onclick = () => {
    yaw = origin
    tilt = 0.35
    exag.value = '1'
    focus.checked = true
    update()
  }
  modal.querySelectorAll<HTMLButtonElement>('[data-view]').forEach((button) => {
    button.onclick = () => {
      mode = button.dataset.view as Mode
      update()
    }
  })
  focus.onchange = showEvents.onchange = exag.onchange = update
  const observer = new ResizeObserver(draw)
  observer.observe(canvas)
  modal.onclose = () => {
    observer.disconnect()
    cancelAnimationFrame(pending)
    modal.classList.remove('volume')
    modal.onclose = null
  }
  update()
}
