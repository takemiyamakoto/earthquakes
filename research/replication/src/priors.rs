//! Rebuild the chronological shared priors using the same pre-issue packets
//! and the same training streams as Boundary. Outcome counts in each packet
//! only check alignment and update later issues.
//! Retain all three static baselines for the learned entry decision.
//! The competition fit sees each complete start, even without a match.
mod competition;
use super::*;
use crate::{
    geometry::{Field, Mode},
    inputs::{Baseline, Data},
    previous::{normalize, Point, Task},
};
pub use competition::{competition, Competition};
#[derive(Deserialize)]
struct Record {
    time: String,
    latitude: f64,
    longitude: f64,
    depth: Option<f64>,
    mag: f64,
}

pub fn catalog() -> Result<Vec<Event>> {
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
pub fn targets() -> Result<Vec<Event>> {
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

fn horizontal(prep: &geometry::Prepared) -> Vec<Field> {
    let mut flat = prep.evaluate(Mode::Flat).0;
    for f in &mut flat {
        if f.mix == [0.; 3] {
            *f = Field::default();
        }
    }
    flat
}

pub struct Annual {
    pub year: i64,
    pub map: Vec<f64>,
    pub history_map: Vec<f64>,
    pub fixed_map: Vec<f64>,
    pub eligible: usize,
    pub start_weights: Vec<f64>,
    pub active: Vec<f64>,
    pub starts: Vec<Start>,
    pub events: Vec<Obs>,
}

// Components of potentially overlapping search windows among matched
// starts only. Used for historical scoring, never as predictors.
fn start_weights(starts: &[&Event]) -> Vec<f64> {
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let point: Vec<_> = starts.iter().map(|e| geo::unit(e.lat, e.lon)).collect();
    let mut ids: Vec<_> = (0..starts.len()).collect();
    for (i, a) in starts.iter().enumerate() {
        for j in (0..i).rev() {
            let dt = a.time - starts[j].time;
            assert!(dt >= 0.);
            if dt > 30. {
                break;
            }
            if geo::arc(point[i], point[j]) <= 200. + 1e-8 {
                let left = root(&mut ids, j);
                let right = root(&mut ids, i);
                ids[right] = left;
            }
        }
    }
    let mut count = vec![0; ids.len()];
    for i in 0..ids.len() {
        ids[i] = root(&mut ids, i);
        count[ids[i]] += 1;
    }
    ids.iter().map(|&id| 1. / count[id] as f64).collect()
}

fn observations(grid: &Grid, events: &[Event], year: i64) -> Vec<Obs> {
    let times: [f64; 12] = std::array::from_fn(|i| data::civil(year, i as i64 + 1, 1) as f64);
    let events = &events
        [events.partition_point(|e| e.year < year)..events.partition_point(|e| e.year <= year)];
    let points: Vec<_> = events.iter().map(|e| geo::unit(e.lat, e.lon)).collect();
    let mut ids: Vec<_> = (0..events.len()).collect();
    fn find(ids: &mut [usize], mut i: usize) -> usize {
        while ids[i] != i {
            ids[i] = ids[ids[i]];
            i = ids[i];
        }
        i
    }
    for (i, e) in events.iter().enumerate() {
        for j in (0..i).rev() {
            if e.time - events[j].time > 30. {
                break;
            }
            if geo::arc(points[i], points[j]) <= 100. + 1e-8 {
                let a = find(&mut ids, i);
                let b = find(&mut ids, j);
                ids[a] = b;
            }
        }
    }
    let mut counts = vec![0; ids.len()];
    for i in 0..ids.len() {
        let k = find(&mut ids, i);
        ids[i] = k;
        counts[k] += 1;
    }
    events
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let cluster = ids[i];
            Obs {
                cell: grid.index(e.lat, e.lon),
                quiet: e.independent,
                month: times.partition_point(|&t| t <= e.time),
                cluster,
                weight: 1. / counts[cluster] as f64,
            }
        })
        .collect()
}

pub fn issued() -> Result<([Vec<f64>; 3], Value)> {
    let path = root().join("research/boundary/results");
    let b: Value = serde_json::from_slice(&fs::read(path.join("model.json"))?)?;
    assert_eq!(b["trainingThrough"], 2023);
    assert_eq!(b["targetsAtIssue"], 0);
    assert!(b["folds"]
        .as_array()
        .unwrap()
        .iter()
        .all(|f| f["priorFraction"] == 0.));
    let bytes = fs::read(path.join("maps.bin"))?;
    let width = b["cells"].as_u64().unwrap() as usize * 4;
    assert_eq!(bytes.len(), width * 4);
    let maps = std::array::from_fn(|j| {
        let part = &bytes[(j + 1) * width..(j + 2) * width];
        assert_eq!(sha(part), b["arms"][j + 1]["mapHash"]);
        part.chunks_exact(4)
            .map(|v| f32::from_le_bytes(v.try_into().unwrap()) as f64)
            .collect()
    });
    Ok((maps, b))
}

pub fn earlier(
    grid: &Grid,
    rows: &[Event],
    targets: &[Event],
    expected: &Value,
) -> Result<Vec<Annual>> {
    let old: Value = serde_json::from_slice(&fs::read(
        root().join("research/conditional/results/model.json"),
    )?)?;
    let issues: Vec<_> = (SECOND..ISSUE).step_by(2).collect();
    let mut maps = Baseline::default();
    let mut caps = Baseline::default();
    let mut years = Vec::new();
    let pairs = parallel::map(&issues, |&issue| {
        let fold = &old["folds"][((issue - 2000) / 2) as usize];
        assert_eq!(fold["historyThrough"], issue - 1);
        let b: [f64; 16] = serde_json::from_value(fold["activeHistory"].clone()).unwrap();
        let (cases, _) = sequences::cases(grid, rows, targets, issue);
        assert_eq!(fold["matched"], cases.len());
        let law = kernel::fit(grid, targets, issue);
        let prep = geometry::prepare_with_sources(grid, rows, issue, &[]);
        let flat = horizontal(&prep);
        let actual = prep.evaluate(Mode::Real).0;
        let global = global_data(grid, rows, targets, issue, &law);
        let active = local_data(grid, &cases, targets, &b, &law);
        let aux = small::prepare(grid, rows, issue);
        let small = local_data(grid, &aux.cases, rows, &b, &law);
        (issue, flat, actual, global, active, small, cases)
    });
    let mut hazard = competition(grid, targets, SECOND);
    for (issue, flat, actual, global, active, small, cases) in pairs {
        // advance() makes a prediction before either training update.
        let [history_map, fixed_map, map] = maps.train(issue, global, &flat, &actual, None).shared;
        let local = caps
            .train(issue, active, &flat, &actual, Some(small))
            .c
            .prior;
        for year in [issue, issue + 1] {
            let mut starts = vec![];
            let mut sources = vec![];
            let mut active = vec![];
            for (c, p) in cases.iter().zip(local.chunks_exact(100)) {
                // No labels for a December start whose horizon is still open
                // may enter the following January update.
                if c.year == year && targets[c.source].time + 30. < data::year(year + 1) {
                    assert!(targets[c.target].year == year);
                    starts.push(Start::new(c, targets, &hazard));
                    sources.push(&targets[c.source]);
                    active.extend(p);
                }
            }
            // Fitted from previous complete windows, updated after prediction.
            let (eligible, matched) = hazard.advance(targets, year);
            assert_eq!(matched, starts.len(), "Window {year}");
            years.push(Annual {
                eligible,
                start_weights: start_weights(&sources),
                history_map: history_map.clone(),
                fixed_map: fixed_map.clone(),
                year,
                map: map.clone(),
                events: observations(grid, targets, year),
                active,
                starts,
            });
        }
    }
    for (name, fit) in [("globalBase", maps.finish()), ("activeBase", caps.finish())] {
        let matched = json!(fit) == expected[name];
        if !matched {
            return Err(format!("{name} did not reproduce Boundary").into());
        }
    }
    Ok(years)
}

pub fn active_issued(
    grid: &Grid,
    history: &[Event],
    cases: &[sequences::Case],
    events: &[Event],
    model: &Value,
) -> Result<[Vec<f64>; 3]> {
    let b: [f64; 16] = serde_json::from_value(model["activeHistory"].clone())?;
    let law = kernel::fit(grid, &targets()?, ISSUE);
    let prep = geometry::prepare_with_sources(grid, history, ISSUE, &[]);
    let flat = horizontal(&prep);
    let actual = prep.evaluate(Mode::Real).0;
    let base = serde_json::from_value(model["activeBase"].clone())?;
    Ok(inputs::replay(
        local_data(grid, cases, events, &b, &law),
        &flat,
        &actual,
        &base,
    )
    .shared)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cluster_crosses_dateline_but_not_a_month_long_gap() {
        let events: Vec<_> = [(0., 179.9), (20., -179.9), (40., 179.9), (71., 179.9)]
            .into_iter()
            .map(|(dt, lon)| Event {
                year: 2016,
                time: data::year(2016) + dt,
                lat: 0.,
                lon,
                depth: None,
                mag: 5.,
                independent: false,
            })
            .collect();
        let obs = observations(&Grid::new(24), &events, 2016);
        assert_eq!(
            start_weights(&events.iter().collect::<Vec<_>>()),
            vec![1. / 3., 1. / 3., 1. / 3., 1.]
        );
        assert_eq!(obs[0].cluster, obs[2].cluster);
        assert_eq!(obs[0].weight, 1. / 3.);
        assert_eq!(obs[3].weight, 1.);
        assert_eq!(obs[3].month, 3);
    }
}
