import './css.mjs'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
const { story } = await import('../src/story.ts')
const read = (path) => readFileSync(new URL('../' + path, import.meta.url), 'utf8')
const data = (name) => JSON.parse(read('public/data/' + name + '.json'))

test('the findings page renders every published study without gaps', () => {
  const html = story({
    model: data('model'), study: data('occurrence'), depths: data('depths'), places: data('places'), sequences: data('sequences'),
    built: data('structures'), synthetic: data('synthetic'), observation: data('observation'), diagnosis: data('diagnosis'),
    polar: data('antarctica'), confirmation: data('confirmation'), forecast: data('forecast'),
  })
  assert.doesNotMatch(html, /NaN|undefined|null|Infinity|_TITLE|_PROSE|_BODY|LEDE|VERDICTS/)
  const ids = [...html.matchAll(/id="finding-(\w+)"/g)].map((m) => m[1])
  assert.deepEqual([...html.matchAll(/href="#findings\/(\w+)"/g)].map((m) => m[1]).filter((id) => !ids.includes(id)), [])
  const charts = html.match(/<figure class="chart">/g).length
  assert(charts >= 9)
  assert.equal(html.match(/<details class="numbers">/g).length, charts, 'every chart has a table')
  // Internal links and downloads must resolve.
  const page = read('index.html') + read('src/main.ts')
  for (const [, view] of html.matchAll(/href="#(\w+)[/"?]/g)) assert(page.includes(`'#${view}'`) || page.includes(`id="${view}"`), view)
  for (const [, file] of html.matchAll(/href="\.\/data\/([\w.-]+)"/g)) assert(read('public/data/' + file).length > 100, file)
})

test('home page claims match the published numbers', () => {
  const home = read('index.html')
  for (const [, id] of home.matchAll(/href="#findings\/(\w+)"/g)) assert.match(read('src/story.ts'), new RegExp(`section\\('${id}'`))
  const verdicts = Object.fromEntries(data('confirmation').protocol.verdicts.map((v) => [v.id, v]))
  assert(verdicts.H2.passed && verdicts.H2.estimates.every((e) => e.interval[0] > 0), 'sheets sharpened the 2026 map')
  // The page says bending improved locations but not clearly depths.
  const [place, lone, depth] = verdicts.H1.estimates
  assert(!verdicts.H1.passed && place.interval[0] > 0 && lone.interval[0] > 0 && depth.interval[0] < 0)
  const k = data('diagnosis').kamchatka
  assert(k.published.gain > 0 && k.without_sequence.gain < 0)
  const tide = data('antarctica').rhythm.find((r) => r.site === 'Whillans Ice Stream' && r.depths === 'subsurface')
  assert(tide.m2_tide < 1e-6 && tide.stands_out.m2_tide < 0.01)
})

test('depth forecast claims match the published numbers', () => {
  const f = data('forecast')
  const gain = (era, events, added) => f[era].find((g) => g.events === events).contrasts.find((c) => c.added === added && c.reference === 'history+sequence')
  for (const era of ['retrospective', 'inspected', 'rehearsal']) {
    const g = gain(era, 'isolated', 'history+sequence+sheets')
    assert(g.depth_log.interval[0] > 0 && g.depth_crps.interval[0] > 0, era)
    // Groups partition the scored events.
    const n = Object.fromEntries(f[era].map((g) => [g.events, g.n]))
    assert.equal(n.isolated + n.clustered, n.all)
  }
  assert(gain('retrospective', 'clustered', 'history+sequence+sheets+joint').depth_log.interval[0] < 0)
  assert.equal(f.years.length, 25)
  assert(f.years.every((y) => y.isolated.interval[0] > 0), 'every year gains')
  assert(f.years.filter((y) => y.clustered.interval[0] > 0).length < 13)
  // The site must not call this confirmed before the 2027 test has run.
  assert.match(read('src/story.ts'), /Do sheets help say how deep\?', 'open'/)
})

test('the sheets in the regional view agree with the published fit', () => {
  const s = data('structures')
  assert.equal(s.fit.events + s.fit.excluded > 90000, true)
  assert.equal(s.patches.filter((p) => p.sheet).length, s.slab2.sheets)
  assert.equal(s.patches.filter((p) => p.sheet && p.slab).length, s.slab2.on_slab)
  for (const p of s.patches) {
    assert(p.dip >= 0 && p.dip <= 90 && p.sigma > 0 && p.spread[0] >= p.spread[1])
    for (let i = 0; i < 3; i++) for (let j = 0; j <= i; j++) assert(Math.abs(p.axes[i].reduce((t, v, k) => t + v * p.axes[j][k], 0) - (i === j)) < 1e-9)
  }
})
