import assert from 'node:assert/strict'
import test from 'node:test'
import { dot, R, rad, xyz } from '../src/catalog.ts'
import { densityGrid, profile } from '../src/density.ts'
import { onEarth } from '../src/ellipsoid.ts'
import { look } from '../src/shells.ts'
import { camera, radius } from '../src/subsurface.ts'
import { blend, block, cutting, density, floor, local, removed, site, strike, voxels } from '../src/voxels.ts'

const near = (a, b, tolerance = 1e-6) => assert.ok(Math.abs(a - b) < tolerance, `${a} != ${b}`)
const deep = (p, depth) => p.map((x) => x * (1 - depth / R))

/** What the shader reads between samples, with and without its correction. */
function read({ field, size: [nx, ny] }, at) {
  const lo = at.map(Math.floor),
    u = at.map((x, i) => x - lo[i])
  const mix = [0, 0, 0, 0]
  for (let k = 0; k < 8; k++) {
    const corner = [k & 1, (k >> 1) & 1, k >> 2]
    const weight = corner.reduce((w, c, i) => w * (c ? u[i] : 1 - u[i]), 1)
    if (!weight) continue
    const i = lo[0] + corner[0] + nx * (lo[1] + corner[1] + ny * (lo[2] + corner[2]))
    for (let m = 0; m < 4; m++) mix[m] += weight * field[4 * i + m]
  }
  return { linear: mix[0], fixed: u.reduce((v, x, i) => blend(v, mix[i + 1], x), mix[0]) }
}

test('the correction recovers a sheet thinner than the sample spacing', () => {
  // Log density of a tilted Gaussian sheet, 0.4 samples thick.
  const log = (x, y, z) => 2.5 - (0.8 * (z - 6) + 0.6 * (x - 6)) ** 2 / (2 * 0.4 ** 2 * Math.LN10) - 0.01 * (y - 6) ** 2
  const n = 13
  const values = new Float32Array(n ** 3)
  for (let z = 0, i = 0; z < n; z++) for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) values[i++] = 10 ** log(x, y, z)
  const packed = voxels(values, n, n, n)
  let worst = 0
  for (const at of [[6.5, 6, 5.5], [5.5, 6.25, 6.5], [6.2, 5.5, 5.9], [6, 6, 6]]) {
    const { linear, fixed } = read(packed, at)
    near(fixed, log(...at), 0.002)
    worst = Math.max(worst, Math.abs(linear - log(...at)))
  }
  // Plain filtering would misplace the value by up to S/8 along each axis.
  assert.ok(worst > 0.3)
})

test('packed values follow the exact fitted density across the date line', () => {
  const patch = {
    origin: [0, 180, 300],
    axes: [[0, -1, 0], [0, 0, 1], [-1, 0, 0]],
    weight: 1,
    spread: [60, 40],
    sigma: 5,
    coef: [0, 0.4, 0, 0.001, 0, 0],
  }
  const events = 2000
  const { values, nx, ny, nz, position } = densityGrid([patch], events, 0, 179.8, 100, 10)
  const packed = voxels(values, nx, ny, nz)
  let compared = 0
  for (const [x, y] of [[9.4, 10.3], [11.5, 9.5], [13.7, 12.2]]) {
    const [lat, lon] = position(x, y, 0)
    const exact = profile([patch], events, lat, lon)
    for (let depth = 5; depth < 695; depth += 5) {
      const truth = Math.log10(exact[depth])
      if (!(truth > -0.3)) continue
      // Judge the error by how far it would move a shell. Flanks are steep.
      const steepness = Math.abs(Math.log10(exact[depth + 1] / exact[depth - 1])) / 2
      const error = Math.abs(read(packed, [x, y, depth / 10]).fixed - truth)
      assert.ok(error < 0.02 || error / steepness < 0.3, `${error / steepness} km at ${depth} km`)
      compared++
    }
  }
  assert.ok(compared > 10)
  near(packed.peak, Math.log10(values.reduce((a, b) => Math.max(a, b))))
})

test('blocks and haze never understate the density beside them', () => {
  const [nx, ny, nz] = [9, 11, 7]
  const values = new Float32Array(nx * ny * nz)
  const hot = [7, 2, 5]
  values[hot[0] + nx * (hot[1] + ny * hot[2])] = 1000
  const { blocks, blockSize, haze, hazeSize, peak } = voxels(values, nx, ny, nz)
  assert.deepEqual(blockSize, [3, 3, 2])
  assert.deepEqual(hazeSize, [5, 6, 4])
  near(peak, 3)
  const [bx, by] = blockSize
  for (let k = 0, i = 0; k < blockSize[2]; k++)
    for (let j = 0; j < by; j++)
      for (let h = 0; h < bx; h++, i++) {
        const beside = [h, j, k].every((b, a) => Math.abs(b - Math.floor(hot[a] / block)) < 2)
        near(blocks[i], beside ? 3 : floor)
      }
  const lit = [...haze.keys()].filter((i) => haze[i] === 3)
  assert.deepEqual(lit, [3, 4].flatMap((x) => [2, 3].map((z) => x + hazeSize[0] * (1 + hazeSize[1] * z))).sort((a, b) => a - b))
  assert.equal(voxels(new Float32Array(27), 3, 3, 3).peak, floor)
})

test('local coordinates invert the sampling grid at the date line and a pole', () => {
  for (const [lat, lon] of [[-20.5, 179.9], [89.5, 0], [-85, 0], [0, 0]]) {
    const { position } = densityGrid([], 0, lat, lon, radius, 50)
    const axes = site(xyz(lat, lon))
    for (const [i, j, k] of [[19, 19, 0], [3, 30, 7], [35, 12, 14]]) {
      const [a, b, depth] = position(i, j, k)
      const [x, y, z] = local(deep(xyz(a, b), depth), axes)
      near(x, (i - 19) * 50, 1e-3)
      near(y, (j - 19) * 50, 1e-3)
      near(z, depth, 1e-3)
    }
  }
})

test('the cut takes the near side first and reaches the map center halfway', () => {
  const center = xyz(-20, 179.9)
  const axes = site(center)
  for (const turn of [0, -28, 90, 170]) {
    const [, up] = camera({ lat: -20, lon: 179.9, tilt: 65, turn })
    // Points on the ground 300 km toward the reader and 300 km away.
    const shift = (km) => {
      const flat = up.map((x, i) => x - dot(up, center) * center[i])
      const n = Math.hypot(...flat)
      return center.map((x, i) => Math.cos(km / R) * x + (Math.sin(km / R) * flat[i]) / n)
    }
    const [close, far] = [shift(-300), shift(300)]
    assert.equal(cutting(0, turn, center, axes), undefined)
    const early = cutting(0.05, turn, center, axes)
    assert.ok(!removed(close, axes, early) && !removed(far, axes, early))
    const half = cutting(0.5, turn, center, axes)
    near(half.at, 0)
    assert.ok(removed(close, axes, half) && !removed(far, axes, half))
    assert.ok(removed(deep(close, 600), axes, half))
    const all = cutting(1, turn, center, axes)
    assert.ok(removed(close, axes, all) && removed(far, axes, all))
    // The dots outside the sampled volume stay.
    assert.ok(!removed(shift(-radius - 20), axes, all))
  }
  // Panning a little keeps the plane under the reader, not the old grid.
  const moved = xyz(-20.5, 179.9)
  near(cutting(0.5, 0, moved, axes).at, 0.5 * (Math.PI / 180) * R, 0.1)
})

test('the pointer finds the shell that is drawn under it, at its own depth', () => {
  // A sheet that dips to the west across the date line, 300 km down in the middle.
  const patch = {
    origin: [0, 180, 300],
    axes: [[0, -1, 0], [0, 0, 1], [-1, 0, 0]],
    weight: 1,
    spread: [140, 120],
    sigma: 25,
    coef: [0, 0.5, 0, 0, 0, 0],
  }
  const events = 4000
  const { values, nx, ny, nz } = densityGrid([patch], events, 0, 179.8, radius, 10)
  const center = xyz(0, 179.8)
  const volume = { ...voxels(values, nx, ny, nz), center }
  const exact = ({ point, depth }) => {
    const row = profile([patch], events, Math.asin(point[2]) / rad, Math.atan2(point[1], point[0]) / rad)
    const k = Math.min(699, Math.floor(depth))
    return Math.log10(row[k] + (row[k + 1] - row[k]) * (depth - k))
  }
  assert.ok(volume.peak > 1.5)
  assert.equal(density(volume, [0, 0, -1]), floor)
  assert.equal(density(volume, [radius + 1, 0, 300]), floor)
  let hits = 0
  for (const [tilt, turn] of [[0, 0], [65, -28], [65, 150], [86, 40]]) {
    const axes = camera({ lat: 0, lon: 179.8, tilt, turn })
    const aim = onEarth(center, 300)
    for (const [dx, dy] of [[0, 0], [60, 20], [-90, -40]]) {
      const [x, y] = [dot(aim, axes[0]) + dx / R, dot(aim, axes[1]) + dy / R]
      const spot = strike(volume, axes, x, y, 1, 0)
      if (!spot) continue
      hits++
      const p = onEarth(spot.point, spot.depth)
      // On the line of sight, on the shell, with nothing as dense in front.
      near(dot(p, axes[0]) * R, dx + dot(aim, axes[0]) * R, 0.05)
      near(dot(p, axes[1]) * R, dy + dot(aim, axes[1]) * R, 0.05)
      near(exact(spot), 1, 0.12)
      const faint = strike(volume, axes, x, y, 0, 0)
      assert.ok(dot(onEarth(faint.point, faint.depth), axes[2]) > dot(p, axes[2]))
      // The same ray still ends inside when only the faint shell counts.
      const best = strike(volume, axes, x, y, 9, 0)
      assert.ok(exact(best) > 1)
    }
    assert.equal(strike(volume, axes, dot(aim, axes[0]) + 700 / R, dot(aim, axes[1]), 1, 0), undefined)
  }
  assert.ok(hits >= 10, `${hits} hits`)
  // A cut takes away the near half, and the pointer goes on to its face.
  const axes = camera({ lat: 0, lon: 179.8, tilt: 65, turn: 0 })
  const cut = cutting(0.5, 0, center, site(center))
  const aim = onEarth(center, 300)
  const whole = strike(volume, axes, dot(aim, axes[0]), dot(aim, axes[1]), 1, 0)
  const sliced = strike(volume, axes, dot(aim, axes[0]), dot(aim, axes[1]), 1, 0, cut)
  assert.ok(dot(onEarth(whole.point, whole.depth), axes[2]) > dot(onEarth(sliced.point, sliced.depth), axes[2]))
  assert.ok(!removed(deep(sliced.point, sliced.depth), site(center), cut))
  // Off the edge of the globe there is nothing to find.
  assert.equal(strike(volume, axes, 1.2, 0, 1, 0), undefined)
})

test('nested shells run from broad to dense, and one shell stands alone', () => {
  const { level, cover } = look('all')
  assert.deepEqual(level, [0, 1, 2])
  assert.ok(cover[0] < cover[1] && cover[1] < cover[2])
  for (const shown of [0, 1, 2]) {
    const { level, cover } = look(shown)
    assert.deepEqual(level, [shown, 99, 99])
    assert.ok(cover[0] > 0.9 && !cover[1] && !cover[2])
  }
})
