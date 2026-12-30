// Draw the learned density itself on the GPU. A ray runs through the sampled
// volume for every pixel, so nested shells, depth lines and a cut face all
// come from the same numbers. rock.ts draws one shell without WebGL 2.
import { R, dot, type XYZ } from './catalog.ts'
import type { Scene } from './earth.ts'
import { onEarth, pole, shape } from './ellipsoid.ts'
import { innerRim, radius, rim, type Axes } from './subsurface.ts'
import { floor, levels, site, type Cut, type Voxels } from './voxels.ts'

type GL = WebGL2RenderingContext
export type Volume = Voxels & { center: XYZ }
/** One shell by its index in `levels`, or all three nested. */
export type Shown = 'all' | 0 | 1 | 2

/** Shared by the shells and the earthquake dots. Points are in Earth radii
 * along the screen's right, up and eye directions. */
export const fieldShader = `
uniform highp sampler3D field;
uniform mat3 site; // East, north and up at the sampled center.
uniform vec3 cut;  // Direction toward the reader and distance along it.
uniform vec3 pole; // The axis that Earth turns about.
const float R = ${R}.;
const float REACH = ${radius}.;
${shape}
vec3 local(vec3 q) {
  vec4 g = ground(q, pole);
  vec3 d = g.xyz * site;
  float h = length(d.xy);
  return vec3(d.xy * (h > 1e-6 ? atan(h, d.z) / h : 1.), g.w) * R;
}
bool gone(vec3 k) { return dot(k.xy, cut.xy) > cut.z; }
`
const vertex = `#version 300 es
layout(location=0) in vec2 corner;
void main() { gl_Position = vec4(corner, 0., 1.); }`
const fragment = `#version 300 es
precision highp float;
precision highp sampler3D;
uniform sampler3D blocks;
uniform vec2 middle; // Center of the globe, in pixels from the bottom left.
uniform float r;     // Pixels per Earth radius.
uniform float fine;  // Pixels drawn per pixel of the page.
uniform vec3 level, cover;
out vec4 ink;
${fieldShader}
const float FLOOR = ${floor.toFixed(1)};
const vec3 LIGHT = normalize(vec3(-.46, .74, .5));
vec4 sum = vec4(0.);
vec3 ball; // The middle of the sampled column, at 350 km.
void under(vec3 color, float a) { sum += (1. - sum.a) * vec4(color * a, a); }

/** Linear filtering plus the correction explained at blend in voxels.ts. */
float raw(vec3 k) {
  vec3 n = vec3(textureSize(field, 0));
  vec3 at = clamp(vec3(k.xy / (2. * REACH) + .5, k.z / 700.), 0., 1.) * (n - 1.);
  vec4 s = textureLod(field, (at + .5) / n, 0.);
  vec3 u = fract(at);
  return s.x - .5 * dot(u * (1. - u), s.yzw);
}
float value(vec3 k) { return k.z < 0. || k.z > 700. ? FLOOR : raw(k); }
vec3 slope(vec3 q) {
  // Differences along the screen axes give a normal in the same frame.
  const float h = 7. / R;
  #define D(o) (raw(local(q + o)) - raw(local(q - o)))
  return vec3(D(vec3(h, 0., 0.)), D(vec3(0., h, 0.)), D(vec3(0., 0., h))) / 14.;
}
/** Change of a quantity per pixel along a surface with normal n. */
float perPixel(vec3 g, vec3 n) {
  float z = max(abs(n.z), .06) * (n.z < 0. ? -1. : 1.);
  return length(g.xy - g.z * n.xy / z) * R / r;
}
/** Lines at every multiple of a spacing, with their width on the page. */
float line(float v, float every, float width, float change) {
  float off = abs(v - every * floor(v / every + .5)) / max(change, 1e-5) / fine;
  // Nearly level ground would smear one line over a wide patch, and a
  // surface seen edge on would pack them solid. Leave them out of both.
  float room = every / max(change * fine, 1e-5);
  return (1. - smoothstep(width * .5, width * .5 + .8, off)) * smoothstep(4., 12., room) * smoothstep(.1, .3, change * r / R);
}
vec3 byDepth(float z) {
  float d = clamp(z / 700., 0., 1.);
  vec3 a = vec3(.36, .97, .95), b = vec3(.16, .62, 1.), c = vec3(.33, .36, 1.);
  return d < .45 ? mix(a, b, d / .45) : mix(b, c, (d - .45) / .55);
}
vec3 byDensity(float v) {
  float d = clamp(v / 3., 0., 1.);
  vec3 a = vec3(.03, .15, .34), b = vec3(.07, .44, .78), c = vec3(.38, .90, 1.), e = vec3(1., .98, .86);
  return d < .333 ? mix(a, b, d * 3.) : d < .667 ? mix(b, c, d * 3. - 1.) : mix(c, e, d * 3. - 2.);
}
float edge(vec3 q) {
  return clamp((dot(ground(q, pole).xyz, site[2]) - ${rim.toFixed(9)}) / ${(innerRim - rim).toFixed(9)}, 0., 1.);
}
void shell(vec3 q, float L, float opacity, float core) {
  vec3 k = local(q);
  vec3 up = ground(q, pole).xyz;
  vec3 n = -normalize(slope(q) + 1e-9);
  bool inside = n.z < 0.;
  if (inside) n = -n;
  // Nearby density overhead closes in on hollows. A short walk toward the
  // light finds what stands in its way.
  float near = 0., shade = 0.;
  for (int i = 1; i <= 3; i++) near += smoothstep(L - 1.1, L + .2, value(local(q + n * float(i) * 16. / R)));
  for (int i = 1; i <= 7; i++) {
    vec3 s = local(q + (n * 9. + LIGHT * float(i) * 24.) / R);
    if (!gone(s)) shade += smoothstep(L - .15, L + .5, value(s));
  }
  float lit = max(0., dot(n, LIGHT)) * exp(-.5 * shade);
  float open = 1. - .2 * near;
  vec3 color = byDepth(k.z);
  color = mix(color, vec3(.93, 1., 1.), .55 * core) * (1. + .22 * core);
  // Some light comes from the reader, or overhanging slabs would go black.
  color *= (.17 + .36 * n.z + .09 * n.y + .55 * lit) * open;
  color += vec3(.75, .93, 1.) * pow(max(0., dot(n, normalize(LIGHT + vec3(0., 0., 1.)))), 38.) * .2 * exp(-shade);
  color += vec3(.22, .62, 1.) * pow(1. - n.z, 3.) * .3 * open;
  // Depth lines every 100 km, stronger every 200.
  float change = perPixel(-up, n);
  float mark = max(.5 * line(k.z, 100., .8, change), .8 * line(k.z, 200., 1.3, change));
  color = mix(color, vec3(.86, .98, 1.), mark * (.35 + .5 * open));
  // Orthographic views have no perspective, so let distance dim the back.
  float back = smoothstep(-300., 900., (ball.z - q.z) * R);
  color *= 1. - .45 * back;
  // A thin film looks denser edge on, which draws its outline.
  float a = 1. - pow(1. - opacity, 1. / max(n.z, .14));
  a = max(a, mark * min(1., opacity * 2.6));
  if (inside) a *= .55;
  under(color, min(a, 1.) * edge(q));
}
/** Shapes that reach sea level are sliced there. Shade that top by density,
 * thinner where the fit is sparse, so the slab below still shows through. */
void lid(vec3 q, float v) {
  if (v < level.x) return;
  vec3 up = ground(q, pole).xyz;
  float d = clamp(v / 3., 0., 1.);
  vec3 color = mix(byDepth(0.) * mix(.2, .74, d), vec3(.78, .98, 1.), .6 * smoothstep(.6, 1., d));
  float ring = 0., change = perPixel(slope(q), up);
  for (int i = 0; i < 3; i++) ring = max(ring, 1. - smoothstep(.3, 1., abs(v - float(i)) / max(change, 1e-5) / fine));
  color = mix(color, vec3(.86, 1., 1.), ring * .55);
  float a = level.x < level.z && level.z < 9. ? mix(.1, .85, smoothstep(.3, 2.3, v)) : .8;
  under(color, max(a, .5 * ring) * edge(q));
}
/** The face of the cut, colored by density, like a slide of tissue. */
void face(vec3 q, float v) {
  vec3 k = local(q), up = ground(q, pole).xyz;
  vec3 n = normalize(site * vec3(cut.xy, 0.));
  float pixel = perPixel(-up, n);
  float depth = max(.35 * line(k.z, 100., .7, pixel), .55 * line(k.z, 200., 1., pixel));
  float full = step(level.x, v);
  vec3 color = mix(vec3(.05, .12, .2), byDensity(v), full);
  color = mix(color, vec3(.8, .93, 1.), depth * (full > 0. ? .5 : .55));
  float ring = 0.;
  float change = perPixel(slope(q), n);
  for (int i = 0; i < 3; i++) ring = max(ring, 1. - smoothstep(.4, 1.1, abs(v - float(i)) / max(change, 1e-5) / fine));
  if (v > -.5) color = mix(color, vec3(.96, 1., 1.), ring * .8);
  under(color, max(mix(.34, .97, full), .7 * ring * step(-.5, v)) * edge(q));
}
void main() {
  vec2 s = (gl_FragCoord.xy - middle) / r;
  vec2 top = leave(s, pole, A, B);
  ink = vec4(0.);
  if (top.y <= 0.) return;
  // Enter at sea level and leave at 700 km, inside a ball around the grid.
  // The deep limit has a little to spare, since it is not quite an ellipsoid.
  const float DEEP = 701. / R;
  vec2 base = leave(s, pole, A - DEEP, B - DEEP);
  ball = surface(site[2], pole) - site[2] * 350. / R;
  float half2 = 1.17e6 / (R * R) - dot(s - ball.xy, s - ball.xy);
  if (half2 <= 0.) return;
  float start = min(top.x, ball.z + sqrt(half2));
  float end = max(max(base.y > 0. ? base.x : 0., 0.), ball.z - sqrt(half2));
  if (start <= end) return;
  const float STEP = 6. / R;
  float t = start, last = start, was = FLOOR;
  bool open = true; // Nothing has been crossed yet, or it was cut away.
  for (int i = 0; i < 420 && t >= end && sum.a < .985; i++) {
    vec3 q = vec3(s, t), k = local(q);
    bool off = gone(k);
    float v = off || length(k.xy) > REACH ? FLOOR : value(k);
    if (!off && open) {
      if (i > 0 && start - t > STEP * .5) {
        // Settle on the plane between the last two steps.
        float lo = t, hi = last;
        for (int j = 0; j < 7; j++) {
          float m = .5 * (lo + hi);
          if (gone(local(vec3(s, m)))) hi = m; else lo = m;
        }
        vec3 p = vec3(s, lo), kp = local(p);
        if (kp.z >= 0. && kp.z <= 700. && length(kp.xy) < REACH) face(p, raw(kp));
      } else if (start == top.x) {
        v = raw(k);
        lid(q, v);
      }
      was = v;
      open = false;
    } else if (!off) {
      bool rising = v > was;
      for (int j = 0; j < 3; j++) {
        int m = rising ? j : 2 - j;
        float L = level[m];
        if ((was < L) == (v < L)) continue;
        float lo = last, hi = t, a = was, b = v, c = t;
        for (int n = 0; n < 3; n++) {
          c = mix(lo, hi, clamp((L - a) / (b - a), .02, .98));
          float x = value(local(vec3(s, c)));
          if ((x < L) == (a < L)) { lo = c; a = x; } else { hi = c; b = x; }
        }
        shell(vec3(s, c), L, cover[m], m == 2 ? 1. : 0.);
      }
      was = v;
    } else {
      open = true;
      was = FLOOR;
    }
    last = t;
    vec3 at = vec3(k.xy / (2. * REACH) + .5, k.z / 700.);
    bool empty = !off && texture(blocks, at).r < level.x;
    t -= empty ? 4. * STEP : STEP;
  }
  // Dim the map behind the sampled column, as if looking into the ground.
  // Judge each ray where it passes closest to the column's axis.
  vec3 axis = site[2];
  float close = clamp(dot(s, axis.xy) * axis.z / max(1. - axis.z * axis.z, 1e-6), end, start);
  under(vec3(.012, .032, .062), .58 * edge(vec3(s, close)));
  ink = sum;
}`

/** Upload to a texture unit. WebGL 2 can filter half floats everywhere. */
export function upload(gl: GL, unit: number, data: Float32Array, [x, y, z]: [number, number, number], filter: number, old?: WebGLTexture) {
  if (old) gl.deleteTexture(old)
  const texture = gl.createTexture()!
  gl.activeTexture(gl.TEXTURE0 + unit)
  gl.bindTexture(gl.TEXTURE_3D, texture)
  for (const side of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T, gl.TEXTURE_WRAP_R]) gl.texParameteri(gl.TEXTURE_3D, side, gl.CLAMP_TO_EDGE)
  gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MIN_FILTER, filter)
  gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MAG_FILTER, filter)
  gl.pixelStorei(gl.UNPACK_ALIGNMENT, 4)
  if (data.length === 4 * x * y * z) gl.texImage3D(gl.TEXTURE_3D, 0, gl.RGBA16F, x, y, z, 0, gl.RGBA, gl.FLOAT, data)
  else gl.texImage3D(gl.TEXTURE_3D, 0, gl.R16F, x, y, z, 0, gl.RED, gl.FLOAT, data)
  return texture
}
/** The site's axes as seen on screen, one column each. */
export const seen = (axes: Axes, center: XYZ) => new Float32Array(site(center).flatMap((a) => axes.map((b) => dot(a, b))))
export const uncut: [number, number, number] = [0, 0, 1e6]
export const plane = (cut?: Cut): [number, number, number] => (cut ? [...cut.toward, cut.at] : uncut)

/** Opacity of each shell. Alone, a shell is nearly solid. */
export function look(shown: Shown): { level: number[]; cover: number[] } {
  const logs = levels.map(Math.log10)
  return shown === 'all'
    ? { level: logs, cover: [0.07, 0.5, 0.95] }
    : { level: [logs[shown], 99, 99], cover: [0.93, 0, 0] }
}

export function shells() {
  const canvas = document.createElement('canvas')
  const gl = canvas.getContext('webgl2', { alpha: true, antialias: false, premultipliedAlpha: true, preserveDrawingBuffer: true }) as GL | null
  if (!gl) throw new Error('WebGL 2 is unavailable')
  let program: WebGLProgram
  const places = new Map<string, WebGLUniformLocation | null>()
  const at = (name: string) => {
    if (!places.has(name)) places.set(name, gl.getUniformLocation(program, name))
    return places.get(name)!
  }
  function make(gl: GL) {
    program = gl.createProgram()!
    places.clear()
    for (const [kind, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
      const shader = gl.createShader(kind)!
      gl.shaderSource(shader, source)
      gl.compileShader(shader)
      if (!gl.isContextLost() && !gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? 'shader')
      gl.attachShader(program, shader)
    }
    gl.linkProgram(program)
    if (!gl.isContextLost() && !gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? 'link')
    gl.useProgram(program)
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer())
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
    gl.enableVertexAttribArray(0)
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0)
    held = undefined
    key = ''
  }
  let held: Volume | undefined
  let textures: WebGLTexture[] = []
  let key = ''
  make(gl)
  canvas.addEventListener('webglcontextlost', (e) => e.preventDefault())
  canvas.addEventListener('webglcontextrestored', () => {
    textures = []
    make(gl)
  })
  // Draw coarser while the globe turns if this device can't keep up.
  let pace = 1,
    before = 0
  function measure(moving: boolean) {
    const now = performance.now()
    const wait = now - before
    before = now
    if (!moving || wait > 250) return
    pace = Math.min(1, Math.max(0.4, pace * (wait > 36 ? 0.9 : wait < 21 ? 1.03 : 1)))
  }
  return {
    draw(ctx: CanvasRenderingContext2D, v: Scene, axes: Axes, volume: Volume, shown: Shown, cut: Cut | undefined, moving: boolean, opacity: number) {
      const { level, cover } = look(shown)
      if (gl.isContextLost() || volume.peak <= level[0]) return
      measure(moving)
      const ratio = moving ? pace : pace < 0.7 ? 1.25 : 2
      // Cover the sampled column only. It sags with the globe's curvature.
      const pad = (1.01 * v.r * radius) / R
      const site = onEarth(volume.center)
      const [cx, cy] = [v.r * dot(site, axes[0]), v.r * dot(site, axes[1])]
      const x0 = Math.max(0, Math.floor(v.x + cx - pad - (Math.max(0, cx) * 700) / R))
      const y0 = Math.max(0, Math.floor(v.y - cy - pad + (Math.min(0, cy) * 700) / R))
      const w = Math.ceil(Math.min(v.width - x0, 2 * pad + (Math.abs(cx) * 700) / R + 1))
      const h = Math.ceil(Math.min(v.height - y0, 2 * pad + (Math.abs(cy) * 700) / R + 1))
      if (w <= 0 || h <= 0) return
      const next = [v.x, v.y, v.r, x0, y0, w, h, ratio, shown, cut?.at, axes.flat()].join()
      if (held !== volume) {
        textures = [
          upload(gl, 0, volume.field, volume.size, gl.LINEAR, textures[0]),
          upload(gl, 1, volume.blocks, volume.blockSize, gl.NEAREST, textures[1]),
        ]
        held = volume
        key = ''
      }
      if (key !== next) {
        key = next
        const [W, H] = [Math.ceil(w * ratio), Math.ceil(h * ratio)]
        if (canvas.width !== W || canvas.height !== H) [canvas.width, canvas.height] = [W, H]
        gl.viewport(0, 0, W, H)
        gl.uniform1i(at('field'), 0)
        gl.uniform1i(at('blocks'), 1)
        gl.uniformMatrix3fv(at('site'), false, seen(axes, volume.center))
        gl.uniform3f(at('cut'), ...plane(cut))
        gl.uniform3f(at('pole'), ...pole(axes))
        gl.uniform2f(at('middle'), (v.x - x0) * ratio, H - (v.y - y0) * ratio)
        gl.uniform1f(at('r'), v.r * ratio)
        gl.uniform1f(at('fine'), ratio)
        gl.uniform3fv(at('level'), level)
        gl.uniform3fv(at('cover'), cover)
        gl.drawArrays(gl.TRIANGLES, 0, 3)
      }
      ctx.save()
      ctx.globalAlpha = opacity
      ctx.imageSmoothingQuality = 'high'
      ctx.drawImage(canvas, x0, y0, canvas.width / ratio, canvas.height / ratio)
      ctx.restore()
    },
  }
}
