//! Curves where two patches meet, inside both footprints.

use crate::linalg::{dot, V3};
use crate::patch::Patch;

#[derive(Clone, Debug)]
pub struct Segment {
    pub ends: [V3; 2],
    /// Angle between the two surfaces in degrees, from 0 to 90.
    pub angle: f64,
}

/// Trace the zero set of `b`'s residual over a triangulated grid on `a`.
/// Keep segments within `reach` standard deviations on both patches where
/// the normals differ by at least `min_angle` degrees.
pub fn intersect(a: &Patch, b: &Patch, steps: usize, reach: f64, min_angle: f64) -> Vec<Segment> {
    let (a, b) = if a.spread[0] * a.spread[1] <= b.spread[0] * b.spread[1] {
        (a, b)
    } else {
        (b, a)
    };
    let at = |s: f64, t: f64| [s * reach * a.spread[0], t * reach * a.spread[1]];
    let value = |[u, v]: [f64; 2]| b.residual(a.surface(u, v));
    let node = |i: usize, j: usize| {
        let p = at(
            2. * i as f64 / steps as f64 - 1.,
            2. * j as f64 / steps as f64 - 1.,
        );
        (p, value(p))
    };
    type Node = ([f64; 2], f64);
    let root = |p: Node, q: Node| {
        let (mut lo, mut hi) = (0., 1.);
        let mix = |t: f64| [0, 1].map(|k| p.0[k] + t * (q.0[k] - p.0[k]));
        for _ in 0..24 {
            let m = (lo + hi) / 2.;
            if (value(mix(m)) > 0.) == (p.1 > 0.) {
                lo = m;
            } else {
                hi = m;
            }
        }
        mix(hi)
    };
    let mut out = vec![];
    let mut triangle = |mut p: Node, mut q: Node, mut r: Node| {
        let side = [p.1 > 0., q.1 > 0., r.1 > 0.];
        if side[0] == side[1] && side[0] == side[2] {
            return;
        }
        if side[0] == side[1] {
            std::mem::swap(&mut p, &mut r);
        } else if side[0] == side[2] {
            std::mem::swap(&mut p, &mut q);
        }
        let ends = [root(p, q), root(p, r)];
        let mut angle: f64 = 90.;
        for [u, v] in ends {
            if a.reach(u, v) > reach {
                return;
            }
            let [bu, bv, _] = b.local(a.surface(u, v));
            if b.reach(bu, bv) > reach {
                return;
            }
            let cos = dot(a.normal(u, v), b.normal(bu, bv)).abs().min(1.);
            angle = angle.min(cos.acos().to_degrees());
        }
        if angle >= min_angle {
            out.push(Segment {
                ends: ends.map(|[u, v]| a.surface(u, v)),
                angle,
            });
        }
    };
    let mut previous: Vec<Node> = (0..=steps).map(|i| node(i, 0)).collect();
    for j in 1..=steps {
        let row: Vec<Node> = (0..=steps).map(|i| node(i, j)).collect();
        for i in 1..=steps {
            triangle(previous[i - 1], previous[i], row[i]);
            triangle(previous[i - 1], row[i - 1], row[i]);
        }
        previous = row;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linalg::{norm, sub};

    fn flat(axes: [V3; 3], spread: [f64; 2]) -> Patch {
        Patch {
            weight: 1.,
            n: 100.,
            origin: [0., 0., 50.],
            axes,
            coef: [0.; 6],
            spread,
            sigma: 1.,
        }
    }

    #[test]
    fn a_vertical_wall_crosses_a_level_sheet_at_a_right_angle() {
        let level = flat([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], [40., 30.]);
        let wall = flat([[0., 1., 0.], [0., 0., 1.], [1., 0., 0.]], [20., 10.]);
        let line = intersect(&level, &wall, 40, 2., 10.);
        let length: f64 = line.iter().map(|s| norm(sub(s.ends[0], s.ends[1]))).sum();
        // The wall limits the trace to two of its 20 km standard deviations.
        assert!((length - 80.).abs() < 1e-3, "{length}");
        for s in &line {
            assert!((s.angle - 90.).abs() < 1e-9);
            for p in s.ends {
                assert!(p[0].abs() < 1e-3 && (p[2] - 50.).abs() < 1e-3);
            }
        }
        assert!(intersect(&level, &level.clone(), 40, 2., 10.).is_empty());
    }

    #[test]
    fn a_bowl_meets_a_plane_in_a_ring() {
        let level = flat([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], [60., 60.]);
        let mut bowl = flat(level.axes, [50., 50.]);
        bowl.coef = [-5., 0., 0., 0.002, 0., 0.002];
        let ring = intersect(&bowl, &level, 80, 2., 5.);
        let length: f64 = ring.iter().map(|s| norm(sub(s.ends[0], s.ends[1]))).sum();
        assert!(
            (length - std::f64::consts::TAU * 50.).abs() < 0.5,
            "{length}"
        );
    }
}
