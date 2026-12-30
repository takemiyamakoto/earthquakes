//! Compare elastic and hydraulic responses with the same load, mechanisms,
//! calendar shifts and depth bands. See reversal-plan.md.
use crate::bathy::Bathy;
use crate::coupled::{shift, Resolved, STEPS};
use crate::crust::Crust;
use crate::diffusion::{skin_km, DIFFUSIVITIES, PERIOD_HOURS};
use crate::elastic::{phases, Ocean, Surface};
use crate::hankel::{Grid, Transfer, Waves};
use crate::stats::{mean, DRAWS};
use crate::transfer_stats::{Samples, Study, Track};
use crate::{dates, ocean, quiet, Error, Event};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::thread;

struct Model {
    ocean: Ocean,
    bathy: Bathy,
    crust: Crust,
    grid: Grid,
    fine: Grid,
}

struct Receiver {
    year: i64,
    depth: f64,
    solid: f64,
    moho: f64,
    original: Track,
    samples: Option<Samples>,
    refined: Option<Track>,
}

pub(crate) struct Clock(pub(crate) [Waves; STEPS]);

impl Clock {
    pub(crate) fn track(&self, w: Waves) -> Track {
        self.0
            .map(|p| 1000. * p.iter().zip(w).map(|(v, x)| (v * x).re).sum::<f64>())
    }
    pub(crate) fn full(&self, response: &Transfer, d: usize) -> Track {
        self.track(std::array::from_fn(|i| {
            response.layered[i] + response.extra[d][i]
        }))
    }
}

impl Model {
    fn receiver(&self, e: &Event, year: i64, check: bool) -> Receiver {
        let dates: Track = std::array::from_fn(|i| shift(e.time, year, i));
        let clock = Clock(dates.map(phases));
        let baseline = |depth| {
            let site = Event { depth, ..*e };
            let pressure = Surface::new(&site, &self.ocean, None, 500., 32, 64);
            dates.map(|t| 1000. * Resolved::new(pressure.water(t), e.planes).coupled())
        };
        // Catalog depth is positive below sea level. Positive topography
        // adds overburden and water depth subtracts from it.
        let solid = e.depth + self.bathy.elevation_km(e.lat, e.lon);
        let profile = self.crust.profile(e.lat, e.lon);
        let moho = profile[..profile.len() - 1]
            .iter()
            .map(|r| r.thickness_km)
            .sum();
        let mut r = Receiver {
            year,
            depth: e.depth,
            solid,
            moho,
            original: baseline(e.depth),
            samples: None,
            refined: None,
        };
        if solid <= 0. {
            return r;
        }
        let min_z = if e.depth > 70. { solid.min(15.) } else { solid };
        let field = self.grid.spectrum(e, &self.ocean, min_z);
        let s = field.at(e, &profile, solid);
        let at_15 = (e.depth > 70.).then(|| {
            let shallow = field.at(e, &profile, 15.);
            [clock.track(shallow.uniform), clock.full(&shallow, 1)]
        });
        r.samples = Some(Samples {
            bathy: baseline(solid),
            spectral: clock.track(s.uniform),
            layered: clock.track(s.layered),
            diffused: std::array::from_fn(|i| clock.full(&s, i)),
            shear: clock.track(s.shear),
            normal: clock.track(s.normal),
            at_15,
        });
        if check {
            let high = self
                .fine
                .spectrum(e, &self.ocean, solid)
                .at(e, &profile, solid);
            r.refined = Some(clock.full(&high, 1));
        }
        r
    }
}

#[derive(Default)]
struct Check {
    n: usize,
    squares: f64,
    errors: f64,
}
impl Check {
    fn record(&mut self, main: &Track, fine: &Track) {
        let (ma, mb) = (mean(main), mean(fine));
        self.n += 1;
        for (&x, &y) in main.iter().zip(fine) {
            self.squares += (x - ma).powi(2);
            self.errors += ((x - ma) - (y - mb)).powi(2);
        }
    }
    fn report(&self) -> Value {
        json!({"sites":self.n,"rms_difference_pa":(self.errors/(self.n*STEPS) as f64).sqrt(),
            "relative_rms_difference":(self.errors/self.squares).sqrt()})
    }
}

fn compare(events: &[Event], model: &Model) -> Value {
    let mut study = Study::default();
    let mut checks: [Check; 3] = Default::default();
    let mut min_solid = f64::INFINITY;
    let mut sequence = [0usize; 3];
    let mut selected = Vec::new();
    for (i, e) in events.iter().enumerate() {
        let year = dates::date(e.time.floor() as i64).0;
        if !(1977..=2025).contains(&year)
            || e.mw < 5.5
            || e.depth <= 0.
            || e.depth > 150.
            || !quiet(e, &events[..i])
        {
            continue;
        }
        let band = [40., 70.].partition_point(|&d| e.depth > d);
        let check = sequence[band].is_multiple_of(40);
        sequence[band] += 1;
        selected.push((e, year, check));
    }
    // Compute in bounded batches. Reduce in chronological order so results
    // are identical for different machine sizes.
    let workers = thread::available_parallelism().map_or(1, |n| n.get().min(6));
    for (i, batch) in selected.chunks(1200).enumerate() {
        let rows = thread::scope(|scope| {
            let tasks: Vec<_> = batch
                .chunks(batch.len().div_ceil(workers))
                .map(|chunk| {
                    scope.spawn(move || {
                        chunk
                            .iter()
                            .map(|&(e, y, c)| model.receiver(e, y, c))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            tasks
                .into_iter()
                .flat_map(|t| t.join().unwrap())
                .collect::<Vec<_>>()
        });
        for r in rows {
            study.record(
                r.year,
                r.depth,
                r.solid,
                r.moho,
                &r.original,
                r.samples.as_ref(),
            );
            if r.solid > 0. {
                min_solid = min_solid.min(r.solid)
            }
            if let (Some(x), Some(y)) = (r.samples, r.refined) {
                let band = [40., 70.].partition_point(|&d| r.depth > d);
                checks[band].record(&x.diffused[1], &y);
            }
        }
        eprintln!(
            "Integrated {} / {} receivers",
            i * 1200 + batch.len(),
            selected.len()
        );
    }
    let mut result = study.report();
    result["numerics"] = json!({"minimum_positive_solid_km":min_solid,
       "depth_0_40":checks[0].report(),"depth_40_70":checks[1].report(),"depth_70_150":checks[2].report()});
    result
}

pub fn study(root: &Path, archive: &[u8]) -> Result<Value, Error> {
    let history = ocean::history(root, archive)?;
    let model = Model {
        ocean: Ocean::read(root)?,
        bathy: Bathy::read(root)?,
        crust: Crust::read(root)?,
        grid: Grid::new(false),
        fine: Grid::new(true),
    };
    let mut result = compare(&history, &model);
    let old: Value = serde_json::from_slice(&std::fs::read(
        root.join("research/loading/ocean-results.json"),
    )?)?;
    for (band, prior) in [
        ("depth_0_40", &old["pooled"]["overall"]),
        ("depth_40_70", &old["diagnostics"]["depth_40_70"]),
        ("depth_70_150", &old["diagnostics"]["depth_70_150"]),
    ] {
        let replay = &result["pooled"][band]["original"];
        if prior["events"] != replay["events"]
            || ["mean_excess", "matched_rms"].iter().any(|key| {
                (prior[*key].as_f64().unwrap() - replay[*key].as_f64().unwrap()).abs() > 1e-6
            })
        {
            return Err(format!("original ocean comparison changed in {band}").into());
        }
    }
    result["design"] = json!({
        "plan_sha256":format!("{:x}",Sha256::digest(include_bytes!("../reversal-plan.md"))),
        "pooled":[[1977,1999],[2014,2025]],"repeat":[2000,2013],"steps":STEPS,"draws":DRAWS,
        "diffusivity_m2_s":DIFFUSIVITIES,"constituents":["M2","S2","K1","O1"],
        "skin_depth_km":DIFFUSIVITIES.map(|d|PERIOD_HOURS.map(|t|skin_km(d,t)))
    });
    Ok(result)
}
