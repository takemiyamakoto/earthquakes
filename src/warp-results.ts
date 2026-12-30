import { count } from './catalog.ts'

type Control = 'off' | 'gate' | 'originalFixed' | 'historical' | 'withoutErrors'
type Score = { hits: number; log: number }
type Scores = Record<Control | 'warp', Score> & { events: number }
type EventRow = { issue: string; id: string; lat: number; lon: number; cell: number; mag: number }
type Trace = EventRow & { ranks: Record<Control | 'warp', number> }
type Switch = EventRow & { rank: number; otherRank: number; change: 'gained' | 'lost' }
type Pair = { lost: number; gained: number; log: number[]; hitRate: number[] }
type Three = { events: number; historical: Score; lean: Score; off: Score }
type Weekly = {
  scores: Three
  years: Record<string, Three>
  unpinned: Three
  comparisons: { historical: Pair; off: Pair }
  switches: { off: Switch[] }
  sixVsOff: Pair & { switches: Switch[] }
}
type Study = {
  scores: Scores
  comparisons: Record<Control, Pair>
  changes: Record<Control, number>
  examples: Trace[]
}
const signed = (x: number, figures = 6) => (x > 0 ? '+' : '') + x.toFixed(figures)
const range = (pair: Pair) => pair.log.map((x) => signed(x)).join(' to ')
const row = (title: string, v: Score) =>
  `<tr><td>${title}</td><td>${count(v.hits)}</td><td>${v.log.toFixed(6)}</td></tr>`
const place: Record<string, string> = {
  ak024vrx24o: 'Salcha',
  us7000mcrx: 'Port McNeill',
  us7000n8tu: 'Kokopo',
  us6000rmka: 'Chos Malal',
  us7000pvt7: 'Bluff',
  us6000mva0: 'Crane',
  ak025dxe5mlz: 'Fox River',
}
export function warpResults(
  study: HTMLDetailsElement,
  inspect: (e: EventRow, reference: 'off' | 'earlier', training: 'warp' | 'gate' | 'lean' | 'six') => void,
  summary: HTMLButtonElement,
) {
  const body = study.querySelector('div')!
  let request: Promise<[Study, Weekly]> | undefined
  async function read<T>(name: string): Promise<T> {
    const file = await fetch('./data/warp-' + name + '.json')
    if (!file.ok) throw Error('Missing replay')
    return file.json()
  }
  const scores = () => (request ??= Promise.all([read<Study>('score'), read<Weekly>('weekly')]))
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
      const [data, weekly] = await scores()
      if (!study.isConnected) return
      const { scores: s, comparisons: c } = data
      const { years, unpinned: u, sixVsOff: pair } = weekly
      const best = weekly.scores.historical
      body.innerHTML = `<h4>2024–25 · ${count(s.events)} first events</h4>
      <p>One adjustment to the 3D fit caught <b>${count(best.hits)}</b> and missed <b>${s.events - best.hits}</b>. We tried this version after seeing the replay. The model selected earlier tied movement off on hits.</p>
      <table class="daily-board"><thead><tr><th>Forecast</th><th>Hits</th><th>Mean log</th></tr></thead><tbody>
        ${row('6 · one adjustment', best)}
        ${row('10 · weekly', s.withoutErrors)}
        ${row('12 · selected earlier', s.warp)}
        ${row('Movement off', s.off)}
        ${row('Earlier gated 3D', s.gate)}
        ${row('12 with weekly off', s.historical)}
        ${row('Earlier fixed refit', s.originalFixed)}
      </tbody></table>
      <p>Higher is better. We scored the top 3,667 of 73,336 cells each day. Only the first M4.8+ event per cell per UTC month counts. A depth of exactly 10 km excludes it. A repeat cannot replace it.</p>
      <h4>Two gains from one adjustment</h4>
      <p>Six directions moved the fitted patches using data through 2023. We held that shape fixed and kept daily activity updates. Against movement off it gained ${pair.gained} hits and lost ${pair.lost}.</p>
      <div class="warp-static"></div>
      <p>Mean log improved by ${signed(best.log - s.off.log)} nats per event. Across 2,000 paired month resamples the 95% range was ${range(pair)}. The hit-rate difference ranged from ${pair.hitRate.map((v) => signed(v * 100, 2)).join(' to ')} percentage points. Both ranges include zero.</p>
      <h4>What did weekly movement add?</h4>
      <p>Four more directions used the previous 91 days of activity. They added Chos Malal and lost Crane and Fox River. Mean log changed by ${signed(s.withoutErrors.log - best.log)}. The paired range was ${range(weekly.comparisons.historical)}.</p>
      <p>Compare all ten directions with movement off. Select a place to inspect its rank and 3D fit.</p>
      <div class="warp-cases"></div>
      <p>Salcha and Chos Malal crossed the cutoff even though their probabilities fell. The cutoff fell further. Port McNeill gained probability.</p>
      <h4>How Makoto Learn moves the fit</h4>
      <p>Makoto Learn used forecast errors on 9,857 earlier first events to learn how far to shift, tilt and bend patches. No 2024–25 depths entered the forecast.</p>
      <p>The model selected on 2022–23 used twelve directions. Two came from maps of errors over four and twelve years. The ten-direction check switched off those two inputs and kept the other learned weights.</p>
      <p>With twelve directions, motion changed ${count(data.changes.off)} daily selections, gaining ${c.off.gained} hit and losing ${c.off.lost}. Mean log changed by ${signed(s.warp.log - s.off.log)} (${range(c.off)}).</p>
      <h4>Why the earlier rule kept 2,265 hits</h4>
      <p>Four misses sat within 100 ranks of the cutoff. Earlier gated 3D cut the local score for every one. Changes to competitors alone would have brought Port McNeill and Chos Malal inside. Both local decreases cancelled the gains.</p>
      <p>Compare the earlier gated rank with the selected twelve-direction rank.</p>
      <div class="warp-places"></div>
      <h4>How stable was the lead?</h4>
      <table class="daily-board"><thead><tr><th>Period</th><th>6 directions</th><th>Log change</th></tr></thead><tbody>
        ${['2024', '2025'].map((k) => `<tr><td>${k}</td><td>${count(years[k].historical.hits)} / ${count(years[k].events)}</td><td>${signed(years[k].historical.log - years[k].off.log)}</td></tr>`).join('')}
      </tbody></table>
      <p>Log changes compare with movement off. Excluding other common default depths left ${count(u.events)} first events. Six directions caught ${count(u.historical.hits)} and movement off caught ${count(u.off.hits)}.</p>
      <p>This replay is exploratory. The same years have been examined repeatedly. Fitted changes cannot establish fault motion or predict event times.</p>
      <p><a href="./data/warp-score.json" download>Scores and selected event ranks ↓</a><br><a href="./data/warp-weekly.json" download>Six directions and weekly changes ↓</a><br><a href="./data/warp-comparison.json" download>Ten-direction comparisons ↓</a><br><a href="./data/warp-model.json" download>Fitted weights ↓</a> · <a href="./data/gate-audit.json" download>Earlier audit ↓</a></p>`
      const button = (
        target: string,
        e: EventRow,
        title: string,
        ref: 'off' | 'earlier',
        training: 'warp' | 'lean' | 'six' = 'warp',
      ) => {
        const btn = document.createElement('button')
        btn.textContent = title
        btn.onclick = () => inspect(e, ref, training)
        if (training !== 'warp' && e.id === data.examples[0].id) btn.className = 'warp-' + training
        body.querySelector(target)!.append(btn)
      }
      for (const e of pair.switches)
        button(
          '.warp-static',
          e,
          `${place[e.id] ?? e.issue} · #${count(e.otherRank)} → #${count(e.rank)}`,
          'off',
          'six',
        )
      for (const e of weekly.switches.off)
        button(
          '.warp-cases',
          e,
          `${e.change === 'gained' ? 'Gain' : 'Loss'} · ${place[e.id] ?? e.issue} · #${count(e.otherRank)} → #${count(e.rank)}`,
          'off',
          'lean',
        )
      for (const e of data.examples)
        button(
          '.warp-places',
          e,
          `${place[e.id] ?? e.issue} · #${count(e.ranks.gate)} → #${count(e.ranks.warp)}`,
          'earlier',
        )
      if (document.activeElement === study.querySelector('summary')) study.scrollIntoView({ block: 'start' })
    } catch {
      request = undefined
      body.textContent = 'The movement study could not load. Close and reopen to retry.'
      study.ontoggle = load
    }
  }
  study.ontoggle = load
  return () => {
    const fit = summary.dataset.fit ?? 'warp'
    if (summary.dataset.ready === fit) return
    summary.dataset.ready = fit
    scores()
      .then(([{ scores: s }, weekly]) => {
        const n = fit === 'six' ? 6 : fit === 'lean' ? 10 : 12
        const active = n === 6 ? weekly.scores.historical : n === 10 ? s.withoutErrors : s.warp
        if (summary.isConnected && summary.dataset.ready === fit)
          summary.innerHTML = `<span>2024–25 · Scores and rank changes →</span>${n} directions · <b>${count(active.hits)} / ${count(s.events)}</b> · ${active.log.toFixed(6)} log`
      })
      .catch(() => {
        request = undefined
        delete summary.dataset.ready
      })
  }
}
