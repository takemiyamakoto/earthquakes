//! Compare frozen location distributions on two distinct sample spaces.
#[path = "../../robust/src/activity.rs"]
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
mod learner;
mod report;
mod score;
mod sequences;
mod shape;
use curved_patches::parallel;
use data::{root, Result};
use grid::Grid;
use learner::*;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use shape::{Field, Mode};
use std::fs;
use std::path::Path;

const BANDS: usize = 240;
const ISSUE: i64 = 2024;
const START: i64 = 2000;
const SECOND: i64 = 2004;
const VALIDATE: i64 = 2016;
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

fn names() -> Vec<String> {
    ["real", "history", "fixed", "summary"]
        .map(str::to_owned)
        .into_iter()
        .chain((1..=99).map(|i| format!("shuffle{i:02}")))
        .chain(["horizontal", "base", "ungated", "muted"].map(str::to_owned))
        .collect()
}
fn mode(index: usize) -> Mode {
    match index {
        0 | 3 | 104..=106 => Mode::Real,
        1 | 2 | 103 => Mode::Flat,
        4..=102 => Mode::Shuffle(91000 + index as u64 - 3),
        _ => panic!("unknown treatment"),
    }
}

fn digest(fields: &[Field]) -> String {
    let mut h = Sha256::new();
    for f in fields {
        for x in f.mix.into_iter().chain(f.summary) {
            h.update(x.to_le_bytes());
        }
        for s in f.scales {
            for x in s
                .slope
                .into_iter()
                .chain([s.bend, s.reliability, s.fit])
                .chain(s.fabric)
            {
                h.update(x.to_le_bytes());
            }
        }
    }
    format!("{:x}", h.finalize())
}

fn active(cases: &[sequences::Case], fields: &[Field], model: &Model) -> Vec<f64> {
    predict(&caps(cases, &model.base), fields, model)
}

fn static_task(grid: &Grid, rows: &[Event], targets: &[Event], issue: i64, stage: &Value) -> Task {
    let path = root().join(format!(".cache/footprint/direct/{issue}.json"));
    let packet: Packet =
        serde_json::from_slice(&fs::read(path).expect("packet")).expect("direct prior");
    assert_eq!(packet.issue, issue);
    assert_eq!(stage["issue"], issue);
    assert_eq!(stage["firstTrainingThrough"], issue - 1);
    let b: [f64; 16] = serde_json::from_value(stage["baseWeights"].clone()).unwrap();
    let n = grid.len();
    assert_eq!(packet.prior.len(), n);
    let mut prior: Vec<_> = packet.prior.iter().map(|p| *p as f32 as f64).collect();
    assert!(prior.iter().all(|p| p.is_finite() && *p > 0.));
    let mut mass = vec![0.; n];
    let mut counts = vec![0; n];
    for e in targets
        .iter()
        .filter(|r| r.year >= issue && r.year < issue + 2)
    {
        let i = grid.index(e.lat, e.lon);
        counts[i] += 1;
        mass[i] += if e.independent { 1. } else { 0.5 };
    }
    assert_eq!(counts, packet.counts);
    let seen = counts.iter().sum::<usize>();
    assert_eq!(stage["targets"], seen);
    assert_eq!(seen == 0, issue == ISSUE);
    let before = &rows[..rows.partition_point(|e| e.year < issue)];
    let fields = activity::fields(grid, before, issue, &prior);
    let points = fields
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let gain = b
                .iter()
                .zip(f.base)
                .map(|(b, x)| b * x)
                .sum::<f64>()
                .clamp(-1.6, 1.6);
            prior[i] *= gain.exp();
            let common = std::array::from_fn(|j| match j {
                6 => gain as f32,
                7 => f.base[14] as f32,
                _ => f.sequence[j] as f32,
            });
            let sector = ((grid.latlon[i][1] + 180.).rem_euclid(360.) / 60.) as usize;
            Point {
                cell: i,
                sector,
                common,
                extra: f.extra.map(|x| x as f32),
                origin: [0.; 2],
                offset: [0.; 2],
            }
        })
        .collect();
    normalize(&mut prior, n);
    Task {
        points,
        prior,
        y: counts.into_iter().map(|x| x as f64).collect(),
        mass,
        size: n,
    }
}

struct Training {
    issue: i64,
    globe: Task,
    local: Task,
    field: shape::Prepared,
}
struct Fitted {
    global: Model,
    local: Model,
    changes: Vec<usize>,
    map: Vec<f32>,
}

fn fit() -> Result<()> {
    let grid = Grid::new(BANDS);
    let rows = catalog()?;
    let targets = targets()?;
    let previous: Value = serde_json::from_slice(&fs::read(
        root().join("research/robust/results/model.json"),
    )?)?;
    let issues: Vec<_> = (START..=ISSUE).step_by(2).collect();
    let mut trace = vec![];
    let mut past = vec![];
    let mut folds = vec![];
    let mut active_base = [0.; 16];
    let prepared = parallel::map(&issues, |&issue| {
        let (cases, starts) = if issue < ISSUE {
            sequences::cases(&grid, &rows, &targets, issue)
        } else {
            (vec![], 0)
        };
        let history = if issue < ISSUE {
            Some(local_history(&cases))
        } else {
            None
        };
        let common = (issue >= SECOND).then(|| {
            let stage = &previous["firstStage"][((issue - SECOND) / 2) as usize];
            let globe = static_task(&grid, &rows, &targets, issue, stage);
            let field = shape::prepare(&grid, &rows, issue);
            (globe, field)
        });
        eprintln!(
            "prepared {issue} with {starts} anchors, {} matches",
            cases.len()
        );
        (common, cases, starts, history)
    });
    for (issue, (common, cases, starts, history)) in issues.into_iter().zip(prepared) {
        if let Some((globe, field)) = common {
            assert_eq!(past.len() as i64 * 2 + START, issue);
            active_base = average(&past);
            let local = caps(&cases, &active_base);
            trace.push(json!({"issue":issue,"staticEvents":globe.y.iter().sum::<f64>() as usize,"eligibleStarts":starts,"matched":cases.len(),"geometryEvents":field.eligible,"historyThrough":issue-1,"activeHistory":active_base}));
            folds.push(Training {
                issue,
                globe,
                local,
                field,
            });
        } else {
            trace.push(json!({"issue":issue,"eligibleStarts":starts,"matched":cases.len()}));
        }
        if let Some(row) = history {
            past.push(row);
        }
    }
    let order = names();
    let indices: Vec<_> = (0..104).collect();
    let complete = std::sync::atomic::AtomicUsize::new(0);
    let mut forecasts = parallel::map(&indices, |&i| {
        let arm = Arm::at(i);
        let mut globe = Roll::default();
        let mut local = Roll::default();
        let mut changes = vec![];
        for w in &folds[..folds.len() - 1] {
            let (fields, n) = w.field.evaluate(mode(i));
            changes.push(n);
            globe.advance(w.issue, &w.globe, arm, &fields);
            local.advance(w.issue, &w.local, arm, &fields);
        }
        let end = folds.last().unwrap();
        assert_eq!(end.issue, ISSUE);
        assert!(end.local.y.is_empty());
        let (fields, n) = end.field.evaluate(mode(i));
        changes.push(n);
        let hash = digest(&fields);
        let global = globe.finish(arm, [0.; 16], hash.clone());
        let local = local.finish(arm, active_base, hash);
        let map = predict(&end.globe, &fields, &global)
            .into_iter()
            .map(|x| x as f32)
            .collect();
        let done = complete.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        if done <= 4 || done.is_multiple_of(10) || done == indices.len() {
            eprintln!("{done} of {} paired fits", indices.len());
        }
        Fitted {
            global,
            local,
            changes,
            map,
        }
    });
    // Frozen diagnostics to distinguish the common prior, forced geometry
    // and the real fit with only its six arrangement coefficients muted.
    let end = folds.last().unwrap();
    let (fields, _) = end.field.evaluate(Mode::Real);
    for name in &order[104..] {
        let mut global = forecasts[0].global.clone();
        let mut local = forecasts[0].local.clone();
        for m in [&mut global, &mut local] {
            match name.as_str() {
                "base" => m.shares = [[0.; 2]; 6],
                "ungated" => m.shares = [[0.5; 2]; 6],
                "muted" => {
                    for b in &mut m.coefficients {
                        b[10..].fill(0.);
                    }
                }
                _ => unreachable!(),
            }
        }
        let map = predict(&end.globe, &fields, &global)
            .into_iter()
            .map(|x| x as f32)
            .collect();
        forecasts.push(Fitted {
            global,
            local,
            changes: vec![0; folds.len()],
            map,
        });
    }
    assert_eq!(forecasts.len(), order.len());
    let model = json!({
      "order":order,"issue":ISSUE,"trainingThrough":ISSUE-1,"targetsAtIssue":0,"cells":grid.len(),"bands":BANDS,
      "folds":trace,"staticInputs":[activity::BASE.to_vec(),activity::SEQUENCE.to_vec(),activity::EXTRA.to_vec()],"sequenceInputs":sequences::NAMES,
      "active":forecasts.iter().map(|f|&f.local).collect::<Vec<_>>(),
      "static":forecasts.iter().map(|f|&f.global).collect::<Vec<_>>(),
      "changedDepthsByIssue":forecasts.iter().map(|f|&f.changes).collect::<Vec<_>>()
    });
    let dir = root().join("research/conditional/results");
    fs::create_dir_all(&dir)?;
    let binary: Vec<u8> = forecasts
        .iter()
        .flat_map(|f| f.map.iter().flat_map(|x| x.to_le_bytes()))
        .collect();
    for (name, bytes) in [
        ("model.json", serde_json::to_vec_pretty(&model)?),
        ("maps.bin", binary),
    ] {
        let path = dir.join(name);
        if dir.join("freeze.json").exists() && fs::read(&path)? != bytes {
            return Err("rebuild differs from frozen fit".into());
        }
        fs::write(path, bytes)?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [command] if command == "fit" => fit(),
        [command, path] if command == "score" => score::score(Path::new(path)),
        _ => Err("use fit or the score-conditional.mjs wrapper".into()),
    }
}
