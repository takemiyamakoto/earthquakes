//! Cross-fitted two-year location forecasts. This binary has no replay reader.
mod activity;
#[allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
#[allow(dead_code)]
#[path = "../../atlas/src/geo.rs"]
mod geo;
#[allow(dead_code)]
#[path = "../../atlas/src/grid.rs"]
mod grid;
mod learn;
mod shape;
use curved_patches::parallel;
use data::{root, Result};
use grid::Grid;
use learn::{Fit, Row, Window};
use serde::Deserialize;
use serde_json::{json, Value};
use std::fs;

const BANDS: usize = 240;
const ISSUE: i64 = 2024;
const START: i64 = 2000;
const SECOND: i64 = 2004;
const VALIDATE: i64 = 2016;
const BASE_STEPS: usize = 16;
const SEEDS: [u64; 9] = [701, 702, 703, 704, 705, 706, 707, 708, 709];

#[derive(Clone)]
pub struct Event {
    pub year: i64,
    pub time: f64,
    pub lat: f64,
    pub lon: f64,
    pub depth: Option<f64>,
    pub mag: f64,
    pub independent: bool,
}

// A causal proximity screen. Every earlier M4.8+ event can contribute,
// including those itself preceded by another one. Simultaneous events
// cannot affect one another, and Jan 1 never resets the 30-day window.
fn screen(rows: &mut [Event]) {
    let mut earlier = std::collections::VecDeque::new();
    for e in rows {
        if e.mag < 4.8 {
            continue;
        }
        let here = geo::unit(e.lat, e.lon);
        while earlier.front().is_some_and(|&(t, _)| t < e.time - 30.) {
            earlier.pop_front();
        }
        e.independent = !earlier
            .iter()
            .rev()
            .any(|&(t, p)| t < e.time && geo::arc(p, here) <= 100.);
        earlier.push_back((e.time, here));
    }
}

#[derive(Deserialize)]
struct Record {
    time: String,
    latitude: f64,
    longitude: f64,
    depth: Option<f64>,
    mag: f64,
}

fn catalog() -> Result<Vec<Event>> {
    let mut reader = csv::Reader::from_path(root().join(".cache/footprint/history.csv"))?;
    let mut events = vec![];
    for record in reader.deserialize::<Record>() {
        let r = record?;
        let year = r.time.get(..4).ok_or("time")?.parse::<i64>()?;
        if year >= ISSUE || !(r.mag >= 4. && r.latitude.abs() <= 90. && r.longitude.abs() <= 180.) {
            return Err("invalid or post-cutoff training record".into());
        }
        if year < 1900 {
            continue;
        }
        events.push(Event {
            year,
            time: data::timestamp(&r.time).ok_or("bad time")?,
            lat: r.latitude,
            lon: r.longitude,
            depth: r.depth,
            mag: r.mag,
            independent: false,
        });
    }
    if events.len() != 505197 || !events.windows(2).all(|a| a[0].time <= a[1].time) {
        return Err("expected the ordered history snapshot through 2023".into());
    }
    screen(&mut events);
    Ok(events)
}

// Only the pre-issue history-only prior from Direct is reused. Neither the
// Direct geometry nor any of the tuned Direct/Trust weights are loaded.
#[derive(Deserialize)]
struct Packet {
    issue: i64,
    prior: Vec<f64>,
    counts: Vec<usize>,
}
struct Common {
    first: Window,
    sequence: Vec<[f64; 6]>,
    extra: Vec<[f64; 8]>,
    base: Vec<f64>,
    track: Vec<f64>,
}

// The broader M4+ archive also contains reports outside the study's
// 0–700 km acquisition window. Use the canonical target snapshot, loading
// only the epicenter, timestamp and magnitude. Screen it separately.
#[derive(Deserialize)]
struct Target {
    time: String,
    latitude: f64,
    longitude: f64,
    mag: f64,
}
fn targets() -> Result<Vec<Event>> {
    let mut data = csv::Reader::from_path(root().join(".cache/footprint/geometry.csv"))?;
    let mut out = vec![];
    for r in data.deserialize::<Target>() {
        let e = r?;
        let year = e.time.get(..4).ok_or("time")?.parse::<i64>()?;
        if !(1990..ISSUE).contains(&year) || e.mag < 4.8 {
            return Err("invalid target".into());
        }
        out.push(Event {
            year,
            time: data::timestamp(&e.time).ok_or("time")?,
            lat: e.latitude,
            lon: e.longitude,
            mag: e.mag,
            depth: None,
            independent: false,
        });
    }
    assert_eq!(out.len(), 97910);
    assert!(out.windows(2).all(|s| s[0].time <= s[1].time));
    screen(&mut out);
    Ok(out)
}

fn prepare(grid: &Grid, rows: &[Event], targets: &[Event], issue: i64) -> Result<Common> {
    let path = root().join(format!(".cache/footprint/direct/{issue}.json"));
    let packet: Packet = serde_json::from_slice(&fs::read(path)?)?;
    let n = grid.len();
    assert_eq!(packet.issue, issue);
    assert_eq!(packet.prior.len(), n);
    // Match the published history map's precision.
    let prior: Vec<_> = packet.prior.into_iter().map(|v| v as f32 as f64).collect();
    assert!(prior.iter().all(|&v| v.is_finite() && v > 0.));
    assert!((prior.iter().sum::<f64>() - 1.).abs() < 1e-6);
    let before = &rows[..rows.partition_point(|e| e.year < issue)];
    let fields = activity::fields(grid, before, issue, &prior);
    let mut counts = vec![0; n];
    let mut isolated = vec![0; n];
    for e in targets[targets.partition_point(|e| e.year < issue)..]
        .iter()
        .take_while(|e| e.year < issue + 2)
        .filter(|e| e.mag >= 4.8)
    {
        let i = grid.index(e.lat, e.lon);
        counts[i] += 1;
        isolated[i] += usize::from(e.independent);
    }
    if packet.counts != counts {
        return Err(format!("target count mismatch for {issue}").into());
    }
    assert_eq!(counts.iter().sum::<usize>() == 0, issue == ISSUE);
    let first = Window {
        issue,
        prior,
        counts,
        isolated,
        x: fields.iter().map(|f| f.base).collect(),
    };
    Ok(Common {
        first,
        sequence: fields.iter().map(|f| f.sequence).collect(),
        extra: fields.into_iter().map(|f| f.extra).collect(),
        base: vec![],
        track: vec![],
    })
}

fn previous(w: &Common, fit: Fit) -> Vec<f64> {
    fit.predict(&w.first, 1.)
}

// Stage one is fitted from zero for each origin. Error tracking is updated
// only after a forecast and its pre-issue features have been materialized.
fn cross_fit(windows: &mut [Common]) -> Vec<Value> {
    let mut trace = vec![];
    let n = windows[0].first.prior.len();
    let mut gain = vec![0.; n];
    let mut exposure = vec![0.; n];
    for i in 2..windows.len() {
        let issue = windows[i].first.issue;
        let train: Vec<_> = windows[..i].iter().map(|w| &w.first).collect();
        let mut fit = Fit::default();
        for step in 0..BASE_STEPS {
            fit.update(&train, issue, step, false);
        }
        let w = &mut windows[i];
        w.base = previous(w, fit);
        w.track = (0..n)
            .map(|j| (6_f64 * gain[j] / (8. + exposure[j])).clamp(-3., 3.))
            .collect();
        let seen = w.first.counts.iter().sum::<usize>();
        let prior = &w.first.prior;
        if issue < ISSUE {
            for j in 0..n {
                gain[j] += w.first.counts[j] as f64 * (w.base[j] / prior[j]).ln()
                    - seen as f64 * (w.base[j] - prior[j]);
                exposure[j] += seen as f64 * prior[j];
            }
        }
        trace.push(json!({"issue":issue,"firstTrainingThrough":issue-1,"firstTrainingPairs":i,"baseWeights":fit.0,"targets":seen,"independent":w.first.isolated.iter().sum::<usize>()}));
    }
    trace
}

fn correction(
    grid: &Grid,
    events: &[Event],
    w: &Common,
    mode: Option<shape::Mode>,
) -> (Window, Value) {
    let issue = w.first.issue;
    let (features, stats) = match mode {
        None => (w.extra.clone(), Value::Null),
        Some(m) => {
            let before = &events[..events.partition_point(|e| e.year < issue)];
            let (shape, summary) = shape::fields(grid, before, issue, m);
            assert!(summary.retained > 0 && summary.eligible <= before.len());
            (shape, json!(summary))
        }
    };
    assert_eq!(features.len(), grid.len());
    let x = features
        .into_iter()
        .enumerate()
        .map(|(i, extra)| {
            let mut row: Row = [0.; 16];
            row[..6].copy_from_slice(&w.sequence[i]);
            row[6] = 2. * (w.base[i] / w.first.prior[i]).ln();
            row[7] = w.track[i];
            row[8..].copy_from_slice(&extra);
            row.map(|v| {
                assert!(v.is_finite());
                v.clamp(-3., 3.)
            })
        })
        .collect();
    (
        Window {
            issue,
            x,
            prior: w.base.clone(),
            counts: w.first.counts.clone(),
            isolated: w.first.isolated.clone(),
        },
        stats,
    )
}

fn run(export: bool) -> Result<()> {
    let clock = std::time::Instant::now();
    let grid = Grid::new(BANDS);
    let events = catalog()?;
    let targets = targets()?;
    let stop = if export { ISSUE } else { ISSUE - 2 };
    let issues: Vec<_> = (START..=stop).step_by(2).collect();
    let mut common = parallel::map(&issues, |&issue| {
        prepare(&grid, &events, &targets, issue).map_err(|e| e.to_string())
    })
    .into_iter()
    .collect::<std::result::Result<Vec<_>, _>>()?;
    eprintln!(
        "{}s, prepared {} issues",
        clock.elapsed().as_secs(),
        common.len()
    );
    let trace = cross_fit(&mut common);
    let common = &common[2..];
    let end = common.partition_point(|w| w.first.issue < ISSUE);
    assert_eq!(end, 10);
    assert_eq!(common[0].first.issue, SECOND);
    assert_eq!(common.len(), end + usize::from(export));
    eprintln!(
        "{}s, cross-fitted shared first stage",
        clock.elapsed().as_secs()
    );
    let mut modes = vec![
        ("real".to_string(), Some(shape::Mode::Real)),
        ("history".to_string(), None),
        ("fixed".to_string(), Some(shape::Mode::Flat)),
    ];
    for (i, seed) in SEEDS.into_iter().enumerate() {
        modes.push((
            format!("shuffle{}", i + 1),
            Some(shape::Mode::Shuffle(seed)),
        ));
    }
    let mut models = serde_json::Map::new();
    let mut order = vec![];
    let mut bytes = vec![];
    let mut eligible = None;
    for (name, mode) in modes {
        let (windows, stats): (Vec<_>, Vec<_>) =
            parallel::map(common, |w| correction(&grid, &events, w, mode))
                .into_iter()
                .unzip();
        if mode.is_some() {
            let counts: Vec<_> = stats
                .iter()
                .map(|s| s["eligible"].as_u64().unwrap())
                .collect();
            if let Some(expected) = &eligible {
                assert_eq!(&counts, expected);
            } else {
                eligible = Some(counts);
            }
        }
        let train = &windows[..end];
        let (trials, selected) = learn::select(&grid, train);
        let choice = &trials[selected];
        eprintln!(
            "{}s, {name} validation, {} steps × {}, utility {:+.7}",
            clock.elapsed().as_secs(),
            choice.steps,
            choice.strength,
            choice.score
        );
        let mut spec = json!({"trials":trials,"selected":selected,"stats":stats});
        if export {
            let mut fit = Fit::default();
            let pairs: Vec<_> = train.iter().collect();
            for step in 0..choice.steps {
                fit.update(&pairs, ISSUE, step, true);
            }
            let p = fit.predict(&windows[end], choice.strength);
            spec["weights"] = json!(fit.0);
            assert_eq!(p.len(), grid.len());
            for v in p {
                let f = v as f32;
                assert!(f.is_finite() && f > 0.);
                bytes.extend_from_slice(&f.to_le_bytes());
            }
        }
        order.push(name.clone());
        models.insert(name, spec);
    }
    let model = json!({
        "bands":BANDS,"areas":learn::AREAS,"minimum":4.8,"issue":ISSUE,"through":ISSUE+1,
        "trainingThrough":VALIDATE-1,"validationThrough":ISSUE-1,"targetsAtIssue":common.get(end).map_or(0,|w|w.first.counts.iter().sum::<usize>()),
        "trainingIssues":(SECOND..VALIDATE).step_by(2).collect::<Vec<_>>(),
        "validationIssues":(VALIDATE..ISSUE).step_by(2).collect::<Vec<_>>(),
        "firstStage":trace,"order":order,"shuffleSeeds":SEEDS,"models":models,
        "baseFeatures":activity::BASE,"sequenceFeatures":activity::SEQUENCE,
        "forecastFeatures":["log first-stage adjustment times two","earlier local skill"],
        "geometryFeatures":shape::NAMES,"additionalHistory":activity::EXTRA
    });
    let dir = root().join("research/robust/results");
    let mut summary = serde_json::to_vec_pretty(&model)?;
    summary.push(b'\n');
    if !export {
        fs::write(root().join(".cache/footprint/robust-dev.json"), summary)?;
        return Ok(());
    }
    fs::create_dir_all(&dir)?;
    let locked = dir.join("lock.json").exists();
    for (name, content) in [("model.json", summary), ("maps.bin", bytes)] {
        let path = dir.join(name);
        if locked {
            if fs::read(path)? != content {
                return Err(format!("rebuild differs from frozen {name}").into());
            }
        } else {
            fs::write(path, content)?;
        }
    }
    eprintln!("{}s, completed", clock.elapsed().as_secs());
    Ok(())
}

fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("dev") => run(false),
        Some("fit") => run(true),
        _ => Err("use dev or fit".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn screen_handles_dates_magnitude_boundary_and_simultaneous_events() {
        let quake = |time: f64, lon: f64, mag: f64| Event {
            year: if time < 0. { 2009 } else { 2010 },
            time: data::year(2010) + time,
            lon,
            lat: 0.,
            mag,
            depth: None,
            independent: false,
        };
        let mut rows = [
            quake(-1., 179.9, 4.8),
            quake(0., -179.9, 4.8),
            quake(0., 0., 4.7),
            quake(1., 0., 5.),
            quake(1., 0., 5.),
            quake(30., -179.9, 5.),
            quake(31.01, 0., 5.),
        ];
        screen(&mut rows);
        assert_eq!(
            rows.map(|e| e.independent),
            [true, false, false, true, true, false, true]
        );
    }

    #[test]
    fn cross_fitted_map_cannot_depend_on_own_counts() {
        fn toy(issue: i64) -> Common {
            let mut counts = vec![0; 100];
            counts[3] = 10;
            counts[60] = 1;
            let x = (0..100)
                .map(|i| std::array::from_fn(|k| ((i + k * 7) as f64).sin()))
                .collect();
            Common {
                first: Window {
                    issue,
                    prior: vec![0.01; 100],
                    counts,
                    isolated: vec![0; 100],
                    x,
                },
                sequence: vec![],
                extra: vec![],
                base: vec![],
                track: vec![],
            }
        }
        let mut a = [toy(2000), toy(2002), toy(2004), toy(2006)];
        cross_fit(&mut a);
        let mut b = [toy(2000), toy(2002), toy(2004), toy(2006)];
        b[2].first.counts.swap(3, 93);
        cross_fit(&mut b);
        assert_eq!(a[2].base, b[2].base);
        assert_eq!(a[2].track, b[2].track);
        assert_ne!(a[3].track, b[3].track);
        assert_ne!(a[3].base, b[3].base);
    }

    #[test]
    fn recorded_design_agrees_with_search() {
        let p: Value = serde_json::from_str(include_str!("../design.json")).unwrap();
        assert_eq!(p["areas"], json!(learn::AREAS));
        assert_eq!(p["updates"], json!(learn::STEPS));
        assert_eq!(p["strengths"], json!(learn::SCALES));
        assert_eq!(p["shuffleSeeds"], json!(SEEDS));
        assert_eq!(p["baseUpdates"], BASE_STEPS);
        assert_eq!(p["issue"], ISSUE);
        assert_eq!(p["bands"], BANDS);
    }
}
