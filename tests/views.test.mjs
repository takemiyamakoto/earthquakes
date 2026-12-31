import './css.mjs'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
const { contour, pinned } = await import('../src/overlays.ts')
const { polar, unpolar } = await import('../src/antarctica.ts')
const { intervals, plot, ticks } = await import('../src/charts.ts')

const near = (a, b, e = 1e-6) => assert(Math.abs(a - b) < e, `${a} is not ${b}`)
const data = (name) => JSON.parse(readFileSync(new URL('../public/data/' + name, import.meta.url)))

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
