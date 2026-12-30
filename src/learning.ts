// The daily learner calibrates a frozen Makoto forecast. All inputs are
// epicenters and magnitudes. No event in a UTC day can update its own map.
import { day } from './feed.ts'
import { limit, type LearningEvent } from './learning-data.ts'
import type { Cells } from './outlook.ts'
import type { spatialKernel } from './learning-geometry.ts'

export const firstIssue = Date.UTC(2024, 0, 1)
const start = Date.UTC(2015, 0, 1)
const halfLives = [2, 30]
const memory = 180 * day
const productivity = (m: number) => 10 ** (0.65 * (Math.min(m, 8) - 4.8))
const sigmoid = (x: number) => 1 / (1 + Math.exp(-x))
export type Arm = 'learning' | 'constant' | 'radial' | 'muted'
export const arms: Arm[] = ['learning', 'constant', 'radial', 'muted']
type Kernel = ReturnType<typeof spatialKernel>
interface Source {
  time: number
  size: number
  points: ReturnType<Kernel>
}
export interface Seeds {
  stable: Float32Array
  muted: Float32Array
}
export interface Parameters {
  // Relative strength of short and long memory, and the two 3D gates.
  beta: number[]
  squares: number[]
}
export const initial = (): Parameters => ({ beta: [0, 0, 0, 0], squares: [4, 4, 4, 4] })
export interface Shares {
  fast: number
  slow: number
  stable: number
  shape: number
}
export interface Issue {
  time: number
  shares: Shares
  probability: (cell: number) => number
  map: () => Float64Array
  update: (cells: number[]) => Parameters
}

function normalized(a: Float32Array, n: number) {
  const sum = a.reduce((x, y) => x + y, 0)
  if (a.length !== n || Math.abs(sum - 1) > 1e-5 || !a.every((x) => x > 0))
    throw Error('Invalid starting map')
  return Float64Array.from(a, (x) => x / sum)
}

function valid(e: LearningEvent) {
  return (
    typeof e.id === 'string' &&
    e.id.length > 0 &&
    Number.isSafeInteger(e.time) &&
    e.time >= start &&
    e.time < limit &&
    Number.isFinite(e.lat) &&
    Number.isFinite(e.lon) &&
    Math.abs(e.lat) <= 90 &&
    Math.abs(e.lon) <= 180 &&
    Number.isFinite(e.mag) &&
    e.mag >= 4.8
  )
}

function sorted(events: LearningEvent[]) {
  const seen = new Set<string>()
  for (const e of events) {
    if (!valid(e) || seen.has(e.id)) throw Error('Invalid or duplicate learning observation')
    seen.add(e.id)
  }
  return [...events].sort((a, b) => a.time - b.time || (a.id < b.id ? -1 : 1))
}

// A training day contributes to two decaying spatial fields. Storing
// sparse kernels lets us reconstruct any past issue from its own prefix.
export class Activity {
  private readonly stable: Float64Array
  private readonly muted: Float64Array
  private readonly scale: number[]
  private readonly kernel: Kernel
  private sources: Source[] = []
  private readonly n: number
  constructor(cells: Cells, seeds: Seeds, history: LearningEvent[], kernel: Kernel) {
    this.n = cells.n
    this.kernel = kernel
    this.stable = normalized(seeds.stable, this.n)
    this.muted = normalized(seeds.muted, this.n)
    const prior = sorted(history)
    if (!prior.length || prior.at(-1)!.time >= firstIssue) throw Error('Expected only earlier history')
    const average = (prior.reduce((sum, e) => sum + productivity(e.mag), 0) * day) / (firstIssue - start)
    // Integral of the truncated exponential. At average historical
    // activity the prior shares are 82% background, 12% fast and 6% slow.
    this.scale = halfLives.map(
      (h, i) => (i ? 0.06 : 0.12) / ((average * h * (1 - 2 ** (-memory / day / h))) / Math.LN2),
    )
    for (const e of prior) if (e.time >= firstIssue - memory) this.add(e)
  }

  add(e: LearningEvent) {
    if (!valid(e) || e.time < (this.sources.at(-1)?.time ?? 0)) throw Error('Invalid activity sequence')
    this.sources.push({ time: e.time, size: productivity(e.mag), points: this.kernel(e.lat, e.lon, e.mag) })
  }

  fields(time: number, scratch?: Float64Array[]) {
    if (time < firstIssue || time > limit || time % day !== 0) throw Error('Invalid daily issue')
    const n = this.n
    const [a, b, c, d] = scratch
      ? scratch.map((x) => x.fill(0))
      : Array.from({ length: 4 }, () => new Float64Array(n))
    let fast = 0,
      slow = 0
    for (let k = this.sources.length - 1; k >= 0; k--) {
      const e = this.sources[k],
        age = time - e.time
      if (age <= 0) continue
      if (age > memory) break
      const f = this.scale[0] * e.size * 2 ** (-age / day / halfLives[0])
      const s = this.scale[1] * e.size * 2 ** (-age / day / halfLives[1])
      fast += f
      slow += s
      for (const p of e.points) {
        const i = p.cell
        a[i] += f * p.radial
        b[i] += f * p.geometry
        c[i] += s * p.radial
        d[i] += s * p.geometry
      }
    }
    const { stable, muted } = this
    return (arm: Arm, state: Parameters): Issue => {
      const { beta, squares } = arm === 'constant' ? initial() : state
      const u = Math.exp(beta[0]),
        v = Math.exp(beta[1])
      const g = arm === 'muted' ? 0 : sigmoid(beta[2])
      const h = arm === 'muted' || arm === 'radial' ? 0 : sigmoid(beta[3])
      const z = 0.82 + fast * u + slow * v
      const shares = { fast: (fast * u) / z, slow: (slow * v) / z, stable: g, shape: h }
      const probability = (i: number) =>
        (0.82 * (g * stable[i] + (1 - g) * muted[i]) +
          u * (a[i] + h * (b[i] - a[i])) +
          v * (c[i] + h * (d[i] - c[i]))) /
        z
      return {
        time,
        shares,
        probability,
        map() {
          const values = new Float64Array(n)
          for (let i = 0; i < n; i++) values[i] = probability(i)
          return values
        },
        update(ids) {
          if (arm === 'constant') return initial()
          if (!ids.length) return state
          // Exact derivatives of log normalized probability, evaluated
          // before changing any coefficient or adding any of today's shocks.
          const gradient = [0, 0, 0, 0]
          for (const i of ids) {
            const mass = z * probability(i)
            gradient[0] += (u * (a[i] + h * (b[i] - a[i]))) / mass - shares.fast
            gradient[1] += (v * (c[i] + h * (d[i] - c[i]))) / mass - shares.slow
            gradient[2] += (0.82 * g * (1 - g) * (stable[i] - muted[i])) / mass
            gradient[3] += (h * (1 - h) * (u * (b[i] - a[i]) + v * (d[i] - c[i]))) / mass
          }
          const next = initial()
          for (let j = 0; j < 4; j++) {
            const score = gradient[j] * Math.min(1, 12 / ids.length)
            next.squares[j] = squares[j] + score * score
            const move = (0.25 * score) / Math.sqrt(next.squares[j])
            next.beta[j] = Math.max(-3, Math.min(3, beta[j] * (1 - 1 / 365) + move))
          }
          return next
        },
      }
    }
  }
}

export interface Frame {
  time: number
  events: LearningEvent[]
  cells: number[]
  issue: Record<Arm, Issue>
}
type States = Record<Arm, Parameters>
function byArm<T>(f: (arm: Arm) => T): Record<Arm, T> {
  return { learning: f('learning'), constant: f('constant'), radial: f('radial'), muted: f('muted') }
}

// Rebuilding on a catalog correction replaces the entire affected suffix.
// Identical data, including a refresh, produce exactly the same state.
export function replay(
  cells: Cells,
  seeds: Seeds,
  kernel: Kernel,
  history: LearningEvent[],
  observations: LearningEvent[],
  end: number,
  score?: (frame: Frame) => void,
) {
  if (!Number.isSafeInteger(end) || end % day !== 0 || end < firstIssue || end > limit)
    throw Error('Invalid learning horizon')
  const events = sorted(observations)
  const priorIds = new Set(history.map((e) => e.id))
  if (events.some((e) => priorIds.has(e.id))) throw Error('Duplicate learning observation across periods')
  if (events.length && (events[0].time < firstIssue || events.at(-1)!.time >= end))
    throw Error('Outside completed days')
  const activity = new Activity(cells, seeds, history, kernel)
  const states = new Map<number, States>(),
    batches = new Map<number, LearningEvent[]>()
  let state = byArm(initial),
    j = 0
  // Only reuse buffers during internal fitting. Exported maps and the
  // public score callback must stay valid after the next update.
  const scratch = score ? undefined : Array.from({ length: 4 }, () => new Float64Array(cells.n))
  const frame = (time: number, buffers?: Float64Array[]): Frame => {
    const before = states.get(time)
    if (!before) throw Error('Unknown issue')
    const fields = activity.fields(time, buffers)
    const batch = batches.get(time) ?? []
    return {
      time,
      events: batch,
      cells: batch.map((e) => cells.index(e.lat, e.lon)),
      issue: byArm((arm) => fields(arm, before[arm])),
    }
  }
  for (let time = firstIssue; time < end; time += day) {
    states.set(time, state)
    const start = j
    while (j < events.length && events[j].time < time + day) j++
    if (j === start) continue
    const batch = events.slice(start, j)
    batches.set(time, batch)
    const f = frame(time, scratch)
    score?.(f)
    state = byArm((a) => f.issue[a].update(f.cells))
    for (const e of batch) activity.add(e)
  }
  states.set(end, state)
  return { frame: (time: number) => frame(time), states, end, events }
}

// Exact top area with ascending cell index for ties. Select the kth score
// in a scratch array instead of sorting a full globe for each day.
export function mask(p: Float64Array) {
  const k = Math.ceil(0.05 * p.length)
  const a = p.slice()
  let lo = 0,
    hi = p.length - 1
  while (lo < hi) {
    const pivot = a[(lo + hi) >>> 1]
    let i = lo,
      j = hi
    while (i <= j) {
      while (a[i] > pivot) i++
      while (a[j] < pivot) j--
      if (i <= j) {
        const t = a[i]
        a[i++] = a[j]
        a[j--] = t
      }
    }
    if (k - 1 <= j) hi = j
    else if (k - 1 >= i) lo = i
    else break
  }
  const cut = a[k - 1],
    selected = new Uint8Array(a.length)
  let left = k
  for (let i = 0; i < a.length; i++)
    if (p[i] > cut) {
      selected[i] = 1
      left--
    }
  for (let i = 0; left > 0 && i < a.length; i++)
    if (p[i] === cut) {
      selected[i] = 1
      left--
    }
  if (left) throw Error('Incomplete daily probability map')
  return selected
}
