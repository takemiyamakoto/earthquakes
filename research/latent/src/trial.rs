//! Rolling trials against the finished design in ../next.
//!
//! `latent dev <days> [names]` scores 2000-2013, the years used to choose a
//! design. `latent final <days> [names]` scores a chosen one through 2026.
//! `latent placebo <days> [names]` checks that nothing is found where there is
//! nothing to find.
//!
//! Rows, the reference count, the known features and the forests to beat are
//! read from .cache/next, where `next dev` and `next final` leave them. Every
//! log ratio here is relative to that design's physics, before its forests.
use crate::data::{root, threshold, year, Quake, Result};
use crate::fold::Row;
use crate::geo::{unit, R};
use crate::grid::Grid;
use crate::history::past;
use crate::lift::{tuned, Components, Matrix, Waves};
use crate::net::{self, Data, Shape, PLACES};
use crate::places::BANDS;
use crate::study::World;
use crate::trees::Grove;
use curved_patches::{parallel, rng::Rng};
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::json;
use std::path::PathBuf;

/// First window with rows, and the first in ../next. Two windows only train.
const FIRST: i64 = 1996;
const NEXT: i64 = 1992;
const TESTED: usize = 2;
const KNOWN: usize = 20;
/// Width of the waves that describe a place, km.
const REGION: f64 = 1000.;
/// Bump after changing how a net or another variant is fitted.
const VERSION: u32 = 1;

/// A row as ../next keeps it.
#[derive(Deserialize)]
struct Kept {
    cell: usize,
    issue: f64,
    event: Option<usize>,
    mass: f64,
    live: f64,
    folded: f64,
}
#[derive(Deserialize)]
struct Seen {
    count: Vec<f64>,
    features: Vec<Vec<f64>>,
}
fn read<T: DeserializeOwned>(path: PathBuf) -> std::result::Result<T, String> {
    let name = path.display().to_string();
    let bytes = std::fs::read(path).map_err(|e| format!("{name}: {e}. Run `next` first"))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("{name}: {e}"))
}

struct Spot {
    cell: usize,
    issue: f64,
    hit: bool,
    /// Expected events under the reference that a drawn cell stands for.
    mass: f64,
    /// Reference count in this cell.
    count: f64,
}
struct Window {
    start: i64,
    spots: Vec<Spot>,
    data: Data,
    /// Log ratios of the live model and of the forests in ../next.
    live: Vec<f64>,
    forest: Vec<f64>,
}

/// Replace every earthquake with one drawn from the reference itself, and set
/// the reference to the right total. Nothing is left to find, so a method that
/// still gains is fooling itself.
fn placebo(w: Window) -> Window {
    let mut rng = Rng::new(w.start as u64);
    let drawn: Vec<usize> = (0..w.spots.len()).filter(|&i| !w.spots[i].hit).collect();
    let hits = w.spots.len() - drawn.len();
    let mut sums = vec![];
    let mut total = 0.;
    for &i in &drawn {
        total += w.spots[i].mass;
        sums.push(total);
    }
    let picked = (0..hits).map(|_| {
        let u = rng.unit() * total;
        drawn[sums.partition_point(|s| *s <= u).min(drawn.len() - 1)]
    });
    let rows: Vec<usize> = picked.chain(drawn.iter().copied()).collect();
    let scale = hits as f64 / total;
    let mut data = w.data.pick(&rows);
    let spots: Vec<Spot> = rows
        .iter()
        .enumerate()
        .map(|(n, &i)| {
            let (s, hit) = (&w.spots[i], n < hits);
            let mass = if hit { 0. } else { s.mass * scale };
            (data.hit[n], data.mass[n]) = (f32::from(u8::from(hit)), mass as f32);
            data.crowd[n] = 1.;
            Spot {
                cell: s.cell,
                issue: s.issue,
                hit,
                mass,
                count: s.count * scale,
            }
        })
        .collect();
    let zero = vec![0.; rows.len()];
    Window {
        start: w.start,
        spots,
        data,
        live: zero.clone(),
        forest: zero,
    }
}

type Bins = (Vec<u32>, Vec<(u16, f32)>);
/// The binned past of every row, kept on disk because it is slow to gather.
fn pasts(
    spots: &[(usize, f64)],
    source: &Source,
    path: &std::path::Path,
) -> std::result::Result<Bins, String> {
    if let Ok(b) = std::fs::read(path) {
        let word = |b: &[u8]| -> [u8; 4] { b.try_into().unwrap() };
        let (from, bins) = b.split_at(4 * (spots.len() + 1));
        return Ok((
            from.chunks_exact(4)
                .map(|b| u32::from_le_bytes(word(b)))
                .collect(),
            bins.chunks_exact(6)
                .map(|b| {
                    (
                        u16::from_le_bytes([b[0], b[1]]),
                        f32::from_le_bytes(word(&b[2..])),
                    )
                })
                .collect(),
        ));
    }
    let sky = source
        .sky
        .get_or_init(|| Sky::new().map_err(|e| e.to_string()))
        .as_ref()?;
    let (mut from, mut bins) = (vec![0], vec![]);
    for &(cell, issue) in spots {
        bins.extend(past(
            &sky.events,
            &sky.lone,
            source.grid.latlon[cell],
            issue,
        ));
        from.push(bins.len() as u32);
    }
    let mut out: Vec<u8> = from.iter().flat_map(|v: &u32| v.to_le_bytes()).collect();
    for (b, n) in &bins {
        out.extend(b.to_le_bytes());
        out.extend(n.to_le_bytes());
    }
    // Written aside first, so that no other run reads half a file.
    let aside = path.with_extension(std::process::id().to_string());
    std::fs::write(&aside, out)
        .and_then(|()| std::fs::rename(&aside, path))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((from, bins))
}

fn window(
    kept: &[Kept],
    start: i64,
    days: f64,
    source: &Source,
) -> std::result::Result<Window, String> {
    let folder = root().join(".cache/next");
    let tail = format!("lean-{days}-{start}-{}-1.json", kept.len());
    let seen: Seen = read(folder.join(&tail))?;
    let tested = start >= FIRST + 2 * TESTED as i64;
    let forest: Vec<f64> = if tested {
        read(folder.join(format!("four forests, 20 features-{tail}")))?
    } else {
        vec![]
    };
    let ratio = |c: &[f64]| {
        c.iter()
            .zip(&seen.count)
            .map(|(a, b)| (a / b).ln())
            .collect()
    };
    let folded: Vec<f64> = kept.iter().map(|k| k.folded).collect();
    let waves = Waves::new(3, PLACES, REGION / R, 77);
    let wide = Grid::new(18);
    let mut data = Data {
        d: KNOWN,
        ..Default::default()
    };
    let mut crowds: std::collections::HashMap<(usize, u64), f32> = Default::default();
    let mut homes = vec![];
    for ((k, x), count) in kept.iter().zip(&seen.features).zip(&seen.count) {
        let at = source.grid.latlon[k.cell];
        let hit = f32::from(u8::from(k.event.is_some()));
        data.dense.extend(x.iter().map(|v| *v as f32));
        data.place.extend(waves.of(&unit(at[0], at[1])));
        data.hit.push(hit);
        data.mass.push((k.mass * count) as f32);
        homes.push((wide.index(at[0], at[1]), k.issue.to_bits()));
        *crowds.entry(homes[homes.len() - 1]).or_default() += hit;
    }
    let at: Vec<(usize, f64)> = kept.iter().map(|k| (k.cell, k.issue)).collect();
    let path = root().join(format!(
        ".cache/latent/past-{days}-{start}-{}.bin",
        kept.len()
    ));
    (data.from, data.bins) = pasts(&at, source, &path)?;
    data.crowd = homes.iter().map(|h| crowds[h]).collect();
    data.merge();
    let spots = kept
        .iter()
        .zip(&seen.count)
        .map(|(k, c)| Spot {
            cell: k.cell,
            issue: k.issue,
            hit: k.event.is_some(),
            mass: k.mass * c,
            count: *c,
        })
        .collect();
    let live = if tested { ratio(&folded) } else { vec![] };
    // Both forecasts start from the live ETAS, so its count must be there.
    assert!(kept.iter().all(|k| k.live > 0.));
    Ok(Window {
        start,
        spots,
        forest: ratio(&forest),
        live,
        data,
    })
}

/// The cells, and the catalog when something needs it.
struct Source {
    grid: Grid,
    sky: std::sync::OnceLock<std::result::Result<Sky, String>>,
}
/// Every earthquake, and which ones count as background.
struct Sky {
    events: Vec<Quake>,
    lone: Vec<bool>,
}
impl Sky {
    fn new() -> Result<Self> {
        let w = World::new()?;
        // One rule for background, from the years before any window.
        let cut = threshold(&w.near[..w.all.partition_point(|e| e.time < year(FIRST))]);
        Ok(Self {
            lone: w.near.iter().map(|v| *v > cut).collect(),
            events: w.all,
        })
    }
}

/// How a variant turns earlier windows into log ratios for the next.
#[derive(Clone, Debug)]
enum Kind {
    /// A learned encoder, averaged over several starts.
    Net(Shape),
    /// Random waves of the known features.
    Waves(usize),
    /// Forests on the known features and an encoder's channels.
    TreesNet(Shape),
    /// Forests on the known features and principal components of the past.
    TreesPast(usize),
}
const STARTS: u64 = 2;

fn variants() -> Vec<(&'static str, Kind)> {
    let base = Shape {
        k: 0,
        place: 0,
        hidden: 24,
        ridge: 3.,
        rich: false,
        calm: 0.,
        steps: 2000,
    };
    let of = |k: usize| Shape { k, ..base };
    vec![
        ("known", Kind::Net(base)),
        ("latent2", Kind::Net(of(2))),
        ("latent4", Kind::Net(of(4))),
        ("latent8", Kind::Net(of(8))),
        ("latent16", Kind::Net(of(16))),
        ("latent32", Kind::Net(of(32))),
        (
            "known s1000",
            Kind::Net(Shape {
                steps: 1000,
                ..base
            }),
        ),
        (
            "known s4000",
            Kind::Net(Shape {
                steps: 4000,
                ..base
            }),
        ),
        (
            "latent16 s1000",
            Kind::Net(Shape {
                steps: 1000,
                ..of(16)
            }),
        ),
        (
            "latent16 s4000",
            Kind::Net(Shape {
                steps: 4000,
                ..of(16)
            }),
        ),
        (
            "latent16 r10",
            Kind::Net(Shape {
                ridge: 10.,
                ..of(16)
            }),
        ),
        (
            "latent16 r30",
            Kind::Net(Shape {
                ridge: 30.,
                ..of(16)
            }),
        ),
        (
            "latent16 half",
            Kind::Net(Shape {
                calm: 0.5,
                ..of(16)
            }),
        ),
        ("latent16 place", Kind::Net(Shape { place: 4, ..of(16) })),
        (
            "latent16 rich",
            Kind::Net(Shape {
                rich: true,
                ..of(16)
            }),
        ),
        ("waves512", Kind::Waves(512)),
        ("trees latent8", Kind::TreesNet(of(8))),
        ("trees past8", Kind::TreesPast(8)),
    ]
}

/// Known features of row i.
fn known(w: &Window, i: usize) -> impl Iterator<Item = f64> + '_ {
    w.data.dense[i * KNOWN..(i + 1) * KNOWN]
        .iter()
        .map(|v| f64::from(*v))
}

/// Forests on known features plus others, fitted as in ../next.
fn trees(train: &[&Window], test: &Window, more: &dyn Fn(&Window) -> Vec<Vec<f64>>) -> Vec<f64> {
    let rows = |w: &Window| -> Vec<Row> {
        let z = more(w);
        w.spots
            .iter()
            .enumerate()
            .map(|(i, s)| Row {
                x: known(w, i).chain(z[i].iter().copied()).collect(),
                hit: f64::from(u8::from(s.hit)),
                mass: s.mass,
            })
            .collect()
    };
    let sets: Vec<Vec<Row>> = train.iter().map(|w| rows(w)).collect();
    let columns: Vec<usize> = (0..sets[0][0].x.len()).collect();
    let (check, early) = sets.split_last().expect("two or more windows");
    let early: Vec<&Row> = early.iter().flatten().collect();
    let check: Vec<&Row> = check.iter().collect();
    let grove = Grove::fit(&early, &check, &columns, 100 + train.len() as u64, 4);
    rows(test).iter().map(|r| grove.log(&r.x)).collect()
}

fn predict(kind: &Kind, train: &[&Window], test: &Window) -> Vec<f64> {
    let data: Vec<&Data> = train.iter().map(|w| &w.data).collect();
    match kind {
        Kind::Net(shape) => {
            let mut sum = vec![0.; test.spots.len()];
            for s in 0..STARTS {
                let net = net::fit(&data, *shape, 1 + s);
                sum.iter_mut()
                    .zip(net.logs(&test.data))
                    .for_each(|(a, b)| *a += b / STARTS as f64);
            }
            sum
        }
        Kind::Waves(count) => {
            // Known features in standard units, as they are, then as waves.
            let all = |c: usize| {
                train
                    .iter()
                    .flat_map(move |w| w.data.dense.iter().skip(c).step_by(KNOWN))
                    .map(|v| f64::from(*v))
            };
            let n = train.iter().map(|w| w.spots.len()).sum::<usize>() as f64;
            let scale: Vec<[f64; 2]> = (0..KNOWN)
                .map(|c| {
                    let m = all(c).sum::<f64>() / n;
                    [
                        m,
                        (all(c).map(|v| (v - m).powi(2)).sum::<f64>() / n)
                            .sqrt()
                            .max(1e-6),
                    ]
                })
                .collect();
            let waves = Waves::new(KNOWN, *count, 5., 11);
            let make = |w: &Window| {
                let mut m = Matrix {
                    d: KNOWN + count,
                    hit: w.data.hit.clone(),
                    mass: w.data.mass.clone(),
                    z: vec![],
                };
                for i in 0..w.spots.len() {
                    let z: Vec<f64> = known(w, i)
                        .zip(&scale)
                        .map(|(v, s)| ((v - s[0]) / s[1]).clamp(-4., 4.))
                        .collect();
                    m.z.extend(z.iter().map(|v| *v as f32));
                    // Waves have variance 1/count. Bring the sum to unit size.
                    m.z.extend(waves.of(&z).iter().map(|v| v * 3.));
                }
                m
            };
            let parts: Vec<Matrix> = train.iter().map(|w| make(w)).collect();
            tuned(&parts.iter().collect::<Vec<_>>(), &[100., 10., 1.]).logs(&make(test))
        }
        Kind::TreesNet(shape) => {
            let net = net::fit(&data, *shape, 1);
            trees(train, test, &|w: &Window| net.latents(&w.data))
        }
        Kind::TreesPast(k) => {
            let c = Components::new(&data, *k, 5);
            trees(train, test, &|w: &Window| {
                (0..w.spots.len()).map(|i| c.of(&w.data, i)).collect()
            })
        }
    }
}

type Logs = Vec<Vec<f64>>;
/// Gain in log score per event of log ratios `a` over `b`. Ranges resample
/// areas 1,100 km across by quarter. Each holds its earthquakes and the
/// difference in expected counts. With `once`, a cell counts once per issue
/// however many earthquakes it had, so no aftershock storm can decide a score.
fn gain(
    grid: &Grid,
    tested: &[&Window],
    a: &[Vec<f64>],
    b: &[Vec<f64>],
    once: bool,
) -> (usize, f64, [f64; 2]) {
    let wide = Grid::new(18);
    let mut sums: std::collections::BTreeMap<usize, [f64; 2]> = Default::default();
    for ((t, a), b) in tested.iter().zip(a).zip(b) {
        let mut seen = std::collections::HashSet::new();
        for ((s, a), b) in t.spots.iter().zip(a).zip(b) {
            let [lat, lon] = grid.latlon[s.cell];
            let v = sums
                .entry(wide.index(lat, lon) + 10_000 * (s.issue / 91.3125) as usize)
                .or_default();
            if !s.hit {
                v[0] -= s.mass * (a.exp() - b.exp());
            } else if !once {
                v[0] += a - b;
                v[1] += 1.;
            } else if seen.insert((s.cell, s.issue.to_bits())) {
                // ln of the chance of one or more, less that of none.
                let odds = |l: f64| (-(-s.count * l.exp()).exp_m1()).ln() + s.count * l.exp();
                v[0] += odds(*a) - odds(*b);
                v[1] += 1.;
            }
        }
    }
    let blocks: Vec<[f64; 2]> = sums.into_values().collect();
    let n: f64 = blocks.iter().map(|b| b[1]).sum();
    let mean = blocks.iter().map(|b| b[0]).sum::<f64>() / n;
    let mut rng = Rng::new(3);
    let mut found: Vec<f64> = (0..2000)
        .map(|_| {
            let (mut g, mut m) = (0., 0.);
            for _ in 0..blocks.len() {
                let b = blocks[rng.below(blocks.len())];
                g += b[0];
                m += b[1];
            }
            g / m
        })
        .collect();
    found.sort_by(f64::total_cmp);
    (n as usize, mean, [found[50], found[1949]])
}

/// The mean log ratio of two forecasts.
fn blend(a: &Logs, b: &Logs) -> Logs {
    a.iter()
        .zip(b)
        .map(|(a, b)| a.iter().zip(b).map(|(a, b)| 0.5 * (a + b)).collect())
        .collect()
}

pub fn run(args: &[String]) -> Result<()> {
    let clock = std::time::Instant::now();
    let note = |s: &str| eprintln!("{:6.1} s  {s}", clock.elapsed().as_secs_f64());
    let mode = args.first().map_or("", String::as_str);
    let days: f64 = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(1.);
    let only: Vec<&str> = args.iter().skip(2).map(String::as_str).collect();
    let until = match mode {
        "dev" | "placebo" => 2012,
        "final" => 2026,
        _ => return Err("usage: latent dev|placebo|final <days> [variants]".into()),
    };
    let folder = root().join(".cache/latent");
    std::fs::create_dir_all(&folder)?;
    let source = Source {
        grid: Grid::new(BANDS),
        sky: Default::default(),
    };
    let grid = &source.grid;
    let kept: Vec<Vec<Kept>> =
        read(root().join(format!(".cache/next/spots-{days}-{until}-1.json")))?;
    let starts: Vec<i64> = (FIRST..=until).step_by(2).collect();
    let mut windows: Vec<Window> = parallel::map(&starts, |&s| {
        window(&kept[((s - NEXT) / 2) as usize], s, days, &source)
    })
    .into_iter()
    .collect::<std::result::Result<_, _>>()?;
    if mode == "placebo" {
        windows = windows.into_iter().map(placebo).collect();
    }
    note("windows");
    let chosen: Vec<(&str, Kind)> = variants()
        .into_iter()
        .filter(|v| only.is_empty() || only.contains(&v.0))
        .collect();
    // The largest fits start first.
    let mut jobs: Vec<(usize, usize)> = (TESTED..windows.len())
        .flat_map(|b| (0..chosen.len()).map(move |k| (b, k)))
        .collect();
    jobs.reverse();
    let mut found = parallel::map(&jobs, |&(b, k)| -> Vec<f64> {
        let (name, kind) = &chosen[k];
        let (w, n) = (&windows[b], windows[b].spots.len());
        let path = folder.join(format!(
            "{}-{name}-{days}-{}-{n}-{VERSION}.json",
            if mode == "placebo" { "placebo" } else { "next" },
            w.start
        ));
        if let Ok(v) = read(path.clone()) {
            return v;
        }
        let out = predict(kind, &windows[..b].iter().collect::<Vec<_>>(), w);
        if std::fs::write(&path, json!(out).to_string()).is_err() {
            eprintln!("could not cache {}", path.display());
        }
        out
    });
    found.reverse();
    note("fits");
    let mut sets: Vec<(String, Logs)> = vec![
        (
            "live".into(),
            windows[TESTED..].iter().map(|w| w.live.clone()).collect(),
        ),
        (
            "physics".into(),
            windows[TESTED..]
                .iter()
                .map(|w| vec![0.; w.spots.len()])
                .collect(),
        ),
        (
            "forests".into(),
            windows[TESTED..].iter().map(|w| w.forest.clone()).collect(),
        ),
    ];
    for (k, (name, _)) in chosen.iter().enumerate() {
        let logs = (0..windows.len() - TESTED)
            .map(|b| found[b * chosen.len() + k].clone())
            .collect();
        let both = blend(&logs, &sets[2].1);
        sets.push((name.to_string(), logs));
        sets.push((format!("{name} + forests"), both));
    }
    let periods: &[(&str, i64, i64)] = if until == 2012 {
        &[("2000-2013", 2000, 2014)]
    } else {
        &[
            ("2000-2013", 2000, 2014),
            ("2014-2025", 2014, 2026),
            ("2026", 2026, 2027),
        ]
    };
    for &(label, from, to) in periods {
        let ids: Vec<usize> = (TESTED..windows.len())
            .filter(|&b| (from..to).contains(&windows[b].start))
            .collect();
        let tested: Vec<&Window> = ids.iter().map(|&b| &windows[b]).collect();
        let part = |l: &Logs| -> Logs { ids.iter().map(|&b| l[b - TESTED].clone()).collect() };
        println!(
            "{label}, {days} days: gain over the forests, every event | each cell once | by window"
        );
        let goal = part(&sets[2].1);
        for (name, logs) in &sets {
            let l = part(logs);
            let [a, b] = [false, true].map(|once| {
                let g = gain(grid, &tested, &l, &goal, once);
                format!("{:+.4} [{:+.4}, {:+.4}]", g.1, g.2[0], g.2[1])
            });
            let each: Vec<String> = (0..ids.len())
                .map(|i| {
                    format!(
                        "{:+.3}",
                        gain(grid, &tested[i..=i], &l[i..=i], &goal[i..=i], false).1
                    )
                })
                .collect();
            println!("  {name:26} {a} | {b} | {}", each.join(" "));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three earthquakes in one cell on one day, one elsewhere, and two drawn
    /// cells that stand for four expected events.
    fn small() -> Window {
        let spot = |cell, hit| Spot {
            cell,
            issue: 9000.,
            hit,
            mass: if hit { 0. } else { 2. },
            count: 0.01,
        };
        let spots = vec![
            spot(5, true),
            spot(5, true),
            spot(5, true),
            spot(900, true),
            spot(5, false),
            spot(70, false),
        ];
        let n = spots.len();
        let data = Data {
            d: 1,
            dense: (0..n).map(|i| i as f32).collect(),
            place: vec![0.; n * PLACES],
            hit: spots.iter().map(|s| f32::from(u8::from(s.hit))).collect(),
            mass: spots.iter().map(|s| s.mass as f32).collect(),
            crowd: vec![1.; n],
            from: vec![0; n + 1],
            ..Default::default()
        };
        Window {
            start: 2000,
            spots,
            data,
            live: vec![0.; n],
            forest: vec![0.; n],
        }
    }

    #[test]
    fn a_storm_counts_once_and_extra_expected_events_cost() {
        let (grid, w) = (Grid::new(40), small());
        let zero = vec![vec![0.; 6]];
        // Twice the rate everywhere: ln 2 for each event, less four extra due.
        let twice = vec![vec![2_f64.ln(); 6]];
        let (n, g, _) = gain(&grid, &[&w], &twice, &zero, false);
        assert!(n == 4 && (g - (2_f64.ln() - 1.)).abs() < 1e-12);
        // Twice the rate only in the stormy cell.
        let storm = vec![w
            .spots
            .iter()
            .map(|s| if s.cell == 5 { 2_f64.ln() } else { 0. })
            .collect::<Vec<_>>()];
        let every = gain(&grid, &[&w], &storm, &zero, false).1;
        assert!((every - (3. * 2_f64.ln() - 2.) / 4.).abs() < 1e-12);
        let (n, once, _) = gain(&grid, &[&w], &storm, &zero, true);
        let odds = |v: f64| (1. - (-v).exp()).ln() + v;
        assert!(n == 2 && (once - (odds(0.02) - odds(0.01) - 2.) / 2.).abs() < 1e-9);
    }

    #[test]
    fn a_placebo_keeps_totals_and_draws_only_from_the_reference() {
        let w = placebo(small());
        let hits: Vec<&Spot> = w.spots.iter().filter(|s| s.hit).collect();
        assert_eq!(hits.len(), 4);
        assert!(hits.iter().all(|s| s.cell != 900));
        assert!((w.spots.iter().map(|s| s.mass).sum::<f64>() - 4.).abs() < 1e-9);
        assert!(w.data.dense[..4].iter().all(|v| *v >= 4.));
    }
}
