import assert from 'node:assert/strict'
import test from 'node:test'
import { dot, xyz } from '../src/catalog.ts'
import { dragTurn, scrollZoom, twoFingers, webkitGesture } from '../src/globe-gesture.ts'
import { camera, maxZoom } from '../src/subsurface.ts'

const point = (clientX, clientY) => ({ clientX, clientY })
const contacts = (x, y, angle = 0, radius = 60) => {
  const a = angle * Math.PI / 180
  const dx = Math.cos(a) * radius, dy = Math.sin(a) * radius
  return [point(x - dx, y - dy), point(x + dx, y + dy)]
}
const still = { zoom: 6, turn: 0, dx: 0, dy: 0 }
const wheel = (deltaX, deltaY, deltaMode = 0, ctrlKey = false) => ({ deltaX, deltaY, deltaMode, ctrlKey })

test('scrolling zooms whatever sent it, by the same amount in small steps as in one', () => {
  // A Mac mouse and a trackpad send small steps, other mice whole notches.
  const small = Array.from({ length: 10 }, () => scrollZoom(wheel(0, -10), 800)).reduce((a, b) => a * b)
  assert.ok(Math.abs(small - scrollZoom(wheel(0, -100), 800)) < 1e-12)
  assert.equal(scrollZoom(wheel(0, -100), 800), Math.exp(0.25))
  assert.ok(scrollZoom(wheel(0, 4.000244140625), 800) < 1)
  assert.ok(scrollZoom(wheel(0, 3, 1), 800) < 1)
  assert.ok(scrollZoom(wheel(0, -1, 2), 800) > 1)
  assert.equal(scrollZoom(wheel(0, -5000), 800), Math.exp(0.3))
})

test('a pinch zooms faster than a scroll, and a sideways slide does nothing', () => {
  assert.equal(scrollZoom(wheel(0, -10, 0, true), 800), Math.exp(0.1))
  assert.equal(scrollZoom(wheel(-40, 6), 800), 1)
  assert.equal(scrollZoom(wheel(0, 0), 800), 1)
  assert.ok(scrollZoom(wheel(6, -40), 800) > 1)
})

test('a drag carries the near side of the shape along with the pointer', () => {
  for (const turn of [-28, 0, 140]) {
    const view = { lat: -20, lon: 179, tilt: 65, turn }
    const [, up, eye] = camera(view)
    // Just toward the reader from the point that the view turns about, along the ground.
    const ground = xyz(view.lat, view.lon)
    const flat = eye.map((v, i) => v - dot(eye, ground) * ground[i])
    const seen = ({ tilt, turn }) => {
      const [right, top] = camera({ ...view, tilt, turn })
      return [dot(flat, right), dot(flat, top)]
    }
    const before = seen(view)
    assert.ok(Math.abs(before[0]) < 1e-9 && before[1] < 0 && dot(up, ground) > 0)
    const [yaw, still] = dragTurn(40, 0)
    assert.ok(still === 0 && seen({ tilt: 65, turn: turn + yaw })[0] > 0.1, 'dragging right must move the near side right')
    const [none, pitch] = dragTurn(0, 40)
    assert.ok(none === 0 && seen({ tilt: 65 + pitch, turn })[1] < before[1] - 0.1, 'dragging down must move the near side down')
  }
})

test('WebKit pinch and twist are cumulative, including across the 180° seam', () => {
  const move = webkitGesture()
  assert.deepEqual(move(1.004, 2), { zoom: 1, turn: 0 })
  assert.deepEqual(move(1.5, 40), { zoom: 1.5, turn: 40 })
  assert.deepEqual(move(1.5, 175), { zoom: 1, turn: 135 })
  assert.deepEqual(move(0.75, -175), { zoom: 0.5, turn: 10 })
  assert.deepEqual(move(0, NaN), { zoom: 1, turn: 0 })
})

test('trackpad twists include fine adjustments, reversals and the last reported angle', () => {
  const move = webkitGesture()
  assert.deepEqual(move(1, 0.5), { zoom: 1, turn: 0.5 })
  assert.deepEqual(move(1, -2), { zoom: 1, turn: -2.5 })
  assert.deepEqual(move(undefined, -5), { zoom: 1, turn: -3 })
  assert.deepEqual(move(1, -5), { zoom: 1, turn: 0 })
  assert.deepEqual(move(1, 0), { zoom: 1, turn: 5 })
})

test('a small change in finger separation during a twist does not zoom the globe', () => {
  const move = webkitGesture()
  assert.deepEqual(move(1.02, 8), { zoom: 1, turn: 8 })
  assert.deepEqual(move(0.97, 27), { zoom: 1, turn: 19 })
  assert.deepEqual(move(1.25, 28), { zoom: 1.25, turn: 1 })
  assert.deepEqual(move(1, 30), { zoom: 0.8, turn: 2 })
})

test('parallel movement carries the view along, in the overview and in 3D', () => {
  for (const close of [false, true]) {
    const pair = twoFingers(...contacts(180, 350), 6)
    assert.deepEqual(pair.move(...contacts(200, 400), close), { ...still, dx: 20, dy: 50 })
    assert.deepEqual(pair.move(...contacts(170, 390), close), { ...still, dx: -30, dy: -10 })
  }
})

test('fingers that turn a little on the way in only turn the view in 3D', () => {
  const pair = twoFingers(...contacts(180, 350), 1)
  assert.equal(pair.move(...contacts(180, 350, 20), false).turn, 0)
  assert.equal(pair.move(...contacts(180, 350, 3), true).turn, 0)
  assert.ok(Math.abs(pair.move(...contacts(180, 350, 20), true).turn - 20) < 1e-9)
})

test('a twist turns clockwise through the angle seam and can accompany a pinch', () => {
  const pair = twoFingers(...contacts(160, 350, 175), 6)
  const first = pair.move(...contacts(160, 350, -175), true)
  assert.deepEqual(first, { ...still, turn: 10 })
  const second = pair.move(...contacts(160, 350, -135, 90), true)
  assert.ok(Math.abs(second.zoom - 9) < 1e-9)
  assert.equal(second.turn, 40)
  const reverse = pair.move(...contacts(160, 350, 175), true)
  assert.ok(Math.abs(reverse.zoom - 6) < 1e-9)
  assert.equal(reverse.turn, -50)
})

test('either touch contact can stay fixed while the other turns through an arc', () => {
  for (const flip of [false, true]) {
    const fixed = point(160, 380)
    const pivot = (angle) => {
      const moving = point(160 + 85 * Math.cos(angle), 380 + 85 * Math.sin(angle))
      return flip ? [moving, fixed] : [fixed, moving]
    }
    const pair = twoFingers(...pivot(0), 6)
    let turn = 0
    for (let i = 1; i <= 30; i++) {
      const step = pair.move(...pivot(i * Math.PI / 60), true)
      turn += step.turn
      assert.equal(step.zoom, 6)
    }
    assert.ok(Math.abs(turn - 90) < 1e-8)
  }
})

test('small tremors and a pinch with one fixed contact leave the camera angles alone', () => {
  const pair = twoFingers(point(100, 280), point(180, 360), 6)
  const { zoom, turn } = pair.move(point(99, 281), point(181, 362), true)
  assert.deepEqual([zoom, turn], [6, 0])
  const stretch = pair.move(point(100, 280), point(220, 400), true)
  assert.deepEqual([stretch.zoom, stretch.turn], [9, 0])
  const limit = pair.move(point(100, 280), point(500, 680), true)
  assert.equal(limit.zoom, maxZoom)
  assert.ok(pair.move(point(100, 280), point(490, 670), true).zoom < maxZoom)
})

test('fingers meeting and passing one another do not flip the globe', () => {
  const pair = twoFingers(...contacts(150, 340), 6)
  assert.deepEqual(pair.move(point(150, 340), point(150, 340), true), still)
  assert.deepEqual(pair.move(...contacts(150, 340, 180), true), still)
  assert.equal(pair.move(...contacts(150, 340, 205), true).turn, 25)
})
