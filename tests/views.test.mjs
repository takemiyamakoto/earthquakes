import './css.mjs'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
const { link, parse, plan, regions, pinned } = await import('../src/lab.ts')
const { contour } = await import('../src/overlays.ts')
const { orbit, project } = await import('../src/gl.ts')
const { polar, unpolar } = await import('../src/antarctica.ts')
const { intervals, plot, ticks } = await import('../src/charts.ts')

const near = (a, b, e = 1e-6) => assert(Math.abs(a - b) < e, `${a} is not ${b}`)
const data = (name) => JSON.parse(readFileSync(new URL('../public/data/' + name, import.meta.url)))

test('lab links restore every control', () => {
  for (const region of Object.keys(regions)) assert.equal(link(parse('#lab/' + region)), '#lab/' + region)
  const s = { ...parse('#lab/japan'), tone: 'dip', model: 'first', slab: true, pins: false, bars: true, depth: [40, 310], cut: 62, stretch: 2.5, months: 17 }
  assert.deepEqual(parse(link(s)), s)
})

test('lab links reject unknown regions and tame bad values', () => {
  assert.equal(parse('#lab/atlantis'), undefined)
  assert.equal(parse('#lab/toString'), undefined)
  assert.equal(parse('#lab').region, 'tonga')
  const s = parse('#lab/andes?color=red&model=best&top=900&base=-4&cut=abc&stretch=99&months=0')
  assert.deepEqual([s.tone, s.model, s.depth, s.cut, s.stretch, s.months], ['support', 'sheets', [0, 700], 100, 5, 1])
})

test('regional projection keeps distance and crosses the dateline', () => {
  const at = plan([-20.5, -178.2])
  near(at(-20.5, -178.2)[0], 0)
  const [x, y] = at(-20.5, 179.8)
  assert(x < 0)
  near(Math.hypot(x, y), 6371 * 2 * Math.asin(Math.cos((20.5 * Math.PI) / 180) * Math.sin(Math.PI / 180)), 1e-6)
  near(at(-19.5, -178.2)[1], (6371 * Math.PI) / 180, 1e-6)
})

test('the camera centers its target and puts depth below the surface', () => {
  const m = orbit({ yaw: 0, tilt: 0.3, zoom: 1 }, 700, 350, 1.5)
  const middle = project(m, [0, 0, 350], 1, 900, 600)
  near(middle[0], 450, 1e-3)
  near(middle[1], 300, 1e-3)
  assert(project(m, [0, 0, 700], 1, 900, 600)[1] > project(m, [0, 0, 0], 1, 900, 600)[1])
  assert(project(m, [300, 0, 350], 1, 900, 600)[0] > 450)
})

test('contours interpolate and skip gaps in a slab', () => {
  const plane = new Map()
  for (let i = 0; i < 4; i++) for (let j = 0; j < 4; j++) plane.set(i + ',' + j, 10 * j)
  const lines = contour(plane, 15)
  assert.equal(lines.length, 3)
  for (const p of lines.flat()) near(p[1], 1.5)
  plane.delete('0,1')
  assert.equal(contour(plane, 15).length, 2)
  assert.equal(contour(plane, 99).length, 0)
})

test('the polar map matches EPSG and inverts', () => {
  const [x, y] = polar(-75, 50)
  near(x, 1255.38079, 1e-2)
  near(y, 1053.38956, 1e-2)
  for (const p of [[-60.5, 179], [-77.53, 167.17], [-88, -33]]) unpolar(...polar(...p)).forEach((v, i) => near(v, p[i], 1e-7))
})

test('default depths agree with the catalog script', () => {
  assert.deepEqual([5, 10, 33, 35, 100, 150, 600, 10.01, 50, 34].map(pinned), [true, true, true, true, true, true, true, false, false, false])
})

test('charts escape text, include a table and keep zero on the axis', () => {
  assert.deepEqual(ticks(-1, 1, 4), [-1, -0.5, 0, 0.5, 1])
  const html = intervals({ title: 'a < b', note: '', unit: 'nats', rows: [{ label: '<i>x</i>', value: 0.2, interval: [-0.1, 0.5] }] })
  assert(!html.includes('<i>x</i>') && html.includes('a &lt; b') && html.includes('<table>') && html.includes('tick zero'))
  assert(html.includes('95% range −0.100 to +0.500'))
  const gap = plot({ title: 't', note: '', x: ['1', '2', '3'], format: String, series: [{ name: 's', color: '#fff', values: [1, null, 2] }] })
  assert.equal(gap.match(/M[\d.]+ [\d.]+(?=")/g)?.length ?? 0, 1, 'a missing value breaks the line')
  assert(!/NaN|undefined/.test(html + gap))
})

test('published studies agree with their inputs', () => {
  const d = data('diagnosis.json'),
    old = data('occurrence.json'),
    o = data('observation.json')
  near(d.kamchatka.published.gain, 0.0296, 1e-4)
  assert.equal(d.kamchatka.published.events, 6382)
  assert.equal(d.crossings.with_crossing, 42)
  assert.equal(o.years.reduce((s, y) => s + y.n, 0), 70403 + 33889)
  assert(old)
  const s = data('structures.json')
  assert.equal(s.patches.length > 0, true)
  for (const seam of s.seams) assert(seam.patches.every((i) => s.patches[i]) && seam.angle >= 15 && seam.angle <= 90)
})

test('the whole region fits on phones and wide screens', () => {
  for (const [w, h] of [[390, 470], [960, 680], [1600, 700]]) {
    const m = orbit({ yaw: 0.4, tilt: 0.42, zoom: 1.3 }, 900, 350, w / h)
    for (let a = 0; a < 6.28; a += 0.2) {
      const [x, y] = project(m, [900 * Math.cos(a), 900 * Math.sin(a), 0], 1, w, h)
      assert(x > 0 && x < w && y > 0 && y < h, `${w}x${h} cuts the rim at ${a.toFixed(1)}`)
    }
  }
})
