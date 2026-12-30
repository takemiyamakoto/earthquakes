import { count } from './catalog.ts'
import type { GateModel } from './gate-replay.ts'

type Score = { hits: number; log: number }
type Scores = Record<
  | 'gate'
  | 'off'
  | 'open'
  | 'patchOnly'
  | 'unweighted'
  | 'historical'
  | 'supportOff'
  | 'support'
  | 'originalFixed'
  | 'calibrated'
  | 'original',
  Score
> & { events: number }
type Example = { issue: string; lat: number; lon: number; cell: number; mag: number }
type Flip = Example & { change: 'gained' | 'lost'; rank: number; otherRank: number }
type Pair = { gained: number; lost: number; log: number[] }
type Replay = {
  scores: Scores
  verdict: { strict: boolean }
  changes: { off: number }
  comparisons: Record<'off' | 'historical' | 'supportOff' | 'originalFixed', Pair>
  switches: Record<'off' | 'originalFixed', Flip[]>
  unpinned: Scores
  kokopo: Example & { ranks: Record<'off' | 'gate', number> }
}
const delta = (v: number) => (v > 0 ? '+' : '') + v.toFixed(6)
const interval = (p: Pair) => p.log.map(delta).join(' to ')
async function read<T>(name: string): Promise<T> {
  const r = await fetch('./data/gate-' + name + '.json')
  if (!r.ok) throw Error('Missing gate data')
  return r.json()
}

export function gateResults(
  study: HTMLDetailsElement,
  inspect: (e: Example, reference: 'off' | 'earlier', training: 'gate' | 'support') => void,
  summary: HTMLButtonElement,
) {
  const body = study.querySelector('div')!
  let request: Promise<Replay> | undefined
  const scores = () => (request ??= read<Replay>('score'))
  summary.onclick = () => {
    study.open = true
    const title = study.querySelector('summary')!
    title.focus({ preventScroll: true })
    title.scrollIntoView({ block: 'start', inline: 'nearest' })
  }
  async function load() {
    if (!study.open) return
    study.ontoggle = null
    try {
      const [data, { model }] = await Promise.all([scores(), read<GateModel>('model')])
      if (!study.isConnected) return
      const { scores: s, comparisons: c, kokopo, unpinned: u } = data
      const row = (label: string, v: Score) =>
        `<tr><td>${label}</td><td>${count(v.hits)}</td><td>${v.log.toFixed(6)}</td></tr>`
      const comparison = (key: keyof typeof c) =>
        `${c[key].gained} gained · ${c[key].lost} lost. Mean log changed by ${delta(s.gate.log - s[key].log)} nats per event. The paired 95% range was ${interval(c[key])}.`
      const fraction = (k: number) => Math.round(100 * model.gate[k]) + '%'
      body.innerHTML = `<h4>2024–25 · ${count(s.events)} first events</h4>
      <p>Makoto Learn caught <b>${count(s.gate.hits)}</b> and missed <b>${s.events - s.gate.hits}</b> in the top 5% of Earth. ${data.verdict.strict ? 'It led every matched comparison on both scores.' : 'It beat the earlier models on both scores. Movement off kept every hit, so the strict test fell short.'} This replay is exploratory.</p>
      <table class="daily-board"><thead><tr><th>Forecast</th><th>Hits</th><th>Mean log</th></tr></thead><tbody>
      ${row('Gated 3D', s.gate)}
      ${row('Movement off', s.off)}
      ${row('Historical shift only', s.historical)}
      ${row('Patch weights only', s.patchOnly)}
      ${row('Cutoff rule only', s.unweighted)}
      ${row('Full shifts everywhere', s.open)}
      ${row('Earlier fixed refit', s.originalFixed)}
      ${row('Local support · off', s.supportOff)}
      ${row('Local support', s.support)}
      ${row('Adaptive 3D', s.original)}
      ${row('Calibrated 3D', s.calibrated)}
      </tbody></table>
      <p>Higher is better. Every day the map selects 3,667 of 73,336 cells. We kept the first M4.8+ event per cell per UTC month, then dropped reports at exactly 10 km. A repeat never replaces a dropped event.</p>
      <h4>What did movement add?</h4>
      <p>Movement replaced ${count(data.changes.off)} selected cell-days. All the extra hits over earlier models were already present after recalibrating reporting and activity.</p>
      <p><b>Against movement off</b> · ${comparison('off')}</p>
      <p><b>Against historical shifts alone</b> · ${comparison('historical')}</p>
      <p>We resampled whole months together 2,000 times. Both ranges include zero. The small log gain may reflect variation between months.</p>
      <div class="gate-cases gate-off"></div>
      <h4>How much did each patch move?</h4>
      <p>Makoto Learn fitted the weights on ${count(model.count)} first events from 2016–23. It compared the changes suggested by activity from M4.0 to below M4.8 and from M4.8+ events in the preceding 91 days.</p>
      <table class="daily-board"><thead><tr><th>Patch change</th><th>Agree</th><th>Other</th></tr></thead><tbody>
      ${['Offset', 'Tilt', 'Curvature'].map((name, i) => `<tr><td>${name}</td><td>${fraction(i + 9)}</td><td>${fraction(i + 6)}</td></tr>`).join('')}
      </tbody></table>
      <p>The percentages show how much of each proposed weekly change was retained. Blue shows the resulting fitted geometry. ${model.boundary === undefined ? 'Each location can further discount its effect on the odds based on recent activity, agreement with historical changes and distance from the selection cutoff.' : 'Only locations near the starting selection cutoff receive a local change in odds. The weight falls to zero one log unit from the cutoff. The whole map is then normalized.'} Fitted movement cannot establish fault motion or event times.</p>
      <h4>Why the earlier rule kept all 2,261 hits</h4>
      <p>It replaced 22,672 daily selections. Only one miss started within 100 ranks of the cutoff. South of Kokopo, Papua New Guinea, the changes to other cells would have lifted that miss from rank 3,706 to 3,659. Its own probability fell enough to push it back to 3,771.</p>
      <p>Already captured events accounted for 98.9% of the net log loss. A hit counts the same anywhere above the cutoff, even when its probability falls.</p>
      <button class="gate-before">Inspect the earlier Kokopo miss →</button>
      <button class="gate-kokopo">Kokopo with gated 3D · #${count(kokopo.ranks.off)} → #${count(kokopo.ranks.gate)}</button>
      <h4>Against the earlier fixed refit</h4>
      <p>${comparison('originalFixed')} Choose an event to inspect the two ranks.</p>
      <div class="gate-cases gate-earlier"></div>
      <p>After dropping all common default depths, gated 3D caught ${count(u.gate.hits)} of ${count(u.events)} at ${u.gate.log.toFixed(6)}. Movement off caught ${count(u.off.hits)} at ${u.off.log.toFixed(6)}.</p>
      <p><a href="./data/gate-score.json" download>All scores and rank changes ↓</a><br><a href="./data/gate-model.json" download>Fitted weights ↓</a> · <a href="./data/motion-audit.json" download>Earlier audit ↓</a></p>`
      for (const key of ['off', 'originalFixed'] as const) {
        const ref = key === 'off' ? 'off' : 'earlier'
        const examples = body.querySelector('.gate-' + ref)!
        for (const e of data.switches[key]) {
          const btn = document.createElement('button')
          btn.textContent = `${e.change === 'gained' ? 'Gain' : 'Loss'} · ${e.issue} · #${count(e.otherRank)} → #${count(e.rank)}`
          btn.onclick = () => inspect(e, ref, 'gate')
          examples.append(btn)
        }
      }
      body.querySelector<HTMLButtonElement>('.gate-before')!.onclick = () => inspect(kokopo, 'off', 'support')
      body.querySelector<HTMLButtonElement>('.gate-kokopo')!.onclick = () => inspect(kokopo, 'off', 'gate')
      if (document.activeElement === study.querySelector('summary')) study.scrollIntoView({ block: 'start' })
    } catch {
      request = undefined
      body.textContent = 'The gated replay could not load. Close and reopen to retry.'
      study.ontoggle = load
    }
  }
  study.ontoggle = load
  return () => {
    if (summary.dataset.ready) return
    summary.dataset.ready = '1'
    scores()
      .then(({ scores: s }) => {
        if (summary.isConnected)
          summary.innerHTML = `<span>2024–25 · Scores and patch changes →</span>Gated 3D · <b>${count(s.gate.hits)} / ${count(s.events)} hits</b> · ${s.gate.log.toFixed(4)} log`
      })
      .catch(() => {
        request = undefined
        delete summary.dataset.ready
      })
  }
}
