// A small WebGL renderer for depth sections: dots, translucent faces, lines.
// Positions are km east, km north and km down. The shader applies exaggeration,
// the depth window, the cutaway plane and the time filter, so controls stay fast.
import type { XYZ } from './catalog.ts'

export interface Dots {
  at: Float32Array
  color: Float32Array
  /** Diameter in CSS pixels and month index, interleaved. */
  look: Float32Array
}
export interface Mesh {
  at: Float32Array
  color: Float32Array
}
export interface Camera {
  yaw: number
  tilt: number
  zoom: number
}
export interface Limits {
  depth: [number, number]
  /** Keep points whose distance along `angle` is below `cut` km. */
  cut: number
  angle: number
  /** Hide sheets farther than this from the region's center, in km. */
  rim: number
  months: [number, number]
  /** Enlarge the three most recent months during playback. */
  flash: boolean
  stretch: number
}

const shared = `
uniform mat4 view; uniform float stretch;
uniform vec2 depth; uniform vec3 cut;
varying float gone;
vec4 place(vec3 p) {
  gone = (p.z < depth.x - .01 || p.z > depth.y + .01 || dot(p.xy, cut.xy) > cut.z) ? 1. : 0.;
  return view * vec4(p.x, p.y, -p.z * stretch, 1.);
}`
const dotVertex = `attribute vec3 at; attribute vec4 color; attribute vec2 look;
uniform vec2 months; uniform float ratio; uniform float flash; varying vec4 ink; ${shared}
void main() {
  gl_Position = place(at);
  if (look.y >= 0. && (look.y < months.x || look.y >= months.y)) gone = 1.;
  gl_PointSize = look.x * ratio * (flash > 0. && look.y >= months.y - 3. ? 1.8 : 1.); ink = color;
}`
const dotFragment = `precision mediump float; varying vec4 ink; varying float gone;
void main() {
  if (gone > .5) discard;
  float r = length(gl_PointCoord - .5) * 2.;
  if (r > 1.) discard;
  gl_FragColor = vec4(mix(ink.rgb, ink.rgb * .55, smoothstep(.72, 1., r)), ink.a);
}`
const meshVertex = `attribute vec3 at; attribute vec4 color; varying vec4 ink; varying vec2 ground; uniform float rim; ${shared}
void main() { gl_Position = place(at); ink = color; ground = at.xy / rim; }`
const meshFragment = `precision mediump float; varying vec4 ink; varying float gone; varying vec2 ground;
void main() { if (gone > .001 || dot(ground, ground) > 1.) discard; gl_FragColor = vec4(ink.rgb, ink.a); }`

function multiply(a: number[], b: number[]) {
  return Array.from({ length: 16 }, (_, i) => {
    let s = 0
    for (let k = 0; k < 4; k++) s += a[(i % 4) + 4 * k] * b[4 * (i >> 2) + k]
    return s
  })
}

/** Column-major view and projection matrix for an orbiting camera. */
export function orbit({ yaw, tilt, zoom }: Camera, radius: number, middle: number, aspect: number) {
  const [s, c, u, d] = [Math.sin(yaw), Math.cos(yaw), Math.cos(tilt), Math.sin(tilt)]
  // Rows: screen right, screen up, toward the viewer.
  const right = [c, s, 0]
  const up = [-s * d, c * d, u]
  const back = [s * u, -c * u, d]
  const eye = 5.2 * radius
  // The scene keeps its width on tall screens and its height on wide ones.
  const f = 3.6 * zoom * Math.min(1, aspect)
  const rotate = [0, 1, 2].flatMap((i) => [right[i], up[i], back[i], 0])
  const shift = [right, up, back].map((r) => r[2] * middle)
  const model = [...rotate, shift[0], shift[1], shift[2] - eye, 1]
  const [near, far] = [eye * 0.05, eye * 3]
  const project = [f / aspect, 0, 0, 0, 0, f, 0, 0, 0, 0, (far + near) / (near - far), -1, 0, 0, (2 * far * near) / (near - far), 0]
  return multiply(project, model)
}

/** Clip coordinates to CSS pixels, or undefined behind the camera. */
export function project(m: number[], [x, y, z]: XYZ, stretch: number, width: number, height: number) {
  const p = [x, y, -z * stretch, 1]
  const row = (i: number) => p.reduce((s, v, k) => s + v * m[4 * k + i], 0)
  const w = row(3)
  return w > 0 ? ([((row(0) / w + 1) / 2) * width, ((1 - row(1) / w) / 2) * height] as const) : undefined
}

type Program = { id: WebGLProgram; at: (name: string) => number; to: (name: string) => WebGLUniformLocation | null }
type Stored = { count: number; parts: { name: string; size: number; buffer: WebGLBuffer }[] }

export class Renderer {
  private gl: WebGLRenderingContext
  private dots: Program
  private mesh: Program
  private stored = new Map<string, Stored>()
  readonly canvas: HTMLCanvasElement
  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas
    const gl = canvas.getContext('webgl', { antialias: true, premultipliedAlpha: false, alpha: false })
    if (!gl) throw new Error('WebGL is unavailable')
    this.gl = gl
    this.dots = this.build(dotVertex, dotFragment)
    this.mesh = this.build(meshVertex, meshFragment)
  }
  private build(vertex: string, fragment: string): Program {
    const { gl } = this
    const id = gl.createProgram()!
    for (const [kind, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
      const shader = gl.createShader(kind)!
      gl.shaderSource(shader, source)
      gl.compileShader(shader)
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? 'shader')
      gl.attachShader(id, shader)
    }
    gl.linkProgram(id)
    if (!gl.getProgramParameter(id, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(id) ?? 'link')
    return { id, at: (n) => gl.getAttribLocation(id, n), to: (n) => gl.getUniformLocation(id, n) }
  }
  set(name: string, data?: Dots | Mesh) {
    const { gl } = this
    this.stored.get(name)?.parts.forEach((p) => gl.deleteBuffer(p.buffer))
    this.stored.delete(name)
    if (!data?.at.length) return
    const parts = (['at', 'color', 'look'] as const).flatMap((key) => {
      const values = key in data ? (data as Dots)[key] : undefined
      if (!values) return []
      const buffer = gl.createBuffer()!
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer)
      gl.bufferData(gl.ARRAY_BUFFER, values, gl.STATIC_DRAW)
      return [{ name: key, size: { at: 3, color: 4, look: 2 }[key], buffer }]
    })
    this.stored.set(name, { count: data.at.length / 3, parts })
  }
  draw(matrix: number[], limits: Limits, order: [string, 'dots' | 'faces' | 'lines'][]) {
    const { gl, canvas } = this
    const ratio = Math.min(devicePixelRatio, 2)
    const [w, h] = [Math.round(canvas.clientWidth * ratio), Math.round(canvas.clientHeight * ratio)]
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h]
    gl.viewport(0, 0, w, h)
    gl.clearColor(0.027, 0.04, 0.062, 1)
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT)
    gl.enable(gl.DEPTH_TEST)
    gl.enable(gl.BLEND)
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA)
    for (const [name, kind] of order) {
      const item = this.stored.get(name)
      if (!item) continue
      const program = kind === 'dots' ? this.dots : this.mesh
      gl.useProgram(program.id)
      gl.uniformMatrix4fv(program.to('view'), false, matrix)
      gl.uniform1f(program.to('stretch'), limits.stretch)
      gl.uniform2f(program.to('depth'), ...limits.depth)
      gl.uniform3f(program.to('cut'), Math.sin(limits.angle), Math.cos(limits.angle), limits.cut)
      if (kind === 'dots') {
        gl.uniform2f(program.to('months'), ...limits.months)
        gl.uniform1f(program.to('ratio'), ratio)
        gl.uniform1f(program.to('flash'), Number(limits.flash))
      } else gl.uniform1f(program.to('rim'), limits.rim)
      const used = item.parts.map(({ name: part, size, buffer }) => {
        const slot = program.at(part)
        gl.bindBuffer(gl.ARRAY_BUFFER, buffer)
        gl.enableVertexAttribArray(slot)
        gl.vertexAttribPointer(slot, size, gl.FLOAT, false, 0, 0)
        return slot
      })
      // Faces veil what lies behind them without hiding it.
      gl.depthMask(kind === 'dots')
      gl.drawArrays(kind === 'dots' ? gl.POINTS : kind === 'lines' ? gl.LINES : gl.TRIANGLES, 0, item.count)
      used.forEach((slot) => gl.disableVertexAttribArray(slot))
    }
    gl.depthMask(true)
  }
}
