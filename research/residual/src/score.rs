//! Score full grids and check the compressed training ledger against them.
use crate::{
    archive::{self, N},
    data, fit,
    grid::Grid,
    metrics::{self, Performance},
    output, save, Result,
};
use curved_patches::{parallel, rng::Rng};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs};
const K: usize = 21;
type Gains = [f64; K];
fn names(chosen: usize) -> [String; K] {
    std::array::from_fn(|i| {
        if i < 18 {
            fit::name(i)
        } else {
            format!(
                "{}-{}",
                fit::name(chosen),
                ["background-only", "active-only", "delayed"][i - 18]
            )
        }
    })
}
#[derive(Clone, Default)]
struct Block {
    n: u64,
    g: Gains,
}
impl Block {
    fn add(&mut self, b: &Block) {
        self.n += b.n;
        for k in 0..K {
            self.g[k] += b.g[k];
        }
    }
    fn report(&self, names: &[String; K]) -> Value {
        let mut d = json!({"events":self.n});
        for j in 0..K {
            d[&names[j]] = json!(self.g[j] / self.n as f64);
        }
        d
    }
}
#[derive(Default)]
struct Board {
    p: [Performance; 2],
    coarse: BTreeMap<usize, Vec<Block>>,
    years: BTreeMap<usize, Block>,
    sectors: [Block; 4],
    groups: [[metrics::Counts; 2]; 3],
    issue: Vec<Value>,
    late_brier: f64,
}
fn rank(order: &mut [(f64, usize)], labels: &[u16], p: &mut Performance) {
    let count = N.div_ceil(20);
    order.select_nth_unstable_by(count, |a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    for &(_, c) in &order[..count] {
        p.hit += labels[c] as u64;
        p.occupied_hit += u64::from(labels[c] > 0);
    }
}
fn increment(n: u16, m: f64, v: f64) -> f64 {
    v * n as f64 - m * v.exp_m1()
}
struct Geo {
    grid: Grid,
    deep: Vec<bool>,
    reg: Vec<usize>,
    sectors: Vec<usize>,
    events: Vec<data::Quake>,
    size: usize,
}
impl Geo {
    fn new() -> Result<Self> {
        let grid = Grid::new(320);
        let reg = fit::coarse(&grid);
        let sectors = grid
            .latlon
            .iter()
            .map(|p| ((p[1] + 180.) / 90.) as usize)
            .collect();
        let mut deep = vec![false; N];
        for row in csv::Reader::from_path(data::root().join("data/reference/slab2.csv"))?
            .deserialize::<(String, f64, f64, f64)>()
        {
            let (_, lat, lon, d) = row?;
            if d >= 70. {
                deep[grid.index(lat, lon)] = true;
            }
        }
        Ok(Self {
            grid,
            deep,
            reg,
            sectors,
            events: archive::catalog()?,
            size: Grid::new(18).len(),
        })
    }
}
fn cluster(h: usize, y: usize) -> f64 {
    let past = archive::ledger(h, y - 2);
    (100 + past.iter().map(|d| d.occupied).sum::<usize>()) as f64
        / (100 + past.iter().map(|d| d.n).sum::<usize>()) as f64
}
fn window(geo: &Geo, h: usize, y: usize, chosen: usize) -> Board {
    let mut b = Board::default();
    let q = cluster(h, y);
    let fixed = archive::read("background", h, y);
    let recent = archive::read("active", h, y);
    let late = archive::read("delayed", h, y);
    let m = fit::load(h, y, "active");
    let adj = fit::predict(&m, &recent, &geo.reg, true);
    let displaced = fit::predict(&m, &late, &geo.reg, true);
    let stable = fit::predict(&fit::load(h, y, "background"), &fixed, &geo.reg, false);
    let mult: Vec<_> = stable.iter().map(|v| v[chosen].exp()).collect();
    let mut ranks = [vec![(0., 0); N], vec![(0., 0); N]];
    let mut bg = vec![(0u32, 0.); N];
    let mut current = None;
    let schedule = archive::ledger(h, y);
    let mut total = Block::default();
    let mut change = vec![None; N];
    let mut delayed = vec![None; N];
    // Background log multipliers stay fixed within a fit block, so for all
    // learners we can sum penalties and labels before taking differences.
    let finish = |b: &mut Board, quarter, yr, bg: &mut Vec<(u32, f64)>, total: &mut Block| {
        for (i, a) in bg.iter_mut().enumerate() {
            let mut v = Block::default();
            for j in 0..9 {
                let x = stable[i][j];
                v.g[j] = x * a.0 as f64 - a.1 * x.exp_m1();
                v.g[j + 9] = v.g[j];
            }
            v.g[18] = v.g[chosen];
            b.coarse.get_mut(&quarter).unwrap()[geo.reg[i]].add(&v);
            b.years.get_mut(&yr).unwrap().add(&v);
            b.sectors[geo.sectors[i]].add(&v);
            total.add(&v);
            *a = (0, 0.);
        }
    };
    archive::census(h, y, &schedule, |d, mu| {
        let yr = y + usize::from(d.t >= data::year(y as i64 + 1) as usize);
        let quarter = (d.t as f64 / 91.3125) as usize;
        if let Some((a, z)) = current {
            if (quarter, yr) != (a, z) {
                finish(&mut b, a, z, &mut bg, &mut total);
            }
        }
        current = Some((quarter, yr));
        let blocks = b
            .coarse
            .entry(quarter)
            .or_insert_with(|| vec![Block::default(); geo.size]);
        let year = b.years.entry(yr).or_default();
        let labels = archive::labels(&geo.grid, &geo.events, d.t, h);
        change.fill(None);
        delayed.fill(None);
        let a = recent.partition_point(|r| (r.day as usize) < d.t);
        let z = late.partition_point(|r| (r.day as usize) < d.t);
        for j in a..a + d.modeled {
            change[recent[j].cell as usize] = Some(j);
        }
        for j in z..z + d.delayed {
            delayed[late[j].cell as usize] = Some(j);
        }
        let mut day = 0.;
        let mut events = 0;
        for i in 0..N {
            let n = labels[i];
            events += n as usize;
            let rate = mu[i];
            let live = change[i].is_some();
            let mut model = rate * mult[i];
            let mut alt = model;
            if live || delayed[i].is_some() || n > 0 {
                let mut v = Block {
                    n: n as u64,
                    ..Default::default()
                };
                if let Some(j) = change[i] {
                    for k in 0..18 {
                        v.g[k] = increment(n, rate, adj[j][k]);
                    }
                    v.g[19] = v.g[chosen];
                    model = rate * adj[j][chosen].exp();
                }
                if let Some(j) = delayed[i] {
                    alt = rate * displaced[j][chosen].exp();
                }
                // The rest of the delayed rate is the unaltered background prediction.
                v.g[20] = increment(
                    n,
                    rate,
                    delayed[i].map_or(stable[i][chosen], |j| displaced[j][chosen]),
                );
                blocks[geo.reg[i]].add(&v);
                year.add(&v);
                b.sectors[geo.sectors[i]].add(&v);
                total.add(&v);
            } else {
                let gain = rate * (1. - mult[i]);
                blocks[geo.reg[i]].g[20] += gain;
                year.g[20] += gain;
                b.sectors[geo.sectors[i]].g[20] += gain;
                total.g[20] += gain;
            }
            if !live {
                bg[i].0 += n as u32;
                bg[i].1 += rate;
            }
            let shift = if n > 0 {
                n as f64 * (model / rate).ln()
            } else {
                0.
            };
            day += shift + rate - model;
            if alt != model {
                let r = f64::from(n > 0);
                b.late_brier += (metrics::probability(alt, q) - r).powi(2)
                    - (metrics::probability(model, q) - r).powi(2);
            }
            for (j, u) in [rate, model].into_iter().enumerate() {
                b.p[j].add(n, u, q);
                ranks[j][i] = (u, i);
                b.groups[usize::from(live)][j].add(n, u);
                if geo.deep[i] {
                    b.groups[2][j].add(n, u);
                }
            }
        }
        assert_eq!(events, d.n);
        for j in 0..2 {
            rank(&mut ranks[j], &labels, &mut b.p[j]);
        }
        b.issue.push(json!([d.t, d.n, day]));
    });
    let (a, z) = current.unwrap();
    finish(&mut b, a, z, &mut bg, &mut total);
    let check: Value =
        serde_json::from_slice(&fs::read(output(&format!("gains-{h}-{y}.json"))).unwrap()).unwrap();
    for j in 0..18 {
        assert!((total.g[j] - check["gains"][fit::name(j)].as_f64().unwrap()).abs() < 1e-6);
    }
    assert_eq!(total.n, check["events"].as_u64().unwrap());
    assert!((total.g[18] + total.g[19] - total.g[chosen]).abs() < 1e-6);
    assert!((total.g[chosen] - b.p[1].n.score() + b.p[0].n.score()).abs() < 0.0001);
    eprintln!("complete census {h} days {y}");
    b
}
fn intervals(v: &[Block], chosen: usize) -> ([Vec<f64>; K], [Vec<f64>; K]) {
    let mut rng = Rng::new(3);
    let (mut vs, mut diff): ([Vec<f64>; K], [Vec<f64>; K]) =
        (Default::default(), Default::default());
    for _ in 0..2000 {
        let mut t = Block::default();
        for _ in 0..v.len() {
            t.add(&v[rng.below(v.len())]);
        }
        if t.n > 0 {
            for k in 0..K {
                vs[k].push(t.g[k] / t.n as f64);
                diff[k].push((t.g[chosen] - t.g[k]) / t.n as f64);
            }
        }
    }
    let band = |mut x: Vec<f64>| {
        assert!(x.len() >= 1900);
        x.sort_by(f64::total_cmp);
        let k = x.len() / 40;
        vec![x[k], x[x.len() - 1 - k]]
    };
    (vs.map(band), diff.map(band))
}
impl Board {
    fn append(&mut self, b: Self) {
        for j in 0..2 {
            self.p[j].merge(&b.p[j]);
            for i in 0..3 {
                self.groups[i][j].merge(&b.groups[i][j]);
            }
        }
        for j in 0..4 {
            self.sectors[j].add(&b.sectors[j]);
        }
        self.late_brier += b.late_brier;
        for (yr, t) in b.years {
            assert!(self.years.insert(yr, t).is_none());
        }
        for (k, blocks) in b.coarse {
            let bg = self
                .coarse
                .entry(k)
                .or_insert_with(|| vec![Block::default(); blocks.len()]);
            for (a, b) in bg.iter_mut().zip(blocks) {
                a.add(&b);
            }
        }
        self.issue.extend(b.issue);
    }
    fn report(&self, h: usize, period: &str, chosen: usize) -> Value {
        let names = names(chosen);
        let grid: Vec<Block> = self.coarse.values().flatten().cloned().collect();
        let mut total = Block::default();
        for b in &grid {
            total.add(b);
        }
        let n = total.n as f64;
        let (vs, diff) = intervals(&grid, chosen);
        let (yearly, _) = intervals(&self.years.values().cloned().collect::<Vec<_>>(), chosen);
        let mut ids = (0..grid.len()).collect::<Vec<_>>();
        ids.sort_by_key(|&i| std::cmp::Reverse(grid[i].n));
        let omit = |j: usize, k: usize| {
            let mut s = total.g[j];
            let mut d = n;
            for &i in &ids[..k] {
                s -= grid[i].g[j];
                d -= grid[i].n as f64;
            }
            s / d
        };
        let mut gains = json!({});
        for j in 0..K {
            gains[&names[j]] = json!({"gain":total.g[j]/n,"range":vs[j],"yearRange":(self.years.len()>1).then_some(&yearly[j]),
 "withoutLargest":omit(j,1),"withoutTopTen":omit(j,10),"chosenMinus":(total.g[chosen]-total.g[j])/n,"pairedRange":diff[j]});
        }
        let mut years = json!({});
        for (yr, c) in &self.years {
            years[yr.to_string()] = c.report(&names);
        }
        let mut groups = json!({});
        for (j, k) in ["outside", "recent", "deep"].iter().enumerate() {
            let [a, b] = self.groups[j];
            groups[*k] =
                json!({"gain":(b.score()-a.score())/(a.events as f64),"Soon":a,"chosen":b});
        }
        let before = &self.p[0];
        let after = &self.p[1];
        let orig: Value = serde_json::from_slice(
            &fs::read(data::root().join(format!(
                "research/showcase/results/scores-{period}-{h}.json"
            )))
            .unwrap(),
        )
        .unwrap();
        let old = &orig["models"]["Soon"];
        assert_eq!(total.n, before.n.events);
        assert_eq!(total.n, old["counts"]["events"].as_u64().unwrap());
        assert_eq!(before.n.cells, old["counts"]["cells"].as_u64().unwrap());
        assert_eq!(before.hit, old["hit"].as_u64().unwrap());
        assert!((before.n.expected - old["counts"]["expected"].as_f64().unwrap()).abs() < 1e-4);
        assert!((before.n.score() - old["score"].as_f64().unwrap()).abs() < 1e-4);
        assert!(
            (before.brier / before.n.cells as f64 - old["brier"].as_f64().unwrap()).abs() < 1e-12
        );
        assert!((after.n.score() - before.n.score() - total.g[chosen]).abs() < 1e-4);
        json!({"days":h,"period":period,"chosen":names[chosen],"gains":gains,"blocks":grid.len(),"largest":grid[ids[0]].n,
 "Soon":before.report(),"forecast":after.report(),"delayedBrier":(after.brier+self.late_brier)/(before.n.cells as f64),
 "groups":groups,"years":years,"sectors":self.sectors.iter().map(|c|c.report(&names)).collect::<Vec<_>>()})
    }
}
pub fn run(h: usize, through: usize) -> Result<()> {
    let selection: Value = serde_json::from_slice(&fs::read(output("choice.json"))?)?;
    let chosen = (0..18)
        .find(|&k| fit::name(k) == selection["chosen"].as_str().unwrap())
        .unwrap();
    let phase = match through {
        2012 => "dev",
        2024 => "replay",
        2026 => "extension",
        _ => unreachable!(),
    };
    let geo = Geo::new()?;
    let mut board = Board::default();
    for part in parallel::map(&fit::years(through).collect::<Vec<_>>(), |&y| {
        window(&geo, h, y, chosen)
    }) {
        board.append(part);
    }
    save(
        output(&format!("scores-{phase}-{h}.json")),
        &board.report(h, phase, chosen),
    )?;
    save(output(&format!("issues-{phase}-{h}.json")), &board.issue)
}
