//! Chronological tidal histories for the same-year timing comparison.
//! Per-event input and output belong only in the local ignored cache.
use crate::coupled::{shift, STEPS};
use crate::elastic::phases;
use crate::friction::{Load, Parameters, State, BASE, CASES};
use crate::hankel::Waves;
use crate::subduction::Model;
use crate::{dates, ocean, Error, Event};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::thread;

#[derive(Clone, Copy)]
pub(crate) enum Action {
    Grid,
    Quake([f64; 3]),
    January,
    Sample(usize),
}

pub(crate) struct Knot {
    pub time: f64,
    pub tide: Load,
    pub mean: f64,
    pub action: Action,
}

pub(crate) fn ordered(t: f64, year: i64, steps: &[[f64; 4]]) -> Vec<(f64, Action)> {
    let start = dates::civil(year - 10, 1, 1) as f64;
    let cutoff = dates::civil(year, 1, 1) as f64;
    let mut special = vec![(cutoff, Action::January)];
    for &[u, s, n, m] in steps {
        assert!((start..cutoff).contains(&u));
        special.push((u, Action::Quake([s, n, m])));
    }
    special.extend((0..STEPS).map(|i| (shift(t, year, i), Action::Sample(i))));
    special.sort_by(|a, b| a.0.total_cmp(&b.0));
    special
}

pub(crate) fn path(
    start: f64,
    special: &[(f64, Action)],
    waves: &[Waves; 3],
    daily: usize,
) -> Vec<Knot> {
    let mut knots = Vec::with_capacity(daily * 4020 + special.len());
    let mut grid = 0;
    let mut append = |time, action| {
        let phase = phases(time);
        let project = |w: &Waves| w.iter().zip(phase).map(|(a, b)| (a * b).re).sum::<f64>();
        let tide = Load {
            shear: project(&waves[0]),
            normal: project(&waves[1]),
        };
        knots.push(Knot {
            time,
            tide,
            mean: project(&waves[2]),
            action,
        });
    };
    append(start, Action::Grid);
    for &(time, action) in special {
        while start + (grid + 1) as f64 / (daily as f64) < time {
            grid += 1;
            append(start + grid as f64 / daily as f64, Action::Grid);
        }
        append(time, action);
    }
    knots
}

fn integrate(path: &[Knot], params: Parameters) -> Value {
    let mut wet = State::new(params);
    let mut dry = wet;
    wet.start_tide(path[0].tide);
    let zero = Load::default();
    let mut jan = None;
    let mut with = vec![f64::NAN; STEPS];
    let mut without = with.clone();
    for step in path.windows(2) {
        let (a, b) = (&step[0], &step[1]);
        let dt = b.time - a.time;
        wet.advance(dt, a.tide, b.tide);
        dry.advance(dt, zero, zero);
        match b.action {
            Action::Grid => (),
            Action::Quake(jump) => {
                wet.earthquake(b.tide, jump);
                dry.earthquake(zero, jump);
            }
            Action::January => {
                jan = Some([dry.pore, dry.relief, dry.age, dry.log_rate()]);
            }
            Action::Sample(j) => {
                with[j] = wet.log_rate();
                without[j] = dry.log_rate();
            }
        }
    }
    assert!(with.iter().chain(&without).all(|x| x.is_finite()));
    json!({"with":with, "without":without, "january":jan.unwrap(),
           "min_pa":wet.min_compression.min(dry.min_compression)})
}

pub(crate) fn receiver<'a>(events: &'a [Event], row: &Value) -> (&'a Event, i64) {
    let year = row["year"].as_i64().unwrap();
    let time = row["time"].as_f64().unwrap();
    assert!((1986..=2025).contains(&year));
    assert!((dates::civil(year, 1, 1) as f64..dates::civil(year + 1, 1, 1) as f64).contains(&time));
    let idx = events.partition_point(|e| e.time < time - 1e-8);
    let mut matches = events[idx..]
        .iter()
        .take_while(|e| e.time <= time + 1e-8)
        .filter(|e| {
            [
                ("lat", e.lat),
                ("lon", e.lon),
                ("mw", e.mw),
                ("depth", e.depth),
            ]
            .into_iter()
            .all(|(k, v)| (v - row[k].as_f64().unwrap()).abs() < 1e-8)
        });
    let event = matches.next().expect("cannot match target");
    assert!(matches.next().is_none());
    (event, year)
}

fn evaluate(model: &Model, events: &[Event], row: &Value) -> Value {
    let (event, year) = receiver(events, row);
    let steps: Vec<[f64; 4]> = serde_json::from_value(row["steps"].clone()).unwrap();
    let special = ordered(event.time, year, &steps);
    let waves = model.state_waves(event);
    let start = dates::civil(year - 10, 1, 1) as f64;
    let hourly = path(start, &special, &waves, 24);
    let mut raw = vec![f64::NAN; STEPS];
    for point in &hourly {
        if let Action::Sample(i) = point.action {
            raw[i] = point.tide.coulomb();
        }
    }
    let mut cases = json!({});
    for &(name, params) in CASES {
        cases[name] = integrate(&hourly, params);
    }
    drop(hourly);
    cases["half_hour"] = integrate(&path(start, &special, &waves, 48), BASE);
    json!({"time":event.time, "ocean_pa":raw, "cases":cases})
}

pub(crate) fn inputs(root: &Path) -> Result<(Value, String), Error> {
    let raw = std::fs::read(root.join(".cache/loading/state-input.json"))?;
    let input: Value = serde_json::from_slice(&raw)?;
    let digest = format!("{:x}", Sha256::digest(include_bytes!("../state-plan.md")));
    if input["plan_sha256"] != digest {
        return Err("state input plan changed".into());
    }
    let rows = input["targets"].as_array().ok_or("missing target rows")?;
    if rows.len() != 212 {
        return Err("changed eleven-cell sample".into());
    }
    Ok((input, format!("{:x}", Sha256::digest(&raw))))
}

pub fn export(root: &Path, archive: &[u8]) -> Result<(), Error> {
    let (input, input_hash) = inputs(root)?;
    let rows = input["targets"].as_array().unwrap();
    let events = ocean::history(root, archive)?;
    let model = Model::read(root, &events)?;
    let workers = thread::available_parallelism().map_or(1, |n| n.get().min(8));
    let result: Vec<_> = thread::scope(|scope| {
        let mut handles = vec![];
        for batch in rows.chunks(rows.len().div_ceil(workers)) {
            handles.push(scope.spawn(|| {
                batch
                    .iter()
                    .map(|r| evaluate(&model, &events, r))
                    .collect::<Vec<_>>()
            }));
        }
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    let output = json!({"plan_sha256":input["plan_sha256"],"input_sha256":input_hash,
                        "targets":result});
    serde_json::to_writer(std::io::stdout().lock(), &output)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decimated_candidates_are_sorted_before_simulation() {
        let year = 2000;
        let first = dates::civil(year, 1, 1) as f64;
        let actions = ordered(first + 365.8, year, &[[first - 0.1, 0., 0., 0.]]);
        assert_eq!(actions.len(), STEPS + 2);
        assert!(matches!(actions[0].1, Action::Quake(_)));
        assert!(matches!(actions[1].1, Action::January));
        assert!(matches!(actions.last().unwrap().1, Action::Sample(0)));
        assert!(actions.windows(2).all(|w| w[0].0 < w[1].0));
    }

    #[test]
    #[should_panic]
    fn exclude_even_early_target_year_sources() {
        let t = dates::civil(2000, 1, 1) as f64;
        ordered(t + 4., 2000, &[[t, 1., 1., 0.]]);
    }
}
