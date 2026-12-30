import { count } from './catalog.ts'

const labels = {
  novel: 'Two stages',
  still: 'Two stages · fixed',
  coupled: 'Joint training',
  jointOff: 'Joint · fixed',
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
type Arm = keyof typeof labels
type Score = { hits: number; log: number }
type Sample = {
  scores: Record<Arm, Score> & { events: number }
  comparisons: Record<
    'still' | 'response',
    { gained: number; lost: number; log: number[]; hitRate: number[] }
  >
}
type Flip = {
  first: boolean
  change: 'gained' | 'lost'
  issue: string
  cell: number
  lat: number
  lon: number
  rank: number
  otherRank: number
}
interface Archive {
  all: Sample
  first: Sample
  eligible: Sample
  flips: Flip[]
}

const difference = (x: number) => (x > 0 ? '+' : '') + x.toFixed(6)
function table(sample: Sample, paired: Sample) {
  const s = { ...sample.scores, jointOff: paired.scores.still }
  const rows = (Object.keys(labels) as Arm[]).map(
    (k) => `<tr><td>${labels[k]}</td><td>${count(s[k].hits)}</td><td>${s[k].log.toFixed(6)}</td></tr>`,
  )
  function explain(label: string, item: Sample) {
    const c = item.comparisons.still
    const change = item.scores.novel.log - item.scores.still.log
    return `<p>${label} gained ${c.gained} hits and lost ${c.lost} when shape changes were enabled. Mean log changed by ${difference(change)} nats/event. The 95% range from resampling months was ${c.log.map(difference).join(' to ')}.</p>`
  }
  return `<table class="daily-board"><thead><tr><th>${count(s.events)} events</th><th>Hits</th><th>Mean log</th></tr></thead>
    <tbody>${rows.join('')}</tbody></table>
    ${explain('Two stages', sample)}${explain('Joint training', paired)}`
}
export function novelResults(
  block: HTMLDetailsElement,
  inspect: (e: Flip, training: 'joint' | 'separate') => void,
) {
  block.ontoggle = async () => {
    if (!block.open) return
    block.ontoggle = null
    const panel = block.querySelector('div')!
    try {
      const res = await fetch('./data/novel-score.json')
      if (!res.ok) throw Error('Missing replay')
      const data: Archive = await res.json()
      const paired: Archive = await fetch('./data/novel-paired.json').then((file) => file.json())
      if (!block.isConnected) return
      const { first, all, eligible } = data

      panel.innerHTML = `<p>In the exploratory 2024–25 replay, joint training caught the most first events. Moving its patches gained four net hits but slightly lowered its mean log score. No model led on both measures across both samples.</p>
        <p>Each forecast selects 5% of Earth. Higher scores are better. “Fixed” turns off movement after training. Earlier forecasts used fewer inputs.</p>
        <h4>First in each cell per month</h4>
        ${table(first, paired.first)}
        <p>Inspect a first event that crossed the cutoff when we enabled the shape update.</p>
        <div class="novel-examples"></div>
        <h4>All earthquakes</h4>
        ${table(all, paired.all)}
        <p>Joint training learns shape and activity together. The M4.8+ row removes smaller inputs from the two-stage rule.</p>
        <p>Makoto Learn trained on 2004–23. The blue volume is a fitted hypothesis. This test cannot establish fault motion or predict event times.</p>
        <h4>First events with reranking</h4>
        <p>For this separate test we excluded cells occupied on earlier days this month. We redistributed the probability and ranked the remaining cells for every model. Joint training led on both measures. The difference from holding its field fixed was small.</p>
        ${table(eligible, paired.eligible)}
        <a href="./data/novel-score.json" download>Scores ↓</a> · <a href="./data/novel-paired.json" download>Joint ↓</a> · <a href="./data/novel-model.json" download>Model ↓</a>`
      const list = panel.querySelector('.novel-examples')!
      for (const [training, rows] of [
        ['separate', data.flips],
        ['joint', paired.flips],
      ] as const)
        for (const kind of ['gained', 'lost']) {
          const sample = rows.filter((s) => s.first && s.change === kind)
          const example = sample.sort(
            (a, b) => Math.abs(b.rank - b.otherRank) - Math.abs(a.rank - a.otherRank),
          )[0]
          if (!example) continue
          const button = document.createElement('button')
          button.textContent =
            (training === 'joint' ? 'Joint' : 'Two stages') +
            (kind === 'gained' ? ' gain' : ' loss') +
            ' · ' +
            example.issue +
            ' →'
          button.onclick = () => inspect(example, training)
          list.append(button)
        }
      if (!list.childElementCount) list.previousElementSibling?.remove()
    } catch {
      panel.textContent = 'Adaptive field scores unavailable.'
    }
  }
}
