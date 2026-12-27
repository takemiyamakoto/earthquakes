import { clamp, rad, wrap } from './catalog.ts'

type Scroll = Pick<WheelEvent, 'deltaMode' | 'deltaX' | 'deltaY' | 'ctrlKey' | 'timeStamp'> & { momentum?: boolean }

type Segment = { x: number; y: number; tilt: number; slide: number }
type Heading = { heading: number; start: Segment }

/** A short stroke can curve without turning its tangent very far. For
 * a shallow arc of chord length d, twice its signed area is approximately
 * d² × sweep / 6, with the sweep in radians. */
function smallArc(path: Heading[], end: Segment, unit: number, bend: number) {
  let x = 0, y = 0, area = 0
  for (let i = 0; i <= path.length; i++) {
    const step = i === path.length ? end : path[i].start
    area += x * step.y - y * step.x
    x += step.x
    y += step.y
  }
  const d = Math.hypot(x, y)
  if (d < (unit ? 10 * unit : 0.1) || d > 64 * (unit || 1)) return 0
  const sweep = 6 * area / (d * d * rad)
  const degrees = Math.abs(sweep)
  if (degrees < (unit ? 16 : 0.7) || degrees > 42 || bend / sweep < 0.35) return 0

  // A 1° pivot can travel a fraction of a pixel. Require repeated bends
  // in the same direction so a wobble doesn't take over a straight slide.
  let tolerance = unit ? 0.8 * unit : 0.003 * d
  if (degrees < 8) {
    // Compare over a quarter of the stroke to smooth dense samples.
    const gap = Math.max(1, Math.floor(path.length / 4))
    let variation = 0, bends = 0
    for (let i = gap; i < path.length; i++) {
      const change = (path[i].heading - path[i - gap].heading) / gap
      variation += Math.abs(change)
      if (change * Math.sign(sweep) > 0.015) bends++
    }
    if (bends < 3 || variation > 1.2 * Math.abs(bend)) return 0
    // For the smallest sweeps allow only 6% of the expected peak
    // distance from the chord (d × sweep in radians / 8).
    tolerance = degrees < 3.5
      ? 0.06 * d * degrees * rad / 8
      : (path.length < 8 ? 0.001 : 0.0015) * d
  }

  // A smooth arc bows away from its chord like t(1-t). Check the fit
  // along the whole stroke to reject jagged paths.
  let u = 0, v = 0, peak = 0
  for (const { start } of path) {
    u += start.x
    v += start.y
    const t = (u * x + v * y) / (d * d)
    const offset = u * y - v * x
    if (Math.abs(offset - 3 * area * t * (1 - t)) > tolerance * d) return 0
    peak = Math.max(peak, Math.abs(offset))
  }
  // With rounded positions, the chord and a sample can each be half
  // a step off on each axis. Preserve the slide inside that band.
  if (unit && (peak <= (Math.abs(x) + Math.abs(y)) * unit || Math.abs(area) < d * unit)) return 0
  return sweep
}

/** For larger, less regular arcs, require several bends in the same
 * direction. Compare across more samples on slower strokes to smooth
 * out pixel rounding. */
function sustainedTurn(path: Heading[], sweep: number) {
  if (Math.abs(sweep) < 28) return false
  const n = path.length - 1
  const gap = n < 6 ? 1 : Math.max(3, Math.floor(n / 4))
  let travel = 0, net = 0, consistent = 0
  for (let i = 1; i <= n; i++) {
    if ((path[i].heading - path[i - 1].heading) * Math.sign(sweep) > 3 / gap) consistent++
    if (i < gap) continue
    const change = (path[i].heading - path[i - gap].heading) / gap
    net += change
    travel += Math.abs(change)
  }
  return consistent >= 3 && net * Math.sign(sweep) >= Math.max(20, 0.75 * travel)
}

/** Some drivers quantize in device pixels before Chrome scales the
 * deltas. Estimate the common increment on both axes. Treat finer
 * input as continuous. Allow for rounding to single precision. */
function scrollStep(step: number | undefined, delta: number) {
  if (!delta || step === 0) return step
  let a = step ?? 0, b = Math.abs(delta)
  while (b > 1e-5) {
    const remainder = Math.abs(a - Math.round(a / b) * b)
    a = b
    b = remainder
  }
  return a >= 0.125 - 1e-5 ? a : 0
}

/** With one finger resting and the other tracing an arc, the midpoint
 * travels half as far but turns through the same angle. Chrome can pass
 * us this path as scroll deltas. Reversing both axes (natural scrolling)
 * leaves the signed change in direction unchanged. */
function circularSlide() {
  const path: Heading[] = []
  let quantum: number | undefined
  let previous: Segment | undefined, current: Segment | undefined
  let level: number | undefined
  let pending = 0
  return (dx: number, dy: number, tilt: number, slide: number, momentum: boolean) => {
    // Keep the last tangent and any inertia from becoming a tilt.
    const idle = level === undefined ? undefined : null
    if (momentum) return idle
    quantum = scrollStep(scrollStep(quantum, dx), dy)
    // The first few deltas may be multiples of a smaller step.
    const unit = quantum === undefined || quantum > 4 ? 1 : quantum
    const rounded = unit > 0
    // Start at 1/128 px on precise trackpads. Double the spacing every
    // six headings until we recognize a turn, so slow, wide circles
    // still fit in the same window.
    const scale = level === undefined ? Math.floor(path.length / 6) : 0
    const spacing = rounded ? 2 * unit : Math.min(2, 2 ** scale / 128)
    // The second packet can reveal that the first was already long
    // enough to give a heading. Keep it separate before adding more.
    if (!previous && current && Math.hypot(current.x, current.y) >= spacing) {
      previous = current
      current = undefined
    }
    current ??= { x: 0, y: 0, tilt, slide }
    current.x += dx
    current.y += dy
    if (Math.hypot(current.x, current.y) < spacing) return idle
    const a = previous, b = current
    previous = b
    current = undefined
    if (!a) return idle
    // Use overlapping chords to smooth pixel rounding without losing
    // the short path of a pivot. Reject sharp corners before smoothing.
    if (a.x * b.x + a.y * b.y <= 0) {
      path.length = 0
      pending = 0
      return idle
    }
    const angle = Math.atan2(a.y + b.y, a.x + b.x) / rad
    const last = path.at(-1)?.heading ?? angle
    const bend = wrap(angle - last)
    if (Math.abs(bend) > 55) {
      path.length = 0
      pending = 0
    }
    path.push({ heading: last + bend, start: a })
    if (path.length > 48) path.shift()
    const n = path.length - 1
    if (!n) return idle
    const span = Math.min(n, 3)
    const turn = (path[n].heading - path[n - span].heading) / span
    let catchUp = rounded ? 9 : 4
    if (level === undefined) {
      // A short stroke can arrive in just four packets. With only
      // three headings, require both bends to have the same sign.
      if (n < 2 || (n === 2 && (!rounded || bend * (last - path[0].heading) <= 0))) return
      const sweep = path[n].heading - path[0].heading
      // If the direction changed almost entirely in the last two
      // samples, wait for a curve after the corner.
      const recentBend = path[n].heading - path[n - 2].heading
      if (rounded && n >= 4 && Math.abs(sweep) >= 25 && Math.abs(recentBend) >= Math.abs(sweep) * 0.85) {
        const start = path[0].start
        a.tilt = start.tilt
        a.slide = start.slide
        path.splice(0, n)
        return
      }
      let short = smallArc(path, b, unit, sweep)
      if (!short && !sustainedTurn(path, sweep)) {
        // Recheck the most recent part of a stroke if the driver initially
        // constrained motion to one axis, or the user started with a slide.
        if (n < 7 || !rounded) return
        const recent = path.slice(-Math.max(6, Math.ceil(path.length / 2)))
        short = smallArc(recent, b, unit, path[n].heading - recent[0].heading)
        if (!short) return
      }
      // Subtract any turn already applied as a horizontal slide.
      level = path[0].start.tilt
      const applied = slide - path[0].start.slide
      pending = (short ? short - turn : sweep) - applied
      // Undo an opposing slide first, even if the stroke ends here.
      if ((short || sweep) * applied < 0) catchUp += Math.abs(applied)
    }
    // Ease in the turn that accumulated while the stroke was ambiguous.
    const yaw = clamp(turn + clamp(pending, -catchUp, catchUp), -18, 18)
    pending -= yaw - turn
    return { turn: yaw, tilt: clamp(level - tilt, -5, 5) }
  }
}

/** A short pivot can look exactly like a sideways slide. Give the first
 * pixel about one degree, then ease back to the normal slide rate. The
 * extra turn peaks at 2.5° after 10 px. Use net travel so combining packets
 * or retracing the stroke doesn't change the result. */
function sidewaysTurn(x: number) {
  return -x * (0.18 + 1 / (1 + Math.abs(x) / 10) ** 2)
}

/** A trackpad slide and a mouse wheel both arrive as wheel events. Keep
 * the first action through momentum, including when a zoom reaches 3D. */
export function wheelGesture(circles = true, calibratedTurn?: number) {
  let last = -Infinity, turning = false, coasting = false
  let arc: ReturnType<typeof circularSlide> | undefined
  let motion: 'sweep' | 'slide' | undefined
  let x = 0, y = 0, slide = 0
  return (event: Scroll, close: boolean, height: number, pitch = 0) => {
    const { deltaMode, deltaX, deltaY, ctrlKey, timeStamp, momentum = false } = event
    const pixels = deltaY * (deltaMode === 1 ? 16 : deltaMode === 2 ? height : 1)
    // Chromium and Firefox report pinch as a Ctrl-modified wheel event.
    if (ctrlKey || deltaMode !== 0) {
      last = -Infinity
      const gain = ctrlKey && deltaMode === 0 ? 0.01 : 0.0025
      return { zoom: Math.exp(-clamp(pixels, -120, 120) * gain) }
    }
    if (!deltaX && !deltaY) return
    // A slow pivot may deliver just one pixel at a time, with longer
    // gaps between samples. Keep the usual cutoff for larger swipes.
    const pause = arc && Math.hypot(deltaX, deltaY) <= 2 ? 280 : 180
    if (timeStamp - last > pause || !close || (coasting && !momentum)) {
      // Discrete wheels commonly report 100 or 120 pixels per notch.
      const notch = !deltaX && Number.isInteger(deltaY) && Math.abs(deltaY) >= 90
      turning = close && !notch
      arc = circles && turning ? circularSlide() : undefined
      x = y = slide = 0
      motion = undefined
    }
    last = timeStamp
    coasting = momentum
    if (!turning) return { zoom: Math.exp(-clamp(pixels, -120, 120) * 0.0025) }

    if (momentum && motion !== 'slide') return
    const rotation = arc?.(deltaX, deltaY, pitch, slide, momentum)
    if (rotation === null) return
    if (rotation) return rotation

    // Small cross-axis drift is common on a mostly straight swipe.
    // Accumulate subpixel input so a slow, deliberate slide still works.
    const dx = Math.abs(deltaX) > Math.abs(deltaY) * 0.1 ? clamp(deltaX, -90, 90) : 0
    x += dx
    if (Math.abs(deltaY) > Math.abs(deltaX) * 0.1) y += clamp(deltaY, -90, 90)
    // A clear horizontal start turns immediately, even if the trackpad
    // rounds away the curve. The arc detector above still sees every sample.
    if (!motion) {
      const start = calibratedTurn ? Math.min(2, 1 / Math.abs(calibratedTurn)) : 0.5
      const ratio = calibratedTurn ? 1.5 : 2.5
      if (Math.abs(x) >= start && Math.abs(x) > ratio * Math.abs(y)) motion = 'sweep'
      else if (Math.max(Math.abs(x), Math.abs(y)) >= (calibratedTurn ? start : 2)) motion = 'slide'
      else return
    }
    if (motion === 'sweep' && !calibratedTurn) {
      // Ignore minor drift, but let a deliberate diagonal or vertical
      // movement take over without replaying earlier sideways travel.
      if (Math.abs(deltaY) <= Math.abs(deltaX) / 2) y = 0
      if (Math.abs(y) >= 3) {
        motion = 'slide'
        x = dx
      }
    }
    let turn = 0, tilt = 0
    if (motion === 'sweep') {
      turn = clamp(calibratedTurn ? x * calibratedTurn : sidewaysTurn(x) - slide, -18, 18)
      if (calibratedTurn) x = 0
    } else {
      if (Math.abs(x) >= 2) {
        turn = -x * 0.18
        x = 0
      }
      if (Math.abs(y) >= 2) {
        tilt = y * 0.12
        y = 0
      }
    }
    slide += turn
    if (turn || tilt) return { turn, tilt }
  }
}

/** WebKit reports cumulative magnification and clockwise degrees since
 * gesturestart. Convert each to a change since the last sample. */
export function webkitGesture() {
  let scale = 1, angle = 0
  let twisting = false, scaling = false
  return (nextScale: number, rotation: number) => {
    let zoom = 1, turn = 0
    const hasScale = Number.isFinite(nextScale) && nextScale > 0
    // macOS already recognizes a pure twist. Follow even fine adjustments,
    // but ignore small changes of angle during a pinch and vice versa.
    const minTurn = hasScale && nextScale !== 1 ? 3 : 0
    if (Number.isFinite(rotation) && (twisting || Math.abs(rotation) > minTurn)) {
      twisting = true
      turn = wrap(rotation - angle)
      angle = rotation
    }
    if (hasScale && (scaling || Math.abs(nextScale - 1) > (twisting ? 0.04 : 0.01))) {
      scaling = true
      zoom = nextScale / scale
      scale = nextScale
    }
    return { zoom, turn }
  }
}

type Contact = { clientX: number; clientY: number }

function measure(a: Contact, b: Contact) {
  const dx = b.clientX - a.clientX, dy = b.clientY - a.clientY
  return {
    x: (a.clientX + b.clientX) / 2,
    y: (a.clientY + b.clientY) / 2,
    dx, dy,
    distance: Math.hypot(dx, dy),
    angle: Math.atan2(dy, dx) / rad,
  }
}

/** Track the same two contacts in pointer-down order. Separation zooms,
 * twisting turns, and parallel movement controls the two camera angles.
 * Wait for deliberate movement on each axis before taking it over. */
export function twoFingers(a: Contact, b: Contact, zoom: number) {
  let start = measure(a, b), previous = start
  let scaling = false, twisting = false, slidingX = false, slidingY = false
  function move(a: Contact, b: Contact, close: boolean) {
    const now = measure(a, b)
    const dx = now.x - previous.x, dy = now.y - previous.y
    let turn = 0, tilt = 0
    // When fingers meet their direction is ambiguous. Start fresh as
    // they separate so crossing them never flips the view by 180°.
    if (Math.min(previous.distance, now.distance) < 12) {
      start = previous = now
      scaling = twisting = slidingX = slidingY = false
      return { zoom, turn, tilt, dx: 0, dy: 0 }
    }
    if (scaling || Math.abs(now.distance - start.distance) > Math.max(4, start.distance * 0.035)) {
      zoom = clamp(zoom * now.distance / (scaling ? previous.distance : start.distance), 0.75, 14)
      scaling = true
    }
    if (close) {
      // Both fingers must travel together. A pinch with one stationary
      // finger also moves the midpoint, but should not change the angles.
      if (slidingX || Math.abs(now.x - start.x) > 6 + Math.abs(now.dx - start.dx) / 2) {
        turn = (slidingX ? dx : now.x - start.x) * 0.45
        slidingX = true
      }
      if (slidingY || Math.abs(now.y - start.y) > 6 + Math.abs(now.dy - start.dy) / 2) {
        tilt = -(slidingY ? dy : now.y - start.y) * 0.32
        slidingY = true
      }
      if (twisting || Math.abs(wrap(now.angle - start.angle)) > 4) {
        turn += wrap(now.angle - (twisting ? previous.angle : start.angle))
        twisting = true
      }
    }
    previous = now
    return { zoom, turn, tilt, dx: close ? 0 : dx, dy: close ? 0 : dy }
  }
  return { x: start.x, y: start.y, move }
}
