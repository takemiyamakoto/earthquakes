import { clamp, rad, wrap } from './catalog.ts'
import { maxZoom, minZoom } from './subsurface.ts'

type Scroll = Pick<WheelEvent, 'deltaMode' | 'deltaX' | 'deltaY' | 'ctrlKey'>

/** How much a wheel event magnifies the globe. A mouse wheel, a two-finger
 * slide and a pinch all arrive here, and nothing in the event tells a Mac
 * mouse from a trackpad. So scrolling always zooms, at any distance. */
export function scrollZoom({ deltaMode, deltaX, deltaY, ctrlKey }: Scroll, height: number) {
  // A sideways slide always drifts up or down a little.
  if (!ctrlKey && Math.abs(deltaX) > Math.abs(deltaY)) return 1
  const pixels = deltaY * (deltaMode === 1 ? 16 : deltaMode === 2 ? height : 1)
  // Chromium and Firefox report a pinch as a Ctrl-modified wheel event.
  const gain = ctrlKey && deltaMode === 0 ? 0.01 : 0.0025
  return Math.exp(-clamp(pixels, -120, 120) * gain)
}

/** Degrees for a drag in 3D. The near side follows the pointer, as if the
 * reader had taken hold of the shape. */
export const dragTurn = (dx: number, dy: number): [yaw: number, pitch: number] => [-0.35 * dx, -0.3 * dy]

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
 * twisting turns and moving both carries the view along, all at once.
 * Wait for a deliberate pinch or twist before taking it over. */
export function twoFingers(a: Contact, b: Contact, zoom: number) {
  let start = measure(a, b), previous = start
  let scaling = false, twisting = false
  function move(a: Contact, b: Contact, close: boolean) {
    const now = measure(a, b)
    const dx = now.x - previous.x, dy = now.y - previous.y
    let turn = 0
    // When fingers meet their direction is ambiguous. Start fresh as
    // they separate so crossing them never flips the view by 180°.
    if (Math.min(previous.distance, now.distance) < 12) {
      start = previous = now
      scaling = twisting = false
      return { zoom, turn, dx: 0, dy: 0 }
    }
    if (scaling || Math.abs(now.distance - start.distance) > Math.max(4, start.distance * 0.035)) {
      zoom = clamp(zoom * now.distance / (scaling ? previous.distance : start.distance), minZoom, maxZoom)
      scaling = true
    }
    if (close && (twisting || Math.abs(wrap(now.angle - start.angle)) > 4)) {
      turn = wrap(now.angle - (twisting ? previous.angle : start.angle))
      twisting = true
    }
    previous = now
    return { zoom, turn, dx, dy }
  }
  return { x: start.x, y: start.y, move }
}
