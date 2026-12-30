//! Forecast each year, score it, and only then let it into the fit.
use super::*;
use crate::{
    active::Roll,
    inputs::ring,
    train::{fields, Role, QUADRANT},
};
use sequences::N;
use std::io::Write;

const PARTS: [&str; 3] = ["direction", "distance", "map"];

/// Real depths, shuffles of each family with the frozen seeds, and the
/// quadrant-only fit. CONSISTENCY_SHUFFLES overrides the number.
fn arms() -> Vec<usize> {
    let n = std::env::var("CONSISTENCY_SHUFFLES").map_or(199, |v| v.parse().unwrap());
    assert!((1..=PERMUTATIONS).contains(&n));
    std::iter::once(0)
        .chain(1..=n)
        .chain(1000..1000 + n)
        .chain([QUADRANT])
        .collect()
}

fn active_hash(p: &[f64]) -> String {
    sha(&p.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}

/// One set of outcomes with the shared forecasts they are scored against.
struct Season {
    starts: Vec<Start>,
    active: Vec<f64>,
    map: Vec<f64>,
    cells: Vec<usize>,
    /// Cells in the top 5% of the shared map.
    top: Vec<bool>,
}

impl Season {
    fn new(starts: Vec<Start>, active: Vec<f64>, map: Vec<f64>, cells: Vec<usize>) -> Self {
        let top = top(&map);
        Self {
            starts,
            active,
            map,
            cells,
            top,
        }
    }
}

// Issued maps are stored as f32, with ties resolved by cell.
fn top(p: &[f64]) -> Vec<bool> {
    let mut ids: Vec<_> = (0..p.len()).collect();
    let k = p.len().div_ceil(20);
    ids.select_nth_unstable_by(k - 1, |&a, &b| {
        (p[b] as f32).total_cmp(&(p[a] as f32)).then(a.cmp(&b))
    });
    let mut out = vec![false; p.len()];
    for &i in &ids[..k] {
        out[i] = true;
    }
    out
}

fn top_five(p: &[f64], label: usize) -> bool {
    let x = p[label];
    let above = |(j, &v): (usize, &f64)| v > x || (v == x && j < label);
    p.iter().enumerate().filter(|&e| above(e)).count() < 5
}

/// Gains in log probability, and hits gained or lost, in the order of PARTS.
#[derive(Default, Clone)]
struct Row {
    gain: [Vec<f32>; 3],
    hit: [Vec<i8>; 3],
}

impl Row {
    fn add(&mut self, part: usize, new: f64, old: f64, hit: bool, before: bool) {
        self.gain[part].push((new / old).ln() as f32);
        self.hit[part].push(i8::from(hit) - i8::from(before));
    }

    fn score(
        &mut self,
        active: &Roll,
        map: &maps::Roll,
        plan: &maps::Prepared,
        f: &[spatial::Field],
        s: &Season,
    ) {
        // The outcome never reaches a forecast.
        let blind: Vec<_> = s.starts.iter().map(Start::blind).collect();
        let bearing = active.direction(&blind, f, &s.active);
        let common = active.predict_common(&blind, f, &s.active);
        let distance = active.predict(&blind, f, &s.active);
        for (i, start) in s.starts.iter().enumerate() {
            let at = i * N..(i + 1) * N;
            let y = start.label;
            for (part, new, old) in [(0, &bearing, &s.active), (1, &distance, &common)] {
                let (p, q) = (&new[at.clone()], &old[at.clone()]);
                self.add(part, p[y], q[y], top_five(p, y), top_five(q, y));
            }
        }
        let p = map.forecasts(plan, f, &s.map, &[1.]).pop().unwrap();
        let hits = top(&p);
        for &c in &s.cells {
            let issued = |v: f64| f64::from(v as f32);
            self.add(2, issued(p[c]), issued(s.map[c]), hits[c], s.top[c]);
        }
    }
}

/// What is known of an outcome only after the forecast.
struct Case {
    part: &'static str,
    year: i64,
    lat: f64,
    lon: f64,
    ring: usize,
    depth: f64,
}

#[derive(Deserialize)]
struct Reported {
    time: String,
    latitude: f64,
    longitude: f64,
    depth: f64,
    mag: f64,
}

/// M4.8+ rows and their reported depths, in the order of the frozen loaders.
fn catalog(path: &str, years: std::ops::Range<i64>) -> Result<(Vec<Event>, Vec<f64>)> {
    let mut rows = vec![];
    for r in csv::Reader::from_path(root().join(path))?.deserialize::<Reported>() {
        let r = r?;
        let year: i64 = r.time.get(..4).ok_or("time")?.parse()?;
        if !years.contains(&year) || r.mag < 4.8 {
            continue;
        }
        let event = Event {
            year,
            time: data::timestamp(&r.time).ok_or("time")?,
            lat: r.latitude,
            lon: r.longitude,
            depth: None,
            mag: r.mag,
            independent: false,
        };
        rows.push((event, r.depth));
    }
    rows.sort_by(|a, b| a.0.time.total_cmp(&b.0.time));
    let (mut events, depth): (Vec<_>, Vec<_>) = rows.into_iter().unzip();
    screen(&mut events);
    Ok((events, depth))
}

pub fn run() -> Result<()> {
    let frozen: Value = serde_json::from_slice(&fs::read(results().join("model.json"))?)?;
    let grid = Grid::new(BANDS);
    let (maps, old) = priors::issued()?;
    let history = priors::catalog()?;
    let targets = priors::targets()?;
    eprintln!("Rebuilding the shared forecasts");
    let years = priors::earlier(&grid, &history, &targets, &old)?;
    for (y, fold) in years.iter().zip(frozen["folds"].as_array().ok_or("folds")?) {
        assert_eq!(fold["year"], y.year);
        assert_eq!(fold["mapSha256"], sha(&map_bytes(&y.map)), "{}", y.year);
        assert_eq!(fold["activeSha256"], active_hash(&y.active), "{}", y.year);
    }

    // Outcomes, matched again from the catalog to learn where, when and how
    // deep they were reported. The order must be that of the trainer.
    let (seen, depth) = catalog(".cache/footprint/geometry.csv", 1990..ISSUE)?;
    assert_eq!(seen.len(), targets.len());
    let mut cases = [vec![], vec![], vec![]];
    let mut note = |s: &[(&Event, &Event, usize, f64)], e: &[(&Event, f64)]| {
        for &(start, end, ring, depth) in s {
            for (k, part) in PARTS[..2].iter().enumerate() {
                cases[k].push(Case {
                    part,
                    year: end.year.min(start.year),
                    lat: start.lat,
                    lon: start.lon,
                    ring,
                    depth,
                });
            }
        }
        for &(e, depth) in e {
            cases[2].push(Case {
                part: PARTS[2],
                year: e.year,
                lat: e.lat,
                lon: e.lon,
                ring: 9,
                depth,
            });
        }
    };
    let mut seasons = vec![];
    for y in &years {
        let issue = y.year - y.year.rem_euclid(2);
        let (pairs, _) = sequences::pairs_above(&seen, issue, 4.8);
        let kept: Vec<_> = pairs
            .into_iter()
            .filter(|&(s, _)| seen[s].year == y.year && seen[s].time + 30. < data::year(y.year + 1))
            .collect();
        assert_eq!(kept.len(), y.starts.len());
        let rows: Vec<_> = kept
            .iter()
            .zip(&y.starts)
            .map(|(&(s, t), start)| {
                assert_eq!(start.cell, grid.index(seen[s].lat, seen[s].lon));
                assert_eq!(start.lag, seen[t].time - seen[s].time);
                (&seen[s], &seen[t], ring(start.label), depth[t])
            })
            .collect();
        let events: Vec<_> = seen
            .iter()
            .zip(&depth)
            .filter(|(e, _)| e.year == y.year)
            .map(|(e, &d)| (e, d))
            .collect();
        assert_eq!(events.len(), y.events.len());
        assert!(events
            .iter()
            .zip(&y.events)
            .all(|((e, _), o)| o.cell == grid.index(e.lat, e.lon)));
        note(&rows, &events);
        seasons.push(Season::new(
            y.starts.clone(),
            y.active.clone(),
            y.map.clone(),
            y.events.iter().map(|e| e.cell).collect(),
        ));
    }

    // The 2024-25 replay, from the single forecast issued for both years.
    let (events, depths) = catalog("data/catalog.csv", ISSUE - 1..ISSUE + 2)?;
    let (matched, _) = sequences::cases(&grid, &history, &events, ISSUE);
    let competition = priors::competition(&grid, &targets, ISSUE);
    let base = priors::active_issued(&grid, &history, &matched, &events, &old)?;
    let starts: Vec<_> = matched
        .iter()
        .map(|c| Start {
            competition: competition.predict(&events[c.source]),
            ..Start::new(c, &events, &competition)
        })
        .collect();
    let rows: Vec<_> = matched
        .iter()
        .map(|c| {
            (
                &events[c.source],
                &events[c.target],
                ring(c.label),
                depths[c.target],
            )
        })
        .collect();
    let late: Vec<_> = events
        .iter()
        .zip(&depths)
        .filter(|(e, _)| e.year >= ISSUE)
        .map(|(e, &d)| (e, d))
        .collect();
    note(&rows, &late);
    let cells = late.iter().map(|(e, _)| grid.index(e.lat, e.lon)).collect();
    let last = Season::new(starts, base[2].clone(), maps[2].clone(), cells);

    let issues: Vec<_> = (SECOND..=ISSUE).collect();
    let prep = parallel::map(&issues, |&y| {
        let plan = match years.get((y - SECOND) as usize) {
            Some(r) => maps::prepare(&grid, &history, y, &r.history_map, &r.fixed_map, &r.map),
            None => maps::prepare(&grid, &history, y, &maps[0], &maps[1], &maps[2]),
        };
        (spatial::prepare(&grid, &history, y), plan)
    });

    let arms = arms();
    eprintln!("Walking {} arms through {} years", arms.len(), years.len());
    let clock = std::time::Instant::now();
    let rows = parallel::map(&arms, |&i| {
        let mut active = Roll::default();
        let mut map = maps::Roll::default();
        let mut row = Row::default();
        for ((y, season), (geometry, plan)) in years.iter().zip(&seasons).zip(&prep) {
            let f = fields(geometry, i);
            row.score(&active, &map, plan, &f, season);
            match Role::at(y.year) {
                Role::Slopes => {
                    map.fit_year(plan, &f, &y.map, &y.events);
                    active.fit_year(&y.starts, &f, &y.active);
                }
                Role::Gate => {
                    map.gate_year(plan, &f, &y.map, &y.events);
                    active.gate_year(&y.starts, &f, &y.active);
                }
                // Selection years never reach a coefficient.
                Role::Select => {}
            }
        }
        let fit = &frozen["arms"][i]["fit"];
        assert_eq!(json!(active), fit["active"], "{}", train::tag(i));
        assert_eq!(json!(map), fit["map"], "{}", train::tag(i));
        let (geometry, plan) = prep.last().unwrap();
        row.score(&active, &map, plan, &fields(geometry, i), &last);
        row
    });
    eprintln!(
        "All coefficients equal the frozen ones. {:.0} s",
        clock.elapsed().as_secs_f64()
    );

    let dir = root().join(".cache/consistency");
    fs::create_dir_all(&dir)?;
    let mut gain = std::io::BufWriter::new(fs::File::create(dir.join("gain.f32"))?);
    let mut hit = std::io::BufWriter::new(fs::File::create(dir.join("hit.i8"))?);
    for row in &rows {
        for k in 0..PARTS.len() {
            assert_eq!(row.gain[k].len(), cases[k].len());
            for v in &row.gain[k] {
                gain.write_all(&v.to_le_bytes())?;
            }
            hit.write_all(&row.hit[k].iter().map(|&v| v as u8).collect::<Vec<_>>())?;
        }
    }
    gain.flush()?;
    hit.flush()?;
    let mut table = csv::Writer::from_path(dir.join("cases.csv"))?;
    table.write_record(["part", "year", "lat", "lon", "ring", "depth"])?;
    for c in cases.iter().flatten() {
        let v = [
            c.year.to_string(),
            c.lat.to_string(),
            c.lon.to_string(),
            c.ring.to_string(),
            c.depth.to_string(),
        ];
        table.write_record(std::iter::once(c.part.to_string()).chain(v))?;
    }
    table.flush()?;
    let names: Vec<_> = arms.iter().map(|&i| train::tag(i)).collect();
    fs::write(dir.join("arms.json"), serde_json::to_vec(&names)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hits_count_the_first_of_tied_tiles() {
        let mut p = [0.01; N];
        assert!(top_five(&p, 4) && !top_five(&p, 5));
        p[50] = 0.02;
        assert!(top_five(&p, 50) && top_five(&p, 3) && !top_five(&p, 4));
    }

    #[test]
    fn a_twentieth_of_the_cells_is_marked() {
        let p: Vec<_> = (0..200).map(|i| 1. / (i + 1) as f64).collect();
        let t = top(&p);
        assert!(t[..10].iter().all(|&x| x) && !t[10..].iter().any(|&x| x));
    }
}
