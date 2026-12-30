//! Compare frozen location distributions on two distinct sample spaces.
#[path = "../../robust/src/activity.rs"]
mod activity;
#[path = "../../partition/src/balance.rs"]
mod balance;
mod clusters;
#[path = "../../partition/src/contrast.rs"]
mod contrast;
mod cutoff;
#[allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
#[path = "../../partition/src/displacement.rs"]
mod displacement;
mod ensemble;
mod horizontal;
const EXPERTS: [&str; 8] = [
    inputs::EXPERTS[0],
    inputs::EXPERTS[1],
    inputs::EXPERTS[2],
    inputs::EXPERTS[3],
    inputs::EXPERTS[4],
    inputs::EXPERTS[5],
    inputs::EXPERTS[6],
    "cutoff",
];
#[allow(dead_code)]
#[path = "../../transfer/src/features.rs"]
mod features;
#[allow(dead_code)]
#[path = "../../atlas/src/geo.rs"]
mod geo;
#[path = "../../partition/src/geometry.rs"]
mod geometry;
#[allow(dead_code)]
#[path = "../../atlas/src/grid.rs"]
mod grid;
#[allow(dead_code)]
#[path = "../../transfer/src/hierarchy.rs"]
mod hierarchy;
#[path = "../../partition/src/inputs.rs"]
mod inputs;
#[allow(dead_code)]
#[path = "../../transfer/src/kernel.rs"]
mod kernel;
#[allow(dead_code)]
#[path = "../../transfer/src/inputs.rs"]
mod legacy;
#[allow(dead_code)]
#[path = "../../conditional/src/learner.rs"]
mod previous;
#[path = "../../directional/src/report.rs"]
mod report;
mod score;
#[allow(dead_code)]
#[path = "../../transfer/src/sequences.rs"]
mod sequences;
#[allow(dead_code)]
#[path = "../../conditional/src/shape.rs"]
mod shape;
#[allow(dead_code)]
#[path = "../../transfer/src/small.rs"]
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
        f.fingerprint(&mut chunk);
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
    global: ensemble::Model,
    active: ensemble::Model,
    law: displacement::Law,
    contrast: [contrast::Contrast; 2],
    cutoff: [cutoff::Cutoff; 2],
    fingerprint: String,
    map_hash: String,
    stage_hashes: Vec<String>,
    changed: Vec<usize>,
    supported: usize,
    double: usize,
    extended: usize,
    oriented: usize,
    reconstruction: geometry::DepthTrace,
}

struct Fold {
    issue: i64,
    prep: geometry::Prepared,
    globe: Space,
    active: Space,
    transport: displacement::Design,
    groups: [clusters::Groups; 2],
}

impl Fold {
    fn origin(&self) -> usize {
        self.globe.c.size + self.transport.static_count
    }
    fn inputs(
        &self,
        fields: &[Field],
        law: &displacement::Law,
    ) -> (inputs::Matrix, inputs::Matrix) {
        let (g, a) = self.transport.predict(fields, law);
        (
            self.globe.inputs(fields, &g, 0),
            self.active.inputs(fields, &a, self.origin()),
        )
    }
    fn adjusted(&self, fields: &[Field], arm: &Arm) -> (inputs::Matrix, inputs::Matrix) {
        let (mut g, mut a) = self.inputs(fields, &arm.law);
        arm.contrast[0].transform(self.issue, &self.globe.c, g.last_mut().unwrap());
        arm.contrast[1].transform(self.issue, &self.active.c, a.last_mut().unwrap());
        g.push(arm.cutoff[0].transform(self.issue, &self.globe.c, &g));
        if !self.active.c.prior.is_empty() {
            a.push(arm.cutoff[1].transform(self.issue, &self.active.c, &a));
        }
        (g, a)
    }
    fn matched(&mut self, laws: &mut [displacement::Law]) {
        assert!(self.issue < ISSUE);
        let seeds: Vec<_> = contrast::SEEDS.collect();
        let refs: Vec<_> = parallel::map(&seeds, |&seed| {
            let mut law = laws[(seed - seeds[0]) as usize];
            let (fields, _) = self.prep.evaluate(Mode::Shuffle(seed));
            let (mut g, mut a) = self.inputs(&fields, &law);
            self.transport.learn(&fields, &mut law);
            (g.pop().unwrap(), a.pop().unwrap(), law)
        });
        let (mut globe, mut active) = (vec![], vec![]);
        for ((g, a, law), state) in refs.into_iter().zip(laws) {
            *state = law;
            globe.push(g);
            active.push(a);
        }
        self.globe.pairs = contrast::Pairs::new(self.issue, &self.globe.c, &globe);
        self.active.pairs = contrast::Pairs::new(self.issue, &self.active.c, &active);
    }
    fn distribution(&self, i: usize, fields: &[Field], arm: &Arm) -> (Vec<f64>, Vec<f64>) {
        if (1..=3).contains(&i) {
            return (
                self.globe.shared[i - 1].clone(),
                self.active.shared[i - 1].clone(),
            );
        }
        let (g, a) = self.adjusted(fields, arm);
        let global = ensemble::predict(&self.globe.c, &g, &arm.global);
        let active = if self.active.c.prior.is_empty() {
            vec![]
        } else {
            ensemble::predict(&self.active.c, &a, &arm.active)
        };
        (global, active)
    }
    fn center(&mut self, laws: &mut [displacement::Law]) {
        let seeds: Vec<_> = inputs::REFS.collect();
        assert_eq!(seeds.len(), laws.len());
        let refs: Vec<_> = parallel::map(&seeds, |&seed| {
            let mut law = laws[(seed - seeds[0]) as usize];
            let (fields, _) = self.prep.evaluate(Mode::Shuffle(seed));
            let (g, a) = self.inputs(&fields, &law);
            if self.issue < ISSUE {
                self.transport.learn(&fields, &mut law);
            }
            (g, a, law)
        });
        let mut static_refs = vec![];
        let mut active_refs = vec![];
        for ((g, a, law), state) in refs.into_iter().zip(laws) {
            static_refs.push(g);
            active_refs.push(a);
            *state = law;
        }
        self.globe.center(static_refs.into_iter());
        self.active.center(active_refs.into_iter());
    }
}

fn run_one(i: usize, folds: &[Fold], end: &Fold) -> (Arm, Vec<u8>) {
    let mut g = ensemble::Roll::default();
    let mut a = ensemble::Roll::default();
    let mut law = displacement::Law::default();
    let mut contrast: [contrast::Contrast; 2] = Default::default();
    let mut cutoff: [cutoff::Cutoff; 2] = Default::default();
    let mut changed = vec![];
    let control = (1..=3).contains(&i);
    if !control {
        for w in folds {
            let (fields, n) = w.prep.evaluate(mode(i));
            changed.push(n);
            let (mut gx, mut ax) = w.inputs(&fields, &law);
            // Only the old coefficients can enter this issue's predictions.
            for ((x, space), fit) in [(&mut gx, &w.globe), (&mut ax, &w.active)]
                .into_iter()
                .zip(&mut contrast)
            {
                let previous = fit.clone();
                let x = x.last_mut().unwrap();
                fit.advance(w.issue, &space.pairs, x);
                previous.transform(w.issue, &space.c, x);
            }
            gx.push(cutoff[0].advance(w.issue, &w.globe.c, &gx));
            ax.push(cutoff[1].advance(w.issue, &w.active.c, &ax));
            // Predict the displacement with previous windows before updating it.
            g.advance(w.issue, &w.globe.c, &gx, &w.groups[0]);
            a.advance(w.issue, &w.active.c, &ax, &w.groups[1]);
            w.transport.learn(&fields, &mut law);
        }
    }
    let (fields, n, reconstruction) = end.prep.evaluate_with_trace(mode(i));
    changed.push(n);
    let grid = &fields[..end.globe.c.size];
    let mut arm = Arm {
        global: if control {
            Default::default()
        } else {
            g.finish(i == 0)
        },
        active: if control {
            Default::default()
        } else {
            a.finish(i == 0)
        },
        changed,
        cutoff,
        contrast,
        law,
        reconstruction,
        fingerprint: digest(&fields[..end.origin()]),
        map_hash: String::new(),
        stage_hashes: vec![],
        supported: grid.iter().filter(|s| s.sheets[0].weight > 0.).count(),
        double: grid.iter().filter(|s| s.sheets[1].weight > 0.).count(),
        extended: grid
            .iter()
            .filter(|s| s.mix == [0.; 3] && s.quad.support > 0.)
            .count(),
        oriented: grid.iter().filter(|s| s.quad.support > 0.).count(),
    };
    let map = if control {
        map_bytes(&end.distribution(i, &fields, &arm).0)
    } else {
        let (g, _) = end.adjusted(&fields, &arm);
        let m = &arm.global;
        arm.stage_hashes = [&m.original, &m.clustered]
            .map(|f| {
                sha(&map_bytes(&ensemble::predict(
                    &end.globe.c,
                    &g,
                    &m.variant(f),
                )))
            })
            .to_vec();
        map_bytes(&ensemble::predict(&end.globe.c, &g, m))
    };
    arm.map_hash = sha(&map);
    (arm, if i < 4 { map } else { vec![] })
}

fn horizontal(prep: &geometry::Prepared) -> Vec<Field> {
    let mut flat = prep.evaluate(Mode::Flat).0;
    for f in &mut flat {
        if f.mix == [0.; 3] {
            *f = Field::default();
        }
    }
    flat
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
        let law = kernel::fit(&grid, &targets, issue);
        let transport = displacement::prepare(&grid, &targets, issue, &cases, &targets, &law);
        assert_eq!(
            transport.sources.len(),
            transport.static_count + cases.len()
        );
        let prep = geometry::prepare_with_sources(&grid, &rows, issue, &transport.sources);
        assert_eq!(fold["geometryEvents"], prep.eligible);
        let global = global_data(&grid, &rows, &targets, issue, &law);
        let local = local_data(&grid, &cases, &targets, &b, &law);
        let small = (issue < ISSUE).then(|| {
            let aux = small::prepare(&grid, &rows, issue);
            (local_data(&grid, &aux.cases, &rows, &b, &law), aux.trace)
        });
        let trace = json!({"issue":issue,"historyThrough":issue-1,"events":global.base.y.iter().sum::<f64>()as usize,
            "matches":cases.len(),"starts":starts,"eligibleDepths":prep.eligible,"kernel":law.trace,
            "small":small.as_ref().map(|(_,t)|t),"displacement":transport.trace,"staticSources":transport.static_count});
        let groups = if issue < ISSUE {
            [
                clusters::static_groups(&grid, &targets, issue),
                clusters::active_groups(&cases, &targets, issue),
            ]
        } else {
            Default::default()
        };
        let history_features = if issue < ISSUE {
            horizontal::features(&cases, &targets)
        } else {
            vec![]
        };
        eprintln!("prepared {issue}");
        (
            issue,
            prep,
            global,
            local,
            b,
            trace,
            transport,
            small.map(|(s, _)| s),
            groups,
            history_features,
        )
    });
    let mut global_base = Baseline::default();
    let mut active_base = Baseline::default();
    let mut trace = vec![];
    let mut folds = vec![];
    let mut active_history = [0.; 16];
    let mut references = vec![displacement::Law::default(); inputs::REFS.count()];
    let mut matched = vec![displacement::Law::default(); contrast::SEEDS.count()];
    let mut mix = balance::Mix::default();
    let mut bearing_history = ensemble::Roll::default();
    let mut history_cutoff = cutoff::Cutoff::default();
    for (issue, prep, global, local, b, mut t, transport, small, groups, mut hx) in data {
        t["clusters"] = json!(groups.each_ref().map(clusters::Groups::counts));
        t["priorFraction"] = json!(mix.fraction());
        let flat = horizontal(&prep);
        let actual = prep.evaluate(Mode::Real).0;
        let (mut globe, active) = if issue == ISSUE {
            active_history = b;
            assert!(local.base.y.is_empty());
            (
                inputs::replay(global, &flat, &actual, &global_base.finish()),
                inputs::replay(local, &flat, &actual, &active_base.finish()),
            )
        } else {
            (
                global_base.train(issue, global, &flat, &actual, None),
                active_base.train(issue, local, &flat, &actual, small),
            )
        };
        mix.apply(issue, &mut globe, transport.prior());
        if issue < ISSUE {
            // Baselines use Transfer's original loss. Only residual fitting
            // receives region-month balanced outcomes.
            globe.c.mass = balance::training_weights(&grid, &targets, issue);
            let total = globe.c.mass.iter().sum::<f64>();
            assert!((total - globe.c.y.iter().sum::<f64>()).abs() < 1e-6);
            t["balancedMass"] = json!(total);
            hx.push(history_cutoff.advance(issue, &active.c, &hx));
            bearing_history.advance(issue, &active.c, &hx, &groups[1]);
        }
        trace.push(t);
        let mut fold = Fold {
            issue,
            prep,
            globe,
            active,
            groups,
            transport,
        };
        fold.center(&mut references);
        if issue < ISSUE {
            fold.matched(&mut matched);
        }
        folds.push(fold);
        eprintln!("centered {issue}");
    }
    let bearing_history = bearing_history.finish(true);
    let end = folds.pop().unwrap();
    assert_eq!(end.issue, ISSUE);
    if limit == 0 {
        return ensemble::stability::run(&folds);
    }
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
        "order":order,"issue":ISSUE,"cells":grid.len(),"trainingThrough":ISSUE-1,"targetsAtIssue":0,
        "folds":trace,"globalBase":global_base.finish(),"activeBase":active_base.finish(),"activeHistory":active_history,
        "features":[activity::BASE.to_vec(),activity::SEQUENCE.to_vec(),activity::EXTRA.to_vec(),sequences::NAMES.to_vec()],
        "experts":EXPERTS,"bearingHistory":bearing_history,"historyCutoff":history_cutoff,"displacement":displacement::NAMES,"geometry":features::NAMES,
        "mix":mix,"mixFraction":mix.fraction(),"contrastLaws":matched,"contrastSeeds":contrast::SEEDS.collect::<Vec<_>>(),
        "referenceLaws":references,"referenceSeeds":inputs::REFS.collect::<Vec<_>>(),"firstSeed":FIRST_SEED,
        "arms":fitted.iter().map(|a|&a.0).collect::<Vec<_>>()
    });
    // A new fit must preserve the upstream predictions and depth assignments.
    let previous: Value = serde_json::from_slice(&fs::read(
        root().join("research/partition/results/model.json"),
    )?)?;
    for key in [
        "globalBase",
        "activeBase",
        "activeHistory",
        "order",
        "mix",
        "referenceLaws",
        "contrastLaws",
    ] {
        assert_eq!(model[key], previous[key], "{key}");
    }
    for i in 0..order.len() {
        let (a, b) = (&model["arms"][i], &previous["arms"][i]);
        for key in ["changed", "law", "fingerprint", "contrast"] {
            assert_eq!(a[key], b[key], "{i} {key}");
        }
        if (1..4).contains(&i) {
            assert_eq!(a["mapHash"], b["mapHash"]);
            continue;
        }
        assert_eq!(a["stageHashes"][0], b["mapHash"], "original map {i}");
        for task in ["global", "active"] {
            for head in ["parent", "local"] {
                assert_eq!(
                    &a[task][head]["weights"].as_array().unwrap()[..7],
                    b[task][head]["weights"].as_array().unwrap()
                );
                assert_eq!(
                    &a[task]["original"][head].as_array().unwrap()[..7],
                    b[task][head]["factor"].as_array().unwrap()
                );
            }
        }
    }
    let dir = root().join("research/boundary/results");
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
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [command] if command == "fit" => fit(usize::MAX),
        [command] if command == "benchmark" => fit(24),
        [command] if command == "stability" => fit(0),
        [command, path] if command == "score" => score::score(Path::new(path)),
        _ => Err("Use fit, stability or score-boundary.mjs".into()),
    }
}
