//! Geometry of fitted sheets and history of past events, one row per cell.
use crate::data::{pinned, root, Quake, Result};
use crate::geo::{geodetic, unit};
use crate::grid::{deposit, Grid};
use crate::world::sheetlike;
use curved_patches::{
    dot, linalg::cross, linalg::norm, linalg::scale, linalg::sub, parallel, rng::Rng, seams,
    Mixture, Patch, V3,
};

/// A crossing between two sheets of a mixture.
#[derive(Clone, Debug)]
pub struct Seam {
    pub patches: [usize; 2],
    /// Latitude, longitude, depth for each end of each segment.
    pub path: Vec<[[f64; 3]; 2]>,
    pub angle: f64,
}

pub const MIN_ANGLE: f64 = 15.;
pub const REACH: f64 = 2.;

pub fn crossings(m: &Mixture) -> Vec<Seam> {
    let ids: Vec<usize> = (0..m.patches.len())
        .filter(|&i| sheetlike(&m.patches[i]))
        .collect();
    let mut pairs = vec![];
    for (k, &i) in ids.iter().enumerate() {
        for &j in &ids[k + 1..] {
            let (a, b) = (&m.patches[i], &m.patches[j]);
            if norm(sub(a.origin, b.origin)) < 2.3 * REACH * (a.spread[0] + b.spread[0]) {
                pairs.push((i, j));
            }
        }
    }
    parallel::map(&pairs, |&(i, j)| {
        let lines = seams::intersect(&m.patches[i], &m.patches[j], 48, REACH, MIN_ANGLE);
        let angle = lines.iter().map(|s| s.angle).sum::<f64>() / lines.len().max(1) as f64;
        let path: Vec<_> = lines
            .iter()
            .map(|s| s.ends.map(geodetic))
            .filter(|e| e.iter().all(|p| (0. ..=700.).contains(&p[2])))
            .collect();
        Seam {
            patches: [i, j],
            path,
            angle,
        }
    })
    .into_iter()
    .filter(|s| !s.path.is_empty())
    .collect()
}

pub fn boundaries() -> Result<Vec<[f64; 2]>> {
    let text = std::fs::read(root().join("public/plates/PB2002_boundaries.json"))?;
    let json: serde_json::Value = serde_json::from_slice(&text)?;
    let mut out = vec![];
    for f in json["features"].as_array().ok_or("no features")? {
        let line: Vec<[f64; 2]> = f["geometry"]["coordinates"]
            .as_array()
            .ok_or("no line")?
            .iter()
            .map(|p| [p[1].as_f64().unwrap(), p[0].as_f64().unwrap()])
            .collect();
        for w in line.windows(2) {
            let (a, b) = (unit(w[0][0], w[0][1]), unit(w[1][0], w[1][1]));
            let steps = (crate::geo::arc(a, b) / 10.).ceil().max(1.) as usize;
            for k in 0..=steps {
                let t = k as f64 / steps as f64;
                let p = [0, 1, 2].map(|i| a[i] + t * (b[i] - a[i]));
                let p = scale(p, 1. / norm(p));
                out.push([p[2].asin().to_degrees(), p[1].atan2(p[0]).to_degrees()]);
            }
        }
    }
    Ok(out)
}

/// Distance from each cell center to the nearest listed point, capped.
pub fn distance(grid: &Grid, points: &[[f64; 2]], cap: f64) -> Vec<f64> {
    let mut out = vec![cap; grid.len()];
    // Points sharing a fine cell give nearly equal distances.
    let mut seen = std::collections::HashSet::new();
    for p in points {
        if seen.insert(((p[0] * 20.) as i32, (p[1] * 20.) as i32)) {
            grid.near(p[0], p[1], cap, |i, d| out[i] = out[i].min(d));
        }
    }
    out
}

/// Kernel sums of past epicenters. Every event counts, pinned or not.
pub fn smooth(
    grid: &Grid,
    events: &[Quake],
    width: impl Fn(usize) -> f64 + Sync,
    weight: impl Fn(&Quake) -> f64 + Sync,
) -> Vec<f64> {
    let chunks: Vec<usize> = (0..events.len()).step_by(4000).collect();
    let parts = parallel::map(&chunks, |&a| {
        let mut f = vec![0.; grid.len()];
        for i in a..(a + 4000).min(events.len()) {
            deposit(
                grid,
                &mut f,
                events[i].lat,
                events[i].lon,
                width(i),
                weight(&events[i]),
            );
        }
        f
    });
    let mut out = vec![0.; grid.len()];
    for p in parts {
        out.iter_mut().zip(p).for_each(|(a, b)| *a += b);
    }
    out
}

/// Distance in km to the kth nearest other epicenter, within limits.
pub fn spacing(events: &[Quake], k: usize, low: f64, high: f64) -> Vec<f64> {
    let units: Vec<V3> = events.iter().map(|e| e.unit).collect();
    // Bin by coarse cell so each search touches few candidates.
    let g = Grid::new(90);
    let mut bins: Vec<Vec<usize>> = vec![vec![]; g.len()];
    for (i, e) in events.iter().enumerate() {
        bins[g.index(e.lat, e.lon)].push(i);
    }
    let ids: Vec<usize> = (0..events.len()).collect();
    parallel::map(&ids, |&i| {
        let mut near = vec![];
        g.near(events[i].lat, events[i].lon, high + 160., |c, _| {
            near.extend(
                bins[c]
                    .iter()
                    .filter(|&&j| j != i)
                    .map(|&j| crate::geo::arc(units[i], units[j])),
            );
        });
        if near.len() < k {
            return high;
        }
        near.select_nth_unstable_by(k - 1, f64::total_cmp)
            .1
            .clamp(low, high)
    })
}

pub const NAMES: [&str; 13] = [
    "boundary",
    "history",
    "broad",
    "recent",
    "stress", // baseline
    "support",
    "curvature",
    "crossing", // primary questions
    "gaussian",
    "gradient",
    "angle",
    "complexity",
    "agreement", // secondary
];
pub const BASE: std::ops::Range<usize> = 0..5;

/// History covariates at the start of a window. Nothing later is read.
pub fn history(grid: &Grid, past: &[Quake], start: f64, boundary: &[f64]) -> [Vec<f64>; 5] {
    debug_assert!(past.iter().all(|e| e.time < start));
    let n = past.len() as f64;
    let share = |f: Vec<f64>, n: f64| -> Vec<f64> {
        f.into_iter()
            .map(|v| (v / n.max(1.) * grid.len() as f64 + 1e-3).ln())
            .collect()
    };
    let widths = spacing(past, 3, 18., 120.);
    let fine = share(smooth(grid, past, |i| widths[i], |_| 1.), n);
    let broad = share(smooth(grid, past, |_| 220., |_| 1.), n);
    let late: Vec<Quake> = past
        .iter()
        .filter(|e| e.time >= start - 730.)
        .cloned()
        .collect();
    let recent = share(smooth(grid, &late, |_| 40., |_| 1.), late.len() as f64);
    // Large earthquakes weighted by rupture area and age, as an Omori-like
    // proxy for aftershock sequences still under way.
    let big: Vec<Quake> = past.iter().filter(|e| e.mag >= 6.5).cloned().collect();
    let load = smooth(
        grid,
        &big,
        |i| 15. * 10_f64.powf(0.5 * (big[i].mag - 6.5)),
        |e| 10_f64.powf(e.mag - 6.5) / (1. + (start - e.time) / 30.),
    );
    let load = load.into_iter().map(|v| (1. + 100. * v).ln()).collect();
    [
        boundary.iter().map(|d| (-d / 100.).exp()).collect(),
        fine,
        broad,
        recent,
        load,
    ]
}

#[derive(Clone, Copy, PartialEq)]
pub enum Null {
    None,
    /// Trade curvature values between sheets and spin each crossing about
    /// the sheet it belongs to. Footprints stay fixed.
    Shuffle(u64),
}

/// Eight sheet covariates in the order of `NAMES`.
pub fn geometry(grid: &Grid, m: &Mixture, regional: &Mixture, null: Null) -> [Vec<f64>; 8] {
    features(grid, m, regional, &crossings(m), null)
}

/// The same with crossings already traced, for repeated null draws.
pub fn features(
    grid: &Grid,
    m: &Mixture,
    regional: &Mixture,
    seams: &[Seam],
    null: Null,
) -> [Vec<f64>; 8] {
    let ids: Vec<usize> = (0..m.patches.len())
        .filter(|&i| sheetlike(&m.patches[i]))
        .collect();
    let mut rng = Rng::new(if let Null::Shuffle(s) = null { s } else { 0 });
    let mut donor: Vec<usize> = ids.clone();
    if null != Null::None {
        for i in (1..donor.len()).rev() {
            donor.swap(i, rng.below(i + 1));
        }
    }
    let n = grid.len();
    let (mut count, mut bend, mut gauss) = (vec![0u32; n], vec![0_f64; n], vec![0_f64; n]);
    let (mut slope, mut mixed, mut agree) = (vec![0_f64; n], vec![0_f64; n], vec![0_f64; n]);
    let pairs: Vec<(usize, usize)> = ids.iter().copied().zip(donor).collect();
    let spots = parallel::map(&pairs, |&(i, d)| {
        sample(
            grid,
            m,
            regional,
            &m.patches[i],
            &m.patches[d],
            null == Null::None,
        )
    });
    for list in spots {
        for (cell, s) in list {
            count[cell] += 1;
            bend[cell] = bend[cell].max(s[0]);
            gauss[cell] = gauss[cell].max(s[1]);
            slope[cell] = slope[cell].max(s[2]);
            mixed[cell] = mixed[cell].max(s[3]);
            agree[cell] = agree[cell].max(s[4]);
        }
    }
    let (mut reach, mut angle) = (vec![0_f64; n], vec![0_f64; n]);
    for seam in seams {
        let pivot = geodetic(m.patches[seam.patches[0]].origin);
        let turn = if null == Null::None {
            0.
        } else {
            rng.unit() * std::f64::consts::TAU
        };
        let mut points: Vec<[f64; 2]> = seam.path.iter().flatten().map(|p| [p[0], p[1]]).collect();
        if turn != 0. {
            points = points
                .iter()
                .map(|p| spin(*p, [pivot[0], pivot[1]], turn))
                .collect();
        }
        let mut local: std::collections::HashMap<usize, f64> = Default::default();
        let mut seen = std::collections::HashSet::new();
        for p in points {
            if seen.insert(((p[0] * 10.) as i32, (p[1] * 10.) as i32)) {
                grid.near(p[0], p[1], 400., |i, d| {
                    let v = local.entry(i).or_insert(f64::INFINITY);
                    *v = v.min(d);
                });
            }
        }
        for (i, d) in local {
            let v = (-d / 50.).exp();
            reach[i] = reach[i].max(v);
            angle[i] = angle[i].max(v * seam.angle.to_radians().sin());
        }
    }
    [
        count.iter().map(|&c| f64::from(c).ln_1p()).collect(),
        bend.iter().map(|k| (1000. * k).ln_1p()).collect(),
        reach,
        gauss.iter().map(|k| (1e6 * k).ln_1p()).collect(),
        slope.iter().map(|k| (1e5 * k).ln_1p()).collect(),
        angle,
        mixed,
        agree,
    ]
}

/// Rotate a point about a pivot on the sphere.
pub fn spin(p: [f64; 2], pivot: [f64; 2], turn: f64) -> [f64; 2] {
    let (x, k) = (unit(p[0], p[1]), unit(pivot[0], pivot[1]));
    let (s, c) = turn.sin_cos();
    let kx = cross(k, x);
    let d = dot(k, x) * (1. - c);
    let q = [0, 1, 2].map(|i| x[i] * c + kx[i] * s + k[i] * d);
    [
        q[2].clamp(-1., 1.).asin().to_degrees(),
        q[1].atan2(q[0]).to_degrees(),
    ]
}

// One value set per cell touched by a sheet between 0 and 700 km depth.
fn sample(
    grid: &Grid,
    m: &Mixture,
    regional: &Mixture,
    p: &Patch,
    donor: &Patch,
    full: bool,
) -> Vec<(usize, [f64; 5])> {
    let mut cells: std::collections::BTreeMap<usize, [f64; 5]> = Default::default();
    let gap = grid.km() / 2.5;
    let steps = [0, 1].map(|k| ((REACH * p.spread[k] / gap).ceil() as i32).clamp(3, 60));
    for i in -steps[0]..=steps[0] {
        for j in -steps[1]..=steps[1] {
            let (s, t) = (
                REACH * f64::from(i) / f64::from(steps[0]),
                REACH * f64::from(j) / f64::from(steps[1]),
            );
            if s.hypot(t) > REACH {
                continue;
            }
            let (u, v) = (s * p.spread[0], t * p.spread[1]);
            let x = p.surface(u, v);
            let [lat, lon, z] = geodetic(x);
            if !(0. ..=700.).contains(&z) {
                continue;
            }
            // Curvature read at the matching relative position on the donor.
            let (du, dv) = (s * donor.spread[0], t * donor.spread[1]);
            let k = donor.curvatures(du, dv);
            let e = 1.;
            let top = |a: f64, b: f64| donor.curvatures(a, b)[0].abs();
            let rate = ((top(du + e, dv) - top(du - e, dv)) / (2. * e))
                .hypot((top(du, dv + e) - top(du, dv - e)) / (2. * e));
            let (mut entropy, mut agree) = (0., 0.);
            if full {
                entropy = m
                    .memberships(x, None)
                    .iter()
                    .filter(|q| **q > 1e-9)
                    .map(|q| -q * q.ln())
                    .sum();
                let parent = regional.patches.iter().max_by(|a, b| {
                    let f = |q: &Patch| q.weight.ln() + q.log_density(x, None);
                    f(a).total_cmp(&f(b))
                });
                if let Some(q) = parent {
                    let [a, b, _] = q.local(x);
                    agree = dot(q.normal(a, b), p.normal(u, v)).abs();
                }
            }
            let new = [k[0].abs(), (k[0] * k[1]).abs(), rate, entropy, agree];
            let old = cells.entry(grid.index(lat, lon)).or_insert([0.; 5]);
            for (o, n) in old.iter_mut().zip(new) {
                *o = o.max(n);
            }
        }
    }
    cells.into_iter().collect()
}

/// Events whose depths can inform geometry.
pub fn measured(events: &[Quake]) -> Vec<Quake> {
    events
        .iter()
        .filter(|e| !pinned(e.depth))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::arc;
    #[test]
    fn spinning_keeps_distance_to_the_pivot() {
        let (p, c) = ([10., 179.], [12., -179.5]);
        let q = spin(p, c, 2.1);
        let d = |a: [f64; 2]| arc(unit(a[0], a[1]), unit(c[0], c[1]));
        assert!((d(p) - d(q)).abs() < 1e-6 && arc(unit(p[0], p[1]), unit(q[0], q[1])) > 50.);
    }
}
