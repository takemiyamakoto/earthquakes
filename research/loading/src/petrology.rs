//! Pair the original targets with independent Slab2 tangent planes.
//! Geotherm assignment is kept separate from the timing scores.
use crate::band::{Band, Case, CASES, MAIN};
use crate::coupled::STEPS;
use crate::friction::{Load, State, BASE};
use crate::state::{Action, Knot};
use crate::{dates, ocean, slab::Slabs, state, subduction::Model, Error, Event};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{path::Path, thread};

pub fn sites(root: &Path) -> Result<(), Error> {
    let (input, hash) = state::inputs(root)?;
    let slabs = Slabs::read(root)?;
    let rows: Vec<_> = input["targets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let lat = r["lat"].as_f64().unwrap();
            let lon = r["lon"].as_f64().unwrap();
            let z = r["depth"].as_f64().unwrap();
            slabs.at(lat, lon).map(|f| {
                json!({"id":f.id,"overlap":f.overlap,
            "inward_km":(z-f.depth_km)*f.normal[0],"top_km":f.depth_km,"rms_km":f.rms_km})
            })
        })
        .collect();
    serde_json::to_writer(
        std::io::stdout().lock(),
        &json!({"state_sha256":hash,"frames":rows}),
    )?;
    Ok(())
}

fn combine(a: Load, b: Load) -> Load {
    Load {
        shear: a.shear + b.shear,
        normal: a.normal + b.normal,
    }
}

struct PairMember {
    band: Band,
    fault: State,
    samples: Vec<f64>,
    ocean: bool,
    jan: Option<Band>,
}

impl PairMember {
    fn start(mut band: Band, k: &Knot, ocean: bool) -> Self {
        let mut fault = State::new(BASE);
        if ocean {
            fault.start_tide(k.tide);
            band.jump(k.tide.shear, k.mean);
        }
        Self {
            band,
            fault,
            samples: vec![f64::NAN; STEPS],
            ocean,
            jan: None,
        }
    }

    fn step(&mut self, a: &Knot, b: &Knot) -> Result<(), &'static str> {
        let (from, to, mean) = if self.ocean {
            (a.tide, b.tide, b.mean - a.mean)
        } else {
            (Load::default(), Load::default(), 0.)
        };
        let before = combine(from, self.band.added);
        let days = b.time - a.time;
        self.band
            .advance(days * 86400., to.shear - from.shear, mean)?;
        let after = combine(to, self.band.added);
        // A large drop cannot be passed to the fault as one linear ramp.
        if (after.shear - before.shear).abs() > 1e6 {
            return Err("fault_rate_domain");
        }
        self.fault.advance(days, before, after);
        match b.action {
            Action::Quake(jump) => {
                self.fault.earthquake(after, jump);
                self.band.jump(jump[0], jump[2]);
            }
            Action::January => self.jan = Some(self.band),
            Action::Sample(j) => self.samples[j] = self.fault.log_rate(),
            _ => (),
        }
        Ok(())
    }
}

fn integrate(path: &[Knot], case: Case, profile: &Value) -> Value {
    let band = Band::new(case, profile);
    let mut wet = PairMember::start(band, &path[0], true);
    let mut dry = PairMember::start(band, &path[0], false);
    for pair in path.windows(2) {
        for run in [&mut wet, &mut dry] {
            if let Err(reason) = run.step(&pair[0], &pair[1]) {
                return json!({"stop":reason,"ocean":run.ocean,"diagnostics":run.band.diagnostics()});
            }
        }
    }
    assert!(wet
        .samples
        .iter()
        .chain(&dry.samples)
        .all(|x| x.is_finite()));
    json!({"with":wet.samples,"without":dry.samples,"diagnostics":wet.band.diagnostics(),
        "january":wet.jan.unwrap().diagnostics(),
        "dry_diagnostics":dry.band.diagnostics(),"min_pa":wet.fault.min_compression.min(dry.fault.min_compression)})
}

fn evaluate(model: &Model, events: &[Event], row: &Value, profile: &Value) -> Value {
    if profile["status"] != "mantle" {
        return Value::Null;
    }
    let (event, year) = state::receiver(events, row);
    assert!((event.depth - profile["point"][0].as_f64().unwrap()).abs() < 1e-8);
    let steps = serde_json::from_value::<Vec<[f64; 4]>>(row["steps"].clone()).unwrap();
    let special = state::ordered(event.time, year, &steps);
    let waves = model.state_waves(event);
    let start = dates::civil(year - 10, 1, 1) as f64;
    let hourly = state::path(start, &special, &waves, 24);
    let mut cases = json!({});
    for &case in CASES {
        cases[case.name] = integrate(&hourly, case, profile);
    }
    drop(hourly);
    let fine = state::path(start, &special, &waves, 48);
    cases["half_hour"] = integrate(&fine, MAIN, profile);
    let hot = CASES.iter().find(|c| c.name == "warm_fine").unwrap();
    cases["warm_fine_half_hour"] = integrate(&fine, *hot, profile);
    json!({"time":event.time,"cases":cases})
}

pub fn export(root: &Path, archive: &[u8]) -> Result<(), Error> {
    let (state, hash) = state::inputs(root)?;
    let bytes = std::fs::read(root.join(".cache/loading/thermal-slab/input.json"))?;
    let thermal: Value = serde_json::from_slice(&bytes)?;
    let digest = |data: &[u8]| format!("{:x}", Sha256::digest(data));
    if thermal["state_sha256"] != hash
        || thermal["plan_sha256"] != digest(include_bytes!("../petrology-plan.md"))
        || thermal["ledger_sha256"] != digest(include_bytes!("../slab-temperature.json"))
    {
        return Err("changed panel, geotherms or plan".into());
    }
    let rows = state["targets"].as_array().unwrap();
    let profiles = thermal["profiles"].as_array().unwrap();
    if profiles.len() != rows.len() {
        return Err("missing profiles".into());
    }
    let events = ocean::history(root, archive)?;
    let model = Model::read(root, &events)?;
    let workers = thread::available_parallelism().map_or(1, |n| n.get().min(8));
    let batch = rows.len().div_ceil(workers);
    let targets: Vec<_> = thread::scope(|scope| {
        let handles: Vec<_> = rows
            .chunks(batch)
            .zip(profiles.chunks(batch))
            .map(|(r, p)| {
                let (model, events) = (&model, &events);
                scope.spawn(move || {
                    r.iter()
                        .zip(p)
                        .map(|(x, y)| evaluate(model, events, x, y))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    serde_json::to_writer(
        std::io::stdout().lock(),
        &json!({"input_sha256":digest(&bytes),"targets":targets}),
    )?;
    Ok(())
}
