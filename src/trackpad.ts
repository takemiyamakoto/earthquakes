import { clamp } from './catalog.ts'
import { wheelGesture } from './globe-gesture.ts'

// Only the signed degrees per horizontal pixel are saved. A blocked
// storage area still lets the reader tune the current page.
const key = 'seismic-atlas.trackpad-turn'

function preference() {
  try {
    const gain = Number(localStorage.getItem(key))
    if (Math.abs(gain) >= 0.05 && Math.abs(gain) <= 3) return gain
  } catch {
    return
  }
}

/** Ask for one clockwise sweep with a known starting direction. Even
 * devices that flatten arcs to one axis can report its horizontal travel. */
export function trackpad(note: HTMLElement, button: HTMLButtonElement) {
  const help = note.textContent, tune = button.textContent
  let gain = preference()
  let scroll = wheelGesture(true, gain)
  let sampling = false, timer = 0
  let x = 0, y = 0, travel = 0, pinch = false

  function show(message?: string) {
    clearTimeout(timer)
    sampling = false
    note.textContent = message ?? (gain
      ? 'Trackpad tuned. Hold the lower finger still and sweep the upper one left or right. Slide both up or down to tilt.'
      : help)
    button.textContent = gain ? 'Reset trackpad' : tune
  }
  function save(value?: number) {
    gain = value
    scroll = wheelGesture(true, gain)
    try {
      if (gain) localStorage.setItem(key, String(gain))
      else localStorage.removeItem(key)
    } catch {
      // The setting still works in memory.
    }
    show()
  }
  function finish() {
    if (pinch) return show('Pinch detected. Keep the distance between your fingers steady and try again.')
    if (!travel && !y) return show('No scroll reached the globe. Start by sliding both fingers right, then curve the motion.')
    if (Math.abs(x) < 4 || Math.abs(x) < 1.5 * Math.abs(y) || Math.abs(x) < 0.75 * travel)
      return show('Try a wider sweep to the right. Lift both fingers before moving back.')
    save(Math.sign(x) * clamp(30 / Math.abs(x), 0.05, 3))
  }
  button.onclick = () => {
    if (sampling) return show()
    if (gain) return save()
    sampling = true
    x = y = travel = 0
    pinch = false
    note.textContent = 'With the pointer over the globe, hold the lower finger still. Sweep the upper one from 12 to 1 o’clock, then lift.'
    button.textContent = 'Cancel'
    timer = window.setTimeout(finish, 12000)
  }
  show()
  return {
    cancel() {
      if (sampling) show()
    },
    move(event: WheelEvent & { momentum?: boolean }, close: boolean, height: number, pitch: number) {
      if (!sampling || !close) return scroll(event, close, height, pitch)
      if (event.momentum || event.deltaMode !== 0) return
      pinch ||= event.ctrlKey
      x += event.deltaX
      y += event.deltaY
      travel += Math.abs(event.deltaX)
      clearTimeout(timer)
      timer = window.setTimeout(finish, 450)
    },
  }
}
