//! Compare frozen location distributions on two distinct sample spaces.
#[path = "../../robust/src/activity.rs"]
mod activity;
#[allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
mod features;
#[allow(dead_code)]
#[path = "../../atlas/src/geo.rs"]
mod geo;
mod geometry;
#[allow(dead_code)]
#[path = "../../atlas/src/grid.rs"]
mod grid;
mod hierarchy;
mod inputs;
mod kernel;
#[allow(dead_code)]
#[path = "../../conditional/src/learner.rs"]
mod previous;
#[path = "../../directional/src/report.rs"]
mod report;
mod score;
mod sequences;
#[allow(dead_code)]
#[path = "../../conditional/src/shape.rs"]
mod shape;
mod small;
use curved_patches::parallel;
use data::{root, Result};
use geometry::{Field, Mode};
use grid::Grid;
use inputs::{Baseline, Data, Space};
use previous::{normalize, Point, Task};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

const BANDS: usize = 240;
const ISSUE: i64 = 2024;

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

const PERMUTATIONS: usize = 999;
const FIRST_SEED: u64 = 800001;
fn names() -> Vec<String> {
    ["real", "history", "fixed", "summary"]
        .map(str::to_owned)
        .into_iter()
        .chain((1..=PERMUTATIONS).map(|i| format!("shuffle{i:03}")))
        .collect()
}
fn mode(i: usize) -> Mode {
    match i {
        0 | 3 => Mode::Real,
        1 | 2 => Mode::Flat,
        _ => Mode::Shuffle(FIRST_SEED + i as u64 - 4),
    }
}

fn global_data(
    grid: &Grid,
    rows: &[Event],
    targets: &[Event],
    issue: i64,
    law: &kernel::Kernel,
) -> Data {
    let prior: Value = serde_json::from_slice(
        &fs::read(root().join("research/robust/results/model.json")).unwrap(),
    )
    .unwrap();
    let stage = &prior["firstStage"][((issue - SECOND) / 2) as usize];
    let mut base = static_task(grid, rows, targets, issue, stage);
    // A common mixture for every arm. Historical quiet starts are the only
    // source locations in the convolution, even during replay.
    for (prior, k) in base.prior.iter_mut().zip(&law.map) {
        *prior = 0.85 * *prior + 0.15 * k;
    }
    normalize(&mut base.prior, grid.len());
    let group = (0..grid.len()).map(|i| inputs::region(grid, i)).collect();
    Data {
        base,
        group,
        tiles: features::globe(grid),
        groups: inputs::REGIONS,
        magnitudes: vec![],
        rapid: law.rapid.clone(),
    }
}
fn local_data(
    grid: &Grid,
    cases: &[sequences::Case],
    targets: &[Event],
    b: &[f64; 16],
    law: &kernel::Kernel,
) -> Data {
    let mut base = previous::caps(cases, b);
    let mut rapid = Vec::with_capacity(base.prior.len());
    for (q, case) in base.prior.chunks_exact_mut(100).zip(cases) {
        let (k, r) = law.active(targets[case.source].mag);
        rapid.extend(r);
        // Keep the history-derived directional variation within each ring.
        for window in inputs::RINGS.windows(2) {
            let range = window[0]..window[1];
            let a = q[range.clone()].iter().sum::<f64>();
            let b = k[range.clone()].iter().sum::<f64>();
            for p in &mut q[range] {
                *p *= 0.8 + 0.2 * b / a;
            }
        }
    }
    normalize(&mut base.prior, 100);
    let group = (0..cases.len() * 100)
        .map(|i| i / 100 * 5 + inputs::ring(i))
        .collect();
    Data {
        base,
        group,
        tiles: features::caps(grid, cases, targets),
        groups: cases.len() * 5,
        rapid,
        magnitudes: cases.iter().map(|c| targets[c.source].mag as f32).collect(),
    }
}

fn digest(fields: &[Field]) -> String {
    let mut h = Sha256::new();
    let mut chunk = Vec::with_capacity(8192);
    for f in fields {
        if f.mix == [0.; 3] {
            chunk.extend_from_slice(&[0u8; 104]);
        } else {
            for x in f.mix.into_iter().chain(f.summary).chain(f.fabric) {
                chunk.extend(x.to_le_bytes());
            }
            chunk.extend(f.stability.to_le_bytes());
            for s in f.sheets.into_iter().chain([f.broad]) {
                for x in [s.z, s.slope[0], s.slope[1], s.bend, s.reliability, s.weight] {
                    chunk.extend(x.to_le_bytes());
                }
            }
        }
        if chunk.len() >= 8000 {
            h.update(&chunk);
            chunk.clear();
        }
    }
    h.update(&chunk);
    format!("{:x}", h.finalize())
}
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn map_bytes(p: &[f64]) -> Vec<u8> {
    assert!(
        p.iter().all(|v| *v > 0. && v.is_finite()) && (p.iter().sum::<f64>() - 1.).abs() < 1e-6
    );
    p.iter().flat_map(|v| (*v as f32).to_le_bytes()).collect()
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Arm {
    global: hierarchy::Model,
    active: hierarchy::Model,
    fingerprint: String,
    map_hash: String,
    changed: Vec<usize>,
    supported: usize,
    double: usize,
}
fn distribution(i: usize, s: &Space, fields: &[Field], model: &hierarchy::Model) -> Vec<f64> {
    if (1..=3).contains(&i) {
        s.shared[i - 1].clone()
    } else {
        s.plan.predict(&s.inputs(fields), model)
    }
}
struct Fold {
    issue: i64,
    prep: geometry::Prepared,
    globe: Space,
    active: Space,
    small_static: hierarchy::Plan,
    small_active: Space,
}
struct End {
    prep: geometry::Prepared,
    globe: Space,
}

fn run_one(i: usize, folds: &[Fold], end: &End) -> (Arm, Vec<u8>) {
    let mut g = hierarchy::Roll::default();
    let mut a = hierarchy::Roll::default();
    let mut changed = vec![];
    if !(1..=3).contains(&i) {
        for w in folds {
            let (fields, n) = w.prep.evaluate(mode(i));
            changed.push(n);
            let x = w.globe.inputs(&fields);
            let init = w.small_static.pretrain(&x);
            g.advance(w.issue, &w.globe.plan, &x, false, init);
            let init = w
                .small_active
                .plan
                .pretrain(&w.small_active.inputs(&fields));
            a.advance(
                w.issue,
                &w.active.plan,
                &w.active.inputs(&fields),
                false,
                init,
            );
        }
    }
    let (fields, n) = end.prep.evaluate(mode(i));
    changed.push(n);
    let (global, active) = if (1..=3).contains(&i) {
        Default::default()
    } else {
        (g.finish(), a.finish())
    };
    let map = map_bytes(&distribution(i, &end.globe, &fields, &global));
    let m = Arm {
        global,
        active,
        changed,
        fingerprint: digest(&fields),
        map_hash: sha(&map),
        supported: fields.iter().filter(|s| s.sheets[0].weight > 0.).count(),
        double: fields.iter().filter(|s| s.sheets[1].weight > 0.).count(),
    };
    (m, if i < 4 { map } else { vec![] })
}

fn fit(limit: usize) -> Result<()> {
    let grid = Grid::new(BANDS);
    let rows = catalog()?;
    let targets = targets()?;
    let earlier: Value = serde_json::from_slice(&fs::read(
        root().join("research/conditional/results/model.json"),
    )?)?;
    let issues: Vec<_> = (SECOND..=ISSUE).step_by(2).collect();
    let data = parallel::map(&issues, |&issue| {
        let fold = &earlier["folds"][((issue - 2000) / 2) as usize];
        assert_eq!(fold["historyThrough"], issue - 1);
        assert_eq!(fold["issue"], issue);
        let b: [f64; 16] = serde_json::from_value(fold["activeHistory"].clone()).unwrap();
        let (cases, starts) = if issue < ISSUE {
            sequences::cases(&grid, &rows, &targets, issue)
        } else {
            (vec![], 0)
        };
        assert_eq!(fold["matched"], cases.len());
        let prep = geometry::prepare(&grid, &rows, issue);
        assert_eq!(fold["geometryEvents"], prep.eligible);
        let law = kernel::fit(&grid, &targets, issue);
        let global = global_data(&grid, &rows, &targets, issue, &law);
        let local = local_data(&grid, &cases, &targets, &b, &law);
        let aux = (issue < ISSUE).then(|| {
            let mut aux = small::prepare(&grid, &rows, issue);
            let caps = local_data(&grid, &aux.cases, &rows, &b, &law);
            aux.cases.clear();
            (aux, caps)
        });
        let trace = json!({"issue":issue,"historyThrough":issue-1,"events":global.base.y.iter().sum::<f64>()as usize,"matches":cases.len(),"starts":starts,"eligibleDepths":prep.eligible,"kernel":law.trace,"small":aux.as_ref().map(|(s,_)|&s.trace)});
        eprintln!("prepared {issue}");
        (issue, prep, global, local, b, trace, aux)
    });
    let mut global_base = Baseline::default();
    let mut active_base = Baseline::default();
    let mut trace = vec![];
    let mut folds = vec![];
    let mut end = None;
    let mut active_history = [0.; 16];
    for (issue, prep, global, local, b, t, aux) in data {
        trace.push(t);
        let flat = prep.evaluate(Mode::Flat).0;
        let actual = prep.evaluate(Mode::Real).0;
        if issue == ISSUE {
            assert!(local.base.y.is_empty());
            active_history = b;
            let globe = global.replay(&flat, &actual, &global_base.finish());
            end = Some(End { globe, prep });
        } else {
            let (sm, caps) = aux.unwrap();
            let (globe, small_static) =
                global_base.train_static(global, issue, &flat, &actual, &sm);
            let (active, small_active) =
                active_base.train_active(local, issue, &flat, &actual, caps);
            folds.push(Fold {
                issue,
                prep,
                globe,
                active,
                small_static,
                small_active,
            });
        }
    }
    let mut end = end.unwrap();
    eprintln!("training baselines complete");
    let folds = parallel_center(folds);
    inputs::center(&end.prep, &mut [&mut end.globe]);
    let order = names();
    let indices: Vec<_> = (0..limit.min(order.len())).collect();
    let done = std::sync::atomic::AtomicUsize::new(0);
    let start = std::time::Instant::now();
    let fitted = parallel::map(&indices, |&i| {
        let result = run_one(i, &folds, &end);
        let n = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        if n <= 5 || n.is_multiple_of(25) || n == indices.len() {
            eprintln!(
                "{n}/{} fitted ({:.1}s)",
                indices.len(),
                start.elapsed().as_secs_f64()
            );
        }
        result
    });
    if fitted.len() != order.len() {
        return Ok(());
    }
    let model = json!({
        "order":order,"issue":ISSUE,"cells":grid.len(),"trainingThrough":ISSUE-1,
        "targetsAtIssue":0,"folds":trace,"globalBase":global_base.finish(),
        "activeBase":active_base.finish(),"activeHistory":active_history,
        "features":[activity::BASE.to_vec(),activity::SEQUENCE.to_vec(),
                    activity::EXTRA.to_vec(),sequences::NAMES.to_vec()],
        "geometry":features::NAMES,"basis":inputs::BASIS,"referenceSeeds":inputs::REFS.collect::<Vec<_>>(),
        "firstSeed":FIRST_SEED,"arms":fitted.iter().map(|a|&a.0).collect::<Vec<_>>()
    });
    let dir = root().join("research/transfer/results");
    fs::create_dir_all(&dir)?;
    let maps = fitted.into_iter().flat_map(|a| a.1).collect();
    for (name, bytes) in [
        ("model.json", serde_json::to_vec(&model)?),
        ("maps.bin", maps),
    ] {
        let path = dir.join(name);
        if dir.join("freeze.json").exists() {
            if fs::read(path)? != bytes {
                return Err("Rebuild differs from frozen results".into());
            }
        } else {
            fs::write(path, bytes)?;
        }
    }
    Ok(())
}
fn parallel_center(folds: Vec<Fold>) -> Vec<Fold> {
    let slots: Vec<_> = folds.into_iter().map(std::sync::Mutex::new).collect();
    parallel::map(&slots, |s| {
        let mut w = s.lock().unwrap();
        let Fold {
            globe,
            active,
            small_active,
            prep,
            ..
        } = &mut *w;
        inputs::center(prep, &mut [globe, active, small_active]);
    });
    slots.into_iter().map(|s| s.into_inner().unwrap()).collect()
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [command] if command == "fit" => fit(usize::MAX),
        [command] if command == "benchmark" => fit(20),
        [command, path] if command == "score" => score::score(Path::new(path)),
        _ => Err("Use fit or score-transfer.mjs".into()),
    }
}
