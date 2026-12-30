//! Global and subgroup verification. Explicit population ledger, paired
//! blocks, and an independently accumulated score for each refitted control.
use crate::{
    archive::DAYS,
    census::{self, CELLS, CHUNK},
    data::{year, Result},
    fit::{self, SPECS},
    grid::Grid,
    inputs::{self, Record, Row},
    metrics::{self, probability, Counts, Pair, Performance},
    pack::{self, Day},
    rolling,
};
use curved_patches::parallel;
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs};

const MODEL: [&str; 8] = [
    "steady",
    "ETAS",
    "Outlook",
    "Next",
    "Soon",
    "candidate",
    "delayed",
    "flat",
];
const N: usize = MODEL.len();
const K: usize = 18;
const A: usize = 4;
const B: usize = 5;
const SHARE: usize = CELLS.div_ceil(20);
#[derive(Clone, Default)]
struct Block {
    events: u64,
    raw: [f64; N],
    diff: [f64; K],
}
#[derive(Clone, Copy, Default)]
struct Totals([Counts; N]);
impl Totals {
    fn merge(&mut self, other: &Self) {
        for k in 0..N {
            self.0[k].merge(&other.0[k]);
        }
    }
    fn report(&self, m: usize) -> Value {
        let mut v = json!({"events":self.0[A].events,"cells":self.0[A].cells});
        for k in 0..m {
            let n = &self.0[k];
            v[MODEL[k]] = json!({"expected":n.expected,"score":n.score(),"overSoon":ratio(n.score()-self.0[A].score(),n.events)});
        }
        v
    }
}
fn ratio(delta: f64, n: u64) -> Option<f64> {
    (n > 0).then(|| delta / n as f64)
}
struct Board {
    h: usize,
    m: usize,
    names: String,
    models: [Performance; N],
    years: BTreeMap<usize, Totals>,
    sectors: [Totals; 4],
    groups: [Totals; 4],
    blocks: BTreeMap<usize, Vec<Block>>,
    days: Vec<Value>,
    cluster: Vec<[f64; 2]>,
    trials: [Pair; K],
    brier: [f64; K],
    supported: usize,
    observed: usize,
}
fn credit(pred: &[(f64, usize)], y: &[u16]) -> (u64, u64) {
    let mut hits = 0;
    let mut occupied = 0;
    for &(_, c) in pred {
        hits += y[c] as u64;
        occupied += u64::from(y[c] > 0);
    }
    (hits, occupied)
}
pub fn top(scores: &mut [(f64, usize)], n: usize) {
    if scores.len() > n {
        scores.select_nth_unstable_by(n, |a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    }
}
struct Geo {
    deep: Vec<bool>,
    sector: Vec<usize>,
    coarse: Vec<usize>,
    areas: usize,
}
impl Geo {
    fn new(grid: &Grid) -> Result<Self> {
        let wide = Grid::new(18);
        Ok(Self {
            deep: inputs::deep(grid)?,
            sector: grid
                .latlon
                .iter()
                .map(|p| ((p[1] + 180.) / 90.) as usize)
                .collect(),
            coarse: grid.latlon.iter().map(|p| wide.index(p[0], p[1])).collect(),
            areas: wide.len(),
        })
    }
}
pub fn cluster(h: usize, y: usize) -> Result<f64> {
    if y == 2000 {
        return Ok(1.);
    }
    let previous: Vec<Day> = serde_json::from_slice(&fs::read(pack::ledger(h, y - 2))?)?;
    let events = previous.iter().map(|d| d.n).sum::<usize>();
    let occupied = previous.iter().map(|d| d.occupied).sum::<usize>();
    assert!(occupied <= events);
    Ok((100. + occupied as f64) / (100. + events as f64))
}
pub fn steady(y: usize) -> Result<Vec<f64>> {
    Ok(serde_json::from_slice(&fs::read(pack::cache(&format!(
        "steady-{y}.json"
    )))?)?)
}
impl Board {
    fn new(h: usize, chosen: &str) -> Self {
        Self {
            h,
            m: if h == 1 { 8 } else { 7 },
            names: chosen.into(),
            models: [Performance::default(); N],
            years: BTreeMap::new(),
            sectors: [Totals::default(); 4],
            groups: [Totals::default(); 4],
            blocks: BTreeMap::new(),
            days: vec![],
            cluster: vec![],
            trials: [Pair::default(); K],
            brier: [0.; K],
            supported: 0,
            observed: 0,
        }
    }
    fn window(&mut self, y: usize, geo: &Geo, events: &Record) -> Result<()> {
        let h = self.h;
        let q = cluster(h, y)?;
        self.cluster.push([y as f64, q]);
        let base = steady(y)?;
        let ledger: Vec<Day> = serde_json::from_slice(&fs::read(pack::ledger(h, y))?)?;
        let rows = pack::read(h, y, false)?;
        let delayed = pack::read(h, y, true)?;
        let mut shifts = vec![];
        for s in SPECS {
            shifts.push(if y >= 2004 {
                let f = rolling::fitted(h, y, *s);
                rolling::predict(&f, &rows)
            } else {
                vec![0.; rows.len()]
            });
        }
        let selected = SPECS.iter().position(|s| s.name == self.names).unwrap();
        let late = if y >= 2004 {
            rolling::predict(&rolling::fitted(h, y, fit::named(&self.names)), &delayed)
        } else {
            vec![0.; delayed.len()]
        };
        let mut adjust = vec![[0.; 2]; CELLS];
        let mut ranks = vec![(0., 0); CELLS];
        for start in (0..ledger.len()).step_by(CHUNK) {
            let chunk = census::load(h, y, start)?;
            for (k, values) in chunk.into_iter().enumerate() {
                let d = &ledger[start + k];
                let t = d.t;
                let yr = y + usize::from(t >= year(y as i64 + 1) as usize);
                let a = events.issue(t as f64, h as f64, false);
                let labels = events.outcomes(&a);
                assert_eq!(labels.iter().map(|n| *n as usize).sum::<usize>(), d.n);
                let block = self
                    .blocks
                    .entry((t as f64 / 91.3125) as usize)
                    .or_insert_with(|| vec![Block::default(); geo.areas]);
                let slice = |v: &[Row]| {
                    v.partition_point(|r| (r.day as usize) < t)
                        ..v.partition_point(|r| r.day as usize <= t)
                };
                adjust.fill([0.; 2]);
                let active = slice(&rows);
                assert_eq!(active.len(), d.modeled);
                let mut daily = [0.; N];
                let mut impact = (0., 0);
                for i in active {
                    let r = rows[i];
                    let c = r.cell as usize;
                    assert_eq!(r.y, labels[c]);
                    assert!((r.mu / ((values[c][4] as f64) * d.level[1]) - 1.).abs() < 1e-12);
                    adjust[c][0] = shifts[selected][i];
                    let plain = probability(r.mu, q) - f64::from(r.y > 0);
                    self.supported += 1;
                    self.observed += r.y as usize;
                    for (j, p) in shifts.iter().enumerate() {
                        let e = p[i];
                        let extra = r.mu * e.exp_m1();
                        self.trials[j].add(r.y, e, extra);
                        let change = f64::from(r.y) * e - extra;
                        block[geo.coarse[c]].diff[j] += change;
                        if j == selected && change.abs() > impact.0 {
                            impact = (change.abs(), c);
                        }
                        self.brier[j] += (probability(r.mu + extra, q) - f64::from(r.y > 0))
                            .powi(2)
                            - plain * plain;
                    }
                }
                for i in slice(&delayed) {
                    adjust[delayed[i].cell as usize][1] = late[i];
                }
                let year = self.years.entry(yr).or_default();
                let mut peak = (0., 0);
                for m in 0..self.m {
                    let model = &mut self.models[m];
                    let mut sectors = [Counts::default(); 4];
                    let mut groups = [Counts::default(); 4];
                    let mut annual = Counts::default();
                    for (c, v) in values.iter().enumerate() {
                        let n = labels[c];
                        let mu = match m {
                            0 => base[c] * h as f64,
                            1 => v[0] as f64,
                            2 => v[1] as f64,
                            3 => v[3] as f64 * d.level[0],
                            4 => v[4] as f64 * d.level[1],
                            5 | 6 => v[4] as f64 * d.level[1] * adjust[c][m - 5].exp(),
                            7 => v[2] as f64,
                            _ => unreachable!(),
                        };
                        assert!(mu > 0. && mu.is_finite());
                        ranks[c] = (mu, c);
                        let b = &mut block[geo.coarse[c]];
                        let score = if n == 0 { -mu } else { n as f64 * mu.ln() - mu };
                        if m == A {
                            b.events += n as u64;
                        }
                        if m == 2 {
                            let change = if n == 0 {
                                v[0] as f64 - mu
                            } else {
                                n as f64 * (mu / v[0] as f64).ln() - (mu - v[0] as f64)
                            };
                            if change.abs() > peak.0 {
                                peak = (change.abs(), c);
                            }
                        }
                        b.raw[m] += score;
                        daily[m] += score;
                        model.add(n, mu, q);
                        annual.add(n, mu);
                        sectors[geo.sector[c]].add(n, mu);
                        groups[usize::from(a.active[c])].add(n, mu);
                        if geo.deep[c] {
                            groups[2].add(n, mu)
                        }
                        if adjust[c][0] != 0. {
                            groups[3].add(n, mu)
                        }
                    }
                    top(&mut ranks, SHARE);
                    let (hits, occupied) = credit(&ranks[..SHARE], &labels);
                    model.hit += hits;
                    model.occupied_hit += occupied;
                    year.0[m].merge(&annual);
                    for j in 0..4 {
                        self.sectors[j].0[m].merge(&sectors[j]);
                        self.groups[j].0[m].merge(&groups[j]);
                    }
                }
                self.days.push(json!([
                    t,
                    d.n,
                    daily[B] - daily[A],
                    impact.1,
                    daily[2] - daily[1],
                    peak.1,
                    yr
                ]));
            }
        }
        eprintln!("scored {y} / {h} days");
        Ok(())
    }
    /// Reduce in issue order regardless of scheduler. A quarter can span
    /// a window boundary, so partial block sums must be added, not replaced.
    fn append(&mut self, other: Self) {
        assert_eq!(self.h, other.h);
        assert_eq!(self.names, other.names);
        self.supported += other.supported;
        self.observed += other.observed;
        self.days.extend(other.days);
        self.cluster.extend(other.cluster);
        for (year, t) in other.years {
            assert!(self.years.insert(year, t).is_none());
        }
        for (quarter, blocks) in other.blocks {
            let dest = self
                .blocks
                .entry(quarter)
                .or_insert_with(|| vec![Block::default(); blocks.len()]);
            assert_eq!(dest.len(), blocks.len());
            for (to, src) in dest.iter_mut().zip(blocks) {
                to.events += src.events;
                for i in 0..N {
                    to.raw[i] += src.raw[i];
                }
                for i in 0..K {
                    to.diff[i] += src.diff[i];
                }
            }
        }
        for i in 0..N {
            self.models[i].merge(&other.models[i]);
        }
        for i in 0..4 {
            self.groups[i].merge(&other.groups[i]);
            self.sectors[i].merge(&other.sectors[i]);
        }
        for i in 0..K {
            self.trials[i].merge(&other.trials[i]);
            self.brier[i] += other.brier[i];
        }
    }
    fn finish(&self, period: &str) -> Result<Value> {
        let m = &self.models;
        let observed = m[A].n.events;
        let repeats = m[A].n.repeats;
        let blocks = self.blocks.values().flatten().collect::<Vec<_>>();
        let selected = SPECS.iter().position(|s| s.name == self.names).unwrap();
        let n = observed as f64;
        let biggest = blocks
            .iter()
            .enumerate()
            .max_by_key(|(_, b)| b.events)
            .unwrap()
            .0;
        let pair = |x: usize, y: usize| {
            let v = blocks
                .iter()
                .map(|b| [b.raw[x] - b.raw[y], b.events as f64])
                .collect::<Vec<_>>();
            let sum = m[x].n.score() - m[y].n.score();
            let agreement = (v.iter().map(|b| b[0]).sum::<f64>() - sum).abs() / n;
            assert!(agreement < 1e-6, "block totals {agreement}");
            json!({"gain":sum/n,"interval":metrics::range(&v),
                "withoutLargest":(sum-v[biggest][0])/(n-v[biggest][1]),
                "eventLogFirst":ratio(m[x].n.first_log-m[y].n.first_log,observed-repeats),
                "eventLogRepeat":ratio(m[x].n.repeat_log-m[y].n.repeat_log,repeats),
                "penalty":m[x].n.expected-m[y].n.expected})
        };
        let mut pairs = json!({});
        for [i, j] in [
            [1, 0],
            [2, 1],
            [3, 2],
            [4, 3],
            [4, 2],
            [4, 1],
            [5, 4],
            [6, 4],
            [2, 7],
        ] {
            if j < self.m {
                pairs[format!("{} over {}", MODEL[i], MODEL[j])] = pair(i, j);
            }
        }
        let mut models = json!({});
        for k in 0..self.m {
            models[MODEL[k]] = m[k].report();
        }
        let mut trials = json!({});
        let all: Vec<_> = (0..SPECS.len()).collect();
        let records = parallel::map(&all, |&j| {
            let p = self.trials[j];
            let values = |k: Option<usize>| {
                blocks
                    .iter()
                    .map(|b| {
                        let delta = k.map_or(b.diff[j], |i| b.diff[i] - b.diff[j]);
                        [delta, b.events as f64]
                    })
                    .collect::<Vec<_>>()
            };
            let delta = self.trials[selected].gain - p.gain;
            json!({"gain":p.gain/n,"score":m[A].n.score()+p.gain,"expected":m[A].n.expected+p.penalty,
                "brier":(m[A].brier+self.brier[j])/m[A].n.cells as f64,
                "interval":metrics::range(&values(None)),"candidateOver":delta/n,
                "candidateOverRange":metrics::range(&values(Some(selected))),
                "firstLog":ratio(p.first,observed-repeats),"repeatLog":ratio(p.repeat,repeats)})
        });
        for (s, v) in SPECS.iter().zip(records) {
            trials[s.name] = v;
        }
        assert!((self.trials[selected].gain - (m[B].n.score() - m[A].n.score())).abs() < n * 1e-6);
        let mut groups = json!({});
        for (g, k) in self
            .groups
            .iter()
            .zip(["quiet", "active", "deep", "changed"])
        {
            groups[k] = g.report(self.m);
        }
        let mut annual = json!({});
        for (y, v) in &self.years {
            annual[y.to_string()] = v.report(self.m);
        }
        let by_sector = self.sectors.map(|s| s.report(self.m));
        let units = blocks.len() / self.blocks.len();
        let q = *self.blocks.keys().nth(biggest / units).unwrap();
        let center = Grid::new(18).latlon[biggest % units];
        let mut largest: Vec<_> = blocks.iter().enumerate().collect();
        largest.sort_by_key(|v| std::cmp::Reverse(v.1.events));
        let omits=largest[..10].iter().map(|(i,b)|json!({"quarter":self.blocks.keys().nth(*i/units),
            "cell":i%units,"events":b.events,"gainWithout":(self.trials[selected].gain-b.diff[selected])/(n-b.events as f64)})).collect::<Vec<_>>();
        Ok(
            json!({"days":self.h,"period":period,"candidate":self.names,"models":models,"trials":trials,
            "pairs":pairs,"years":annual,"groups":groups,"longitudeQuadrants":by_sector,
            "edges":metrics::EDGES,"issues":self.days.len(),"topCells":SHARE,"cluster":self.cluster,
            "supportCells":self.supported,"supportEvents":self.observed,
            "largestBlock":{"quarter":q,"center":center,"events":blocks[biggest].events},
            "blockCount":blocks.len(),"omissions":omits}),
        )
    }
}
pub fn run(phase: &str) -> Result<()> {
    let chosen = rolling::selection()?;
    let grid = Grid::new(crate::places::BANDS);
    let geo = Geo::new(&grid)?;
    let events = Record::new(&grid)?;
    let (start, end) = match phase {
        "warmup" => (2000, 2002),
        "dev" => (2004, 2012),
        "replay" => (2014, 2024),
        "extension" => (2026, 2026),
        _ => return Err("expected warmup, dev, replay or extension".into()),
    };
    for h in DAYS {
        let mut b = Board::new(h, &chosen);
        let windows: Vec<_> = (start..=end).step_by(2).collect();
        for part in parallel::map(&windows, |&y| {
            let mut w = Board::new(h, &chosen);
            w.window(y, &geo, &events)
                .map(|()| w)
                .map_err(|e| e.to_string())
        }) {
            b.append(part?);
        }
        let summary = b.finish(phase)?;
        pack::write_file(&pack::result(&format!("issues-{phase}-{h}.json")), &b.days)?;
        pack::write_file(&pack::result(&format!("scores-{phase}-{h}.json")), &summary)?;
    }
    Ok(())
}

/// Fit-free end-to-end exercise on the first 24 monthly issues.
pub fn smoke() -> Result<()> {
    let grid = Grid::new(crate::places::BANDS);
    let geo = Geo::new(&grid)?;
    let events = Record::new(&grid)?;
    let mut b = Board::new(30, "history");
    let mut w = Board::new(30, "history");
    w.window(2000, &geo, &events)?;
    b.append(w);
    let value = b.finish("smoke")?;
    let m = &value["models"];
    assert_eq!(m["candidate"], m["Soon"]);
    assert_eq!(m["delayed"], m["Soon"]);
    assert_eq!(m["Soon"]["counts"]["cells"], 24 * CELLS);
    let n = m["Soon"]["counts"]["events"].as_u64().unwrap();
    println!("Fell back exactly in 24 monthly issues with {n} events");
    Ok(())
}
