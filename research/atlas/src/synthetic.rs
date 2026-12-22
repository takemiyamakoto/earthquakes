//! Known geometry, realistic location errors, and default depths. How often
//! does each method find the truth, and how often does it invent a crossing?
use crate::data::{pinned, Quake};
use crate::geo::{attitude, ecef, geodetic, offset, unit};
use crate::{features, geometry::Frame, surface, world, Event};
use curved_patches::{mixture, parallel, patch::Shape, rng::Rng, Mixture, V3};
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Scene {
    /// One bending slab.
    Slab,
    /// The slab cut by a vertical fault striking north at x = -60 km.
    Crossing,
    /// Scattered hypocenters with no sheet at all.
    Volume,
}
const LAT: f64 = -20.;
const LON: f64 = 179.;

fn slab(x: f64) -> f64 {
    let s = x + 150.;
    30. + 0.35 * s + 0.0008 * s * s
}

fn draw(scene: Scene, n: usize, pins: bool, rng: &mut Rng) -> Vec<Quake> {
    (0..n)
        .map(|i| {
            let (x, y, z) = match scene {
                Scene::Volume => (
                    90. * rng.normal(),
                    90. * rng.normal(),
                    90. + 45. * rng.normal(),
                ),
                Scene::Crossing if i % 3 == 0 => (
                    -60. + 2. * rng.normal(),
                    60. * rng.normal(),
                    68. + 22. * rng.normal(),
                ),
                _ => {
                    let x = -150. + 300. * rng.unit();
                    (x, 80. * rng.normal(), slab(x) + 4. * rng.normal())
                }
            };
            let [lat, lon] = offset(LAT, LON, x + 7. * rng.normal(), y + 7. * rng.normal());
            let mut depth = (z + 6. * rng.normal()).clamp(1., 690.);
            // Shallow sources often receive a default depth, as in ComCat.
            let odds = if depth < 70. { 0.65 } else { 0.08 };
            if pins && rng.unit() < odds {
                depth = if rng.unit() < 0.9 { 10. } else { 35. };
            }
            Quake {
                id: String::new(),
                time: i as f64,
                lat,
                lon,
                depth,
                mag: 5.,
                unit: unit(lat, lon),
                at: ecef(lat, lon, depth),
            }
        })
        .collect()
}

/// The original two-sheet fit and its crossing rule: both footprints within
/// two RMS spreads, depths from 0 to 700 km, surfaces at least 5° apart.
/// Returns the crossing depths found on a 96 by 96 lattice.
fn original(events: &[Quake]) -> (usize, Vec<f64>) {
    let rows: Vec<Event> = events
        .iter()
        .map(|e| Event {
            point: e.unit,
            depth: e.depth,
        })
        .collect();
    let frame = Frame::new(unit(LAT, LON));
    let Ok(fit) = surface::fit(&frame, &rows.iter().collect::<Vec<_>>()) else {
        return (0, vec![]);
    };
    let [a, b] = fit.sheets.as_slice() else {
        return (1, vec![]);
    };
    let on = |s: &surface::Sheet, x: f64, y: f64| {
        let [p, q, t] = s.spread;
        let (dx, dy) = (x - s.center[0], y - s.center[1]);
        let z = surface::depth(&s.coef, [x, y]);
        (0. ..=700.).contains(&z)
            && ((dx * t.cos() + dy * t.sin()) / p).hypot((dy * t.cos() - dx * t.sin()) / q) <= 2.
    };
    let slope = |s: &surface::Sheet, x: f64, y: f64| {
        let [_, b, c, d, e, f] = s.coef;
        [b + 2. * d * x + e * y, c + e * x + 2. * f * y, -1.]
    };
    let base = if a.spread[0] * a.spread[1] < b.spread[0] * b.spread[1] {
        a
    } else {
        b
    };
    let at = |i: usize, j: usize| {
        let (u, v) = (
            2. * base.spread[0] * (i as f64 / 48. - 1.),
            2. * base.spread[1] * (j as f64 / 48. - 1.),
        );
        let (s, c) = base.spread[2].sin_cos();
        [
            base.center[0] + u * c - v * s,
            base.center[1] + u * s + v * c,
        ]
    };
    let gap = |p: [f64; 2]| surface::depth(&a.coef, p) - surface::depth(&b.coef, p);
    let mut depths = vec![];
    for i in 0..96 {
        for j in 0..96 {
            let p = at(i, j);
            for q in [at(i + 1, j), at(i, j + 1)] {
                if (gap(p) > 0.) == (gap(q) > 0.) || !on(a, p[0], p[1]) || !on(b, p[0], p[1]) {
                    continue;
                }
                let (g, h) = (slope(a, p[0], p[1]), slope(b, p[0], p[1]));
                let dot = |u: [f64; 3], v: [f64; 3]| u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
                let cos = dot(g, h).abs() / (dot(g, g) * dot(h, h)).sqrt();
                if cos.min(1.).acos().to_degrees() >= 5. {
                    depths.push(surface::depth(&a.coef, p));
                }
            }
        }
    }
    (2, depths)
}

fn revised(events: &[Quake]) -> Option<Mixture> {
    let points: Vec<V3> = events
        .iter()
        .filter(|e| !pinned(e.depth))
        .map(|e| e.at)
        .collect();
    if points.len() < 24 {
        return None;
    }
    let mut m = mixture::select(&points, None, &world::config(Shape::Flat), None)?;
    m.refine(&points, None, &world::config(Shape::Curved), None);
    Some(m)
}

pub fn study(replicates: u64) -> Value {
    let mut out = vec![];
    for scene in [Scene::Slab, Scene::Crossing, Scene::Volume] {
        for pins in [false, true] {
            for n in [80, 250, 800] {
                let seeds: Vec<u64> = (0..replicates).collect();
                let rows = parallel::map(&seeds, |&s| {
                    let mut rng = Rng::new(s * 7919 + n as u64 * 31 + u64::from(pins));
                    let events = draw(scene, n, pins, &mut rng);
                    let (_, old) = original(&events);
                    let shallow = !old.is_empty() && old.iter().all(|z| *z < 25.);
                    let Some(m) = revised(&events) else {
                        return (!old.is_empty(), shallow, false, None, None, None);
                    };
                    let seams = features::crossings(&m);
                    // The steepest well supported sheet, compared with vertical.
                    let tilt = |p: &curved_patches::Patch| attitude(p.axes[2], LAT, LON)[0];
                    let wall = m
                        .patches
                        .iter()
                        .filter(|p| world::sheetlike(p))
                        .map(tilt)
                        .fold(None, |a: Option<f64>, b| Some(a.map_or(b, |a| a.max(b))));
                    // Mean depth error of the nearest sheet along the true slab.
                    let mut miss = vec![];
                    let mut bend = vec![];
                    for i in -5..=5 {
                        let x = f64::from(i) * 25.;
                        let [lat, lon] = offset(LAT, LON, x, 0.);
                        let p = ecef(lat, lon, slab(x));
                        let near = m
                            .patches
                            .iter()
                            .filter(|q| world::sheetlike(q))
                            .filter(|q| {
                                let [u, v, _] = q.local(p);
                                q.reach(u, v) < 2.
                            });
                        if let Some(q) = near.min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
                        {
                            miss.push(q.distance(p));
                            let [u, v, _] = q.local(p);
                            let rate: f64 = 0.35 + 0.0016 * (x + 150.);
                            bend.push((
                                q.curvatures(u, v)[0].abs(),
                                0.0016 / (1. + rate * rate).powf(1.5),
                            ));
                        }
                    }
                    // Horizontal offset between found and true crossing lines.
                    let gap = seams
                        .iter()
                        .flat_map(|s| s.path.iter().flatten())
                        .map(|p| {
                            ((p[1] - LON + 540.).rem_euclid(360.) - 180.).to_radians()
                                * 6371.
                                * LAT.to_radians().cos()
                                + 60.
                        })
                        .map(f64::abs)
                        .fold(f64::INFINITY, f64::min);
                    let miss = (!miss.is_empty()).then(|| crate::score::mean(&miss));
                    let bend = (!bend.is_empty()).then(|| {
                        [
                            crate::score::mean(&bend.iter().map(|b| b.0).collect::<Vec<_>>()),
                            crate::score::mean(&bend.iter().map(|b| b.1).collect::<Vec<_>>()),
                        ]
                    });
                    (
                        !old.is_empty(),
                        shallow,
                        !seams.is_empty(),
                        miss,
                        bend,
                        wall.map(|w| (w, gap)),
                    )
                });
                let rate = |f: &dyn Fn(usize) -> bool| {
                    (0..rows.len()).filter(|&i| f(i)).count() as f64 / rows.len() as f64
                };
                let median = |mut v: Vec<f64>| {
                    v.sort_by(f64::total_cmp);
                    v.get(v.len() / 2).copied()
                };
                let row = json!({
                    "scene": format!("{scene:?}").to_lowercase(), "default_depths": pins, "events": n, "replicates": rows.len(),
                    "original_crossing_rate": rate(&|i| rows[i].0),
                    "original_shallow_rate": rate(&|i| rows[i].1),
                    "revised_crossing_rate": rate(&|i| rows[i].2),
                    "slab_miss_km": median(rows.iter().filter_map(|r| r.3).collect()),
                    "curvature": median(rows.iter().filter_map(|r| r.4.map(|b| b[0])).collect()),
                    "true_curvature": median(rows.iter().filter_map(|r| r.4.map(|b| b[1])).collect()),
                    "steepest_dip": median(rows.iter().filter_map(|r| r.5.map(|w| w.0)).collect()),
                    "crossing_offset_km": median(rows.iter().filter_map(|r| r.5.map(|w| w.1)).filter(|g| g.is_finite()).collect()),
                });
                eprintln!("{row}");
                out.push(row);
            }
        }
    }
    let _ = geodetic;
    json!({"replicates": replicates, "location_error_km": {"horizontal": 7, "depth": 6}, "rows": out})
}
