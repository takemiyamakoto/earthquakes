//! Cheap trials of the last stage, on 2000-2013.
//!
//! Everything a forest needs is in the cache, so a trial costs only the trees.
//! A forest trained on windows before o and read on window o after every few
//! trees gives the forecast of o for any number of trees, and the stopping
//! curve that later windows may use. No rule reads a window it forecasts.
use crate::data::Result;
use crate::fold::{likelihood, Row};
use crate::grid::Grid;
use crate::level::correct;
use crate::trees::{self, Shape, PLAIN};
use crate::trial::{
    cross_name, first_year, gain, kept, rows, shift_name, shifts, show, small_name, stored, Look,
    Seen, Spot, CHOSEN, LEVEL, TESTED, TRAINED,
};
use curved_patches::parallel;

/// Trees between readings.
const STEP: usize = 25;
const SEEDS: u64 = 4;
const HORIZONS: [f64; 3] = [1., 7., 30.];
/// Positions of two features. See `learn::FEATURES`.
const GROWTH: usize = 14;
const COUNT: usize = 19;
/// Position in a horizon's windows, which start in 1996, of the first scored.
const FIRST: usize = TESTED - TRAINED;

/// How trees see "learned growth". The pace behind it is fitted again before
/// every window, so its zero moves from one window to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Growth {
    Own,
    /// With the overall factor that was fitted beside it.
    Total,
    Gone,
}

/// One way to train the forests.
#[derive(Clone, Copy, Debug)]
struct Run {
    name: &'static str,
    shape: Shape,
    seed: u64,
    /// Years in which a row loses half its weight.
    fade: Option<f64>,
    /// Draw areas by quarter for each tree instead of rows.
    places: bool,
    /// Add what the other horizons' physics says of the same cell and issue.
    cross: bool,
    /// Of `cross`, keep only how far the other log counts lie from this one.
    apart: bool,
    growth: Growth,
    /// Train on forecasts issued at other times of the day or week too.
    phases: bool,
    /// Train on M4.8 and M4.9 earthquakes too, told apart by a feature.
    small: bool,
    /// Train on the rows of every horizon.
    pool: bool,
    /// Correct the level of the physics before the trees see it.
    leveled: bool,
    /// Windows just before a forecast that its forests never see. The number
    /// of trees is then the one `base` would use.
    skip: usize,
}
impl Run {
    fn needs(&self, days: f64, of: f64) -> bool {
        days == of || self.pool
    }
}
const BASE: Run = Run {
    name: "base",
    shape: PLAIN,
    seed: 100,
    fade: None,
    places: false,
    cross: false,
    apart: false,
    growth: Growth::Own,
    phases: false,
    small: false,
    pool: false,
    leveled: false,
    skip: 0,
};
fn runs() -> Vec<Run> {
    let shape = |name, shape| Run {
        name,
        shape,
        ..BASE
    };
    vec![
        BASE,
        Run {
            name: "reseed",
            seed: 100_100,
            ..BASE
        },
        shape("shallow", Shape { depth: 3, ..PLAIN }),
        shape("deep", Shape { depth: 5, ..PLAIN }),
        shape(
            "slow",
            Shape {
                rate: 0.025,
                most: 800,
                ..PLAIN
            },
        ),
        shape(
            "fine",
            Shape {
                least: 10.,
                ..PLAIN
            },
        ),
        shape(
            "coarse",
            Shape {
                least: 75.,
                ..PLAIN
            },
        ),
        Run {
            name: "places",
            places: true,
            ..BASE
        },
        Run {
            name: "fade 4",
            fade: Some(4.),
            ..BASE
        },
        Run {
            name: "fade 8",
            fade: Some(8.),
            ..BASE
        },
        Run {
            name: "pool",
            pool: true,
            ..BASE
        },
        Run {
            name: "pool reseed",
            pool: true,
            seed: 100_100,
            ..BASE
        },
        Run {
            name: "stale",
            skip: 1,
            ..BASE
        },
        Run {
            name: "leveled",
            leveled: true,
            ..BASE
        },
        Run {
            name: "cross",
            cross: true,
            ..BASE
        },
        Run {
            name: "total",
            growth: Growth::Total,
            ..BASE
        },
        Run {
            name: "no growth",
            growth: Growth::Gone,
            ..BASE
        },
        Run {
            name: "apart",
            cross: true,
            apart: true,
            ..BASE
        },
        Run {
            name: "total apart",
            cross: true,
            apart: true,
            growth: Growth::Total,
            ..BASE
        },
        Run {
            name: "small",
            small: true,
            ..BASE
        },
        Run {
            name: "phases",
            phases: true,
            ..BASE
        },
    ]
}

/// One horizon's cells, physics and rows for windows from 1996.
struct Held {
    days: f64,
    spots: Vec<Vec<Spot>>,
    seen: Vec<Seen>,
    rows: Vec<Vec<Row>>,
    /// The physics after its own level correction, and its rows.
    level: Vec<Vec<f64>>,
    leveled: Vec<Vec<Row>>,
    /// The same rows as the other horizons' physics sees them: their log
    /// counts and learned growth.
    cross: Vec<Vec<Vec<f64>>>,
    /// Forecasts issued at other times, by window. The last window has none.
    more: Vec<Vec<(Spot, Row)>>,
    /// How many times `more` repeats each window.
    shifts: usize,
    /// M4.8 and M4.9 earthquakes by window. The last window has none.
    small: Vec<Vec<(Spot, Row)>>,
}
/// Slow extra inputs, read only when a run needs them.
#[derive(Clone, Copy)]
struct Extra {
    cross: bool,
    phases: bool,
    small: bool,
}
impl Held {
    fn read(days: f64, extra: Extra, grid: &Grid) -> Self {
        let mut spots: Vec<Vec<Spot>> =
            kept(&format!("spots-{days}-2012"), || panic!("run dev first"));
        spots.drain(..TRAINED);
        let seen: Vec<Seen> = spots
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let year = first_year(i + TRAINED);
                let name = format!("{}-{days}-{year}-{}", CHOSEN.0, s.len());
                kept(&name, || panic!("run dev first"))
            })
            .collect();
        let own = spots
            .iter()
            .zip(&seen)
            .map(|(s, v)| rows(s, &v.count, &v.features))
            .collect();
        let lists: Vec<&[Spot]> = spots.iter().map(Vec::as_slice).collect();
        let counts: Vec<Vec<f64>> = seen.iter().map(|s| s.count.clone()).collect();
        let level = correct(grid, &lists, &counts, days, LEVEL);
        let leveled = spots
            .iter()
            .zip(&seen)
            .zip(&level)
            .map(|((s, v), c)| rows(s, c, &v.features))
            .collect();
        let year = |b: usize| first_year(b + TRAINED);
        let mut others = vec![vec![]; if extra.cross { spots.len() } else { 0 }];
        for (b, out) in others.iter_mut().enumerate() {
            *out = vec![vec![]; spots[b].len()];
            for from in HORIZONS.into_iter().filter(|d| *d != days) {
                let look: Look = kept(&cross_name(from, days, year(b)), || {
                    panic!("run cross first")
                });
                for (o, x) in out.iter_mut().zip(&look.1) {
                    o.extend([x[COUNT], x[GROWTH]]);
                }
            }
        }
        let more = (0..if extra.phases { spots.len() - 1 } else { 0 })
            .map(|b| {
                let mut out = vec![];
                for shift in shifts(days) {
                    let name = shift_name(days, year(b), shift);
                    let (s, look): (Vec<Spot>, Look) = kept(&name, || panic!("run shift first"));
                    let r = rows(&s, &look.0, &look.1);
                    out.extend(s.into_iter().zip(r));
                }
                out
            })
            .collect();
        let small = (0..if extra.small { spots.len() - 1 } else { 0 })
            .map(|b| {
                let (s, look): (Vec<Spot>, Look) =
                    kept(&small_name(days, year(b)), || panic!("run small first"));
                let r = rows(&s, &look.0, &look.1);
                s.into_iter().zip(r).collect()
            })
            .collect();
        Self {
            small,
            days,
            spots,
            seen,
            rows: own,
            level,
            leveled,
            cross: others,
            more,
            shifts: shifts(days).len(),
        }
    }
    /// The rows and physics counts that a run corrects.
    fn used(&self, run: &Run, b: usize) -> &[Row] {
        &(if run.leveled {
            &self.leveled
        } else {
            &self.rows
        })[b]
    }
    fn counts(&self, run: &Run, b: usize) -> &[f64] {
        if run.leveled {
            &self.level[b]
        } else {
            &self.seen[b].count
        }
    }
    /// The finished design's forests, before the level correction.
    fn forests(&self) -> Vec<Vec<f64>> {
        (FIRST..self.spots.len())
            .map(|b| {
                let year = first_year(b + TRAINED);
                let n = self.spots[b].len();
                let name = format!("{}-{}-{}-{year}-{n}", CHOSEN.1, CHOSEN.0, self.days);
                kept(&name, || panic!("run dev chosen first"))
            })
            .collect()
    }
}

/// The areas by quarter that the scores resample, numbered from zero.
fn places(grid: &Grid, spots: &[&Spot]) -> Vec<u32> {
    let wide = Grid::new(18);
    let mut ids = std::collections::BTreeMap::new();
    spots
        .iter()
        .map(|s| {
            let [lat, lon] = grid.latlon[s.cell];
            let key = wide.index(lat, lon) + 10_000 * (s.issue / 91.3125) as usize;
            let n = ids.len() as u32;
            *ids.entry(key).or_insert(n)
        })
        .collect()
}

/// The features of row `i` of window `b` as one run sees them.
fn seen(run: &Run, h: &Held, b: usize, i: usize) -> Vec<f64> {
    let mut x = steady(run, h, b, &h.rows[b][i].x);
    if run.apart {
        let own = h.rows[b][i].x[COUNT];
        x.extend(h.cross[b][i].iter().step_by(2).map(|v| v - own));
    } else if run.cross {
        x.extend(&h.cross[b][i]);
    }
    if run.pool {
        x.push(h.days.ln());
    }
    if run.small {
        x.push(LARGE);
    }
    x
}
/// The feature that tells the two sizes apart.
const LARGE: f64 = 1.;
const SMALL: f64 = 0.;

/// A row's own features, with learned growth as the run wants it.
fn steady(run: &Run, h: &Held, b: usize, x: &[f64]) -> Vec<f64> {
    let mut x = x.to_vec();
    match run.growth {
        Growth::Own => {}
        Growth::Total => x[GROWTH] += h.seen[b].pace.map_or(0., |p| p[3]),
        Growth::Gone => x[GROWTH] = 0.,
    }
    x
}

/// Rows from windows before `o`, each with its area and quarter if asked.
fn training<'a>(run: &Run, grid: &Grid, held: &[&'a Held], o: usize) -> (Vec<Row>, Vec<u32>) {
    let (mut out, mut from) = (vec![], vec![]);
    let start = crate::data::year(first_year(o + TRAINED));
    for h in held {
        let parts = 1 + if run.phases { h.shifts } else { 0 };
        let share = 1. / (held.len() * parts) as f64;
        let mut add = |s: &'a Spot, r: &Row, x| {
            let issue = s.issue;
            assert!(issue + h.days <= start, "a row reaches into its forecast");
            let fade = |years| 0.5_f64.powf((start - issue) / (365.2425 * years));
            let w = share * run.fade.map_or(1., fade);
            out.push(Row {
                x,
                hit: w * r.hit,
                mass: w * r.mass,
            });
            from.push(s);
        };
        for b in 0..o - run.skip {
            for (i, (r, s)) in h.used(run, b).iter().zip(&h.spots[b]).enumerate() {
                add(s, r, seen(run, h, b, i));
            }
            if run.small {
                // A second forecast, of the smaller earthquakes. It shares the
                // control cells, scaled to expect as many in this window.
                let own = h.used(run, b).iter().zip(&h.spots[b]).enumerate();
                let hits = h.rows[b].iter().map(|r| r.hit).sum::<f64>();
                let ratio = h.small[b].len() as f64 / hits;
                let size = |mut x: Vec<f64>| {
                    *x.last_mut().expect("a size") = SMALL;
                    x
                };
                for (i, (r, s)) in own.filter(|v| v.1 .0.hit == 0.) {
                    let r = Row {
                        x: vec![],
                        hit: 0.,
                        mass: r.mass * ratio,
                    };
                    add(s, &r, size(seen(run, h, b, i)));
                }
                for (s, r) in &h.small[b] {
                    let mut x = steady(run, h, b, &r.x);
                    x.push(SMALL);
                    add(s, r, x);
                }
            }
            if run.phases {
                let more = h.more[b].iter();
                more.for_each(|(s, r)| add(s, r, steady(run, h, b, &r.x)));
            }
        }
    }
    let groups = if run.places {
        places(grid, &from)
    } else {
        vec![]
    };
    (out, groups)
}

/// Log corrections of window o after 0, STEP, 2 STEP, ... trees, averaged over
/// the forests, for every o from 1 on. The first list belongs to o = 1.
type Reading = Vec<Vec<f32>>;

fn readings(run: &Run, grid: &Grid, held: &[&Held], days: f64) -> Vec<Reading> {
    let name = |h: &Held, o: usize| {
        let year = first_year(o + TRAINED);
        format!("bench {}-{}-{year}-{}", run.name, h.days, h.spots[o].len())
    };
    // Forests that serve every horizon train on all. Others train on their own.
    let mine: Vec<&Held> = held
        .iter()
        .filter(|h| run.needs(days, h.days))
        .copied()
        .collect();
    let windows = mine[0].rows.len();
    let todo: Vec<usize> = (1 + run.skip..windows)
        .rev()
        .filter(|&o| mine.iter().any(|h| !stored(&name(h, o))))
        .collect();
    let mut jobs: Vec<(usize, u64)> = vec![];
    for &o in &todo {
        jobs.extend((0..SEEDS).map(|k| (o, run.seed + (o as u64) + 7919 * k)));
    }
    let found = parallel::map(&jobs, |&(o, seed)| {
        let (rows, groups) = training(run, grid, &mine, o);
        let rows: Vec<&Row> = rows.iter().collect();
        let read: Vec<Row> = mine
            .iter()
            .flat_map(|h| {
                h.rows[o].iter().enumerate().map(move |(i, r)| Row {
                    x: seen(run, h, o, i),
                    ..*r
                })
            })
            .collect();
        let read: Vec<&Row> = read.iter().collect();
        let columns: Vec<usize> = (0..read[0].x.len()).collect();
        let step = STEP * run.shape.most / PLAIN.most;
        trees::stages((&rows, &groups), &columns, &run.shape, seed, step, &read)
    });
    for (o, forests) in todo.iter().zip(found.chunks(SEEDS as usize)) {
        let mut from = 0;
        for h in &mine {
            let n = h.rows[*o].len();
            kept(&name(h, *o), || -> Reading {
                (0..forests[0].len())
                    .map(|s| {
                        (from..from + n)
                            .map(|i| {
                                let sum: f64 = forests.iter().map(|f| f[s][i]).sum();
                                ((sum / SEEDS as f64 * 1e5).round() / 1e5) as f32
                            })
                            .collect()
                    })
                    .collect()
            });
            from += n;
        }
    }
    (1..windows)
        .map(|o| {
            if o <= run.skip {
                return vec![];
            }
            let h = held.iter().find(|h| h.days == days).expect("loaded");
            kept(&name(h, o), || unreachable!("made above"))
        })
        .collect()
}

/// How the number of trees for a window follows from earlier windows.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stop {
    Shared,
    SharedScaled,
    Rolling,
    RollingScaled,
    All,
}
const STOPS: [(&str, Stop); 5] = [
    ("shared", Stop::Shared),
    ("shared, scaled", Stop::SharedScaled),
    ("rolling", Stop::Rolling),
    ("rolling, scaled", Stop::RollingScaled),
    ("all", Stop::All),
];

/// The stage to use for window `b`. `curves[o]` holds the likelihood of window
/// o by stage, and `before[o]` the events that trained it. Only windows before
/// `b` may be read.
fn stage(stop: Stop, curves: &[Vec<f64>], before: &[f64], b: usize) -> usize {
    let most = curves[1].len() - 1;
    let best = |f: &dyn Fn(usize) -> f64| -> usize {
        (0..=most).fold(0, |a, s| if f(s) > f(a) { s } else { a })
    };
    let last = || best(&|s| curves[b - 1][s]);
    match stop {
        Stop::Shared => last(),
        Stop::SharedScaled => {
            let n = last() as f64 * before[b] / before[b - 1];
            (n.round() as usize).min(most)
        }
        Stop::Rolling => best(&|s| (1..b).map(|o| curves[o][s]).sum()),
        Stop::RollingScaled => best(&|s| {
            (1..b)
                .map(|o| {
                    let at = s as f64 * before[o] / before[b];
                    let (i, w) = (at as usize, at.fract());
                    let next = curves[o][(i + 1).min(most)];
                    curves[o][i] + w * (next - curves[o][i])
                })
                .sum()
        }),
        Stop::All => most,
    }
}

/// Scores of one horizon against the finished design.
struct Judge<'a> {
    grid: &'a Grid,
    days: f64,
    tested: Vec<&'a [Spot]>,
    /// The finished design before and after its level correction.
    raw: Vec<Vec<f64>>,
    goal: Vec<Vec<f64>>,
}
impl Judge<'_> {
    fn score(&self, a: &[Vec<f64>], b: &[Vec<f64>]) -> (usize, f64, [f64; 2]) {
        let a: Vec<&[f64]> = a.iter().map(Vec::as_slice).collect();
        let b: Vec<&[f64]> = b.iter().map(Vec::as_slice).collect();
        gain(self.grid, &self.tested, &a, &b)
    }
    fn print(&self, name: &str, counts: &[Vec<f64>], note: &str) {
        let level = correct(self.grid, &self.tested, counts, self.days, LEVEL);
        show(name, self.score(&level, &self.goal));
        let each: Vec<String> = (0..self.tested.len())
            .map(|i| {
                let (a, b) = (&level[i], &self.goal[i]);
                let g = gain(self.grid, &self.tested[i..=i], &[a], &[b]);
                format!("{} {:+.4}", first_year(i + TESTED), g.1)
            })
            .collect();
        println!("        by window: {}", each.join("  "));
        let g = self.score(counts, &self.raw);
        println!(
            "        forests alone {:+.4} [{:+.4}, {:+.4}]  {note}",
            g.1, g.2[0], g.2[1]
        );
    }
}

/// `only` lists runs. Names joined by + are averaged in the log.
pub fn run(days: f64, only: &[&str]) -> Result<()> {
    let grid = Grid::new(crate::places::BANDS);
    let all = runs();
    let groups: Vec<Vec<Run>> = only
        .iter()
        .map(|g| {
            let find = |n: &str| all.iter().find(|r| r.name == n).copied();
            let list: Option<Vec<Run>> = g.split('+').map(find).collect();
            list.ok_or_else(|| format!("no run called {g}").into())
        })
        .collect::<Result<_>>()?;
    let any = |f: &dyn Fn(&Run) -> bool| groups.iter().flatten().any(f);
    // Each horizon loads what the runs that use it ask for.
    let extra = |d: f64| Extra {
        cross: any(&|r| r.cross && r.needs(days, d)),
        phases: any(&|r| r.phases && r.needs(days, d)),
        small: any(&|r| r.small && r.needs(days, d)),
    };
    let load: Vec<f64> = HORIZONS
        .into_iter()
        .filter(|d| any(&|r| r.needs(days, *d)))
        .collect();
    let plain: Vec<Held> = load
        .iter()
        .map(|&d| Held::read(d, extra(d), &grid))
        .collect();
    let held: Vec<&Held> = plain.iter().collect();
    let h = held.iter().find(|h| h.days == days).ok_or("1, 7 or 30")?;
    let tested: Vec<&[Spot]> = h.spots[FIRST..].iter().map(Vec::as_slice).collect();
    let raw = h.forests();
    let judge = Judge {
        grid: &grid,
        days,
        goal: correct(&grid, &tested, &raw, days, LEVEL),
        tested,
        raw,
    };
    let before: Vec<f64> = (0..h.rows.len())
        .map(|o| h.rows[..o].iter().flatten().map(|r| r.hit).sum())
        .collect();
    println!("{days} days. Full pipeline over the next.md design, then forests alone.");
    for (title, group) in only.iter().zip(&groups) {
        // Logs of the forecast over the physics for each rule and window.
        let mut sums = vec![vec![vec![]; judge.tested.len()]; STOPS.len()];
        for r in group {
            let read = readings(r, &grid, &held, days);
            let guide = if r.skip > 0 {
                &readings(&BASE, &grid, &held, days)
            } else {
                &read
            };
            // Window 0 has no earlier window, so its curve stays empty.
            let mut curves = vec![vec![]];
            for (o, stages) in guide.iter().enumerate() {
                let rows: Vec<&Row> = h.used(r, o + 1).iter().collect();
                let of = |s: &Vec<f32>| {
                    let eta: Vec<f64> = s.iter().map(|v| f64::from(*v)).collect();
                    likelihood(&rows, &eta)
                };
                curves.push(stages.iter().map(of).collect());
            }
            println!("{}", r.name);
            for (o, c) in curves.iter().enumerate().skip(1) {
                let hits: f64 = h.rows[o].iter().map(|r| r.hit).sum();
                let text: Vec<String> = c
                    .iter()
                    .map(|v| format!("{:.1}", 1e3 * (v - c[0]) / hits))
                    .collect();
                let year = first_year(o + TRAINED);
                println!("    curve {year}, thousandths: {}", text.join(" "));
            }
            let step = STEP * r.shape.most / PLAIN.most;
            for ((name, stop), sum) in STOPS.into_iter().zip(&mut sums) {
                let at: Vec<usize> = (FIRST..h.rows.len())
                    .map(|b| stage(stop, &curves[..b], &before, b))
                    .collect();
                let trees: Vec<usize> = at.iter().map(|s| s * step).collect();
                println!("    {name}: {trees:?} trees");
                for ((i, s), sum) in at.iter().enumerate().zip(sum) {
                    let b = i + FIRST;
                    sum.resize(h.rows[b].len(), 0.);
                    let base = h.counts(r, b).iter().zip(&h.seen[b].count);
                    for ((v, l), (c, p)) in sum.iter_mut().zip(&read[b - 1][*s]).zip(base) {
                        *v += (f64::from(*l) + (c / p).ln()) / group.len() as f64;
                    }
                }
            }
        }
        for ((name, _), logs) in STOPS.into_iter().zip(&sums) {
            let counts: Vec<Vec<f64>> = logs
                .iter()
                .enumerate()
                .map(|(i, l)| {
                    let pairs = h.seen[i + FIRST].count.iter().zip(l);
                    pairs.map(|(c, l)| c * l.exp()).collect()
                })
                .collect();
            judge.print(&format!("{title}, {name}"), &counts, "");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::Span;

    #[test]
    fn a_stopping_rule_reads_only_earlier_windows() {
        // Later windows prefer far more trees. Nothing may follow them.
        let peak = |at: f64| -> Vec<f64> { (0..17).map(|s| -(s as f64 - at).powi(2)).collect() };
        let before = [0., 100., 200., 300., 400.];
        let early = [vec![], peak(2.), peak(4.)];
        let full = [early.as_slice(), &[peak(16.), peak(16.)]].concat();
        for (_, stop) in STOPS {
            assert_eq!(
                stage(stop, &early, &before, 3),
                stage(stop, &full, &before, 3)
            );
        }
        assert_eq!(stage(Stop::Shared, &early, &before, 3), 4);
        assert_eq!(stage(Stop::SharedScaled, &early, &before, 3), 6);
        assert_eq!(stage(Stop::Rolling, &early, &before, 3), 3);
        // Two trees for a hundred events and four for two hundred make six.
        assert_eq!(stage(Stop::RollingScaled, &early, &before, 3), 6);
        assert_eq!(stage(Stop::All, &early, &before, 3), 16);
    }

    /// Three windows of 7-day forecasts, two cells a week and one shift.
    fn held(late: f64) -> Held {
        let spot = |issue: f64, event: Option<usize>| Spot {
            cell: 5,
            issue,
            event,
            mass: f64::from(u8::from(event.is_none())),
            live: 1.,
            folded: 1.,
        };
        let start = |b: usize| crate::data::year(first_year(b + TRAINED));
        let weeks = |b: usize, shift: f64| -> Vec<Spot> {
            let span = Span::new(start(b) + shift, start(b + 1), 7.);
            let n = ((span.end - span.start) / 7.).round() as usize;
            (0..n)
                .map(|k| span.start + 7. * k as f64)
                .flat_map(|t| [spot(t, Some(1)), spot(t, None)])
                .collect()
        };
        // The one feature is the window, to show which windows were used.
        let row = |b: usize, s: &Spot| Row {
            x: vec![b as f64],
            hit: f64::from(u8::from(s.event.is_some())),
            mass: s.mass,
        };
        let spots: Vec<Vec<Spot>> = (0..3).map(|b| weeks(b, 0.)).collect();
        let rows = |b: usize, s: &[Spot]| -> Vec<Row> { s.iter().map(|s| row(b, s)).collect() };
        let mut more: Vec<Vec<(Spot, Row)>> = vec![];
        for b in 0..2 {
            let s = weeks(b, 3.);
            let r = rows(b, &s);
            more.push(s.into_iter().zip(r).collect());
        }
        let last = spot(start(2) - 7. + late, None);
        let r = row(1, &last);
        more[1].push((last, r));
        Held {
            days: 7.,
            rows: spots.iter().enumerate().map(|(b, s)| rows(b, s)).collect(),
            level: vec![],
            leveled: vec![],
            spots,
            seen: vec![],
            cross: vec![],
            more,
            shifts: 1,
            small: vec![],
        }
    }

    #[test]
    fn forests_train_on_earlier_windows_only() {
        let grid = Grid::new(20);
        let h = held(0.);
        let phases = Run {
            phases: true,
            ..BASE
        };
        for o in 1..3 {
            for run in [BASE, phases] {
                let (rows, _) = training(&run, &grid, &[&h], o);
                assert!(rows.iter().all(|r| r.x[0] < o as f64));
                assert!(rows.iter().any(|r| r.x[0] == o as f64 - 1.));
            }
        }
        // Every earthquake keeps a weight of about one however often its week
        // was forecast.
        let hits = |run: &Run| -> f64 {
            let (rows, _) = training(run, &grid, &[&h], 2);
            rows.iter().map(|r| r.hit).sum()
        };
        assert!((hits(&phases) / hits(&BASE) - 1.).abs() < 0.01);
    }

    #[test]
    fn small_earthquakes_say_where_and_not_how_many() {
        let mut h = held(0.);
        // Two small earthquakes a week in the first window, one in the second.
        h.small = (0..2)
            .map(|b| {
                let cells = h.spots[b].iter().zip(&h.rows[b]);
                let hits = cells.filter(|v| v.1.hit > 0.);
                let twice = hits.flat_map(|v| vec![v; 2 - b]);
                twice
                    .map(|(s, r)| {
                        let r = Row {
                            x: r.x.clone(),
                            ..*r
                        };
                        (s.clone(), r)
                    })
                    .collect()
            })
            .collect();
        let run = Run {
            small: true,
            ..BASE
        };
        let (rows, _) = training(&run, &Grid::new(20), &[&h], 2);
        let sum = |b: f64, size: f64| {
            let mine = rows.iter().filter(|r| r.x == [b, size]);
            mine.fold([0.; 2], |a, r| [a[0] + r.hit, a[1] + r.mass])
        };
        for b in [0., 1.] {
            let ([hit, mass], [small, less]) = (sum(b, LARGE), sum(b, SMALL));
            assert!((small / hit - (2. - b)).abs() < 1e-9);
            assert!((small / less - hit / mass).abs() < 1e-9);
        }
        assert!(rows.iter().all(|r| r.x[0] < 2.));
        // The forecast itself is always of the large ones.
        assert_eq!(seen(&run, &h, 2, 0), [2., LARGE]);
    }

    #[test]
    #[should_panic(expected = "a row reaches into its forecast")]
    fn a_week_that_runs_into_the_forecast_is_refused() {
        let run = Run {
            phases: true,
            ..BASE
        };
        training(&run, &Grid::new(20), &[&held(1.)], 2);
    }

    #[test]
    fn shifted_forecasts_stay_inside_their_window() {
        for days in HORIZONS {
            for shift in shifts(days) {
                for b in TRAINED..TRAINED + 9 {
                    let [a, z] = [b, b + 1].map(|b| crate::data::year(first_year(b)));
                    let span = Span::new(a + shift, z, days);
                    assert!(shift > 0. && shift < days);
                    assert!(span.end <= z && span.end > z - days, "{days} {shift}");
                    assert!(span.issue(z - 1e-6) >= a);
                }
            }
        }
    }
}
