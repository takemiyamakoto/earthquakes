import assert from 'node:assert/strict'
import test from 'node:test'
import { twoFingers, webkitGesture, wheelGesture } from '../src/globe-gesture.ts'

const point = (clientX, clientY) => ({ clientX, clientY })
const contacts = (x, y, angle = 0, radius = 60) => {
  const a = angle * Math.PI / 180
  const dx = Math.cos(a) * radius, dy = Math.sin(a) * radius
  return [point(x - dx, y - dy), point(x + dx, y + dy)]
}
const still = { zoom: 6, turn: 0, tilt: 0, dx: 0, dy: 0 }

const wheel = (timeStamp, deltaX, deltaY, deltaMode = 0) => ({ timeStamp, deltaX, deltaY, deltaMode, ctrlKey: false })

test('pixel slides tilt and turn independently, with diagonal travel and slow subpixel movement', () => {
  const move = wheelGesture()
  assert.deepEqual(move(wheel(0, 0.2, -25), true, 800), { turn: 0, tilt: -3 })
  assert.deepEqual(move(wheel(8, -50, 1), true, 800), { turn: 9, tilt: 0 })
  assert.deepEqual(move(wheel(16, 50, 25), true, 800), { turn: -9, tilt: 3 })
  for (let i = 0; i < 3; i++) assert.equal(move(wheel(20 + i, 0.5, 0), true, 800), undefined)
  assert.ok(move(wheel(24, 0.5, 0), true, 800).turn < 0)
})

// A circular two-finger slide arrives as successive displacements. Round
// positions first so that small, slow circles include single-pixel steps.
function arc(sweep, radius, samples, start = 0, quantize = Math.round) {
  const at = (i) => {
    const a = (start + sweep * i / samples) * Math.PI / 180
    return [quantize(radius * Math.cos(a)), quantize(radius * Math.sin(a))]
  }
  return Array.from({ length: samples }, (_, i) => {
    const [x, y] = at(i)
    const [u, v] = at(i + 1)
    return wheel(i * 12, u - x, v - y)
  })
}

test('circular slides turn both ways, across the angle seam and with either scroll direction', () => {
  for (const direction of [1, -1]) for (const start of [0, 90, 180, 270]) {
    for (const [radius, samples] of [[32, 60], [95, 24], [170, 40], [120, 360]]) {
      const move = wheelGesture()
      let tilt = 65, turn = 0
      for (const e of arc(180 * direction, radius, samples, start)) {
        const step = move(e, true, 800, tilt)
        if (!step) continue
        assert.ok(Math.abs(step.turn) <= 18)
        turn += step.turn
        tilt = Math.max(0, Math.min(76, tilt + step.tilt))
      }
      assert.ok(turn * direction > 90 && turn * direction < 200)
      assert.equal(tilt, 65)
    }
  }
})

test('short trackpad arcs turn in place when Chrome reports the midpoint of a one-finger pivot', () => {
  for (const direction of [1, -1]) for (const start of [0, 45, 90, 135, 180, 225, 270, 315]) {
    for (const [radius, sweep, samples] of [[24, 90, 18], [40, 60, 25], [48, 75, 16], [56, 60, 35]]) {
      const move = wheelGesture()
      let tilt = 53, turn = 0
      // The second finger stays fixed, halving the radius of the reported
      // path. The browser can round this much smaller motion to whole pixels.
      for (const event of arc(direction * sweep, radius / 2, samples, start)) {
        const step = move(event, true, 800, tilt)
        if (!step) continue
        assert.ok(Math.abs(step.turn) <= 18)
        tilt += step.tilt
        turn += step.turn
      }
      assert.equal(tilt, 53)
      assert.ok(direction * turn > sweep / 3 && direction * turn < sweep * 1.3)
    }
  }
})

test('small pivots turn both ways with subpixel input or a sufficiently clear rounded curve', () => {
  const precise = value => value
  for (const direction of [1, -1]) for (const start of [0, 45, 90, 135, 180, 225, 270, 315]) {
    for (const [sweep, radius, samples, quantize] of [
      [12, 24, 12, precise], [15, 12, 8, precise], [20, 32, 10, precise],
      [20, 120, 18, Math.round], [25, 60, 18, Math.round],
    ]) {
      const move = wheelGesture()
      let tilt = 53, turn = 0
      for (const e of arc(direction * sweep, radius, samples, start, quantize)) {
        const step = move(e, true, 800, tilt)
        if (!step) continue
        assert.ok(Math.abs(step.turn) <= 18)
        turn += step.turn
        tilt += step.tilt
      }
      assert.equal(tilt, 53)
      assert.ok(turn * direction > sweep * 0.6 && turn * direction < sweep * 1.3)
    }
  }
})

test('precise pivots down to one degree turn in place even with subpixel travel', () => {
  for (const direction of [1, -1]) for (const start of [0, 45, 89, 135, 179, 269]) {
    for (const [sweep, radius, samples] of [
      [1, 8, 5], [1, 8, 18], [1, 24, 40], [1, 60, 70], [2, 60, 12],
      [5, 8, 12], [5, 12, 18], [5, 24, 40], [5, 60, 70],
    ]) {
      const move = wheelGesture()
      let tilt = 53, turn = 0
      for (const e of arc(sweep * direction, radius, samples, start, Math.fround)) {
        const step = move(e, true, 800, tilt)
        if (!step) continue
        tilt += step.tilt
        turn += step.turn
      }
      assert.equal(tilt, 53)
      assert.ok(Math.abs(turn - direction * sweep) < 0.2 * sweep)
    }
  }
})

test('the same rounded pivot survives display scaling, fractional pixels and reversed scrolling', () => {
  for (const scale of [1 / 3, 0.5, 0.8, 1, -1.25, 2, 3]) for (const sign of [1, -1]) {
    for (const [sweep, radius, samples] of [[25, 60, 18], [90, 12, 18], [20, 120, 4]]) {
      const move = wheelGesture()
      let tilt = 53, turn = 0
      for (const e of arc(sweep * sign, radius, samples, 90)) {
        const step = move({
          ...e, deltaX: Math.fround(e.deltaX * scale), deltaY: Math.fround(e.deltaY * scale),
        }, true, 800, tilt)
        if (!step) continue
        tilt += step.tilt
        turn += step.turn
      }
      assert.equal(tilt, 53)
      assert.ok(sign * turn > sweep * 0.45 && sign * turn < sweep * 1.4, String(turn))
    }
  }
})

test('a short straight slide can flow into a rounded pivot without lifting', () => {
  const steps = [[0, 5], [0, 5], [0, 6], [0, 5], [0, 5], [0, 5], [0, 6], [0, 5],
    [0, 5], [0, 5], [-1, 6], [-1, 5], [-1, 5], [-1, 5], [-2, 5], [-1, 5]]
  for (const sign of [1, -1]) {
    const move = wheelGesture()
    let tilt = 50, turn = 0
    for (const [i, [x, y]] of steps.entries()) {
      const step = move(wheel(12 * i, x * sign, y), true, 800, tilt)
      if (!step) continue
      tilt += step.tilt
      turn += step.turn
    }
    assert.equal(tilt, 50)
    assert.ok(turn * sign > 14 && turn * sign < 28)
  }
})

test('a first horizontal sweep turns without tuning, even when Chrome rounds a 1° arc to one pixel', () => {
  for (const sign of [1, -1]) {
    const move = wheelGesture()
    let turn = 0
    for (const e of arc(sign, 60, 18, 90)) {
      const step = move(e, true, 800, 65)
      if (!step) continue
      assert.equal(step.tilt, 0)
      turn += step.turn
    }
    assert.equal(Math.round(sign * turn), 1)
    assert.equal(move({ ...wheel(220, -sign * 8, 2), momentum: true }, true, 800), undefined)
    assert.deepEqual(move(wheel(230, 0, 25), true, 800), { turn: 0, tilt: 3 })
  }
})

test('sideways sweeps depend on net travel, including fractional steps, reversals and long slides', () => {
  function replay(steps) {
    const move = wheelGesture()
    let turn = 0
    for (const [i, x] of steps.entries()) {
      const step = move(wheel(i * 12, x, 0), true, 800)
      if (!step) continue
      assert.equal(step.tilt, 0)
      assert.ok(Math.abs(step.turn) <= 18)
      turn += step.turn
    }
    return turn
  }
  assert.equal(replay([0.2, -0.2, 0.2, -0.2]), 0)
  assert.ok(replay([-0.5]) > 0.5)
  assert.equal(replay([0.25, 0.25, 0.25, 0.25]), replay([1]))
  assert.equal(replay([1, 1, 2, -3, -1]), 0)
  const long = replay(Array(60).fill(-1))
  assert.equal(long, replay([-60]))
  assert.ok(long >= 60 * 0.18 && long < 60 * 0.18 + 2.5)
})

test('sideways sweeps ignore vertical drift and release for deliberate tilt and diagonal travel', () => {
  const move = wheelGesture()
  for (const [i, [x, y]] of [[-4, 1], [-3, 1], [-3, 1], [-2, 1]].entries()) {
    const step = move(wheel(i * 12, x, y), true, 800)
    assert.ok(step.turn > 0)
    assert.equal(step.tilt, 0)
  }
  assert.deepEqual(move(wheel(50, 0, 25), true, 800), { turn: 0, tilt: 3 })
  assert.deepEqual(move(wheel(60, -50, 25), true, 800), { turn: 9, tilt: 3 })
})

test('a tuned trackpad can turn on one axis while vertical slides, zoom and momentum stay separate', () => {
  for (const gain of [-2, 2]) {
    const move = wheelGesture(true, gain)
    assert.deepEqual(move(wheel(0, 0.5, 0), true, 800), { turn: gain / 2, tilt: 0 })
    assert.deepEqual(move(wheel(10, 3, 2), true, 800), { turn: 3 * gain, tilt: 0 })
    assert.equal(move({ ...wheel(20, 4, 0), momentum: true }, true, 800), undefined)
    assert.deepEqual(move(wheel(30, 0, 25), true, 800), { turn: 0, tilt: 3 })
    assert.ok(move({ ...wheel(40, 0, -10), ctrlKey: true }, true, 800).zoom > 1)
    assert.ok(move(wheel(50, 0, 120), true, 800).zoom < 1)
    assert.ok(move(wheel(60, 0, -10), false, 800).zoom > 1)
  }
})

test('tiny movements without a clear curve keep their ordinary slide behavior', () => {
  for (const events of [
    arc(1, 60, 18),
    arc(5, 24, 18),
    arc(0.3, 60, 12, 90, Math.fround),
    // An abrupt change at the end can give the same area as a fine arc.
    [0, 1, 2, 3, 6].map((y, i) => wheel(i * 12, 0.025, y * 0.0001)),
    Array.from({ length: 18 }, (_, i) => wheel(i * 12, 0.015, i % 2 ? 0.0001 : -0.0001)),
    Array.from({ length: 24 }, (_, i) => wheel(i * 12, 0.12, i % 2 ? 0.004 : -0.004)),
  ]) {
    const move = wheelGesture(), plain = wheelGesture(false)
    for (const event of events) assert.deepEqual(move(event, true, 800), plain(event, true, 800))
  }
})

test('a few pixels of straight motion or a small tremor retain slide controls', () => {
  for (const steps of [
    [[0, 2], [1, 1], [1, 3], [1, 1], [1, 3], [2, 2], [1, 2]],
    [[0.5, 0.02], [0.55, -0.05], [0.48, 0.04], [0.6, -0.01], [0.52, 0.03], [0.5, -0.04]],
  ]) {
    const move = wheelGesture(), plain = wheelGesture(false)
    for (const [i, [x, y]] of steps.entries()) {
      const e = wheel(i * 12, x, y)
      assert.deepEqual(move(e, true, 800), plain(e, true, 800))
    }
  }
})

test('pixel rounding on a slow diagonal slide never becomes a pivot', () => {
  for (const scale of [0.5, 0.8, 1, 2, 3]) for (const slope of [0.18, 0.47, 0.75, -0.35, -0.83]) {
    const move = wheelGesture(), plain = wheelGesture(false)
    for (let i = 0; i < 80; i++) {
      const e = wheel(i * 12, scale, scale * (Math.round((i + 1) * slope) - Math.round(i * slope)))
      assert.deepEqual(move(e, true, 800), plain(e, true, 800))
    }
  }
})

test('a slow compact arc tolerates gaps between pixels and releases after a pause', () => {
  const move = wheelGesture()
  let tilt = 65, turn = 0, timeStamp = 0
  for (const [i, event] of arc(90, 12, 18, 90).entries()) {
    timeStamp += i % 4 === 0 ? 230 : 60
    const step = move({ ...event, timeStamp }, true, 800, tilt)
    if (!step) continue
    tilt += step.tilt
    turn += step.turn
  }
  assert.equal(tilt, 65)
  assert.ok(turn > 30)
  assert.deepEqual(move(wheel(timeStamp + 300, 0, 2), true, 800, tilt), { turn: 0, tilt: 0.24 })
})

test('straight slides, tremors, corners and reversals keep their original controls', () => {
  const move = wheelGesture(), plain = wheelGesture(false)
  for (const [i, [x, y]] of [[12, 0], [12, 0], [11, 1], [12, -2], [12, 2], [11, -1],
    [0, 14], [0, 13], [0, -12], [0, -13], [-8, -8], [-7, -8], [-8, -7], [-8, -8]].entries()) {
    const e = wheel(i * 12, x, y)
    assert.deepEqual(move(e, true, 800), plain(e, true, 800))
  }
})

test('a circle consumes its momentum and releases for a new slide, pinch, wheel or overview', () => {
  const events = arc(120, 80, 12)
  const circle = () => {
    const move = wheelGesture()
    for (const e of events) move(e, true, 800)
    return move
  }
  const move = circle()
  assert.equal(move({ ...wheel(150, 0, 14), momentum: true }, true, 800), undefined)
  assert.deepEqual(move(wheel(166, 0, 25), true, 800), { turn: 0, tilt: 3 })
  assert.deepEqual(circle()(wheel(400, 0, 25), true, 800), { turn: 0, tilt: 3 })
  assert.ok(circle()({ ...wheel(150, 0, -12), ctrlKey: true }, true, 800).zoom > 1)
  assert.ok(circle()(wheel(150, 0, 3, 1), true, 800).zoom < 1)
  assert.ok(circle()(wheel(150, 0, 20), false, 800).zoom < 1)
})

test('scroll keeps its initial action through zoom thresholds, rapid swipes and momentum', () => {
  const move = wheelGesture()
  assert.ok(move(wheel(0, 0, -20), false, 800).zoom > 1)
  assert.ok(move(wheel(40, 0, -60), true, 800).zoom > 1)
  assert.ok(move(wheel(300, 0, -20), true, 800).tilt < 0)
  assert.ok(move(wheel(320, 0, -120), true, 800).tilt < 0)
  assert.ok(move(wheel(340, 0, -4), true, 800).tilt < 0)
  assert.ok(move(wheel(600, 0, 120), true, 800).zoom < 1)
  assert.ok(move(wheel(620, 0, 10), true, 800).zoom < 1)
})

test('pinch, standard mouse notches and line or page wheels keep zooming in 3D', () => {
  const move = wheelGesture()
  assert.equal(move(wheel(0, 0, -100), true, 800).zoom, Math.exp(0.25))
  assert.ok(move(wheel(300, 30, 0), true, 800).turn < 0)
  assert.equal(move({ ...wheel(310, 0, -10), ctrlKey: true }, true, 800).zoom, Math.exp(0.1))
  assert.ok(move(wheel(320, 0, 3, 1), true, 800).zoom < 1)
  assert.ok(move(wheel(330, 0, -1, 2), true, 800).zoom > 1)
  assert.ok(move(wheel(340, 0, -10), false, 800).zoom > 1)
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

test('parallel movement pans the overview and orbits about a fixed center in 3D', () => {
  const wide = twoFingers(...contacts(180, 350), 1)
  assert.deepEqual(wide.move(...contacts(200, 400), false), { ...still, zoom: 1, dx: 20, dy: 50 })
  const close = twoFingers(...contacts(180, 350), 6)
  assert.deepEqual(close.move(...contacts(180, 400), true), { ...still, tilt: -16 })
  const slide = close.move(...contacts(220, 350), true)
  assert.deepEqual(slide, { ...still, tilt: 16, turn: 18 })
})

test('a twist turns clockwise through the angle seam and can accompany a pinch', () => {
  const pair = twoFingers(...contacts(160, 350, 175), 6)
  const first = pair.move(...contacts(160, 350, -175), true)
  assert.deepEqual(first, { ...still, turn: 10 })
  const second = pair.move(...contacts(160, 350, -135, 90), true)
  assert.ok(Math.abs(second.zoom - 9) < 1e-9)
  assert.equal(second.turn, 40)
  assert.equal(second.tilt, 0)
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
      assert.deepEqual({ ...step, turn: 0 }, still)
    }
    assert.ok(Math.abs(turn - 90) < 1e-8)
  }
})

test('small tremors and a pinch with one fixed contact leave the camera angles alone', () => {
  const pair = twoFingers(point(100, 280), point(180, 360), 6)
  assert.deepEqual(pair.move(point(99, 281), point(181, 362), true), still)
  const stretch = pair.move(point(100, 280), point(220, 400), true)
  assert.deepEqual(stretch, { ...still, zoom: 9 })
  const limit = pair.move(point(100, 280), point(340, 520), true)
  assert.equal(limit.zoom, 14)
  assert.ok(pair.move(point(100, 280), point(330, 510), true).zoom < 14)
})

test('fingers meeting and passing one another do not flip the globe', () => {
  const pair = twoFingers(...contacts(150, 340), 6)
  assert.deepEqual(pair.move(point(150, 340), point(150, 340), true), still)
  assert.deepEqual(pair.move(...contacts(150, 340, 180), true), still)
  assert.equal(pair.move(...contacts(150, 340, 205), true).turn, 25)
})
