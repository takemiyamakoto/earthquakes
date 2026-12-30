//! Replay the frozen maps and sequence models without fitting to any outcomes.
#[path = "sensitivity.rs"]
mod sensitivity;
use crate::{
    data::{timestamp, year, Result},
    geometry::{self, Mode},
    grid::Grid,
    hierarchy::Model,
    inputs::{self, REGIONS, RINGS},
    previous,
    report::{report, Record},
    sequences::{self, N},
    Arm, Event, BANDS, ISSUE,
};
use curved_patches::parallel;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    fs,
    path::Path,
    sync::atomic::{AtomicUsize, Ordering},
};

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
#[derive(Default)]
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

    fn append_previous(
        &self,
        project: &Path,
        names: &mut Vec<String>,
        global: &mut Vec<Scored>,
        active: &mut Vec<Scored>,
    ) -> Result<()> {
        let path = project.join("research/conditional/results");
        let mut model: Value = serde_json::from_slice(&fs::read(path.join("model.json"))?)?;
        let maps = fs::read(path.join("maps.bin"))?;
        let width = 4 * self.grid.len();
        assert_eq!(model["cells"], self.grid.len());
        assert_eq!(model["issue"], ISSUE);
        assert_eq!(model["trainingThrough"], ISSUE - 1);
        let count = model["order"]
            .as_array()
            .ok_or("Missing previous order")?
            .len();
        assert_eq!(maps.len(), width * count);
        // The prior history arm ignores the field. The fixed-depth surface
        // has zero slope, bend and depth summaries, giving zero shape terms.
        let fields = vec![crate::shape::Field::default(); self.grid.len()];
        for (i, expected, name) in [(1, "history", "priorHistory"), (2, "fixed", "priorFixed")] {
            assert_eq!(model["order"][i], expected);
            let m: previous::Model = serde_json::from_value(model["active"][i].take())?;
            assert_eq!(m.arm, previous::Arm::at(i));
            let task = previous::caps(self.cases, &m.base);
            let probabilities = previous::predict(&task, &fields, &m);
            names.push(name.to_owned());
            global.push(self.static_rows(&maps[i * width..(i + 1) * width]));
            active.push(self.active_rows(&probabilities));
        }
        Ok(())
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

pub fn score(project: &Path) -> Result<()> {
    let out = project.join("research/partition/results");
    let grid = Grid::new(BANDS);
    let mut names = crate::names();
    let mut model: Value = serde_json::from_slice(&fs::read(out.join("model.json"))?)?;
    assert_eq!(model["order"], json!(names));
    assert_eq!(model["issue"], ISSUE);
    assert_eq!(model["trainingThrough"], ISSUE - 1);
    assert_eq!(model["targetsAtIssue"], 0);
    assert_eq!(model["cells"], grid.len());
    let arms: Vec<Arm> = serde_json::from_value(model["arms"].take())?;
    let global_base: [Model; 3] = serde_json::from_value(model["globalBase"].take())?;
    let active_base: [Model; 3] = serde_json::from_value(model["activeBase"].take())?;
    let active_history: [f64; 16] = serde_json::from_value(model["activeHistory"].take())?;
    let stored = fs::read(out.join("maps.bin"))?;
    let width = 4 * grid.len();
    assert_eq!(stored.len(), 4 * width);
    assert_eq!(arms.len(), names.len());
    assert_eq!(arms.len(), 1003);

    let history = crate::catalog()?;
    assert!(history.iter().all(|e| e.year < ISSUE));
    let (events, marks) = targets(&grid, project)?;
    let (cases, eligible) = sequences::cases(&grid, &history, &events, ISSUE);
    assert!(!cases.is_empty() && cases.len() <= eligible);
    let replay = Replay {
        events: &events,
        marks: &marks,
        cases: &cases,
        grid: &grid,
        regions: (0..grid.len()).map(|i| inputs::region(&grid, i)).collect(),
    };
    let historical = crate::targets()?;
    let law = crate::kernel::fit(&grid, &historical, ISSUE);
    assert_eq!(law.trace, model["folds"][10]["kernel"]);
    let transport = crate::displacement::prepare(&grid, &historical, ISSUE, &cases, &events, &law);
    assert_eq!(
        json!(transport.static_count),
        model["folds"][10]["staticSources"]
    );
    let prep = geometry::prepare_with_sources(&grid, &history, ISSUE, &transport.sources);
    let mut flat = crate::horizontal(&prep);
    let mut actual = prep.evaluate(Mode::Real).0;
    let mut globe = inputs::replay(
        crate::global_data(&grid, &history, &[], ISSUE, &law),
        &flat,
        &actual,
        &global_base,
    );
    let active = inputs::replay(
        crate::local_data(&grid, &cases, &events, &active_history, &law),
        &flat,
        &actual,
        &active_base,
    );
    let bare = globe.shared.clone();
    let mut mix: crate::balance::Mix = serde_json::from_value(model["mix"].take())?;
    assert_eq!(model["mixFraction"], json!(mix.fraction()));
    mix.apply(ISSUE, &mut globe, transport.prior());
    let mut end = crate::Fold {
        issue: ISSUE,
        prep,
        globe,
        active,
        transport,
    };
    let mut references: Vec<crate::displacement::Law> =
        serde_json::from_value(model["referenceLaws"].take())?;
    end.center(&mut references);
    assert!(end
        .globe
        .c
        .y
        .iter()
        .chain(&end.active.c.y)
        .all(|&v| v == 0.));

    let done = AtomicUsize::new(0);
    let indices: Vec<_> = (0..arms.len()).collect();
    let (mut global_rows, mut active_rows): (Vec<_>, Vec<_>) = parallel::map(&indices, |&i| {
        let arm = &arms[i];
        let fields = end.prep.evaluate(crate::mode(i)).0;
        assert_eq!(
            crate::digest(&fields[..end.origin()]),
            arm.fingerprint,
            "{}",
            names[i]
        );
        let (global, probabilities) = end.distribution(i, &fields, arm);
        let map = crate::map_bytes(&global);
        assert_eq!(crate::sha(&map), arm.map_hash, "{}", names[i]);
        if i < 4 {
            assert_eq!(
                map.as_slice(),
                &stored[i * width..(i + 1) * width],
                "{}",
                names[i]
            );
        }
        let rows = (replay.static_rows(&map), replay.active_rows(&probabilities));
        let n = done.fetch_add(1, Ordering::Relaxed) + 1;
        if n.is_multiple_of(100) || n == arms.len() {
            eprintln!("Replayed {n} of {} partition models", arms.len());
        }
        rows
    })
    .into_iter()
    .unzip();

    // Descriptive ablations only. Neither weights nor calibration depend
    // on the observed ranks. Keep these outside the primary decision.
    for (j, name) in ["bareHistory", "bareFixed", "bareSummary"]
        .into_iter()
        .enumerate()
    {
        names.push(name.to_string());
        global_rows.push(replay.static_rows(&crate::map_bytes(&bare[j])));
        active_rows.push(replay.active_rows(&end.active.shared[j]));
    }
    let (gx, ax) = end.adjusted(&actual, &arms[0]);
    for (parent, name) in [(true, "parentOnly"), (false, "localOnly")] {
        let mute = |m: &crate::ensemble::Model| {
            let mut m = m.clone();
            if parent {
                m.local.factor.fill(0.);
            } else {
                m.parent.factor.fill(0.);
            }
            m
        };
        names.push(name.to_owned());
        global_rows.push(
            replay.static_rows(&crate::map_bytes(&crate::ensemble::predict(
                &end.globe.c,
                &gx,
                &mute(&arms[0].global),
            ))),
        );
        active_rows.push(replay.active_rows(&crate::ensemble::predict(
            &end.active.c,
            &ax,
            &mute(&arms[0].active),
        )));
    }
    for (which, name) in inputs::EXPERTS.iter().enumerate() {
        let mute = |m: &crate::ensemble::Model| {
            let mut m = m.clone();
            m.parent.factor[which] = 0.;
            m.local.factor[which] = 0.;
            m
        };
        names.push(format!("without-{name}"));
        let map = crate::map_bytes(&crate::ensemble::predict(
            &end.globe.c,
            &gx,
            &mute(&arms[0].global),
        ));
        global_rows.push(replay.static_rows(&map));
        active_rows.push(replay.active_rows(&crate::ensemble::predict(
            &end.active.c,
            &ax,
            &mute(&arms[0].active),
        )));
    }
    // For older controls, return to the original support (no extrapolated
    // fits at empty centers). The new model has already finished scoring.
    for f in flat.iter_mut().chain(&mut actual) {
        if f.mix == [0.; 3] {
            *f = Default::default();
        }
    }
    let archive = project.join("research/transfer/results");
    let transfer: Value = serde_json::from_slice(&fs::read(archive.join("model.json"))?)?;
    let old_maps = fs::read(archive.join("maps.bin"))?;
    assert_eq!(transfer["activeHistory"], json!(active_history));
    let old_models: [Model; 3] = serde_json::from_value(transfer["activeBase"].clone())?;
    let old = crate::local_data(&grid, &cases, &events, &active_history, &law).replay(
        &flat,
        &actual,
        &old_models,
    );
    for (j, name) in ["transferHistory", "transferFixed"].into_iter().enumerate() {
        names.push(name.to_owned());
        global_rows.push(replay.static_rows(&old_maps[(j + 1) * width..(j + 2) * width]));
        active_rows.push(replay.active_rows(&old.shared[j]));
    }
    replay.append_previous(project, &mut names, &mut global_rows, &mut active_rows)?;
    // Reproduce the previous directional controls on the identical outcomes.
    // These used a single angle multiplier, no small-event training, no
    // ring-specific deviations and no mixture with the displacement law.
    let old = project.join("research/directional/results");
    let previous: Value = serde_json::from_slice(&fs::read(old.join("model.json"))?)?;
    let maps = fs::read(old.join("maps.bin"))?;
    assert_eq!(previous["issue"], ISSUE);
    assert_eq!(previous["activeHistory"], json!(active_history));
    let mut legacy = [Model::default(); 3];
    for (k, m) in legacy.iter_mut().enumerate() {
        let old = &previous["activeBase"][k];
        m.weights = serde_json::from_value(old["weights"].clone())?;
        m.factor.fill(old["factor"][1].as_f64().unwrap());
        m.factor[0] = old["factor"][0].as_f64().unwrap();
    }
    let mut old_data = crate::local_data(&grid, &cases, &events, &active_history, &law);
    old_data.base = previous::caps(&cases, &active_history);
    let old_space = old_data.replay(&flat, &actual, &legacy);
    for (j, name) in ["directionalHistory", "directionalFixed"]
        .into_iter()
        .enumerate()
    {
        names.push(name.to_owned());
        global_rows.push(replay.static_rows(&maps[(j + 1) * width..(j + 2) * width]));
        active_rows.push(replay.active_rows(&old_space.shared[j]));
    }
    let checks = replay.checks(&history, &global_rows, &active_rows);
    let result = json!({
        "sensitivity":checks,
        "static": finish(&names, global_rows, grid.len(), true),
        "active": finish(&names, active_rows, N, false),
        "eligibleStarts": eligible, "informativeStarts": cases.len(),
        "coverage": cases.len() as f64 / eligible as f64,
    });
    let mut bytes = serde_json::to_vec_pretty(&result)?;
    bytes.push(b'\n');
    fs::write(out.join("score.json"), bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
