//! Exploratory mechanism-conditioned timing checks. No forecast is issued.
mod background;
mod band;
mod bathy;
mod catalog;
mod clusters;
mod coast;
mod contrasts;
mod coupled;
mod crust;
mod cycle;
#[allow(dead_code)]
#[path = "../../sky/src/dates.rs"]
mod dates;
mod diffusion;
mod downdip;
mod east;
mod elastic;
#[allow(dead_code)]
#[path = "../../sky/src/ephem.rs"]
mod ephem;
mod friction;
mod geography;
mod gravity;
mod hankel;
mod hydraulic_input;
mod hydraulics;
mod layers;
mod m2_clock;
mod magnitude;
mod ocean;
mod olivine;
mod opposition;
mod petrology;
mod receiver;
mod receivers;
mod recurrence;
mod regime;
mod reversal;
mod ringing;
mod seven;
mod seven_tides;
mod slab;
mod state;
mod stats;
mod stress_rate;
mod subduction;
mod thermal;
#[allow(dead_code)]
#[path = "../../sky/src/tide.rs"]
mod tide;
mod transfer_stats;
mod weather;

use catalog::Event;
use curved_patches::dot;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use stats::Comparison;
use std::path::Path;
use weather::Weather;

type Error = Box<dyn std::error::Error>;

/// In the radial, south and east basis. No radial shear for these loads.
#[derive(Default, Clone, Copy, Debug)]
pub struct Stress {
    pub rr: f64,
    pub ss: f64,
    pub ee: f64,
    pub se: f64,
}

impl Stress {
    fn contract(self, b: Self) -> f64 {
        self.rr * b.rr + self.ss * b.ss + self.ee * b.ee + 2. * self.se * b.se
    }
}

fn verified(path: &Path, record: &Value) -> Result<Vec<u8>, Error> {
    let bytes = std::fs::read(path)?;
    if record["bytes"] != bytes.len() || record["sha256"] != format!("{:x}", Sha256::digest(&bytes))
    {
        return Err(format!("{} differs from its manifest", path.display()).into());
    }
    Ok(bytes)
}

/// Great-circle separation on the same geocentric sphere used for the tides.
fn distance(a: &Event, b: &Event) -> f64 {
    dot(a.site.up, b.site.up).clamp(-1., 1.).acos() * tide::RADIUS / 1000.
}

/// A crude sensitivity check on aftershock clustering. Only past events enter.
fn quiet(event: &Event, earlier: &[Event]) -> bool {
    !earlier
        .iter()
        .rev()
        .take_while(|p| event.time - p.time <= 7.)
        .any(|p| p.time < event.time && p.mw >= 5.5 && distance(p, event) <= 200.)
}

#[derive(Default)]
struct Sample {
    tide: Comparison,
    moon: Comparison,
    sun: Comparison,
    planets: Comparison,
    air: Comparison,
    pressure: Comparison,
    temperature: Comparison,
    adjusted: Comparison,
    modes: ringing::Modes,
}

impl Sample {
    fn summary(&self) -> Value {
        json!({
            "moon_and_sun": self.tide.summary("kPa"),
            "moon": self.moon.summary("kPa"),
            "sun": self.sun.summary("kPa"),
            "other_planets": self.planets.summary("kPa"),
            "air_shear_change": self.air.summary("kPa"),
            "pressure_change": self.pressure.summary("kPa"),
            "temperature_change": self.temperature.summary("K"),
            "temperature_after_pressure": self.adjusted.summary("K"),
            "ringing": self.modes.summary()
        })
    }
}

fn study(events: &[Event], weather: &Weather) -> Value {
    let start = dates::civil(2000, 1, 1) as f64;
    let sources = ringing::sources(events, start);
    let smaller = ringing::omit_largest(&sources);
    let mut omitted = ringing::Modes::default();
    let [mut main, mut all, mut no_ten, mut free] = std::array::from_fn(|_| Sample::default());
    for (index, e) in events.iter().enumerate() {
        if e.time < start || e.depth > 40. || e.mw < 5.5 {
            continue;
        }
        let day = e.time.floor() as i64;
        let (y, m, _) = dates::date(day);
        let month = dates::civil(y, m, 1);
        let end = dates::civil(y + i64::from(m == 12), m % 12 + 1, 1);
        let sky: [[f64; 3]; 24] = std::array::from_fn(|k| {
            let time = day as f64 + (e.time.fract() + k as f64 / 24.).fract();
            gravity::gravity(&e.site, time).map(|s| e.shear.contract(s))
        });
        let changes = weather.changes(e.lat, e.lon, day, month, end);
        let record = |sample: &mut Sample| {
            sample.tide.add(month, &sky.map(|[a, b, _]| a + b));
            sample.moon.add(month, &sky.map(|s| s[0]));
            sample.sun.add(month, &sky.map(|s| s[1]));
            sample.planets.add(month, &sky.map(|s| s[2]));
            if let Some(w) = &changes {
                let shear: Vec<_> = w
                    .kpa
                    .iter()
                    .map(|&p| e.shear.contract(weather::air_load(p)))
                    .collect();
                sample.air.add(month, &shear);
                sample.pressure.add(month, &w.kpa);
                sample.temperature.add(month, &w.kelvin);
                sample.adjusted.add(month, &w.adjusted());
            }
            sample.modes.record(e, &sources);
        };
        record(&mut all);
        if quiet(e, &events[..index]) {
            record(&mut main);
            if e.depth != 10. {
                record(&mut no_ten);
            }
            if e.free_depth {
                record(&mut free);
            }
            omitted.record(e, &smaller);
        }
    }
    json!({
        "years": [2000, 2013],
        "catalog": "Global CMT, centroid times, Mw >= 5.5, depth <= 40 km",
        "design": "Retrospective. See docs/loading.md. Mechanisms are known after rupture.",
        "draws": stats::DRAWS,
        "weather_only": weather.on_warming_days(),
        "sources": sources.len(),
        "quiet": main.summary(),
        "all": all.summary(),
        "quiet_without_10_km": no_ten.summary(),
        "quiet_free_depth": free.summary(),
        "quiet_without_largest_source": omitted.summary()
    })
}

fn main() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest: Value = serde_json::from_slice(&std::fs::read(root.join("data/sources.json"))?)?;
    let file = "jan76_dec20.ndk";
    let path = root.join(".cache/sources/gcmt").join(file);
    let archive = verified(&path, &manifest["gcmt"]["files"][file])?;
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let result =
        match args.as_slice() {
            [mode] if mode == "hydraulics" => return hydraulics::export(&root, hydraulics::Study::Hydraulics),
            [mode] if mode == "opposition" => return opposition::export(&root, &archive),
            [mode] if mode == "stress-rate" => return stress_rate::export(&root, &archive),
            [mode] if mode == "magnitude" => return magnitude::export(&root, &archive),
            [mode] if mode == "clusters" => return clusters::export(&root, &archive),
            [mode] if mode == "seven" => return seven::export(&root, &archive),
            [mode] if mode == "downdip" => return downdip::export(&root, &archive),
            [mode] if mode == "east" => return east::export(&root, &archive),
            [mode] if mode == "beats" => return hydraulics::export(&root, hydraulics::Study::Beats),
            [mode] if mode == "hydraulic-input" => return hydraulic_input::export(&root, &archive),
            [mode] if mode == "m2-clock" => return m2_clock::export(&root, &archive),
            [mode] if mode == "receivers" => return receivers::export(&root, &archive),
            [mode] if mode == "slab-thermal" => return petrology::export(&root, &archive),
            [mode] if mode == "slab-sites" => return petrology::sites(&root),
            [mode] if mode == "fault-state" => return state::export(&root, &archive),
            [mode] if mode == "cycle-input" => return cycle::export(&root, &archive),
            [mode] if mode == "ocean" => ocean::study(&root, &archive)?,
            [mode] if mode == "reversal" => reversal::study(&root, &archive)?,
            [mode] if mode == "slab" => subduction::study(&root, &archive)?,
            _ if args.is_empty() || args == ["coupled"] => {
                let events = catalog::read(&path)?;
                let weather = Weather::read(&root.join(".cache/loading"))?;
                if args.is_empty() {
                    study(&events, &weather)
                } else {
                    coupled::study(&root, &events, &weather)?
                }
            }
            _ => return Err(
                "usage: loading [coupled|ocean|reversal|slab|cycle-input|fault-state|slab-sites|slab-thermal|receivers|m2-clock|hydraulic-input|hydraulics|beats|opposition|stress-rate|magnitude|clusters|seven|downdip|east]"
                    .into(),
            ),
        };
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn example(time: f64, lon: f64) -> Event {
        Event {
            time,
            lat: 0.,
            lon,
            depth: 15.,
            free_depth: true,
            mw: 5.5,
            site: tide::Site::new(0., lon),
            plunges: [90., 0., 0.],
            planes: [[0., 1., 0.], [1., 0., 0.]],
            shear: Stress {
                rr: 0.5,
                ss: -0.5,
                ..Stress::default()
            },
        }
    }
    #[test]
    fn great_circle_and_week_cutoffs() {
        let e = example(8., 179.5);
        assert!((distance(&e, &example(1., -179.5)) - 111.195).abs() < 0.01);
        assert!(!quiet(&e, &[example(1., -179.5)]));
        assert!(quiet(&e, &[example(0.99, -179.5)]));
        assert!(quiet(&e, &[example(3., -175.)]));
        assert!(quiet(&e, &[example(8., 179.5)]));
    }
    #[test]
    fn projection_includes_both_shear_entries_and_no_hydrostatic_work() {
        let s = Stress {
            se: 0.5,
            ..Stress::default()
        };
        assert_eq!(s.contract(s), 0.5);
        let d = example(0., 0.).shear;
        assert_eq!(
            d.contract(Stress {
                rr: 1.,
                ss: 1.,
                ee: 1.,
                se: 0.
            }),
            0.
        );
        assert_eq!(d.contract(weather::air_load(1.)), -0.5);
    }
}
