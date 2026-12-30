//! Local load and elastic sensitivity at two one-degree cells. The three
//! disk contributions are complex sums. The wet-node substitutions keep
//! the ocean mask but need not be dynamically realizable tide fields.
use crate::bathy::Bathy;
use crate::crust::Crust;
use crate::elastic::{offset, Ocean, WATER_KPA_PER_M};
use crate::hankel::{Grid, Transfer, Waves};
use crate::receiver::{Fault, Inclusion, Projection};
use crate::slab::Slabs;
use crate::subduction::{RATIO, THICKNESS};
use crate::{downdip, ocean, opposition, Error, Event};
use num_complex::Complex64 as C;
use serde_json::{json, Value};
use std::path::Path;

const CENTERS: [[i32; 2]; 2] = [[2, 127], [6, 127]];
const OUTER: usize = 2;

fn band(km: f64) -> usize {
    if km < 100. {
        0
    } else if km < 250. {
        1
    } else {
        OUTER
    }
}

#[derive(Default, Clone, Copy)]
struct Summary {
    nodes: usize,
    weight: f64,
    amplitude: f64,
    total: C,
}

impl Summary {
    fn add(&mut self, pressure: C, area: f64) {
        if pressure.norm() > 0. {
            self.nodes += 1;
            self.weight += area;
            self.amplitude += pressure.norm() * area;
            self.total += area * pressure;
        }
    }

    fn mean_amp(&self) -> f64 {
        self.amplitude / self.weight
    }

    fn unit(&self) -> C {
        self.total / self.total.norm()
    }

    fn replace(&self, height: C, mode: Mode) -> C {
        let a = height.norm();
        if a == 0. {
            return height;
        }
        let reference_m = self.mean_amp() / WATER_KPA_PER_M;
        match mode {
            Mode::Phase => self.unit() * a,
            Mode::Amp => height * (reference_m / a),
            Mode::Both => self.unit() * reference_m,
        }
    }
}

#[derive(Clone, Copy)]
enum Mode {
    Phase,
    Amp,
    Both,
}

type Ring = [Summary; 2];

/// Use fixed cell centers to distinguish an ocean pattern from migration
/// within a cell. At these latitudes the 500 km disk fits within ±5°.
fn reference(ocean: &Ocean, center: [i32; 2]) -> Result<[Ring; 3], Error> {
    let mut result = [Ring::default(); 3];
    let [lat, lon] = center.map(f64::from);
    let s = lat.to_radians().sin();
    let c = lat.to_radians().cos();
    for i in -40..=40 {
        let y = lat + f64::from(i) / 8.;
        let (u, v) = y.to_radians().sin_cos();
        for j in -40..=40 {
            let dx = f64::from(j) / 8.;
            let km = 6371.
                * (s * u + c * v * dx.to_radians().cos())
                    .clamp(-1., 1.)
                    .acos();
            if km <= 500. {
                for (a, p) in result[band(km)].iter_mut().zip(ocean.pressure(y, lon + dx)) {
                    a.add(p, v);
                }
            }
        }
    }
    if result
        .iter()
        .flatten()
        .any(|r| r.weight <= 0. || r.total.norm() <= 1.0e-12)
    {
        return Err("undefined wet-node reference".into());
    }
    Ok(result)
}

fn stats(r: Ring) -> Value {
    json!({
        "wet_nodes":r.map(|v| v.nodes),
        "mean_amp_kpa":r.map(|v| v.mean_amp()),
        "phase_deg":r.map(|v| v.total.arg().to_degrees()),
        "coherence":r.map(|v| v.total.norm()/v.amplitude)
    })
}

fn pa(w: Waves) -> [[f64; 2]; 2] {
    [w[0], w[1]].map(|v| [1000. * v.re, 1000. * v.im])
}

struct Model {
    bathy: Bathy,
    crust: Crust,
    slabs: Slabs,
    ocean: Ocean,
    grid: Grid,
    refined: Grid,
}

impl Model {
    fn target(&self, e: &Event, center: [i32; 2], ref_ring: Ring) -> Result<Value, Error> {
        let elevation = self.bathy.elevation_km(e.lat, e.lon);
        let z = e.depth + elevation;
        let profile = self.crust.profile(e.lat, e.lon);
        let frame = self.slabs.at(e.lat, e.lon);
        let slab =
            Inclusion::new(frame.as_ref(), &profile, z, elevation).filter(|v| v.inside(THICKNESS));
        let fault = Fault::new(e, None);
        let project = |v: &Transfer| fault.waves(v, slab, RATIO, Projection::Catalog);
        let full = |g: &Grid| g.spectrum(e, &self.ocean, z).at(e, &profile, z);
        let column = full(&self.grid);
        let base = project(&column);
        // The same D=1 correction as the baseline, with the local
        // stiffness jump suppressed. The uniform half-space has no
        // interfaces and its surface correction vanishes at these depths.
        let host = fault.waves(&column, None, RATIO, Projection::Catalog);
        let evaluate =
            |f: &dyn Fn(f64, f64) -> Waves| project(&self.grid.custom(z, f).at(e, &profile, z));
        let rings: [Waves; 3] = std::array::from_fn(|i| {
            evaluate(&|s, w| {
                if band(s.hypot(w)) != i {
                    return Waves::default();
                }
                let (lat, lon) = offset(e.lat, e.lon, s, w);
                self.ocean.pressure(lat, lon)
            })
        });
        for (k, expected) in base.iter().enumerate() {
            let combined = rings.iter().map(|r| r[k]).sum::<C>();
            if (combined - expected).norm() > 1.0e-9 {
                return Err("annular loads disagree with whole footprint".into());
            }
        }
        let mut row = json!({
            "time":e.time,"lat":e.lat,"lon":e.lon,"depth":e.depth,"mw":e.mw,
            "center":center,"base":pa(base),"host":pa(host),"uniform":pa(column.uniform),
            "refined":pa(project(&full(&self.refined))),
            "near":pa(rings[0]),"middle":pa(rings[1]),"far":pa(rings[2])
        });
        for (label, mode) in [
            ("phase", Mode::Phase),
            ("amp", Mode::Amp),
            ("both", Mode::Both),
        ] {
            for (prefix, local) in [("flat", false), ("local", true)] {
                let response = evaluate(&|s, w| {
                    let (lat, lon) = offset(e.lat, e.lon, s, w);
                    if local && band(s.hypot(w)) == OUTER {
                        return self.ocean.pressure(lat, lon);
                    }
                    self.ocean.map_height(lat, lon, |k, h| {
                        if k < 2 {
                            ref_ring[k].replace(h, mode)
                        } else {
                            h
                        }
                    })
                });
                row[format!("{prefix}_{label}")] = json!(pa(response));
            }
        }
        Ok(row)
    }
}

/// Independent material sampling for volume calculations in the ignored
/// cache. Ambiguous or incomplete positions get no slab stiffness jump.
fn slab_grid(slabs: &Slabs) -> Vec<Vec<Option<[f64; 2]>>> {
    (-60..=140)
        .map(|i| {
            (1170..=1370)
                .map(|j| {
                    slabs
                        .at(f64::from(i) / 10., f64::from(j) / 10.)
                        .filter(|v| !v.overlap)
                        .map(|v| [v.depth_km, v.normal[0]])
                })
                .collect()
        })
        .collect()
}

pub fn export(root: &Path, archive: &[u8]) -> Result<(), Error> {
    let events = ocean::history(root, archive)?;
    let model = Model {
        bathy: Bathy::read(root)?,
        crust: Crust::read(root)?,
        slabs: Slabs::read(root)?,
        ocean: Ocean::read(root)?,
        grid: Grid::new(false),
        refined: Grid::new(true),
    };
    let mut references = Vec::new();
    let mut outer = Vec::new();
    for center in CENTERS {
        let rings = reference(&model.ocean, center)?;
        references.push(json!({"center":center,"rings":rings.map(stats)}));
        outer.push(rings[OUTER]);
    }
    let mut targets = Vec::new();
    for (i, e) in events.iter().enumerate() {
        let center = opposition::center(e.lat, e.lon);
        if let Some(j) = CENTERS.iter().position(|&x| x == center) {
            if downdip::eligible(e, &events[..i]) {
                targets.push(model.target(e, center, outer[j])?);
            }
        }
    }
    serde_json::to_writer(
        std::io::stdout().lock(),
        &json!({"references":references, "targets":targets, "slab_grid":slab_grid(&model.slabs)}),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wet_nodes_keep_coast_phase_and_units() {
        let mut r = Summary::default();
        r.add(C::new(0., WATER_KPA_PER_M), 3.);
        r.add(C::new(0., 3. * WATER_KPA_PER_M), 1.);
        r.add(C::default(), 1.);
        assert_eq!(r.nodes, 2);
        let h = C::new(-2., 0.);
        assert!((r.replace(h, Mode::Phase) - C::new(0., 2.)).norm() < 1.0e-12);
        assert!((r.replace(h, Mode::Amp) - C::new(-1.5, 0.)).norm() < 1.0e-12);
        assert!((r.replace(h, Mode::Both) - C::new(0., 1.5)).norm() < 1.0e-12);
        assert_eq!(r.replace(C::default(), Mode::Both), C::default());
        assert_eq!(pa([h; 4]), [[-2000., 0.]; 2]);
    }

    #[test]
    fn circular_reference_crosses_the_phase_seam() {
        let mut r = Summary::default();
        r.add(C::new(-1., 0.1), 1.);
        r.add(C::new(-1., -0.1), 1.);
        assert_eq!(r.unit(), C::new(-1., 0.));
    }

    #[test]
    fn annuli_are_disjoint_for_both_grids() {
        assert_eq!(
            [0., 99.99, 100., 249.99, 250., 500.].map(band),
            [0, 0, 1, 1, 2, 2]
        );
        // The radial breakpoints fall on composite panel boundaries.
        for n in [80, 160] {
            assert_eq!((100 * n) % 500, 0);
            assert_eq!((250 * n) % 500, 0);
        }
    }
}
