//! Mechanism and location controls for the exploratory ocean timing contrast.
use crate::background::{Background, Estimate};
use crate::bathy::Bathy;
use crate::coupled::{shift, STEPS};
use crate::crust::Crust;
use crate::elastic::{phases, Ocean};
use crate::geography::{self, Row};
use crate::hankel::{Grid, Transfer, Waves};
use crate::receiver::{insert_layer, Fault, Inclusion, Projection::*};
use crate::reversal::Clock;
use crate::slab::Slabs;
use crate::stats::{mean, Comparison, DRAWS};
use crate::transfer_stats::{Change, Track};
use crate::{dates, ocean, quiet, Error, Event};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;
use std::thread;

pub(crate) const RATIO: f64 = 1.1;
pub(crate) const THICKNESS: f64 = 50.;
const PERIODS: [&str; 2] = ["pooled", "repeat"];
const BANDS: [&str; 2] = ["depth_0_40", "depth_70_150"];

pub(crate) struct Model {
    ocean: Ocean,
    bathy: Bathy,
    crust: Crust,
    grid: Grid,
    slabs: Slabs,
    background: Background,
}

struct Site {
    row: Row,
    tracks: BTreeMap<&'static str, Track>,
    overlap: bool,
    geometry: Option<(f64, f64)>,
    inside: bool,
    inside15: bool,
    stress: Option<Estimate>,
}

impl Model {
    pub(crate) fn read(root: &Path, history: &[Event]) -> Result<Self, Error> {
        Ok(Self {
            ocean: Ocean::read(root)?,
            bathy: Bathy::read(root)?,
            crust: Crust::read(root)?,
            grid: Grid::new(false),
            slabs: Slabs::read(root)?,
            background: Background::new(history),
        })
    }

    fn history_host(&self, e: &Event) -> (Transfer, Option<Inclusion>) {
        let (host, body, _, _) = self.history_with_pressure(e, []);
        (host, body)
    }

    pub(crate) fn history_with_pressure<const N: usize>(
        &self,
        e: &Event,
        extra_d: [f64; N],
    ) -> (Transfer, Option<Inclusion>, f64, [Waves; N]) {
        let elevation = self.bathy.elevation_km(e.lat, e.lon);
        let solid = e.depth + elevation;
        assert!(solid > 0.);
        let profile = self.crust.profile(e.lat, e.lon);
        let frame = self.slabs.at(e.lat, e.lon);
        let body = Inclusion::new(frame.as_ref(), &profile, solid, elevation)
            .filter(|f| f.inside(THICKNESS));
        let (host, pressure) = self
            .grid
            .spectrum(e, &self.ocean, solid)
            .with_pressure(e, &profile, solid, extra_d);
        (host, body, solid, pressure)
    }

    /// Shear, effective unclamping and mean tension in Pa, ordered M2, S2, K1, O1.
    pub(crate) fn state_waves(&self, e: &Event) -> [Waves; 3] {
        let (host, body) = self.history_host(e);
        Fault::new(e, None).state_waves(&host, body, RATIO)
    }

    /// Same physical solution as the slab study, retaining the full time
    /// track for the catalog direction and recomputing the aligned track
    /// with only information from prior years.
    pub(crate) fn history_tracks(
        &self,
        e: &Event,
        year: i64,
        prior: Option<Estimate>,
    ) -> [Track; 3] {
        let (host, body) = self.history_host(e);
        let clock = Clock(std::array::from_fn(|i| phases(shift(e.time, year, i))));
        let resolve = |bg: Option<Estimate>, rule| {
            if body.is_none() && bg.is_none() {
                clock.full(&host, 1)
            } else {
                clock.track(Fault::new(e, bg).waves(&host, body, RATIO, rule))
            }
        };
        [
            resolve(None, Catalog),
            resolve(self.background.at(e), Aligned),
            resolve(prior, Aligned),
        ]
    }

    fn site(&self, e: &Event, year: i64) -> Option<Site> {
        let elevation = self.bathy.elevation_km(e.lat, e.lon);
        let solid = e.depth + elevation;
        if solid <= 0. {
            return None;
        }
        let profile = self.crust.profile(e.lat, e.lon);
        let frame = self.slabs.at(e.lat, e.lon);
        let unique = frame.as_ref().filter(|f| !f.overlap);
        let bg = self.background.at(e);
        let fault = Fault::new(e, bg);
        let clock = Clock(std::array::from_fn(|i| phases(shift(e.time, year, i))));
        let field = self.grid.spectrum(e, &self.ocean, solid.min(15.));
        let host = field.at(e, &profile, solid);
        let host15 = field.at(e, &profile, 15.);
        let geometry = |z| Inclusion::new(unique, &profile, z, elevation);
        let slab = |z, h| geometry(z).filter(|f| f.inside(h));
        let body = slab(solid, THICKNESS);
        let body15 = slab(15., THICKNESS);
        let reference = clock.full(&host, 1);
        let reference15 = clock.full(&host15, 1);
        // Use the reference exactly when neither correction applies.
        // This avoids giving roundoff the appearance of an interaction.
        let calc = |body: Option<Inclusion>, ratio, projection| {
            if body.is_none() && (matches!(projection, Catalog) || bg.is_none()) {
                reference
            } else {
                clock.track(fault.waves(&host, body, ratio, projection))
            }
        };
        let inclined = calc(body, RATIO, Catalog);
        let stress = calc(None, 1., Aligned);
        let combined = calc(body, RATIO, Aligned);
        let combined15 = if body15.is_none() && !fault.aligned() {
            reference15
        } else {
            clock.track(fault.waves(&host15, body15, RATIO, Aligned))
        };
        let (column, column15) = if let Some(f) = unique {
            let layers = insert_layer(&profile, f, elevation, THICKNESS, RATIO);
            let resolve = |z| clock.track(fault.waves(&field.at(e, &layers, z), None, 1., Aligned));
            (resolve(solid), resolve(15.))
        } else {
            (combined, combined15)
        };
        // With the identity contrast both paths must agree at every phase.
        let identity = clock.track(fault.waves(&host, body, 1., Catalog));
        for (x, y) in identity.into_iter().zip(reference) {
            assert!((x - y).abs() < 1e-6, "inconsistent harmonic projection");
        }
        let excess = |v: &Track| v[0] - mean(v);
        let tracks = BTreeMap::from([
            ("column", column),
            ("column_15", column15),
            ("reference", reference),
            ("reference_15", reference15),
            ("inclined", inclined),
            ("stress", stress),
            ("combined", combined),
            ("combined_15", combined15),
            ("flat", calc(body.map(Inclusion::flat), RATIO, Aligned)),
            ("thin", calc(slab(solid, 30.), RATIO, Aligned)),
            ("thick", calc(slab(solid, 90.), RATIO, Aligned)),
            ("soft", calc(body, 0.9, Aligned)),
            ("stiff", calc(body, 1.2, Aligned)),
            ("preferred", calc(body, RATIO, Preferred)),
        ]);
        let row = Row {
            year,
            event: *e,
            slab: unique.map(|f| f.id.clone()),
            fault: ocean::fault_class(e),
            actual: [excess(&reference), excess(&combined)],
            at15: [excess(&reference15), excess(&combined15)],
        };
        Some(Site {
            row,
            tracks,
            overlap: frame.as_ref().is_some_and(|f| f.overlap),
            geometry: unique.map(|f| (f.normal[0].acos().to_degrees(), f.rms_km)),
            inside: body.is_some(),
            inside15: body15.is_some(),
            stress: bg.filter(|_| fault.aligned()),
        })
    }
}

#[derive(Default)]
struct Band {
    missing: usize,
    overlap: usize,
    unique: usize,
    dip: f64,
    misfit: f64,
    inside: usize,
    inside15: usize,
    supported: usize,
    neighbors: usize,
    years: usize,
    coherence: f64,
    both: usize,
    models: BTreeMap<&'static str, Comparison>,
    changes: BTreeMap<&'static str, Change>,
}

impl Band {
    fn record(&mut self, s: &Site) {
        let year = s.row.year;
        self.overlap += usize::from(s.overlap);
        if let Some((dip, misfit)) = s.geometry {
            self.unique += 1;
            self.dip += dip;
            self.misfit += misfit;
        }
        self.inside += usize::from(s.inside);
        self.inside15 += usize::from(s.inside15);
        if let Some(bg) = s.stress {
            self.supported += 1;
            self.neighbors += bg.events;
            self.years += bg.years;
            self.coherence += bg.coherence;
            self.both += usize::from(s.inside);
        }
        let t = &s.tracks;
        for (&key, track) in t {
            self.models.entry(key).or_default().add(year, track);
        }
        let mut compare = |name, new: &Track, old: &Track| {
            self.changes.entry(name).or_default().add(year, new, old)
        };
        for (key, new, old) in [
            ("slab_only", "inclined", "reference"),
            ("stress_only", "stress", "reference"),
            ("combined", "combined", "reference"),
            ("dip", "combined", "flat"),
            ("transmission", "column", "stress"),
            ("column_depth", "column", "column_15"),
            ("slab_given_stress", "combined", "stress"),
            ("reference_depth", "reference", "reference_15"),
            ("combined_depth", "combined", "combined_15"),
        ] {
            compare(key, &t[new], &t[old]);
        }
        let diff = |a: &str, b: &str| -> Track { std::array::from_fn(|i| t[a][i] - t[b][i]) };
        compare(
            "interaction",
            &diff("combined", "stress"),
            &diff("inclined", "reference"),
        );
        if s.inside {
            compare("slab_inside", &t["inclined"], &t["reference"]);
        }
        if s.stress.is_some() {
            compare("stress_supported", &t["stress"], &t["reference"]);
            if s.inside {
                compare("both_supported", &t["combined"], &t["reference"]);
            }
        }
    }

    fn report(&self) -> Value {
        let average = |sum: f64, n| (n > 0usize).then(|| sum / n as f64);
        let models: BTreeMap<_, _> = self
            .models
            .iter()
            .map(|(k, v)| (k, v.summary("Pa")))
            .collect();
        let changes: BTreeMap<_, _> = self.changes.iter().map(|(k, v)| (k, v.report())).collect();
        json!({"models":models,"changes":changes,"coverage":{
            "nonpositive_solid":self.missing,"overlapping_slabs":self.overlap,
            "unique_slab":self.unique, "mean_dip_deg":average(self.dip,self.unique),
            "mean_corner_rms_km":average(self.misfit,self.unique),
            "inside":self.inside,"inside_15":self.inside15,"stress":self.supported,
            "both":self.both,"mean_neighbors":average(self.neighbors as f64,self.supported),
            "mean_years":average(self.years as f64,self.supported),
            "mean_coherence":average(self.coherence,self.supported)
        }})
    }
}

/// Integrate the two depth bands in parallel. Reduce in catalog order.
pub(crate) fn for_each<T: Send>(
    events: &[Event],
    compute: &(impl Fn(&Event, i64) -> T + Sync),
    mut collect: impl FnMut(&Event, i64, T),
) {
    let mut selected = Vec::new();
    for (i, e) in events.iter().enumerate() {
        let year = dates::date(e.time.floor() as i64).0;
        if (1977..=2025).contains(&year)
            && e.mw >= 5.5
            && e.depth > 0.
            && e.depth <= 150.
            && (e.depth <= 40. || e.depth > 70.)
            && quiet(e, &events[..i])
        {
            selected.push((e, year));
        }
    }
    let workers = thread::available_parallelism().map_or(1, |n| n.get().min(6));
    for (i, batch) in selected.chunks(600).enumerate() {
        let results = thread::scope(|scope| {
            let tasks: Vec<_> = batch
                .chunks(batch.len().div_ceil(workers))
                .map(|chunk| {
                    scope.spawn(move || {
                        chunk
                            .iter()
                            .map(|&(e, y)| compute(e, y))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            tasks
                .into_iter()
                .flat_map(|t| t.join().unwrap())
                .collect::<Vec<_>>()
        });
        for (&(e, y), site) in batch.iter().zip(results) {
            collect(e, y, site);
        }
        eprintln!(
            "Integrated {} / {} sites",
            i * 600 + batch.len(),
            selected.len()
        );
    }
}

fn compare(events: &[Event], model: &Model) -> Value {
    let mut bands: [[Band; 2]; 2] = Default::default();
    let mut rows: [Vec<Row>; 2] = Default::default();
    for_each(events, &|e, y| model.site(e, y), |e, y, site| {
        let p = usize::from((2000..=2013).contains(&y));
        let band = &mut bands[p][usize::from(e.depth > 70.)];
        if let Some(s) = site {
            band.record(&s);
            rows[p].push(s.row);
        } else {
            band.missing += 1;
        }
    });
    let mut out = json!({"across_periods":geography::across_periods(&rows)});
    for (p, key) in PERIODS.iter().enumerate() {
        for (band, name) in BANDS.iter().enumerate() {
            out[*key][*name] = bands[p][band].report();
        }
        out[*key]["geography"] = geography::report(&rows[p]);
    }
    out
}

pub fn study(root: &Path, archive: &[u8]) -> Result<Value, Error> {
    let history = ocean::history(root, archive)?;
    let model = Model::read(root, &history)?;
    let mut result = compare(&history, &model);
    let old: Value =
        serde_json::from_slice(&std::fs::read(root.join("research/loading/reversal.json"))?)?;
    for period in PERIODS {
        for band in BANDS {
            let replay = &result[period][band]["models"]["reference"];
            let prior = &old[period][band]["models"]["D1"];
            if prior["events"] != replay["events"]
                || ["mean_excess", "matched_rms"].iter().any(|k| {
                    (prior[*k].as_f64().unwrap() - replay[*k].as_f64().unwrap()).abs() > 1e-6
                })
            {
                return Err(format!("reference changed in {period} {band}").into());
            }
        }
    }
    result["design"] = json!({
        "plan_sha256":format!("{:x}",Sha256::digest(include_bytes!("../slab-plan.md"))),
        "pooled":[[1977,1999],[2014,2025]],"repeat":[2000,2013],"steps":STEPS,"band_draws":DRAWS,
        "reference":"D1","ratio":RATIO,"thickness_km":THICKNESS,"fixed_solid_km":15.
    });
    Ok(result)
}
