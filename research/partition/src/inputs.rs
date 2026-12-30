//! The priors and seven independent, assignment-specific geometry experts.
//! Every input can be built from the historical catalog and the known start.
pub use crate::legacy::Data;
use crate::{
    contrast::Pairs,
    features::{Raw, Stencil},
    geometry::Field,
    grid::Grid,
    hierarchy::{Choice, Model, Plan, Roll, X},
    previous::{Point, Task},
    sequences, ISSUE,
};
pub const EXPERTS: [&str; 7] = [
    "curvature",
    "connectivity",
    "scales",
    "uncertainty",
    "displacement",
    "reliability",
    "contrast",
];
pub type Matrix = Vec<Vec<X>>;
pub const REFS: std::ops::Range<u64> = 700001..700013;
pub const REGIONS: usize = 36 * 72;
pub const RINGS: [usize; 6] = [0, 4, 16, 36, 64, 100];

pub fn region(grid: &Grid, i: usize) -> usize {
    let [a, b] = grid.latlon[i];
    ((a + 90.) / 5.) as usize * 72 + ((b + 180.) / 5.) as usize
}
pub fn ring(i: usize) -> usize {
    RINGS.partition_point(|&t| t <= i % 100) - 1
}

fn history(p: &Point) -> X {
    std::array::from_fn(|j| if j < 8 { p.common[j] } else { p.extra[j - 8] })
}
fn horizontal(p: &Point, f: &Field) -> X {
    let [e, n] = p.offset;
    let r = e * e + n * n;
    let [u, v] = f.fabric;
    let length = (u * u + v * v).sqrt();
    let axis = if r > 0. {
        (u * (e * e - n * n) + 2. * v * e * n) / r
    } else {
        length
    };
    let mut x = history(p);
    x[8..].copy_from_slice(&[
        axis,
        length * p.common[0],
        axis * p.common[3],
        axis.abs(),
        axis * p.common[1],
        axis * p.extra[0],
        length * p.common[2],
        length * p.extra[3],
    ]);
    x
}
fn summary(p: &Point, f: &Field) -> X {
    let [a, b] = f.summary;
    let [_, m, d] = f.mix;
    let [r, h, k, v, ..] = p.common;
    let t = if p.offset == [0., 0.] { 1. } else { r };
    [
        a * t,
        b * t,
        m * t,
        d * t,
        a * h,
        b * h,
        m * h,
        d * h,
        a * k,
        b * k,
        m * k,
        d * k,
        a * v,
        b * v,
        (a - 0.5).max(0.) * t,
        (b - 0.5).max(0.) * t,
    ]
}

#[derive(Clone, Copy)]
struct Context {
    cell: usize,
    history: f32,
    depth: f32,
    large: f32,
    radial: f32,
}
impl Context {
    fn new(p: &Point, f: &Field, mag: Option<f32>) -> Self {
        let r = p.common[0];
        let active = p.offset != [0., 0.];
        Self {
            cell: p.cell,
            history: p.common[3].clamp(-2., 2.),
            depth: f.mix[1] + 2. * f.mix[2],
            large: if active {
                (mag.expect("start magnitude") - 5.5).clamp(-1., 2.)
            } else {
                p.extra[4].clamp(-2., 2.)
            },
            radial: if active { r } else { p.common[7] },
        }
    }
    // Piecewise-linear basis and interactions. Makoto estimates separate
    // slopes on either side of a hinge. Center *after* the nonlinear lift.
    fn lift(&self, r: Raw) -> X {
        [
            r[0],
            r[1],
            r[2],
            r[3],
            r[4],
            r[5],
            r[6],
            r[7],
            r[0].abs(),
            (r[1] - 0.07).max(0.),
            r[2] * self.large,
            r[3] * self.depth,
            r[4] * self.radial,
            (r[5] - 0.08).max(0.),
            r[6] * self.history,
            r[7] * self.depth,
        ]
    }
}

// Horizontal offsets in the exact starting tangent plane, never a depth
// inferred from the observed successor. Static estimates have no preferred
// compass direction, so use the trace and anisotropy of the Hessian there.
fn project(f: &Field, offset: [f32; 2]) -> [f32; 8] {
    let q = &f.quad;
    if q.support == 0. {
        return [0.; 8];
    }
    let shrink = |x: f32, s: f32| x / (s + x.abs());
    let [a, b, c] = q.curvature;
    let mean = shrink(0.5 * (a + c), 0.005);
    let spread = shrink(((a - c) * (a - c) + 4. * b * b).sqrt(), 0.01);
    let slope = 1. - q.normal[2].abs();
    let [e, n] = offset;
    let r = (e * e + n * n).sqrt();
    let mut v = [
        mean,
        mean.abs(),
        spread,
        slope,
        mean * spread,
        slope * spread,
        0.,
        0.,
    ];
    if r > 0. {
        let [u, w] = q.axis();
        let axis = 2. * ((u * e + w * n) / r).powi(2) - 1.;
        let bend = shrink(q.curve(e / r, n / r), 0.005);
        let gap = shrink(q.residual(e, n, q.z).abs(), 15.);
        v = [
            axis * slope,
            bend,
            bend.abs(),
            axis * spread,
            gap,
            bend * axis,
            gap * slope,
            axis * mean,
        ];
    }
    v.map(|x| x * q.support)
}
impl Context {
    fn experts(&self, r: Raw, src: &Field, offset: [f32; 2], fast: f32, flow: [f32; 4]) -> [X; 7] {
        let (h, d, m, t) = (self.history, self.depth, self.large, self.radial);
        let [x, y, a, b, cross_depth, branch, join, slope, abs, route, broad, alignment, steep, stable, safe, link] =
            r;
        let [rel, az, depth, axis] = flow;
        let k = src.quad.skill;
        let q = project(src, offset);
        // Directional effects may depend on recoverable depth, ambiguity,
        // reporting density and start magnitude. Positive support and a
        // smaller second-branch weight reduce shrinkage toward isotropy.
        let quality = k * src.quad.support;
        let split = 4. * src.sheets[0].weight * src.sheets[1].weight;
        let trust = quality * (1. - 0.75 * split.clamp(0., 1.));
        let mut scales = [0.; 16];
        scales[..8].copy_from_slice(&q);
        scales[8..].copy_from_slice(&[
            broad,
            alignment,
            steep,
            abs - broad,
            a - alignment,
            b - steep,
            alignment * m,
            steep * d,
        ]);
        [
            self.lift(r),
            [
                route,
                join,
                slope,
                branch,
                route - slope,
                route * x,
                route * a,
                route * branch,
                route * h,
                route * d,
                route * m,
                route * t,
                fast * route,
                join * abs,
                slope * cross_depth,
                route * y,
            ],
            scales,
            [
                stable,
                safe,
                link,
                stable * abs,
                stable * b,
                stable * branch,
                k,
                k * h,
                k * t,
                k * axis,
                k * route,
                k * abs,
                k * q[0],
                k * q[1],
                k * q[2],
                k * q[3],
            ],
            [
                rel,
                az,
                depth,
                axis,
                rel * h,
                rel * m,
                az * m,
                az * fast,
                depth * d,
                axis * fast,
                rel * t,
                rel * fast,
                az * h,
                depth * t,
                az * k,
                rel * k,
            ],
            [
                az * trust,
                axis * trust,
                a * trust,
                q[0] * trust,
                az * split,
                axis * split,
                az * stable,
                az * (1. - k),
                az * h * trust,
                axis * h * trust,
                az * m * trust,
                axis * m * trust,
                az * fast * trust,
                axis * fast * trust,
                az * d * trust,
                axis * d * trust,
            ],
            // Four groups for matched depth contrasts: curvature, links,
            // oriented shape, and marginal displacement.
            [
                x,
                y,
                a,
                cross_depth,
                route,
                join,
                branch,
                slope,
                q[0],
                q[1],
                q[2],
                q[3],
                rel,
                az,
                depth,
                axis,
            ],
        ]
    }
}

pub struct Space {
    pub c: Choice,
    pub shared: [Vec<f64>; 3],
    stencils: Vec<Stencil>,
    contexts: Vec<Context>,
    offsets: Vec<[f32; 2]>,
    rapid: Vec<f32>,
    center: Matrix,
    pub pairs: Pairs,
}
impl Space {
    pub fn inputs(&self, fields: &[Field], flow: &[[f32; 4]], origin: usize) -> Matrix {
        let n = self.stencils.len();
        assert_eq!(n, flow.len());
        let mut output: Matrix = (0..EXPERTS.len()).map(|_| Vec::with_capacity(n)).collect();
        let local = self.c.size == 100;
        for (i, s) in self.stencils.iter().enumerate() {
            let p = self.contexts[i];
            let (j, offset) = if local {
                (origin + i / 100, self.offsets[i % 100])
            } else {
                (p.cell, [0.; 2])
            };
            let x = p.experts(s.raw(fields), &fields[j], offset, self.rapid[i], flow[i]);
            for (k, row) in x.into_iter().enumerate() {
                output[k].push(if self.center.is_empty() {
                    row
                } else {
                    std::array::from_fn(|h| row[h] - self.center[k][i][h])
                });
            }
        }
        output
    }

    // The reference order is fixed, independent of thread scheduling.
    pub fn center(&mut self, refs: impl Iterator<Item = Matrix>) {
        assert!(self.center.is_empty());
        let mut n = 0;
        for r in refs {
            n += 1;
            if n == 1 {
                self.center = r;
                continue;
            }
            for (sum, row) in self
                .center
                .iter_mut()
                .flatten()
                .zip(r.into_iter().flatten())
            {
                for (v, x) in sum.iter_mut().zip(row) {
                    *v += x;
                }
            }
        }
        assert_eq!(n, REFS.count());
        for v in self.center.iter_mut().flatten().flatten() {
            *v /= n as f32;
        }
    }
}

fn space(
    issue: i64,
    d: Data,
    flat: &[Field],
    actual: &[Field],
    mut layer: impl FnMut(usize, &Plan, &[X]) -> Vec<f64>,
) -> Space {
    let Task {
        points,
        prior,
        y,
        mass,
        size,
    } = d.base;
    let c = Choice {
        prior,
        y,
        mass,
        size,
        group: d.group,
        groups: d.groups,
        sectors: points.iter().map(|p| p.sector).collect(),
    };
    let mut plan = Plan::new(c, issue);
    let mut shared: [Vec<f64>; 3] = Default::default();
    for (k, out) in shared.iter_mut().enumerate() {
        let x: Vec<_> = points
            .iter()
            .enumerate()
            .map(|(i, p)| match k {
                0 => history(p),
                1 => {
                    let mut x = horizontal(p, &flat[p.cell]);
                    let raw = d.tiles[i].raw(flat);
                    x[6] = raw[6];
                    x[7] = raw[7] * p.common[3];
                    x
                }
                _ => summary(p, &actual[p.cell]),
            })
            .collect();
        *out = layer(k, &plan, &x);
        plan = Plan::new(plan.take(out.clone()), issue);
    }
    let contexts = points
        .iter()
        .enumerate()
        .map(|(i, p)| Context::new(p, &actual[p.cell], d.magnitudes.get(i / 100).copied()))
        .collect();
    Space {
        c: plan.choice,
        pairs: Pairs::default(),
        shared,
        contexts,
        stencils: d.tiles,
        rapid: d.rapid,
        offsets: sequences::offsets(),
        center: vec![],
    }
}

#[derive(Default)]
pub struct Baseline([Roll; 3]);
impl Baseline {
    pub fn train(
        &mut self,
        issue: i64,
        d: Data,
        flat: &[Field],
        actual: &[Field],
        small: Option<Data>,
    ) -> Space {
        assert_eq!(d.base.size == 100, small.is_some());
        let mut init = [[[0.; 16]; 2]; 3];
        if let Some(aux) = small {
            let _ = space(issue, aux, flat, actual, |k, p, x| {
                init[k] = p.pretrain(x);
                p.predict(x, &self.0[k].model())
            });
        }
        space(issue, d, flat, actual, |k, p, x| {
            self.0[k].advance(issue, p, x, true, init[k])
        })
    }
    pub fn finish(&self) -> [Model; 3] {
        std::array::from_fn(|i| self.0[i].finish())
    }
}
pub fn replay(mut d: Data, flat: &[Field], actual: &[Field], models: &[Model; 3]) -> Space {
    d.base.y.fill(0.);
    d.base.mass.fill(0.);
    space(ISSUE, d, flat, actual, |k, p, x| p.predict(x, &models[k]))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_bend_survives_adding_quality_and_displacement() {
        let p = Context {
            cell: 0,
            history: 0.,
            depth: 0.,
            large: 0.,
            radial: 0.6,
        };
        let mut raw = [0.; 16];
        raw[4] = -0.5;
        raw[13] = 0.4;
        let outputs = p.experts(raw, &Field::default(), [0.; 2], 0.1, [0.; 4]);
        assert_eq!(outputs[0][4], -0.5);
        assert_eq!(outputs[0][12], -0.3);
        assert_eq!(outputs[3][0], 0.4);
        assert_eq!(outputs[4], [0.; 16]);
        assert_eq!(outputs[0], p.lift(raw));
    }
}
