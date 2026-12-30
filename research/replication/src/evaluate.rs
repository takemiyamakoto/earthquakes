//! Frozen 2024–25 replay. Target extraction, ranks, block assignments and
//! log decomposition follow Boundary. Each null is reported separately.
#[path = "../../partition/src/sensitivity.rs"]
mod sensitivity;
use crate::{
    data::{timestamp, year, Result},
    grid::Grid,
    inputs::{self, REGIONS, RINGS},
    map_bytes, maps, names, parallel, priors,
    report::{report, Record},
    sequences::{self, N},
    sha, spatial, train, Event, Start, BANDS, ISSUE,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::HashSet, fs, path::Path};
#[derive(Deserialize)]
struct Reading<'a> {
    time: &'a str,
    latitude: f64,
    longitude: f64,
    mag: f64,
    depth: f64,
}

// Scoring metadata never enters the sequence features or the geometry.
struct Mark {
    month: usize,
    cell: usize,
    first: bool,
    regular_depth: bool,
}

fn targets(grid: &Grid, project: &Path) -> Result<(Vec<Event>, Vec<Mark>)> {
    let mut reader = csv::Reader::from_path(project.join("data/catalog.csv"))?;
    let header = reader.headers()?.clone();
    if !header.iter().eq([
        "id",
        "time",
        "latitude",
        "longitude",
        "depth",
        "mag",
        "place",
    ]) {
        return Err("Unexpected evaluation catalog format".into());
    }
    let mut rows = Vec::new();
    for record in reader.records() {
        let record = record?;
        // Read the year before decoding any measurements. Use the preceding
        // year only for the 30-day screen at the start of the replay.
        let y: i64 = record[1].get(..4).ok_or("Missing year")?.parse()?;
        if !(ISSUE - 1..=ISSUE + 1).contains(&y) {
            continue;
        }
        let r: Reading<'_> = record.deserialize(Some(&header))?;
        let time = timestamp(r.time).ok_or("Invalid UTC observation time")?;
        let month: usize = r.time.get(5..7).ok_or("Missing month")?.parse()?;
        if !r.time.ends_with('Z')
            || !(1..=12).contains(&month)
            || !(year(y)..year(y + 1)).contains(&time)
            || !(-90. ..=90.).contains(&r.latitude)
            || !(-180. ..=180.).contains(&r.longitude)
            || !(0. ..=700.).contains(&r.depth)
            || !r.mag.is_finite()
        {
            return Err("Invalid evaluation observation".into());
        }
        if r.mag < 4.8 {
            continue;
        }
        let event = Event {
            time,
            year: y,
            lat: r.latitude,
            lon: r.longitude,
            mag: r.mag,
            depth: None,
            independent: false,
        };
        let mark = Mark {
            month,
            cell: grid.index(event.lat, event.lon),
            first: false,
            regular_depth: r.depth != 10.,
        };
        rows.push((event, mark));
    }
    // Stable input order resolves simultaneous reports consistently.
    rows.sort_by(|a, b| a.0.time.total_cmp(&b.0.time));
    let mut seen = HashSet::new();
    for (event, mark) in &mut rows {
        mark.first = seen.insert((event.year, mark.month, mark.cell));
    }
    let (mut events, marks): (Vec<_>, Vec<_>) = rows.into_iter().unzip();
    crate::screen(&mut events);
    Ok((events, marks))
}

// Use the observed location for resampling and the cell center for sectors.
// For a sequence these describe the start, even across a year boundary.
fn block(event: &Event, month: usize) -> usize {
    let quarter = (event.year - ISSUE) as usize * 4 + (month - 1) / 3;
    let lat = (((event.lat + 90.) / 5.) as usize).min(35);
    let lon = ((event.lon + 180.).rem_euclid(360.) / 5.) as usize;
    (quarter * 36 + lat) * 72 + lon
}

fn check(p: &[f64]) {
    assert!(p.iter().all(|&x| x.is_finite() && x > 0.));
    assert!(
        (p.iter().sum::<f64>() - 1.).abs() <= 1e-6,
        "Unnormalized forecast"
    );
}

// Decode once as issued. Neither normalize again nor use the original f64s.
fn static_ranks(bytes: &[u8]) -> (Vec<usize>, Vec<f64>) {
    let p: Vec<_> = bytes
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes(chunk.try_into().unwrap()) as f64)
        .collect();
    check(&p);
    let mut order: Vec<_> = (0..p.len()).collect();
    order.sort_unstable_by(|&a, &b| p[b].total_cmp(&p[a]).then(a.cmp(&b)));
    let mut rank = vec![0; p.len()];
    for (i, cell) in order.into_iter().enumerate() {
        rank[cell] = i + 1;
    }
    (rank, p)
}

fn label_rank(p: &[f64], label: usize) -> usize {
    check(p);
    let actual = p[label];
    1 + p
        .iter()
        .enumerate()
        .filter(|&(i, &v)| v > actual || (v == actual && i < label))
        .count()
}

// Factor the probability assigned to the recorded class as the probability
// of its parent times the conditional probability within that parent.
#[derive(Default, Clone)]
struct Parts {
    parent: f64,
    within: f64,
}

impl Parts {
    fn add(&mut self, probability: f64, mass: f64) -> f64 {
        assert!(mass >= probability && probability > 0.);
        self.parent += mass.ln();
        self.within += (probability / mass).ln();
        probability.ln()
    }
}

type Scored = (Vec<Record>, Parts);

struct Replay<'a> {
    events: &'a [Event],
    marks: &'a [Mark],
    cases: &'a [sequences::Case],
    grid: &'a Grid,
    regions: Vec<usize>,
}

impl Replay<'_> {
    fn static_rows(&self, map: &[u8]) -> Scored {
        assert_eq!(map.len(), 4 * self.grid.len());
        let (rank, p) = static_ranks(map);
        let mut masses = vec![0.; REGIONS];
        for (&region, &v) in self.regions.iter().zip(&p) {
            masses[region] += v;
        }
        let start = self.events.partition_point(|r| r.year < ISSUE);
        let mut parts = Parts::default();
        let rows = self.events[start..]
            .iter()
            .zip(&self.marks[start..])
            .map(|(e, m)| {
                let sector = ((self.grid.latlon[m.cell][1] + 180.).rem_euclid(360.) / 60.) as usize;
                Record {
                    year: e.year,
                    sector,
                    block: block(e, m.month),
                    first: m.first,
                    independent: e.independent,
                    regular_depth: m.regular_depth,
                    rank: rank[m.cell],
                    log: parts.add(p[m.cell], masses[self.regions[m.cell]]),
                }
            })
            .collect();
        (rows, parts)
    }

    fn active_rows(&self, probabilities: &[f64]) -> Scored {
        assert_eq!(probabilities.len(), self.cases.len() * N);
        let mut parts = Parts::default();
        let rows = self
            .cases
            .iter()
            .zip(probabilities.chunks_exact(N))
            .map(|(case, p)| {
                let e = &self.events[case.source];
                let m = &self.marks[case.source];
                let ring = inputs::ring(case.label);
                let mass = p[RINGS[ring]..RINGS[ring + 1]].iter().sum();
                Record {
                    year: case.year,
                    sector: case.sector,
                    block: block(e, m.month),
                    first: m.first,
                    independent: e.independent,
                    regular_depth: self.marks[case.target].regular_depth,
                    rank: label_rank(p, case.label),
                    log: parts.add(p[case.label], mass),
                }
            })
            .collect();
        (rows, parts)
    }
}
fn changes(real: &[Record], model: &[Record], threshold: usize) -> (usize, usize) {
    let mut real_only = 0;
    let mut model_only = 0;
    for (a, b) in real.iter().zip(model) {
        match (a.rank <= threshold, b.rank <= threshold) {
            (true, false) => real_only += 1,
            (false, true) => model_only += 1,
            _ => {}
        }
    }
    (real_only, model_only)
}

fn finish(names: &[String], scores: Vec<Scored>, cells: usize, is_static: bool) -> Value {
    let (rows, parts): (Vec<_>, Vec<_>) = scores.into_iter().unzip();
    let mut out = report(names, &rows, cells, is_static);
    let (parent, within) = if is_static {
        ("meanRegionLog", "meanWithinRegionLog")
    } else {
        ("meanRingLog", "meanWithinRingLog")
    };
    let threshold = cells.div_ceil(20);
    for ((name, model), score) in names.iter().zip(&rows).zip(parts) {
        let n = model.len() as f64;
        let record = &mut out["pooled"]["models"][name];
        let (gained, lost) = changes(&rows[0], model, threshold);
        record["realOnlyHits"] = json!(gained);
        record["modelOnlyHits"] = json!(lost);
        record[parent] = json!(score.parent / n);
        record[within] = json!(score.within / n);
        assert!(
            ((score.parent + score.within) / n - record["meanLog"].as_f64().unwrap()).abs() < 1e-9
        );
    }
    out
}

// The conditional study keeps the shared summary's distance distribution
// for every cap and assignment, even in rings without an observed match.
fn bearing_check(base: &[f64], p: &[f64]) -> Value {
    assert_eq!(base.len(), p.len());
    assert!(base.len().is_multiple_of(N));
    let mut worst = 0_f64;
    let mut caps = 0;
    let mut replaced = 0;
    let mut inside = [false; N];
    let top = |q: &[f64]| {
        let mut indices = std::array::from_fn::<_, N, _>(|i| i);
        indices.select_nth_unstable_by(4, |&i, &j| q[j].total_cmp(&q[i]).then(i.cmp(&j)));
        <[usize; 5]>::try_from(&indices[..5]).unwrap()
    };
    for (x, y) in base.chunks_exact(N).zip(p.chunks_exact(N)) {
        for r in RINGS.windows(2) {
            let sum = |a: &[f64]| a[r[0]..r[1]].iter().sum::<f64>();
            worst = worst.max((sum(x) - sum(y)).abs());
        }
        if x == y {
            continue;
        }
        inside.fill(false);
        for j in top(x) {
            inside[j] = true;
        }
        let k = top(y).into_iter().filter(|&j| !inside[j]).count();
        replaced += k;
        caps += usize::from(k > 0);
    }
    assert!(worst < 1e-12, "Distance probabilities changed by {worst}");
    json!({"maxRingDifference":worst,"changedCaps":caps,"replacedTiles":replaced})
}

#[derive(Clone)]
struct Predictions {
    maps: [Scored; 2],
    caps: [Scored; 2],
}

// The same report routine expects real/history/fixed/summary followed by
// exactly 999 competitors. "shuffle001" in the tight report refers to
// training record tight001 and uses the same seed as the original shuffle.
fn compare(
    replay: &Replay,
    history: &[Event],
    models: &[Predictions],
    controls: &[Predictions; 3],
    diagnostics: &[Predictions],
    k: usize,
    tight: bool,
) -> Value {
    let mut order = names();
    let start = if tight { 1000 } else { 1 };
    let mut maps = vec![];
    let mut caps = vec![];
    for row in std::iter::once(&models[0])
        .chain(controls)
        .chain(&models[start..start + 999])
        .chain(&models[1999..])
        .chain(diagnostics)
    {
        maps.push(row.maps[k].clone());
        caps.push(row.caps[k].clone());
    }
    order.extend((1999..models.len()).map(train::tag));
    order.extend(
        [
            "unguarded",
            "distance",
            "direction",
            "sharedGate",
            "common",
            "unrefined",
            "calibrated",
            "refined",
        ]
        .map(str::to_owned),
    );
    let sensitivity = replay.checks(history, &maps, &caps);
    let global = finish(&order, maps, replay.grid.len(), true);
    let active = finish(&order, caps, N, false);
    let reporting_pass = ["staticPinned", "activePinned"].iter().all(|task| {
        ["low", "high"].iter().all(|regime| {
            let s = &sensitivity[*task][*regime];
            ["history", "fixed", "shuffleMedian"].iter().all(|other| {
                (0..2).all(|i| s["real"][i].as_f64().unwrap() > s[*other][i].as_f64().unwrap())
            })
        })
    });
    let win = global["consistentWin"] == true && active["consistentWin"] == true && reporting_pass;
    json!({"static":global,"active":active,"consistentWin":win,"reportingPass":reporting_pass,"sensitivity":sensitivity})
}

pub fn run(project: &Path) -> Result<()> {
    let dir = project.join("research/replication/results");
    let grid = Grid::new(BANDS);
    let (maps, old) = priors::issued()?;
    let bytes = fs::read(dir.join("maps.bin"))?;
    let mut data: Value = serde_json::from_slice(&fs::read(dir.join("model.json"))?)?;
    assert_eq!(data["issue"], ISSUE);
    assert_eq!(data["trainingThrough"], ISSUE - 1);
    assert_eq!(data["cells"], grid.len());
    let arms: Vec<train::Arm> = serde_json::from_value(data["arms"].take())?;
    assert_eq!(arms.len(), train::TOTAL);
    let history = priors::catalog()?;
    let prep = spatial::prepare(&grid, &history, ISSUE);
    let plan = maps::prepare(&grid, &history, ISSUE, &maps[0], &maps[1], &maps[2]);
    let competition = priors::competition(&grid, &priors::targets()?, ISSUE);
    assert_eq!(competition.audit(), data["competition"]);
    let (events, marks) = targets(&grid, project)?;
    let (cases, eligible) = sequences::cases(&grid, &history, &events, ISSUE);
    let replay = Replay {
        grid: &grid,
        cases: &cases,
        events: &events,
        marks: &marks,
        regions: (0..grid.len()).map(|i| inputs::region(&grid, i)).collect(),
    };
    let prior = priors::active_issued(&grid, &history, &cases, &events, &old)?;
    let starts: Vec<_> = cases
        .iter()
        .map(|c| Start {
            cell: c.cell,
            mag: events[c.source].mag,
            sector: c.sector,
            origin: c.origin,
            offsets: c.offsets.as_slice().try_into().unwrap(),
            label: usize::MAX,
            lag: f64::NAN,
            radius: f64::NAN,
            intensity_share: f64::NAN,
            competition: competition.predict(&events[c.source]),
        })
        .collect();
    let base = &prior[2];
    let width = 4 * grid.len();
    assert_eq!(bytes.len(), 4 * width);
    let controls = std::array::from_fn(|i| {
        let stored = &bytes[(i + 1) * width..(i + 2) * width];
        assert_eq!(stored, map_bytes(&maps[i]));
        let g = replay.static_rows(stored);
        let a = replay.active_rows(&prior[i]);
        Predictions {
            maps: [g.clone(), g],
            caps: [a.clone(), a],
        }
    });
    let index = (0..arms.len()).collect::<Vec<_>>();
    let paired = parallel::map(&index, |&i| {
        let arm = &arms[i];
        assert_eq!(arm.name, train::tag(i));
        let fit = &arm.fit;
        assert_eq!(arm.map_step, fit.map_choice());
        assert_eq!(arm.active_step, train::choose(&fit.active_cal));
        let f = train::fields(&prep, i);
        let q = fit
            .map
            .forecasts(&plan, &f, &maps[2], &[fit.map_strength(arm.map_step), 1.]);
        let g = std::array::from_fn(|k| {
            let map = map_bytes(&q[k]);
            let hash = if k == 0 {
                &arm.map_hash
            } else {
                &arm.full_hash
            };
            assert_eq!(&sha(&map), hash, "{} map {k}", arm.name);
            if i == 0 && k == 0 {
                assert_eq!(map, &bytes[..width]);
            }
            replay.static_rows(&map)
        });
        let (d, b) = fit.vectors(&f, &starts, base);
        bearing_check(base, &b);
        let joint = fit.joint(&f, &starts, base, &d, &b, train::FULL);
        let parts = breakdown(&replay, &g[1].0, &f, fit, &starts, base, &d, &b, &joint);
        let (d, b) = fit.calibrated(&f, &starts, base, d, b);
        let selected = fit.joint(&f, &starts, base, &d, &b, arm.active_step);
        let a = [replay.active_rows(&selected), replay.active_rows(&joint)];
        (Predictions { maps: g, caps: a }, parts)
    });
    let (models, parts): (Vec<_>, Vec<_>) = paired.into_iter().unzip();
    eprintln!(
        "Verified both static hashes and the conditional bearing on {} models.",
        arms.len()
    );
    let f = train::fields(&prep, 0);
    let m = &arms[0].fit;
    let (d, b) = m.vectors(&f, &starts, base);
    let raw = m.active.predict_raw(&starts, &f, base);
    let shared = m.active.predict_shared(&starts, &f, base);
    let common = m.active.predict_common(&starts, &f, base);
    let mut diagnostics = vec![];
    let (cd, cb) = m.calibrated(&f, &starts, base, d.clone(), b.clone());
    for j in 0..8 {
        let g = std::array::from_fn(|k| {
            if j == 6 {
                let map = m
                    .map
                    .forecasts(&plan, &f, &maps[2], &[m.map_strength(2)])
                    .pop()
                    .unwrap();
                return replay.static_rows(&map_bytes(&map));
            }
            if j != 0 {
                return models[0].maps[k].clone();
            }
            let step = if k == 0 {
                m.map_strength(arms[0].map_step)
            } else {
                1.
            };
            replay.static_rows(&map_bytes(&m.map.unconstrained(&plan, &f, &maps[2], step)))
        });
        let a = [train::pair(arms[0].active_step), 8].map(|step| {
            let q = match j {
                0 => train::combine(base, &raw, &b, step),
                1 => train::combine(base, &d, &b, step / 3 * 3),
                2 => train::combine(base, &d, &b, step % 3),
                3 => train::combine(base, &shared, &b, step),
                4 => train::combine(base, &common, &b, step / 3 * 3),
                5 => train::combine(base, &d, &b, step),
                6 => m.joint(&f, &starts, base, &cd, &cb, train::FULL),
                _ => {
                    let mut v = train::combine(base, &cd, &cb, step);
                    m.active.refine(&starts, &f, base, &mut v);
                    v
                }
            };
            replay.active_rows(&q)
        });
        diagnostics.push(Predictions { maps: g, caps: a });
    }
    let report_pair = |k, tight| {
        compare(
            &replay,
            &history,
            &models,
            &controls,
            &diagnostics,
            k,
            tight,
        )
    };
    let original = report_pair(0, false);
    let tight = report_pair(0, true);
    let passed = original["consistentWin"] == true && tight["consistentWin"] == true;
    let out = json!({"issue":ISSUE,"eligibleStarts":eligible,"informativeStarts":starts.len(),
        "consistentWin":passed,"original":original,"tight":tight,
        "full":{"original":report_pair(1,false),"tight":report_pair(1,true)},
        "bearing":bearing_check(base,&b),
        "components":component_report(&parts)});
    // Both score files must evaluate exactly the same matched controls.
    let before: Value = serde_json::from_slice(&fs::read(
        project.join("research/boundary/results/score.json"),
    )?)?;
    for task in ["static", "active"] {
        let r = &out["original"][task]["pooled"];
        assert_eq!(r["events"], before[task]["pooled"]["events"]);
        for name in ["history", "fixed", "summary"] {
            for key in ["hits", "meanLog"] {
                assert_eq!(
                    r["models"][name][key], before[task]["pooled"]["models"][name][key],
                    "{task} {name} {key}"
                );
            }
        }
        eprintln!(
            "{task} {} cases, {} hits, mean log {}, {} original controls beaten on both",
            r["events"],
            r["models"]["real"]["hits"][2],
            r["models"]["real"]["meanLog"],
            r["shuffle"]["beatenBoth"]
        );
    }
    let next = serde_json::to_vec(&out)?;
    let dst = dir.join("score.json");
    if dst.exists() {
        if fs::read(dst)? != next {
            return Err("Score differs from the recorded replay".into());
        }
    } else {
        fs::write(dst, next)?;
    }
    Ok(())
}

// Fixed, descriptive checks. Keep the same paired competitors in each
// subgroup. Component log scores are relative to the shared summary on
// active sequences and absolute per-cell scores on the static map.
#[derive(Clone, Copy, Default)]
struct Stats {
    n: usize,
    sum: f64,
    hits: usize,
}
impl Stats {
    fn add(&mut self, log: f64, hit: bool) {
        self.n += 1;
        self.sum += log;
        self.hits += usize::from(hit);
    }
}
const SPLITS: [&str; 27] = [
    "quiet10",
    "quietOther",
    "cluster10",
    "clusterOther",
    "distance2024",
    "bearing2024",
    "sharedGate2024",
    "raw2024",
    "distance2025",
    "bearing2025",
    "sharedGate2025",
    "raw2025",
    "below6",
    "atLeast6",
    "outer",
    "inner",
    "common",
    "joint",
    "sharedGate",
    "raw",
    "unrefined",
    "unrefined2024",
    "unrefined2025",
    "bearingFar2024",
    "bearingFar2025",
    "bearingNear2024",
    "bearingNear2025",
];
type Split = [Stats; SPLITS.len()];
#[allow(clippy::too_many_arguments)]
fn breakdown(
    replay: &Replay<'_>,
    map: &[Record],
    fields: &[spatial::Field],
    fit: &train::Fit,
    starts: &[Start],
    prior: &[f64],
    d: &[f64],
    b: &[f64],
    ranked: &[f64],
) -> Split {
    let mut out = [Stats::default(); SPLITS.len()];
    for r in map {
        let k = 2 * usize::from(!r.independent) + usize::from(r.regular_depth);
        out[k].add(r.log, r.rank <= replay.grid.len().div_ceil(20));
    }
    let raw = fit.active.predict_raw(starts, fields, prior);
    let shared = fit.active.predict_shared(starts, fields, prior);
    let common = fit.active.predict_common(starts, fields, prior);
    for (j, case) in replay.cases.iter().enumerate() {
        let range = j * N..(j + 1) * N;
        let p = &prior[range.clone()];
        let d = &d[range.clone()];
        let b = &b[range.clone()];
        let shared = train::combine(p, &shared[range.clone()], b, 8);
        let raw = train::combine(p, &raw[range.clone()], b, 8);
        let unrefined = train::combine(p, d, b, 8);
        let joint = &ranked[range.clone()];
        let label = case.label;
        let mut add =
            |k: usize, x: &[f64]| out[k].add((x[label] / p[label]).ln(), label_rank(x, label) <= 5);
        let year = 4 + 4 * (case.year - ISSUE) as usize;
        add(year, d);
        add(year + 1, b);
        add(year + 2, &shared);
        add(year + 3, &raw);
        add(12 + usize::from(starts[j].mag >= 6.), joint);
        add(14 + usize::from(inputs::ring(label) < 3), joint);
        add(16, &common[range]);
        add(17, joint);
        add(18, &shared);
        add(19, &raw);
        let year = (case.year - ISSUE) as usize;
        add(20, &unrefined);
        add(21 + year, &unrefined);
        add(
            if inputs::ring(label) == 4 {
                23 + year
            } else {
                25 + year
            },
            b,
        );
    }
    out
}

fn component_report(parts: &[Split]) -> Value {
    let mut report = json!({});
    for (k, name) in SPLITS.iter().enumerate() {
        let real = parts[0][k];
        assert!(real.n > 0 && parts.iter().all(|p| p[k].n == real.n));
        let n = real.n as f64;
        let mut item = json!({"events":real.n,"hits":real.hits,"meanLog":real.sum/n});
        for (key, start) in [("original", 1), ("tight", 1000)] {
            let rows = &parts[start..start + 999];
            let count = |f: fn(Stats, Stats) -> bool| rows.iter().filter(|p| f(real, p[k])).count();
            item[key] = json!({
                "meanLog":rows.iter().map(|p|p[k].sum/n).sum::<f64>()/999.,
                "logWins":count(|x,y|x.sum>y.sum),"hitWins":count(|x,y|x.hits>y.hits),
                "logTies":count(|x,y|x.sum==y.sum),"hitTies":count(|x,y|x.hits==y.hits),
                "both":count(|x,y|x.hits>y.hits && x.sum>y.sum),
            });
        }
        report[*name] = item;
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swapping_tiles_inside_one_ring_keeps_the_distance_distribution() {
        let mut prior = [0.01; N];
        prior[4] = 0.015;
        prior[5] = 0.005;
        let mut p = prior;
        p.swap(4, 5);
        let b = bearing_check(&prior, &p);
        assert_eq!(b["changedCaps"], 1);
        assert_eq!(b["replacedTiles"], 1);
    }
    #[test]
    #[should_panic(expected = "Distance probabilities changed")]
    fn check_all_rings_even_when_total_probability_is_unchanged() {
        let mut p = [0.01; N];
        p[5] += 0.005;
        p[95] -= 0.005;
        bearing_check(&[0.01; N], &p);
    }

    #[test]
    fn both_rankings_break_ties_by_lower_index() {
        let bytes: Vec<u8> = [0.125_f32, 0.25, 0.375, 0.25]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        let (ranks, p) = static_ranks(&bytes);
        assert_eq!(ranks, [4, 2, 1, 3]);
        for (i, rank) in ranks.into_iter().enumerate() {
            assert_eq!(label_rank(&p, i), rank);
        }
    }

    #[test]
    fn blocks_wrap_the_seam_and_include_the_last_quarter() {
        let mut e = Event {
            time: year(ISSUE),
            year: ISSUE,
            lat: -90.,
            lon: 180.,
            mag: 5.,
            depth: None,
            independent: false,
        };
        assert_eq!(block(&e, 1), 0);
        e.lon = -180.;
        assert_eq!(block(&e, 3), 0);
        assert_eq!(block(&e, 4), 36 * 72);
        e.year += 1;
        e.lat = 90.;
        e.lon = 179.99;
        assert_eq!(block(&e, 12), 36 * 72 * 8 - 1);
    }

    #[test]
    fn cap_uses_observed_ring_and_source_quarter_but_successor_depth_flag() {
        let grid = Grid::new(12);
        let cell = grid.index(0., 0.);
        let events = [
            Event {
                year: ISSUE,
                time: year(ISSUE + 1) - 1.,
                lat: 0.,
                lon: 0.,
                mag: 5.,
                depth: None,
                independent: true,
            },
            Event {
                year: ISSUE + 1,
                time: year(ISSUE + 1),
                lat: 0.25,
                lon: 0.,
                mag: 5.,
                depth: None,
                independent: false,
            },
        ];
        let marks = [
            Mark {
                month: 12,
                cell,
                first: true,
                regular_depth: true,
            },
            Mark {
                month: 1,
                cell,
                first: true,
                regular_depth: false,
            },
        ];
        let cases = [sequences::Case {
            source: 0,
            target: 1,
            cell,
            year: ISSUE,
            sector: 3,
            label: 4,
            features: vec![],
            offsets: vec![],
            origin: [0.; 2],
        }];
        let replay = Replay {
            grid: &grid,
            events: &events,
            marks: &marks,
            cases: &cases,
            regions: vec![],
        };
        let (rows, parts) = replay.active_rows(&[0.01; N]);
        assert_eq!(rows[0].rank, 5);
        assert_eq!(rows[0].year, ISSUE);
        assert_eq!(rows[0].block / (36 * 72), 3);
        assert!(!rows[0].regular_depth);
        assert!((parts.parent - 0.12_f64.ln()).abs() < 1e-12);
        assert!((parts.within + 12_f64.ln()).abs() < 1e-12);
        assert!((parts.parent + parts.within - rows[0].log).abs() < 1e-12);
    }

    #[test]
    fn paired_changes_count_gains_and_losses_even_when_net_hits_tie() {
        let row = |rank| Record {
            year: ISSUE,
            sector: 0,
            block: 0,
            first: true,
            independent: true,
            regular_depth: true,
            rank,
            log: -1.,
        };
        let real = [row(5), row(6), row(1), row(99)];
        let control = [row(6), row(4), row(1), row(99)];
        assert_eq!(changes(&real, &control, 5), (1, 1));
        assert_eq!(changes(&real, &control, 4), (0, 1));
    }
}
