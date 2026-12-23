//! How deep will the next earthquake at this epicenter be?
//!
//! The reference already sees every earlier earthquake, including the
//! sequence in progress. The question is what fitted sheets add to it.
//! `prepare` uses only events before a window opens. The rolling study, the
//! 2026 rehearsal and the 2027 test all call it and then `score`.
use crate::data::{full, pinned, proximity, read, root, threshold, year, Quake, Result};
use crate::depths::{blocks, contrast};
use crate::geo::arc;
use crate::score::{self, blend, column, mean, nearby, smear, Local, BINS};
use crate::world;
use curved_patches::{parallel, Mixture};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Depth profiles every model draws on.
const PARTS: usize = 4;
const LIVE: usize = 0;
const SEQUENCE: usize = 1;
const SHEETS: usize = 2;
const JOINT: usize = 3;

pub const MODELS: [(&str, &[usize]); 4] = [
    ("history", &[LIVE]),
    ("history+sequence", &[LIVE, SEQUENCE]),
    ("history+sequence+sheets", &[LIVE, SEQUENCE, SHEETS]),
    (
        "history+sequence+sheets+joint",
        &[LIVE, SEQUENCE, SHEETS, JOINT],
    ),
];
const CONTRASTS: [(usize, usize); 4] = [(1, 0), (2, 1), (3, 2), (3, 1)];
const GROUPS: [&str; 2] = ["isolated", "clustered"];

/// Candidates for the reference, chosen separately for each group.
const NEIGHBORS: [usize; 5] = [4, 8, 15, 30, 60];
const BLURS: [f64; 4] = [4., 7., 12., 20.];
const TUNING_EVENTS: usize = 1200;

/// Events with measured depths, and their positions in the whole catalog.
pub struct Book {
    all: Vec<Quake>,
    solid: Vec<Quake>,
    place: Vec<usize>,
    near: Vec<f64>,
}

impl Book {
    /// Proximity looks only backward, so one pass serves every window.
    pub fn new(all: Vec<Quake>) -> Self {
        let near = proximity(&all).into_iter().map(|p| p.1).collect();
        let place: Vec<usize> = (0..all.len()).filter(|&i| !pinned(all[i].depth)).collect();
        let solid = place.iter().map(|&i| all[i].clone()).collect();
        Self {
            all,
            solid,
            place,
            near,
        }
    }
    fn before(&self, time: f64) -> usize {
        self.solid.partition_point(|e| e.time < time)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Group {
    pub name: String,
    pub calibration_events: usize,
    pub neighbors: usize,
    pub blur_km: f64,
    /// One list per entry of `MODELS`, in the order of its parts.
    pub weights: Vec<Vec<f64>>,
}
impl Group {
    fn local(&self) -> Local {
        Local {
            neighbors: self.neighbors,
            blur: self.blur_km,
        }
    }
}

/// Everything needed to score a window, fixed before it opens.
#[derive(Serialize, Deserialize)]
pub struct Forecast {
    pub start_day: f64,
    pub training_events: usize,
    /// Log proximity above which an event counts as isolated.
    pub isolated_above: f64,
    pub groups: Vec<Group>,
    pub profile: Vec<f64>,
    pub sheets: Mixture,
}

fn normal(v: Vec<f64>) -> Option<Vec<f64>> {
    let s: f64 = v.iter().sum();
    (s > 1e-200 && s.is_finite()).then(|| v.into_iter().map(|x| x / s).collect())
}

/// Depths of recent neighbors, weighted by how likely each is to have
/// triggered this event. Constants are rounded from the published ETAS fits.
/// The second profile is broader and guides `JOINT`.
fn sequence(past: &[Quake], e: &Quake) -> [Vec<f64>; 2] {
    let (mut tight, mut broad) = (vec![0.; BINS], vec![0.; BINS]);
    for p in past.iter().rev() {
        let dt = e.time - p.time;
        if dt > 730. {
            break;
        }
        if pinned(p.depth) || (e.lat - p.lat).abs() * 111.2 > 300. {
            continue;
        }
        let r = arc(e.unit, p.unit);
        if r > 300. {
            continue;
        }
        let size = 100. * (0.9 * (p.mag - 5.)).exp();
        let w = (1.25 * (p.mag - 5.)).exp() * (1. + dt / 0.01).powf(-1.02) / size
            * (1. + r * r / size).powi(-2);
        smear(&mut tight, p.depth, 6., w);
        smear(&mut broad, p.depth, 20., w);
    }
    [tight, broad]
}

/// The four profiles for measured event `j`. Reads only earlier events.
fn parts(book: &Book, j: usize, local: Local, sheets: &Mixture, profile: &[f64]) -> [Vec<f64>; 4] {
    let e = &book.solid[j];
    let live = normal(nearby(&book.solid[..j], e, local)).unwrap_or(profile.to_vec());
    let [tight, broad] = sequence(&book.all[..book.place[j]], e);
    let shape = normal(column(sheets, e)).unwrap_or(profile.to_vec());
    let joint = normal(shape.iter().zip(&broad).map(|(a, b)| a * b).collect());
    [
        live.clone(),
        normal(tight).unwrap_or(live),
        shape.clone(),
        joint.unwrap_or(shape),
    ]
}

/// History setting with the best mean log score on calibration events.
fn tune(book: &Book, ids: &[usize], profile: &[f64]) -> Local {
    let sample: Vec<usize> = ids
        .iter()
        .copied()
        .step_by(ids.len().div_ceil(TUNING_EVENTS).max(1))
        .collect();
    let options: Vec<Local> = NEIGHBORS
        .iter()
        .flat_map(|&neighbors| BLURS.iter().map(move |&blur| Local { neighbors, blur }))
        .collect();
    let rows = parallel::map(&sample, |&j| {
        let e = &book.solid[j];
        let mut d: Vec<(f64, f64)> = book.solid[..j]
            .iter()
            .map(|t| (arc(t.unit, e.unit), t.depth))
            .collect();
        // Keep only what the widest option can reach.
        let last = NEIGHBORS[NEIGHBORS.len() - 1].min(d.len()) - 1;
        let reach = d
            .select_nth_unstable_by(last, |a, b| a.0.total_cmp(&b.0))
            .1
             .0
            .max(5.)
            * 4.
            / 1.5;
        d.retain(|p| p.0 <= reach);
        options
            .iter()
            .map(|&k| score::depth(&blend(&mut d, k), profile, e.depth).log)
            .collect::<Vec<_>>()
    });
    let total = |i: usize| rows.iter().map(|r| r[i]).sum::<f64>();
    let best = (0..options.len()).max_by(|&a, &b| total(a).total_cmp(&total(b)));
    options[best.unwrap()]
}

/// Mixture weights by expectation maximization, one pseudo-event per part.
fn weigh(chances: &[Vec<f64>]) -> Vec<f64> {
    let k = chances[0].len();
    let mut w = vec![1. / k as f64; k];
    for _ in 0..300 {
        let mut share = vec![1.; k];
        for c in chances {
            let s: f64 = c.iter().zip(&w).map(|(c, w)| c * w).sum();
            for i in 0..k {
                share[i] += c[i] * w[i] / s.max(1e-300);
            }
        }
        let s: f64 = share.iter().sum();
        w = share.into_iter().map(|v| v / s).collect();
    }
    w
}

/// Fix a forecast for a window opening at `start`. Weights come from
/// `calibrate..start`, scored with sheets fitted before `calibrate`. The
/// sheets are then refitted on everything before `start`.
pub fn prepare(
    book: &Book,
    calibrate: f64,
    start: f64,
    fit: impl Fn(&[Quake]) -> Mixture,
) -> Forecast {
    let (a, b) = (book.before(calibrate), book.before(start));
    let known = book.all.partition_point(|e| e.time < start);
    let isolated_above = threshold(&book.near[..known]);
    let (sheets, profile) = (fit(&book.solid[..a]), score::profile(&book.solid[..a]));
    let groups = GROUPS
        .iter()
        .enumerate()
        .map(|(g, name)| {
            let ids: Vec<usize> = (a..b)
                .filter(|&j| usize::from(book.near[book.place[j]] <= isolated_above) == g)
                .collect();
            assert!(!ids.is_empty(), "no {name} events to calibrate on");
            let local = tune(book, &ids, &profile);
            let chances = parallel::map(&ids, |&j| {
                let bin = (book.solid[j].depth as usize).min(BINS - 1);
                parts(book, j, local, &sheets, &profile)
                    .map(|p| 0.99 * p[bin] + 0.01 * profile[bin])
            });
            let weights = MODELS
                .iter()
                .map(|(_, used)| {
                    let rows: Vec<Vec<f64>> = chances
                        .iter()
                        .map(|c| used.iter().map(|&u| c[u]).collect())
                        .collect();
                    weigh(&rows)
                })
                .collect();
            Group {
                name: (*name).into(),
                calibration_events: ids.len(),
                neighbors: local.neighbors,
                blur_km: local.blur,
                weights,
            }
        })
        .collect();
    Forecast {
        start_day: start,
        training_events: b,
        isolated_above,
        groups,
        profile: score::profile(&book.solid[..b]),
        sheets: fit(&book.solid[..b]),
    }
}

pub struct Scored {
    pub event: Quake,
    pub group: usize,
    /// Within a week and two rupture lengths of an M6.5 or larger event.
    pub after_large: bool,
    pub depth: [score::Depth; MODELS.len()],
}

pub fn score(book: &Book, f: &Forecast, end: f64) -> Vec<Scored> {
    let ids: Vec<usize> = (book.before(f.start_day)..book.before(end)).collect();
    parallel::map(&ids, |&j| {
        let e = &book.solid[j];
        let i = book.place[j];
        let group = usize::from(book.near[i] <= f.isolated_above);
        let g = &f.groups[group];
        let p: [Vec<f64>; PARTS] = parts(book, j, g.local(), &f.sheets, &f.profile);
        let depth = std::array::from_fn(|m| {
            let mut mix = vec![0.; BINS];
            for (&u, w) in MODELS[m].1.iter().zip(&g.weights[m]) {
                mix.iter_mut().zip(&p[u]).for_each(|(a, b)| *a += w * b);
            }
            score::depth(&mix, &f.profile, e.depth)
        });
        let after_large = book.all[..i]
            .iter()
            .rev()
            .take_while(|q| e.time - q.time < 7.)
            .any(|q| q.mag >= 6.5 && arc(e.unit, q.unit) < 2. * 10_f64.powf(0.5 * q.mag - 1.8));
        Scored {
            event: e.clone(),
            group,
            after_large,
            depth,
        }
    })
}

/// Scores and paired differences for each group of events.
pub fn summarize(rows: &[&Scored]) -> Value {
    type Keep = fn(&Scored) -> bool;
    type Read = fn(&score::Depth) -> f64;
    let groups: [(&str, Keep); 5] = [
        ("isolated", |r| r.group == 0),
        ("clustered", |r| r.group == 1),
        ("all", |_| true),
        ("isolated, M5.5 and above", |r| {
            r.group == 0 && r.event.mag >= 5.5
        }),
        ("week after M6.5 and above", |r| r.after_large),
    ];
    let events: Vec<Quake> = rows.iter().map(|r| r.event.clone()).collect();
    let block = blocks(&events);
    let get = |m: usize, f: Read| -> Vec<f64> { rows.iter().map(|r| f(&r.depth[m])).collect() };
    let (log, crps): (Read, Read) = (|d| d.log, |d| -d.crps);
    json!(groups
        .iter()
        .map(|(name, keep)| {
            let kept: Vec<bool> = rows.iter().map(|r| keep(r)).collect();
            let pick = |v: Vec<f64>| {
                mean(
                    &v.iter()
                        .zip(&kept)
                        .filter(|(_, k)| **k)
                        .map(|(v, _)| *v)
                        .collect::<Vec<_>>(),
                )
            };
            let mut ranks = [0; 10];
            for (r, _) in rows.iter().zip(&kept).filter(|(_, k)| **k) {
                ranks[((r.depth[2].rank * 10.) as usize).min(9)] += 1;
            }
            json!({
                "events": name,
                "n": kept.iter().filter(|k| **k).count(),
                "scores": MODELS.iter().enumerate().map(|(m, (model, _))| json!({
                    "model": model,
                    "depth_log": pick(get(m, log)),
                    "depth_crps": -pick(get(m, crps)),
                    "depth_mae": pick(get(m, |d| d.error)),
                })).collect::<Vec<_>>(),
                "contrasts": CONTRASTS.iter().map(|&(a, b)| json!({
                    "added": MODELS[a].0,
                    "reference": MODELS[b].0,
                    "depth_log": contrast(&get(a, log), &get(b, log), &kept, &block),
                    "depth_crps": contrast(&get(a, crps), &get(b, crps), &kept, &block),
                })).collect::<Vec<_>>(),
                "sheet_model_calibration": ranks,
            })
        })
        .collect::<Vec<_>>())
}

fn sheets(events: &[Quake]) -> Mixture {
    world::pair(events).0
}

/// 1990 through December 21, 2026. Every event here has been inspected.
fn inspected() -> Result<Vec<Quake>> {
    let mut all = full()?;
    all.extend(read("data/confirm-2026.csv")?);
    Ok(all)
}

fn setting(f: &Forecast) -> Value {
    json!({"training_events": f.training_events, "patches": f.sheets.patches.len(), "isolated_above": f.isolated_above, "groups": f.groups})
}

pub fn study() -> Result<Value> {
    let book = Book::new(inspected()?);
    let mut windows = vec![];
    for y in (2002..=2026).step_by(2) {
        // The last window ends with the data, on December 21, 2026.
        let f = prepare(&book, year(y - 2), year(y), sheets);
        let rows = score(&book, &f, year(y + 2));
        eprintln!("forecast {y}: {} events", rows.len());
        windows.push((y, setting(&f), rows));
    }
    let table = |from: i64, to: i64| {
        summarize(
            &windows
                .iter()
                .filter(|w| (from..to).contains(&w.0))
                .flat_map(|w| &w.2)
                .collect::<Vec<_>>(),
        )
    };
    // One calendar year is what a yearly test would see.
    let years: Vec<Value> = (2002..=2026)
        .map(|y| {
            let rows: Vec<&Scored> = windows
                .iter()
                .flat_map(|w| &w.2)
                .filter(|r| r.event.time >= year(y) && r.event.time < year(y + 1))
                .collect();
            let events: Vec<Quake> = rows.iter().map(|r| r.event.clone()).collect();
            let logs = |m: usize| rows.iter().map(|r| r.depth[m].log).collect::<Vec<_>>();
            let gain = |g: usize, a: usize| {
                let keep: Vec<bool> = rows.iter().map(|r| r.group == g).collect();
                contrast(&logs(a), &logs(1), &keep, &blocks(&events))
            };
            json!({"year": y, "isolated": gain(0, 2), "clustered": gain(1, 3)})
        })
        .collect();
    Ok(json!({
        "models": MODELS.iter().map(|m| m.0).collect::<Vec<_>>(),
        "retrospective": table(2002, 2014),
        "inspected": table(2014, 2026),
        "rehearsal": table(2026, 2028),
        "years": years,
        "windows": windows.iter().map(|(y, s, r)| {
            json!({"start": y, "n": r.len(), "setting": s})
        }).collect::<Vec<_>>(),
    }))
}

/// Write the complete 2027 forecast, sheets included.
pub fn freeze(file: &str) -> Result<()> {
    let book = Book::new(inspected()?);
    let f = prepare(&book, year(2025), year(2027), sheets);
    std::fs::write(root().join(file), serde_json::to_string(&f)? + "\n")?;
    println!("{}", serde_json::to_string_pretty(&setting(&f))?);
    Ok(())
}

/// Score a frozen forecast on reserved events. The file also holds the last
/// days of 2026, which serve as history and are never scored.
pub fn confirm(frozen: &str, file: &str, end: f64) -> Result<Value> {
    let f: Forecast = serde_json::from_slice(&std::fs::read(root().join(frozen))?)?;
    let mut all = inspected()?;
    let fresh = read(file)?;
    let last = all.last().ok_or("no history")?.time;
    if fresh
        .iter()
        .any(|e| e.time <= last || e.time >= end || e.mag < 4.8)
    {
        return Err("reserved events fall outside the protocol's window or magnitude".into());
    }
    let events = fresh.iter().filter(|e| e.time >= f.start_day).count();
    all.extend(fresh);
    let rows = score(&Book::new(all), &f, end);
    Ok(json!({
        "events": events, "measured_depths": rows.len(), "start_day": f.start_day, "end_day": end,
        "setting": setting(&f), "groups": summarize(&rows.iter().collect::<Vec<_>>()),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{ecef, unit};
    use curved_patches::{mixture, rng::Rng, Shape, V3};

    fn quake(time: f64, lat: f64, lon: f64, depth: f64, mag: f64) -> Quake {
        Quake {
            id: String::new(),
            time,
            lat,
            lon,
            depth,
            mag,
            unit: unit(lat, lon),
            at: ecef(lat, lon, depth),
        }
    }

    // A slab dipping east. Every tenth event repeats the last one's place.
    fn slab(n: usize) -> Vec<Quake> {
        let mut r = Rng::new(5);
        let mut out: Vec<Quake> = vec![];
        for i in 0..n {
            let time = i as f64 * 3.;
            if i % 10 == 9 {
                let p = out[i - 1].clone();
                out.push(quake(time - 2.99, p.lat + 0.01, p.lon, p.depth + 1., 4.9));
                continue;
            }
            let (lat, lon) = (6. * r.unit() - 3., 3. * r.unit());
            let depth = 21.3 + 100. * lon + 8. * (r.unit() - 0.5);
            out.push(quake(time, lat, lon, depth, 5.2));
        }
        out
    }
    fn plain(events: &[Quake]) -> Mixture {
        let points: Vec<V3> = events.iter().map(|e| e.at).collect();
        mixture::select(&points, None, &world::config(Shape::Curved), None).unwrap()
    }

    #[test]
    fn mixture_weights_recover_the_generating_shares() {
        // Two parts that overlap, so no event reveals its source outright.
        let mut r = Rng::new(3);
        let rows: Vec<Vec<f64>> = (0..8000)
            .map(|_| {
                let from = if r.unit() < 0.7 { 0.8 } else { 0.3 };
                let hit = r.unit() < from;
                vec![if hit { 0.8 } else { 0.2 }, if hit { 0.3 } else { 0.7 }]
            })
            .collect();
        assert!((weigh(&rows)[0] - 0.7).abs() < 0.04, "{:?}", weigh(&rows));
    }

    #[test]
    fn sequence_depths_follow_measured_parents_and_skip_defaults() {
        let e = quake(10., 0., 0., 0., 5.);
        let past = [
            quake(1., 0.1, 0., 90.5, 5.),
            quake(9., 0., 0., 10., 7.),
            quake(9.5, 0.05, 0., 40.5, 6.),
        ];
        let [tight, broad] = sequence(&past, &e);
        let peak = (0..BINS).max_by(|&a, &b| tight[a].total_cmp(&tight[b]));
        assert_eq!(peak, Some(40));
        assert!(tight[10] < 0.01 * tight[40] && tight[90] > 0.);
        assert!(broad[20] / broad[40] > tight[20] / tight[40]);
        // Too old, or too far away, to belong to the sequence.
        assert!(sequence(&past, &quake(900., 0., 0., 0., 5.))[0]
            .iter()
            .all(|v| *v == 0.));
        assert!(sequence(&past, &quake(10., 8., 0., 0., 5.))[0]
            .iter()
            .all(|v| *v == 0.));
    }

    #[test]
    fn nothing_after_an_event_or_window_can_change_a_forecast() {
        let events = slab(900);
        let (cal, start) = (1500., 2100.);
        let whole = Book::new(events.clone());
        // Same past, but a different future at the same places.
        let cut = events.partition_point(|e| e.time < start);
        let mut other = events[..cut].to_vec();
        other.extend(
            events[cut..]
                .iter()
                .map(|e| quake(e.time, e.lat, e.lon, 600.5, 7.5)),
        );
        let changed = Book::new(other);
        let (a, b) = (
            prepare(&whole, cal, start, plain),
            prepare(&changed, cal, start, plain),
        );
        assert_eq!(a.groups, b.groups);
        assert_eq!(
            (a.isolated_above, &a.profile),
            (b.isolated_above, &b.profile)
        );
        assert_eq!(
            serde_json::to_string(&a.sheets).unwrap(),
            serde_json::to_string(&b.sheets).unwrap()
        );
        let j = whole.before(start) - 1;
        let local = a.groups[0].local();
        assert_eq!(
            parts(&whole, j, local, &a.sheets, &a.profile),
            parts(&changed, j, local, &a.sheets, &a.profile)
        );
    }

    #[test]
    fn sheets_help_isolated_events_on_a_known_slab_and_survive_saving() {
        let book = Book::new(slab(900));
        let f = prepare(&book, 1500., 2100., plain);
        assert!(f
            .groups
            .iter()
            .flat_map(|g| &g.weights)
            .all(|w| (w.iter().sum::<f64>() - 1.).abs() < 1e-9));
        let copy: Forecast = serde_json::from_str(&serde_json::to_string(&f).unwrap()).unwrap();
        let (rows, again) = (score(&book, &f, 1e9), score(&book, &copy, 1e9));
        for (a, b) in rows.iter().zip(&again) {
            assert!((a.depth[3].log - b.depth[3].log).abs() < 1e-9);
        }
        let gain = |g: usize| {
            mean(
                &rows
                    .iter()
                    .filter(|r| r.group == g)
                    .map(|r| r.depth[2].log - r.depth[1].log)
                    .collect::<Vec<_>>(),
            )
        };
        assert!(gain(0) > 0.1, "isolated {}", gain(0));
        assert!(gain(1) < gain(0), "clustered {}", gain(1));
    }
}
