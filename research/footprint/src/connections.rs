//! Reconstruct the timing of each pre-issue component's observations.
//! Links describe local geometric overlap, not identified physical faults.
use super::*;
use crate::discovery::direct;
use curved_patches::{add, scale, sub};
use std::collections::HashMap;

pub(super) const NAMES: [&str; 8] = [
    "component activity, 2 vs previous 8 years",
    "component activity, 8 vs previous 16 years",
    "direction of recent activity along the component",
    "aligned overlap",
    "crossing overlap",
    "recent activity on aligned neighbors",
    "recent activity on crossing neighbors",
    "eight-year activity weighted by neighbor bend",
];

// Intentionally omit the counts and all forecasts from the packet.
#[derive(serde::Deserialize)]
struct Geometry {
    issue: i64,
    eligible: usize,
    seeds: [Vec<direct::Seed>; 2],
}

#[derive(Clone, Copy, Default)]
struct Activity {
    short: f64,
    long: f64,
    shift: [f64; 2],
}

#[derive(Default)]
struct Timing {
    // Most recent, then preceding, within each of the two windows.
    short: [usize; 2],
    long: [usize; 2],
}
impl Timing {
    fn add(&mut self, age: i64) {
        assert!(age > 0);
        if age <= 10 {
            self.short[usize::from(age > 2)] += 1;
        }
        if age <= 24 {
            self.long[usize::from(age > 8)] += 1;
        }
    }
}

// Log odds of an observation being recent relative to the entire eligible
// catalog in the same window. Give each patch eight global pseudo-events.
fn anomaly([r, b]: [usize; 2], [recent, before]: [usize; 2]) -> f64 {
    if r + b == 0 || recent == 0 || before == 0 {
        return 0.;
    }
    let p = recent as f64 / (recent + before) as f64;
    ((r as f64 / p + 8.) / (b as f64 / (1. - p) + 8.))
        .ln()
        .clamp(-3., 3.)
}

fn activity(p: &Patch, points: &[V3], ages: &[i64], global: &Timing) -> Activity {
    let mut t = Timing::default();
    let mut sums = [[0.; 2]; 2];
    for (&point, &age) in points.iter().zip(ages) {
        t.add(age);
        if age <= 10 {
            let local = p.local(point);
            for k in 0..2 {
                sums[usize::from(age > 2)][k] += (local[k] / p.spread[k]).clamp(-3., 3.);
            }
        }
    }
    // Recent minus earlier centroid in standardized tangent coordinates,
    // shrunk when either period is sparse. Reversing an axis reverses both
    // its shift and its projection coordinate, leaving their product intact.
    let [r, b] = t.short.map(|v| v as f64);
    let shift =
        std::array::from_fn(|k| (b * sums[0][k] - r * sums[1][k]) / (r * b + 2. * (r + b)).max(1.));
    Activity {
        short: anomaly(t.short, global.short),
        long: anomaly(t.long, global.long),
        shift,
    }
}

fn recover(
    before: &[Epicenter],
    issue: i64,
    fixed: bool,
    seeds: &[direct::Seed],
) -> Result<Vec<Activity>> {
    // Replay direct::seeds, including ordering for duplicate locations and
    // the rejected broad groups. No geometry is fitted here.
    let mut points = positions(before, fixed);
    let mut ages = HashMap::<_, Vec<i64>>::with_capacity(points.len());
    let mut global = Timing::default();
    for (&p, e) in points.iter().zip(before.iter().filter(|e| measured(e))) {
        let age = issue - e.year();
        global.add(age);
        ages.entry(p.map(f64::to_bits)).or_default().push(age);
    }
    let mut groups = Vec::new();
    split(&mut points, 96, &mut groups);
    let mut results = Vec::with_capacity(seeds.len());
    for group in groups {
        let times: Vec<_> = group
            .iter()
            .map(|p| ages.get_mut(&p.map(f64::to_bits)).unwrap().pop().unwrap())
            .collect();
        let (n, origin, cov) = moments(group, &vec![1.; group.len()]).unwrap();
        if eigen(cov).0[0].sqrt() > 600. {
            continue;
        }
        let s = seeds
            .get(results.len())
            .ok_or("missing pre-issue component")?;
        let delta = sub(s.patch.origin, origin);
        if dot(delta, delta) > 1e-12 || s.patch.n != n {
            return Err("component membership changed, run prepare-direct again".into());
        }
        results.push(activity(&s.patch, group, &times, &global));
    }
    if results.len() != seeds.len() {
        return Err("unexpected pre-issue component count".into());
    }
    Ok(results)
}

// Gaussian overlap at the common midpoint of two nearby centers. Include
// both finite tangent footprints and perpendicular distances. The 10 km
// tolerance prevents almost planar fits from behaving like point masses.
fn contact(p: &Patch, at: V3) -> (f64, V3, f64) {
    let [u, v, _] = p.local(at);
    let d = p.distance(at) / p.sigma.hypot(10.);
    let k = 100. * p.curvatures(u, v)[0].abs();
    (p.reach(u, v).powi(2) + d * d, p.normal(u, v), k / (1. + k))
}

#[derive(Default)]
struct Links {
    along: f64,
    across: f64,
    recent_along: f64,
    recent_across: f64,
    bent: f64,
}
impl Links {
    fn incoming(&mut self, w: f64, alignment: f64, bend: f64, source: Activity) {
        let a = w * alignment;
        let b = w - a;
        self.along += a;
        self.across += b;
        self.recent_along += a * source.short;
        self.recent_across += b * source.short;
        self.bent += w * bend * source.long;
    }

    fn values(&self) -> [f64; 5] {
        // One inactive neighbor of unit weight shrinks weak contacts.
        [
            (2. * self.along).ln_1p(),
            (4. * self.across).ln_1p(),
            2. * self.recent_along / (1. + self.along),
            2. * self.recent_across / (1. + self.across),
            3. * self.bent / (1. + self.along + self.across),
        ]
        .map(|v| v.clamp(-3., 3.))
    }
}

fn links(seeds: &[direct::Seed], timing: &[Activity]) -> Vec<Links> {
    let mut out: Vec<_> = seeds.iter().map(|_| Links::default()).collect();
    for (i, s) in seeds.iter().enumerate() {
        for (j, other) in seeds[..i].iter().enumerate() {
            let (p, q) = (&s.patch, &other.patch);
            let diff = sub(p.origin, q.origin);
            let d2 = dot(diff, diff);
            if d2 > 200. * 200. {
                continue;
            }
            let at = scale(add(p.origin, q.origin), 0.5);
            let (a, n, bend_p) = contact(p, at);
            let (b, m, bend_q) = contact(q, at);
            let w = (-0.5 * (a + b + d2 / (125. * 125.))).exp();
            // Squaring removes the arbitrary sign of each normal.
            let alignment = dot(n, m).powi(2).min(1.);
            out[i].incoming(w, alignment, bend_q, timing[j]);
            out[j].incoming(w, alignment, bend_p, timing[i]);
        }
    }
    out
}

pub(super) fn features(
    grid: &Grid,
    inputs: &[Epicenter],
    issue: i64,
    fixed: bool,
) -> Result<Vec<[f64; 8]>> {
    let mut packet: Geometry = serde_json::from_slice(&fs::read(direct::packet_path(issue))?)?;
    let before = &inputs[..inputs.partition_point(|e| e.year() < issue)];
    if packet.issue != issue || packet.eligible != before.iter().filter(|e| measured(e)).count() {
        return Err("pre-issue footprint inputs disagree with geometry packet".into());
    }
    let seeds = std::mem::take(&mut packet.seeds[usize::from(fixed)]);
    let timing = recover(before, issue, fixed, &seeds)?;
    let neighbors = links(&seeds, &timing);

    // Same physical-depth restriction and quadrature as Direct with zero
    // deformation. Retain each node's position for the directional signal.
    let nodes = direct::nodes(direct::SAMPLES);
    let weights: Vec<_> = nodes
        .iter()
        .map(|h| (h.base - 0.5 * (h.u * h.u + h.v * h.v + h.z * h.z)).exp())
        .collect();
    let bodies = seeds.into_iter().map(|s| direct::body(grid, s, &nodes));
    let mut out = vec![[0.; 8]; grid.len()];
    let mut mass = vec![1. / grid.len() as f64; grid.len()];
    for ((b, t), near) in bodies.zip(timing).zip(neighbors) {
        if b.sample.is_empty() {
            continue;
        }
        let sum = b
            .sample
            .iter()
            .map(|&(j, _)| weights[j as usize])
            .sum::<f64>();
        let linked = near.values();
        for &(j, i) in &b.sample {
            let cell = b.cells[i as usize];
            let h = nodes[j as usize];
            let w = b.seed.patch.weight * weights[j as usize] / sum;
            mass[cell] += w;
            let y = &mut out[cell];
            y[0] += w * t.short;
            y[1] += w * t.long;
            y[2] += w * (h.u * t.shift[0] + h.v * t.shift[1]).clamp(-3., 3.);
            for (v, a) in y[3..].iter_mut().zip(linked) {
                *v += w * a;
            }
        }
    }
    // One uniform cell of prior mass keeps unsupported tails near zero.
    for (row, support) in out.iter_mut().zip(mass) {
        for v in row {
            *v /= support;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat() -> direct::Seed {
        direct::Seed {
            patch: Patch {
                weight: 1.,
                n: 50.,
                origin: [0.; 3],
                axes: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
                coef: [0.; 6],
                spread: [50., 20.],
                sigma: 3.,
            },
            x: [0.; direct::D],
        }
    }

    #[test]
    fn time_boundaries_and_shrinkage() {
        let mut periods = Timing::default();
        for age in [1, 2, 3, 8, 9, 10, 11, 24, 25] {
            periods.add(age);
        }
        assert_eq!(periods.short, [2, 4]);
        assert_eq!(periods.long, [4, 4]);
        assert_eq!(anomaly([0, 0], [2, 8]), 0.);
        assert!(anomaly([2, 8], [2, 8]).abs() < 1e-12);
        assert!(anomaly([2, 0], [2, 8]) > 0.);
        assert!(anomaly([2, 0], [2, 8]) < anomaly([20, 0], [2, 8]));
        assert!(anomaly([0, 3], [2, 8]) < 0.);
    }

    #[test]
    fn recent_end_follows_the_sheet_axis_and_requires_both_periods() {
        let mut p = flat().patch;
        let sample = [[50., 0., 0.], [-50., 0., 0.]];
        let global = Timing {
            short: [2, 8],
            long: [8, 16],
        };
        let x = activity(&p, &sample, &[1, 7], &global);
        assert!(x.shift[0] > 0.);
        assert_eq!(x.shift[1], 0.);
        assert_eq!(activity(&p, &sample, &[1, 2], &global).shift, [0.; 2]);
        p.axes[0][0] = -1.;
        assert_eq!(
            activity(&p, &sample, &[1, 7], &global).shift[0],
            -x.shift[0]
        );
    }

    #[test]
    fn contacts_are_directional_sign_invariant_and_local() {
        let a = flat();
        let mut b = flat();
        let hot = Activity {
            short: 1.,
            long: 1.,
            ..Activity::default()
        };
        let quiet = Activity::default();
        let paired = |b: &direct::Seed| {
            links(
                &[
                    flat(),
                    direct::Seed {
                        patch: b.patch.clone(),
                        x: b.x,
                    },
                ],
                &[hot, quiet],
            )
        };
        assert_eq!(links(std::slice::from_ref(&a), &[hot])[0].values(), [0.; 5]);
        b.patch.axes[2][2] = -1.;
        let parallel = paired(&b);
        assert_eq!(parallel[0].recent_along, 0.);
        assert_eq!(parallel[1].recent_along, 1.);
        assert_eq!(parallel[1].recent_across, 0.);
        b.patch.axes.swap(1, 2);
        let crossing = paired(&b);
        assert_eq!(crossing[1].recent_along, 0.);
        assert_eq!(crossing[1].recent_across, 1.);
        b.patch.origin[0] = 201.;
        assert_eq!(paired(&b)[1].values(), [0.; 5]);
    }
}
