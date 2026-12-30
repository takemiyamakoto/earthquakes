//! Replay the frozen maps and sequence models without fitting to any outcomes.
use crate::{
    data::{timestamp, year, Result},
    grid::Grid,
    report::{report, Record},
    sequences::{self, N},
    shape, Event, Model, BANDS, ISSUE,
};
use curved_patches::parallel;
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

fn static_report(
    project: &Path,
    grid: &Grid,
    events: &[Event],
    marks: &[Mark],
    names: &[String],
) -> Result<Value> {
    let width = 4 * grid.len();
    let mut bytes = fs::read(project.join("research/conditional/results/maps.bin"))?;
    let mut names = names.to_vec();
    assert_eq!(bytes.len(), width * names.len());
    // Prior benchmarks belong only to the static table, after the shuffles.
    for (dir, model, file, rows) in [
        (
            "research/robust/results",
            "model.json",
            "maps.bin",
            [(1, "history", "robustHistory"), (2, "fixed", "robustFixed")],
        ),
        (
            "research/footprint/network",
            "network-model.json",
            "network.bin",
            [
                (3, "activity", "networkActivity"),
                (1, "fixed", "networkFixed"),
            ],
        ),
    ] {
        let dir = project.join(dir);
        let settings: Value = serde_json::from_slice(&fs::read(dir.join(model))?)?;
        assert_eq!(settings["bands"], BANDS);
        assert_eq!(settings["issue"], ISSUE);
        let prior = fs::read(dir.join(file))?;
        let order = settings["order"]
            .as_array()
            .ok_or("Missing prior map order")?;
        assert_eq!(prior.len(), width * order.len());
        for (i, expected, name) in rows {
            assert_eq!(order[i], expected);
            names.push(name.to_owned());
            bytes.extend_from_slice(&prior[i * width..(i + 1) * width]);
        }
    }
    let maps: Vec<_> = bytes.chunks_exact(width).collect();
    let start = events.partition_point(|r| r.year < ISSUE);
    let rows = parallel::map(&maps, |map| {
        let (rank, p) = static_ranks(map);
        events[start..]
            .iter()
            .zip(&marks[start..])
            .map(|(e, m)| {
                let sector = ((grid.latlon[m.cell][1] + 180.).rem_euclid(360.) / 60.) as usize;
                Record {
                    year: e.year,
                    sector,
                    block: block(e, m.month),
                    first: m.first,
                    independent: e.independent,
                    regular_depth: m.regular_depth,
                    rank: rank[m.cell],
                    log: p[m.cell].ln(),
                }
            })
            .collect::<Vec<_>>()
    });
    Ok(report(&names, &rows, grid.len(), true))
}

pub fn score(project: &Path) -> Result<()> {
    let out = project.join("research/conditional/results");
    let grid = Grid::new(BANDS);
    let names = crate::names();
    let mut model: Value = serde_json::from_slice(&fs::read(out.join("model.json"))?)?;
    assert_eq!(model["order"], json!(names));
    assert_eq!(model["issue"], ISSUE);
    assert_eq!(model["trainingThrough"], ISSUE - 1);
    assert_eq!(model["cells"], grid.len());
    let models: Vec<Model> = serde_json::from_value(model["active"].take())?;
    assert_eq!(models.len(), names.len());
    let (events, marks) = targets(&grid, project)?;
    let global = static_report(project, &grid, &events, &marks, &names)?;
    let history = crate::catalog()?;
    assert!(history.iter().all(|e| e.year < ISSUE));
    let (cases, eligible) = sequences::cases(&grid, &history, &events, ISSUE);
    assert!(!cases.is_empty() && cases.len() <= eligible);
    let prepared = shape::prepare(&grid, &history, ISSUE);
    let indices: Vec<_> = (0..models.len()).collect();
    let rows = parallel::map(&indices, |&i| {
        let (fields, _) = prepared.evaluate(crate::mode(i));
        assert_eq!(
            crate::digest(&fields),
            models[i].fingerprint,
            "{}",
            names[i]
        );
        let probabilities = crate::active(&cases, &fields, &models[i]);
        assert_eq!(probabilities.len(), cases.len() * N);
        cases
            .iter()
            .zip(probabilities.chunks_exact(N))
            .map(|(case, p)| {
                let e = &events[case.source];
                let m = &marks[case.source];
                Record {
                    year: case.year,
                    sector: case.sector,
                    block: block(e, m.month),
                    first: m.first,
                    independent: e.independent,
                    regular_depth: marks[case.target].regular_depth,
                    rank: label_rank(p, case.label),
                    log: p[case.label].ln(),
                }
            })
            .collect::<Vec<_>>()
    });
    let result = json!({
        "static": global, "active": report(&names, &rows, N, false),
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
}
