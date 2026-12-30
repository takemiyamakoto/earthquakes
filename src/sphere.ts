// The moving parts of the globe on the GPU: stars, Earth and earthquake dots.
// Browsers without WebGL 2 use the software renderer in earth.ts instead.
import { band, colors, xyz, type Feature, type Quake, type XYZ } from './catalog.ts'
import { heatGrid, ramp } from './curvature-map.ts'
import type { Scene } from './earth.ts'
import { shape } from './ellipsoid.ts'
import { fieldShader, look, plane, seen, upload, type Shown, type Volume } from './shells.ts'
import type { Axes } from './subsurface.ts'
import type { Cut } from './voxels.ts'

type GL = WebGL2RenderingContext
const options = { alpha: true, antialias: false, premultipliedAlpha: true, failIfMajorPerformanceCaveat: true }

function build(gl: GL, vertex: string, fragment: string) {
  const id = gl.createProgram()!
  for (const [kind, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
    const shader = gl.createShader(kind)!
    gl.shaderSource(shader, '#version 300 es\nprecision highp float;\n' + source)
    gl.compileShader(shader)
    gl.attachShader(id, shader)
    if (!gl.isContextLost() && !gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? 'shader')
  }
  gl.linkProgram(id)
  if (!gl.isContextLost() && !gl.getProgramParameter(id, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(id) ?? 'link')
  const known = new Map<string, WebGLUniformLocation | null>()
  const at = (name: string) => {
    if (!known.has(name)) known.set(name, gl.getUniformLocation(id, name))
    return known.get(name)!
  }
  return { id, at }
}
/** Columns point screen right, screen up and toward the viewer. */
const basis = (v: Scene) => new Float32Array(v.axes?.flat() ?? [...xyz(0, v.lon + 90), ...xyz(v.lat + 90, v.lon), ...xyz(v.lat, v.lon)])
/** The axis that Earth turns about, along the same three directions. */
const pole = (turn: Float32Array) => [turn[2], turn[5], turn[8]] as const
function attribute(gl: GL, slot: number, size: number, data: Float32Array, usage: number) {
  const buffer = gl.createBuffer()!
  gl.bindBuffer(gl.ARRAY_BUFFER, buffer)
  gl.bufferData(gl.ARRAY_BUFFER, data, usage)
  gl.enableVertexAttribArray(slot)
  gl.vertexAttribPointer(slot, size, gl.FLOAT, false, 0, 0)
  return buffer
}
/** Build GPU resources now, and again if the browser drops the context. */
function keep<T>(canvas: HTMLCanvasElement, make: (gl: GL) => T, redraw: () => void) {
  const gl = canvas.getContext('webgl2', options) as GL | null
  if (!gl) throw new Error('WebGL 2 is unavailable')
  const held = { gl, parts: make(gl) }
  canvas.addEventListener('webglcontextlost', (e) => e.preventDefault())
  canvas.addEventListener('webglcontextrestored', () => {
    held.parts = make(gl)
    redraw()
  })
  return held
}

const starVertex = `
layout(location=0) in vec4 star;
uniform mat3 basis; uniform vec2 size, middle; uniform float ratio;
out float glow;
void main() {
  // Stars sit at infinity behind Earth, so they drift against its rotation.
  vec3 v = star.xyz * basis;
  vec2 p = middle + v.xy / max(.05, -v.z) * size.y * .5;
  gl_Position = v.z > -.05 ? vec4(2., 2., 2., 1.) : vec4(p / size * 2. - 1., 0., 1.);
  gl_PointSize = ratio * (1.2 + 2.2 * star.w);
  glow = .1 + .75 * star.w;
}`
const starFragment = `
in float glow; out vec4 ink;
void main() {
  float a = glow * smoothstep(1., .1, 2. * length(gl_PointCoord - .5));
  ink = vec4(vec3(.72, .85, 1.) * a, a);
}`
const earthVertex = `
layout(location=0) in vec2 corner;
void main() { gl_Position = vec4(corner, 0., 1.); }`
const earthFragment = `
uniform mat3 basis; uniform vec2 middle; uniform float r;
uniform vec3 sun, pole; uniform float daylight, heated;
uniform sampler2D relief, heat, palette;
out vec4 ink;
const float PI = 3.14159265358979;
${shape}
float land(float code) { return smoothstep(127.2, 127.8, code); }
float grain(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453) - .5; }
void main() {
  vec2 q = (gl_FragCoord.xy - middle) / r;
  float share = rho(q, pole);
  vec3 color = vec3(0.);
  float cover = clamp((1. - share) * r + .5, 0., 1.);
  if (cover > 0.) {
    vec2 at = share > .9999 ? q / share * .9999 : q;
    vec3 hit = vec3(at, leave(at, pole, A, B).x);
    // Up, along the screen's axes and then Earth's. Its angle is the latitude.
    vec3 s = normalize(hit + pole * dot(hit, pole) * (A * A / (B * B) - 1.));
    float z = max(0., s.z);
    vec3 p = basis * s;
    vec2 uv = vec2(atan(p.y, p.x) / (2. * PI) + .5, .5 - asin(clamp(p.z, -1., 1.)) / PI);
    vec2 grid = vec2(textureSize(relief, 0));
    // Pick the mipmap by hand. Automatic choice draws a seam at 180°.
    float lod = max(0., log2(grid.x / (2. * PI * r * max(z, .12))));
    vec2 d = exp2(lod) / grid;
    #define H(o) (textureLod(relief, uv + (o) * d, lod).r * 255.)
    float h = H(vec2(0.)), w = H(vec2(-1., 0.)), e = H(vec2(1., 0.)), n = H(vec2(0., -1.)), t = H(vec2(0., 1.));
    float up = land(h), high = h - 128.;
    vec4 sides = vec4(land(w), land(e), land(n), land(t));
    float coast = max(max(sides.x, sides.y), max(sides.z, sides.w)) - min(min(sides.x, sides.y), min(sides.z, sides.w));
    float shade = clamp((e - w + t - n) * 2.4, -34., 65.) / 255.;
    vec3 sea = mix(vec3(.085, .215, .30), vec3(.018, .048, .092), pow(clamp(-high / 72., 0., 1.), .5)) + shade * vec3(.34, .52, .7);
    vec3 ground = mix(vec3(.150, .212, .270), vec3(.44, .51, .58), clamp(high / 66., 0., 1.)) + shade * vec3(.92, 1.08, 1.24);
    color = mix(sea, ground, up) + coast * vec3(.055, .125, .155);
    color *= .64 + .41 * z + .29 * s.y - .16 * s.x;
    float height = dot(p, sun);
    float day = smoothstep(-.12, .2, height);
    color *= mix(vec3(1.), mix(vec3(.60, .66, .80), vec3(1.42, 1.38, 1.30), day), daylight);
    color += daylight * exp(-pow((height - .03) / .085, 2.)) * vec3(.075, .032, .012) * (.55 + .45 * up);
    float glint = pow(max(0., dot(p, normalize(sun + basis[2]))), 70.) * (1. - up) * day;
    color += daylight * glint * vec3(.12, .18, .22);
    if (heated > .5) {
      // Interpolate the overlay's opacity separately from curvature.
      // A missing neighbor fades the footprint without inventing low curvature.
      ivec2 cells = textureSize(heat, 0);
      vec2 node = vec2(uv.x * float(cells.x) - .5, clamp(uv.y * float(cells.y) - .5, 0., float(cells.y - 1)));
      ivec2 c = ivec2(floor(node)); vec2 f = node - floor(node);
      #define C(i, j) (texelFetch(heat, ivec2((c.x + i + cells.x) % cells.x, min(c.y + j, cells.y - 1)), 0).r * 255.)
      vec4 v = vec4(C(0, 0), C(1, 0), C(0, 1), C(1, 1));
      vec4 part = vec4((1. - f.x) * (1. - f.y), f.x * (1. - f.y), (1. - f.x) * f.y, f.x * f.y);
      float opacity = dot(part, step(.5, v));
      if (opacity > 0.) {
        vec3 tone = texelFetch(palette, ivec2(int(dot(part, v) / opacity + .5), 0), 0).rgb;
        color = color * (1. - .38 * opacity) + tone * .65 * opacity;
      }
    }
    float rim = 1. - z;
    color += (pow(rim, 3.) * .19 + pow(rim, 12.) * .55) * (1. + s.y * .33) * vec3(.42, .82, 1.2) * mix(1., mix(.5, 1.35, day), daylight);
  }
  // Air glows past the edge, brighter where the Sun is up.
  float g = max(0., share - 1.);
  float lit = mix(1., mix(.42, 1.3, smoothstep(-.35, .45, dot(basis * vec3(q / max(share, 1e-4), 0.), sun))), daylight);
  float air = (.62 * exp(-g * 34.) + .27 * exp(-g * 7.5)) * smoothstep(.62, 0., g) * lit * (1. - cover);
  vec3 sky = mix(vec3(.09, .31, .56), vec3(.45, .78, 1.), exp(-g * 24.));
  color += grain(gl_FragCoord.xy) / 200.;
  ink = vec4(color * cover + sky * air, cover + air * .55);
}`

const dotVertex = `
layout(location=0) in vec3 at; layout(location=1) in vec3 look; layout(location=2) in float born;
uniform mat3 basis; uniform vec2 size, middle; uniform float r, scale, ratio, now, glass;
uniform vec3 inks[4]; uniform float depthScale;
uniform float veiled, level; // How far the learned shape has faded in, and its main shell.
out vec3 tint; out float strength, heat;
${fieldShader}
float haze(vec3 k) {
  vec3 n = vec3(textureSize(field, 0));
  return textureLod(field, (vec3(k.xy / (2. * REACH) + .5, k.z / 700.) * (n - 1.) + .5) / n, 0.).r;
}
/** Light left after the fitted shape between a hypocenter and the reader. */
float through(vec3 q) {
  float depth = 0.;
  for (int i = 1; i <= 22; i++) {
    vec3 k = local(q + vec3(0., 0., float(i) * 16. / R));
    if (k.z < 0. || length(k.xy) > REACH || gone(k)) break;
    depth += smoothstep(level - .2, level + .35, haze(k));
  }
  return mix(.13, 1., exp(-.3 * depth));
}
void main() {
  vec3 v = at * basis;
  float age = now - born;
  gl_Position = vec4(2., 2., 2., 1.); gl_PointSize = 0.;
  if (age < 0. || (v.z < 0. && glass < .5)) return;
  // Straight down from the epicenter, not toward Earth's center.
  vec3 q = surface(v, pole) - v * depthScale * look.y / R;
  vec2 p = middle + q.xy * r;
  // Larger earthquakes flare longer when they appear.
  heat = exp(-age * mix(4.6, 1.5, clamp((look.x - 5.) / 3., 0., 1.)));
  float s = (4.1 + pow(max(0., look.x - 4.8), 1.6) * 1.4) * scale;
  s *= smoothstep(0., .1, age) * (1. + 1.7 * heat);
  gl_Position = vec4(p / size * 2. - 1., 0., 1.);
  gl_PointSize = 2. * s * ratio;
  tint = inks[int(look.z)];
  strength = v.z < 0. ? .22 : mix(.35, 1., smoothstep(0., .16, v.z));
  if (veiled > 0. && v.z > 0.) {
    vec3 k = local(q);
    if (length(k.xy) < REACH) {
      if (gone(k)) { gl_Position = vec4(2., 2., 2., 1.); gl_PointSize = 0.; return; }
      strength *= mix(1., through(q), veiled);
    }
  }
}`
const dotFragment = `
in vec3 tint; in float strength, heat; uniform float veiled; out vec4 ink;
void main() {
  float d = 2. * length(gl_PointCoord - .5);
  if (d > 1.) discard;
  float core = smoothstep(.27, .19, d);
  // Halos pile up over a shape and hide it, so they shrink beside one.
  float halo = (.42 + .3 * heat) * pow(1. - d, 2.1) * (1. - .7 * veiled);
  vec3 color = mix(vec3(1., .957, .79), tint, smoothstep(0., .13, d));
  color = mix(color, vec3(1., .97, .9), heat * .75);
  float a = max(core * .97, halo) * strength;
  // The halo adds light, while the core covers what lies behind it.
  ink = vec4(color * a, mix(a * .72, a, core));
}`

export function sky(canvas: HTMLCanvasElement, relief: ImageBitmap | HTMLImageElement, redraw: () => void) {
  let level: Feature[] | undefined
  const held = keep(
    canvas,
    (gl) => {
      const texture = (unit: number, filter: number) => {
        gl.activeTexture(gl.TEXTURE0 + unit)
        gl.bindTexture(gl.TEXTURE_2D, gl.createTexture())
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT)
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE)
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter)
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter === gl.NEAREST ? gl.NEAREST : gl.LINEAR)
      }
      gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1)
      gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.NONE)
      texture(0, gl.LINEAR_MIPMAP_LINEAR)
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.R8, gl.RED, gl.UNSIGNED_BYTE, relief)
      gl.generateMipmap(gl.TEXTURE_2D)
      texture(2, gl.NEAREST)
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGB8, 256, 1, 0, gl.RGB, gl.UNSIGNED_BYTE, new Uint8Array(ramp.flatMap((c) => c.map(Math.round))))
      texture(1, gl.NEAREST)
      const quad = gl.createVertexArray()
      gl.bindVertexArray(quad)
      attribute(gl, 0, 2, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
      const far = gl.createVertexArray()
      gl.bindVertexArray(far)
      let seed = 77
      const next = () => (seed = (seed * 16807) % 2147483647) / 2147483647
      const stars = new Float32Array(4 * 2600)
      for (let i = 0; i < stars.length; i += 4) {
        const z = 2 * next() - 1,
          a = 2 * Math.PI * next(),
          c = Math.sqrt(1 - z * z)
        stars.set([c * Math.cos(a), c * Math.sin(a), z, next() ** 5], i)
      }
      attribute(gl, 0, 4, stars, gl.STATIC_DRAW)
      level = undefined
      return { quad, far, count: stars.length / 4, earth: build(gl, earthVertex, earthFragment), star: build(gl, starVertex, starFragment) }
    },
    redraw,
  )
  return {
    draw(v: Scene, ratio: number, sun: XYZ, daylight: number, features?: Feature[]) {
      const { gl, parts } = held
      if (gl.isContextLost()) return
      if (features && features !== level) {
        const { grid, width, height } = heatGrid(features)
        gl.activeTexture(gl.TEXTURE1)
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.R8, width, height, 0, gl.RED, gl.UNSIGNED_BYTE, grid)
        level = features
      }
      const turn = basis(v)
      const middle = [v.x * ratio, (v.height - v.y) * ratio] as const
      gl.viewport(0, 0, canvas.width, canvas.height)
      gl.clearColor(0, 0, 0, 0)
      gl.clear(gl.COLOR_BUFFER_BIT)
      gl.enable(gl.BLEND)
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA)
      gl.useProgram(parts.star.id)
      gl.bindVertexArray(parts.far)
      gl.uniformMatrix3fv(parts.star.at('basis'), false, turn)
      gl.uniform2f(parts.star.at('size'), canvas.width, canvas.height)
      gl.uniform2f(parts.star.at('middle'), ...middle)
      gl.uniform1f(parts.star.at('ratio'), ratio)
      gl.drawArrays(gl.POINTS, 0, parts.count)
      const { at, id } = parts.earth
      gl.useProgram(id)
      gl.bindVertexArray(parts.quad)
      gl.uniformMatrix3fv(at('basis'), false, turn)
      gl.uniform3f(at('pole'), ...pole(turn))
      gl.uniform2f(at('middle'), ...middle)
      gl.uniform1f(at('r'), v.r * ratio)
      gl.uniform3f(at('sun'), ...sun)
      gl.uniform1f(at('daylight'), daylight)
      gl.uniform1f(at('heated'), features ? 1 : 0)
      gl.uniform1i(at('relief'), 0)
      gl.uniform1i(at('heat'), 1)
      gl.uniform1i(at('palette'), 2)
      gl.drawArrays(gl.TRIANGLES, 0, 3)
    },
  }
}

/** The learned shape, which hides part of what lies behind it. */
export interface Veil {
  volume: Volume
  axes: Axes
  shown: Shown
  cut?: Cut
  opacity: number
}

/** Earthquake dots. Each flares when it first appears, whether by loading,
 * playback or a filter. */
export function dots(canvas: HTMLCanvasElement, events: Quake[], redraw: () => void) {
  const start = performance.now()
  const clock = () => (performance.now() - start) / 1000
  const slot = new Map(events.map((e, i) => [e, i]))
  const born = new Float32Array(events.length)
  let visible = new Uint8Array(events.length)
  let shown: Quake[] = [],
    index = new Uint32Array(),
    fresh = true,
    until = 0
  const held = keep(
    canvas,
    (gl) => {
      const set = gl.createVertexArray()
      gl.bindVertexArray(set)
      attribute(gl, 0, 3, new Float32Array(events.flatMap((e) => e.point)), gl.STATIC_DRAW)
      attribute(gl, 1, 3, new Float32Array(events.flatMap((e) => [e.mag, e.depth, band(e.depth)])), gl.STATIC_DRAW)
      const times = attribute(gl, 2, 1, born, gl.DYNAMIC_DRAW)
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer())
      fresh = true
      // An idle sampler still needs a texture of its own type.
      const field = upload(gl, 0, new Float32Array(1), [1, 1, 1], gl.LINEAR)
      return { set, times, field, held: undefined as Volume | undefined, program: build(gl, dotVertex, dotFragment) }
    },
    redraw,
  )
  const inks = new Float32Array(colors.flatMap((c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16) / 255)))
  return {
    busy: () => clock() < until,
    /** Change which dots show. Returns those that were hidden before. */
    show(list: Quake[], calm: boolean, spread = 0.2) {
      if (list === shown) return []
      shown = list
      const next = new Uint8Array(events.length)
      index = new Uint32Array(list.length)
      const added: Quake[] = []
      list.forEach((e, k) => {
        const i = slot.get(e)!
        index[k] = i
        next[i] = 1
        if (!visible[i]) added.push(e)
      })
      const now = clock()
      if (added.length > 1500) spread = Math.max(spread, 1.2)
      // The catalog runs in time order, so a batch lights up as it happened.
      added.forEach((e, k) => (born[slot.get(e)!] = calm ? -99 : now + (spread * k) / added.length))
      if (added.length && !calm) until = now + spread + 3
      visible = next
      fresh = true
      return added
    },
    draw(v: Scene, ratio: number, scale: number, glass: boolean, depths: boolean, veil?: Veil) {
      const { gl, parts } = held
      if (gl.isContextLost()) return
      gl.viewport(0, 0, canvas.width, canvas.height)
      gl.clearColor(0, 0, 0, 0)
      gl.clear(gl.COLOR_BUFFER_BIT)
      gl.bindVertexArray(parts.set)
      if (fresh) {
        gl.bindBuffer(gl.ARRAY_BUFFER, parts.times)
        gl.bufferSubData(gl.ARRAY_BUFFER, 0, born)
        gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, index, gl.DYNAMIC_DRAW)
        fresh = false
      }
      if (!index.length) return
      const { id, at } = parts.program
      gl.useProgram(id)
      gl.enable(gl.BLEND)
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA)
      const turn = basis(v)
      gl.uniformMatrix3fv(at('basis'), false, turn)
      gl.uniform3f(at('pole'), ...pole(turn))
      gl.uniform2f(at('size'), canvas.width, canvas.height)
      gl.uniform2f(at('middle'), v.x * ratio, (v.height - v.y) * ratio)
      gl.uniform1f(at('r'), v.r * ratio)
      gl.uniform1f(at('scale'), scale)
      gl.uniform1f(at('ratio'), ratio)
      gl.uniform1f(at('now'), clock())
      gl.uniform1f(at('glass'), glass ? 1 : 0)
      gl.uniform1f(at('depthScale'), depths ? 1 : 0)
      if (veil && parts.held !== veil.volume) {
        parts.field = upload(gl, 0, veil.volume.haze, veil.volume.hazeSize, gl.LINEAR, parts.field)
        parts.held = veil.volume
      }
      gl.uniform1i(at('field'), 0)
      gl.uniform1f(at('veiled'), veil?.opacity ?? 0)
      gl.uniform3f(at('cut'), ...plane(veil?.cut))
      if (veil) {
        gl.uniformMatrix3fv(at('site'), false, seen(veil.axes, veil.volume.center))
        gl.uniform1f(at('level'), look(veil.shown).level[veil.shown === 'all' ? 1 : 0])
      }
      gl.uniform3fv(at('inks'), inks)
      gl.drawElements(gl.POINTS, index.length, gl.UNSIGNED_INT, 0)
    },
  }
}
