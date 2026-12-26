// One forecast layer. Window, size, listing and optional design change
// together, so stale answers cannot repaint a more recent choice.
import { around, circle, date, label, odds, percent } from './ahead.ts'
import { xyz, type Quake } from './catalog.ts'
import { experiment } from './experiment.ts'
import { day } from './feed.ts'
import { forecastFill, localOdds } from './forecast-fill.ts'
import { $ } from './globe.ts'
import type { Place } from './now.ts'
import { arrivals, chance } from './outlook.ts'
import type { Overlay } from './overlays.ts'
import { source, type Source } from './source.ts'

export type LocalChance = (lat: number, lon: number) => string
type Show = (places: Place[], note: string, overlay?: Overlay, local?: LocalChance) => void
const spans: Record<number, string> = { 1: '24 hours', 7: '7 days', 30: '30 days' }

export function live(events: Quake[], url: string, show: Show, weekly: (feed: Source) => Promise<void>) {
  let feed: Source | undefined
  let days = 1,
    turn = 0,
    opening = false,
    previouslyOnline = false
  const design = $<HTMLSelectElement>('design')
  const size = $<HTMLSelectElement>('size')
  const ranking = $<HTMLSelectElement>('ranking')
  const issue = $('issue')
  function offerRetry() {
    const retry = document.createElement('button')
    retry.textContent = 'Try again'
    retry.onclick = update
    issue.append(' ', retry)
  }
  function failure() {
    show([], 'Forecast unavailable. Try again when USGS is reachable.')
    issue.textContent = 'Forecast unavailable.'
    offerRetry()
  }
  async function paint(refresh = false) {
    if (!feed) return
    const id = ++turn
    const archive = !feed.online
    const first = design.value === 'first'
    const span = spans[days],
      magnitude = +size.value
    $('trial').hidden = !first
    $('world-chance').textContent = ''
    $('review').textContent = ''
    $('now').classList.remove('archived')
    if (archive && (previouslyOnline || first)) return failure()
    const when = archive
      ? 'Archive · ' + date(feed.now)
      : 'Issued ' + new Date(feed.now * day).toISOString().slice(11, 16) + ' UTC'
    const prefix = first ? 'Experimental · ' : ''
    issue.textContent = prefix + 'Computing odds…'
    // Keep the current rows until an automatic refresh can restore focus by cell.
    if (!refresh) show([], 'Computing odds…')
    try {
      const model = first ? await experiment(feed) : feed
      const { spots, raised, outlook } = await model.at(days)
      if (turn !== id) return
      const share = feed.larger(magnitude),
        bunch = feed.bunch(days)
      const highest = ranking.value === 'highest' || !raised.length
      const list = (highest ? spots : raised)
        .map((s) => {
          const { now: p, quiet } = odds(s, share, bunch)
          return {
            p,
            quiet,
            cell: s.cell,
            point: xyz(s.lat, s.lon),
            rank: 0,
            name: label(s, feed!.known),
            chance: percent(p),
            size: 'M' + magnitude + '+ in ' + span + (archive ? ' · ' + when : ''),
            ratio: s.expected / s.usual,
            about: around(s, feed!.known, feed!.now),
          }
        })
        .sort((a, b) => b.p - a.p)
        .slice(0, 5)
        .map((s, i) => ({ ...s, rank: i + 1 }))
      issue.textContent = archive ? 'USGS unavailable. ' + when + '.' : prefix + when
      if (archive) offerRetry()
      $('odds-stamp').textContent =
        (archive ? 'Archive ' + date(feed.now) + ' · ' : first ? 'Trial · ' : '') +
        'M' +
        magnitude +
        '+ · ' +
        span +
        ' · Odds only'
      const note = `M${magnitude}+ within ${circle} km · ${span}`
      const heading = archive ? when + ' · ' : prefix + (highest ? 'Highest odds · ' : 'Raised odds · ')
      $('now').classList.toggle('archived', archive)
      const { cells } = feed
      const local: LocalChance | undefined =
        archive || magnitude !== 5
          ? undefined
          : (lat, lon) =>
              prefix +
              percent(localOdds(outlook, cells, lat, lon, bunch)) +
              ' chance of M5+ within ' +
              circle +
              ' km of center · ' +
              span
      show(list, heading + note, forecastFill(outlook, cells), local)
      const sum = (values: Float64Array) => values.reduce((a, b) => a + b, 0)
      const p = chance(arrivals(sum(outlook.rate), sum(outlook.usual), share, bunch))
      $('world-chance').textContent =
        `${percent(p)} chance of at least one M${magnitude}+ anywhere on Earth in ${span} from issue time. Large events can occur outside the shaded areas.`
      const r = await model.review(7).catch(() => undefined)
      if (!r) return
      if (turn === id)
        $('review').textContent =
          `In the previous week, ${r.inside} of ${r.recorded} M5+ events fell in the ${(100 * r.area).toFixed(0)}% of Earth shaded a week earlier.`
    } catch (error) {
      if (turn !== id) return
      console.warn(error)
      if (first) {
        design.value = 'live'
        $('trial-failed').hidden = false
        await paint()
      } else failure()
    }
  }
  function renew() {
    if (!feed) return
    const refresh = previouslyOnline && !!feed.online
    previouslyOnline ||= !!feed.online
    paint(refresh)
    weekly(feed).catch(console.warn)
  }
  async function update() {
    if (opening) return
    if (feed) return feed.update()
    opening = true
    try {
      feed = await source(events, url)
      feed.listen(renew)
      renew()
    } catch (error) {
      console.warn(error)
      failure()
    } finally {
      opening = false
    }
  }
  const buttons = document.querySelectorAll<HTMLButtonElement>('#horizon button')
  buttons.forEach(
    (b) =>
      (b.onclick = () => {
        days = +b.dataset.days!
        buttons.forEach((other) => other.setAttribute('aria-pressed', String(other === b)))
        paint()
      }),
  )
  design.onchange = () => {
    $('trial-failed').hidden = true
    paint()
  }
  size.onchange = ranking.onchange = () => paint()
  update()
  return { update }
}
