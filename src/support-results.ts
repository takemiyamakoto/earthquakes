import { count } from './catalog.ts'

type Score = { hits: number; log: number }
type Scores = {
  events: number
  support: Score
  off: Score
  refitted: Score
  staticUpdate: Score
  unsigned: Score
  original: Score
  originalFixed: Score
  calibrated: Score
}
type Example = { issue: string; lat: number; lon: number; cell: number; mag: number }
type Flip = Example & { change: 'gained' | 'lost'; rank: number; otherRank: number }
type Pair = { gained: number; lost: number; log: number[] }
type Replay = {
  scores: Scores
  verdict: { strict: boolean }
  comparisons: { refitted: Pair; off: Pair; staticUpdate: Pair }
  switches: { off: Flip[]; refitted: Flip[]; originalFixed: Flip[]; staticUpdate: Flip[] }
  unpinned: Scores
  azerbaijan: Example & { ranks: { support: number; refitted: number } }
  archived: Record<string, Score>
}
const delta = (x: number) => (x > 0 ? '+' : '') + x.toFixed(6)
const interval = (v: Pair) => v.log.map(delta).join(' to ')
export function supportResults(
  study: HTMLDetailsElement,
  inspect: (e: Example, reference: 'refit' | 'off' | 'earlier', training: 'support' | 'clean') => void,
  summary: HTMLButtonElement,
) {
  const body = study.querySelector('div')!
  let scores: Promise<Replay> | undefined
  function fetchScores(): Promise<Replay> {
    return (scores ??= fetch('./data/support-score.json').then((file) => {
      if (!file.ok) throw Error('Missing replay')
      return file.json()
    }))
  }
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
      const data = await fetchScores()
      if (!study.isConnected) return
      const { scores: s, comparisons: c, azerbaijan: az, unpinned: u } = data
      const win = data.verdict.strict
      const row = (label: string, score: Score) =>
        `<tr><td>${label}</td><td>${count(score.hits)}</td><td>${score.log.toFixed(6)}</td></tr>`
      body.innerHTML = `<h4>2024–25 · ${count(s.events)} first events</h4>
      <p>Makoto Learn caught ${count(s.support.hits)} and missed ${s.events - s.support.hits} in the top 5% of Earth. ${win ? 'It led every available comparison on both scores.' : 'The earlier fixed refit caught one more. Turning updates off gave the best mean log score.'} This replay is exploratory.</p>
      <p>We kept the first M4.8+ report per cell each UTC month, then excluded reports at exactly 10 km. No later report took its place. Higher scores are better.</p>
      <table class="daily-board"><thead><tr><th>Model</th><th>Hits</th><th>Mean log</th></tr></thead><tbody>
        ${row('Local support', s.support)}
        ${row('Updates off', s.off)}
        ${row('Fixed refit', s.refitted)}
        ${row('Historical shift only', s.staticUpdate)}
        ${row('Magnitude of shift only', s.unsigned)}
        ${row('Earlier adaptive 3D', s.original)}
        ${row('Earlier fixed refit', s.originalFixed)}
        ${row('Earlier calibrated', s.calibrated)}
      </tbody></table>
      <h4>What did moving 3D add?</h4>
      <p>Turning off both the historical and weekly shifts kept the same hits. With updates on, mean log fell by ${Math.abs(s.support.log - s.off.log).toFixed(6)} nats per event. The paired 95% range was ${interval(c.off)}.</p>
      <p>Against the new fixed refit, the moving rule gained ${c.refitted.gained} and lost ${c.refitted.lost}. Mean log changed by ${delta(s.support.log - s.refitted.log)} nats per event. Resampling months gave a 95% range of ${interval(c.refitted)}.</p>
      <p>The weekly update alone gained ${c.staticUpdate.gained} and lost ${c.staticUpdate.lost} against the historical adjustment. Both maps still track daily activity. The mean log difference was ${delta(s.support.log - s.staticUpdate.log)} (${interval(c.staticUpdate)}).</p>
      <p>Near Alotau, Papua New Guinea, the weekly update moved one event from rank 3,668 to 3,662. With all updates off it already ranked 3,667, the last selected cell.</p>
      <button class="support-png">Inspect Alotau with updates off →</button>
      <h4>Gains and losses on the globe</h4>
      <p>Compared with the earlier fixed refit, the new model gained four hits and lost five. Select a day to inspect the change.</p>
      <div class="support-cases"></div>
      <h4>Why Azerbaijan was missed</h4>
      <p>On 19 January 2024 the older fixed refit ranked the M4.8 event 3,633. Relearning the reporting and depth weights moved it below the 3,667 cutoff. The historical shift and a rolling change shared with a neighboring cell moved it farther down.</p>
      <ol class="support-trace">
        <li>Earlier fixed refit <b>3,633</b></li>
        <li>Relearned weights <b>3,679</b></li>
        <li>Historical adjustment <b>3,714</b></li>
        <li>Rolling adjustment <b>3,776</b></li>
        <li>New local support <b>${count(az.ranks.support)}</b></li>
      </ol>
      <p>The new model recovered this event. With updates off it already ranked 3,267.</p>
      <button class="support-az">Inspect the new hit →</button>
      <button class="support-old">Revisit the earlier miss →</button>
      <p>The earlier rolling rule replaced 16,088 daily selections. Only three misses were within 100 ranks of the cutoff. It reduced local intensity for all three and changed no hits.</p>
      <p>After excluding all common default depths, the new model caught ${count(u.support.hits)} of ${count(u.events)} at ${u.support.log.toFixed(6)}. Its fixed refit caught ${count(u.refitted.hits)} at ${u.refitted.log.toFixed(6)}.</p>
      <p>Fitted shifts describe the model’s response to earlier data. They cannot establish fault motion or event times.</p>
      <p><a href="./data/support-score.json" download>Scores and ${Object.keys(data.archived).length} archived comparisons ↓</a><br><a href="./data/az-trace.json" download>Azerbaijan trace ↓</a> · <a href="./data/rolling-audit.json" download>Rolling audit ↓</a></p>`
      const examples = body.querySelector('.support-cases')!
      for (const e of data.switches.originalFixed) {
        const btn = document.createElement('button')
        btn.textContent = `${e.change === 'gained' ? 'Gain' : 'Loss'} · ${e.issue} · #${count(e.otherRank)} → #${count(e.rank)}`
        btn.onclick = () => inspect(e, 'earlier', 'support')
        examples.append(btn)
      }
      for (const ref of ['refitted', 'off'] as const) {
        for (const change of ['gained', 'lost'] as const) {
          const e = data.switches[ref].find((r) => r.change === change)
          if (!e) continue
          const button = document.createElement('button')
          const label = ref === 'refitted' ? 'fixed refit' : 'updates off'
          button.textContent = `${change === 'gained' ? 'Gain' : 'Loss'} vs ${label} · ${e.issue} · #${count(e.otherRank)} → #${count(e.rank)}`
          button.onclick = () => inspect(e, ref === 'refitted' ? 'refit' : 'off', 'support')
          examples.append(button)
        }
        if (examples.childElementCount >= 2) break
      }
      body.querySelector<HTMLButtonElement>('.support-az')!.onclick = () => inspect(az, 'off', 'support')
      body.querySelector<HTMLButtonElement>('.support-old')!.onclick = () => {
        study.open = false
        inspect(az, 'refit', 'clean')
      }
      body.querySelector<HTMLButtonElement>('.support-png')!.onclick = () =>
        inspect(data.switches.staticUpdate[0], 'off', 'support')
      if (document.activeElement === study.querySelector('summary')) study.scrollIntoView({ block: 'start' })
    } catch {
      scores = undefined
      body.textContent = 'The local support replay could not load. Close and reopen to retry.'
      study.ontoggle = load
    }
  }
  study.ontoggle = load
  return () => {
    if (summary.dataset.ready) return
    summary.dataset.ready = '1'
    fetchScores()
      .then(({ scores: s }) => {
        if (!summary.isConnected) return
        summary.innerHTML = `<span>2024–25 · Scores and Azerbaijan →</span>Moving 3D · <b>${count(s.support.hits)} / ${count(s.events)} hits</b> · ${s.support.log.toFixed(4)} log`
      })
      .catch(() => {
        scores = undefined
        delete summary.dataset.ready
      })
  }
}
