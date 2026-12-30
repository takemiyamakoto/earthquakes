import { count } from './catalog.ts'

const names = {
  clean: 'First · moving 3D',
  off: 'Movement off',
  refitted: 'Refit · fixed 3D',
  staticUpdate: 'Historical shift only',
  reportingOnly: 'Reporting adjustment',
  joint: 'Joint training',
  jointOff: 'Joint · fixed',
  two: 'Two stages',
  twoOff: 'Two stages · fixed',
  largeOnly: 'M4.8+ inputs',
  response: 'Learned response',
  frozen: 'Step disabled',
  plain: 'Shape held fixed',
  isotropic: 'Activity only',
  combinedDaily: 'Combined daily',
  constant: 'Fixed weights',
  learning: 'Daily learning',
  flex: 'Evolving 3D',
  local: 'Patch rates only',
  radial: 'Radial spread',
  muted: 'No added 3D',
  starting: 'Combined',
  history: 'History',
  incremental: 'Incremental depth',
  depthOnly: 'Depth statistics',
  stable: 'Stable 3D',
  stableMuted: 'Stable · muted',
}
type Key = keyof typeof names
type Score = { hits: number; log: number }
type Scores = Record<Key, Score> & { events: number }
type Example = {
  issue: string
  lat: number
  lon: number
  mag: number
  cell: number
  rank: number
  otherRank: number
  change: 'gained' | 'lost'
}
interface Replay {
  scores: Scores
  comparisons: { off: { gained: number; lost: number; log: number[] } }
  staticEligible: Record<string, Score>
  unpinned: Scores
  flips: Example[]
}
const delta = (v: number) => (v > 0 ? '+' : '') + v.toFixed(6)
export function cleanResults(
  study: HTMLDetailsElement,
  inspect: (e: Example, reference: 'refit' | 'off', training: 'clean' | 'calibrated') => void,
) {
  study.ontoggle = async () => {
    if (!study.open) return
    study.ontoggle = null
    const body = study.querySelector('div')!
    try {
      const res = await fetch('./data/clean-score.json')
      if (!res.ok) throw Error('Missing scores')
      const {
        scores: s,
        comparisons: { off },
        staticEligible,
        unpinned,
        flips,
      }: Replay = await res.json()
      if (!study.isConnected) return
      const follow: { scores: Scores; switches: { off: Example[]; refitted: Example[] } } = await fetch(
        './data/calibrated-score.json',
      ).then((file) => file.json())
      const keys = Object.keys(names) as Key[]
      const rows = keys.map(
        (k) => `<tr><td>${names[k]}</td><td>${count(s[k].hits)}</td><td>${s[k].log.toFixed(6)}</td></tr>`,
      )
      const extra = follow.scores
      for (const [k, title] of [
        ['clean', 'Calibrated'],
        ['off', 'Calibrated · off'],
        ['refitted', 'Calibrated · refit'],
        ['staticUpdate', 'Calibrated · historical'],
      ] as const)
        rows.push(
          `<tr><td>${title}</td><td>${count(extra[k].hits)}</td><td>${extra[k].log.toFixed(6)}</td></tr>`,
        )
      const fixed = Object.values(staticEligible)
      const all = [...fixed, ...keys.filter((k) => k !== 'clean').map((k) => s[k])]
      const best = (field: keyof Score) => Math.max(...all.map((v) => v[field]))
      const strict = s.clean.hits > best('hits') && s.clean.log > best('log')
      body.innerHTML = `<h4>2024–25 · ${count(s.events)} first events</h4>
        <p>Makoto Learn caught ${count(s.clean.hits)} and missed ${count(s.events - s.clean.hits)} in the top 5% of Earth. ${strict ? 'It led on both scores.' : 'It fell short of beating every control on both scores.'} The fixed refit caught ${count(s.refitted.hits)}. It led on hits. The calibrated follow-up led on mean log score.</p>
        <p>Switching on movement added ${off.gained} hit with ${off.lost} losses. Mean log changed by ${delta(s.clean.log - s.off.log)} nats/event. Resampling months gave a 95% range of ${off.log.map(delta).join(' to ')}.</p>
        <div class="clean-examples"></div>
        <p>We keep the first M4.8+ event in each cell per UTC month, then exclude reports at exactly 10 km. Every model excludes previously occupied cells before ranking. Higher scores are better.</p>
        <table class="daily-board"><thead><tr><th>Model</th><th>Hits</th><th>Mean log</th></tr></thead><tbody>${rows.join('')}</tbody></table>
        <p>Movement off uses identical fitted weights. Refit trains again with fixed geometry. Historical shift only omits the rolling shape update. Reporting adjustment adds no new 3D features. The download includes ${fixed.length} archived map comparisons.</p>
        <p>Excluding all common default depths left ${count(unpinned.events)} events. Moving 3D caught ${count(unpinned.clean.hits)} and scored ${unpinned.clean.log.toFixed(6)}. Movement off caught ${count(unpinned.off.hits)} and scored ${unpinned.off.log.toFixed(6)}.</p>
        <h4>Calibration follow-up</h4>
        <p>After the initial replay, we tested interactions between reporting, activity and depth on earlier years. That fit improved mean log to ${extra.clean.log.toFixed(6)} but caught ${count(extra.clean.hits)} events. The 2024–25 comparison remains exploratory.</p>
        <div class="follow-examples"></div>
        <h4>Why the previous model tied</h4>
        <p>On the original maps the previous joint update lost probability to cells already active that month. Reports at exactly 10 km accounted for 98.9% of its first-event log loss and all four net hits gained. Elsewhere two gains offset two losses.</p>
        <p>Trained on 2004–23. This exploratory test measures catalog locations and reporting patterns. A fitted shift cannot establish fault motion or forecast event times.</p>
        <a href="./data/clean-score.json" download>Scores ↓</a> · <a href="./data/calibrated-score.json" download>Follow-up ↓</a> · <a href="./data/clean-audit.json" download>Earlier audit ↓</a> · <a href="./data/clean-model.json" download>Model ↓</a>`
      const switches: { refitted: Example[] } = await fetch('./data/clean-switches.json').then((r) =>
        r.json(),
      )
      for (const training of ['clean', 'calibrated'] as const) {
        const list = body.querySelector(training === 'clean' ? '.clean-examples' : '.follow-examples')!
        for (const [reference, examples] of [
          ['off', training === 'clean' ? flips : follow.switches.off],
          ['refit', training === 'clean' ? switches.refitted : follow.switches.refitted],
        ] as const)
          for (const e of examples) {
            const btn = document.createElement('button')
            btn.textContent =
              (reference === 'off' ? 'Movement off · ' : 'Refit · ') +
              `${e.change === 'gained' ? 'Gain' : 'Loss'} · ${e.issue} · #${count(e.otherRank)} → #${count(e.rank)}`
            btn.onclick = () => inspect(e, reference, training)
            list.append(btn)
          }
      }
    } catch {
      body.textContent = 'First-event replay unavailable.'
      study.ontoggle = null
    }
  }
}
