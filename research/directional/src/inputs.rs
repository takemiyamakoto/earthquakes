//! Shared, depth-independent forecasts and nested residual models.
//! Forecast-time inputs exclude all candidate labels.
use crate::{
    features::{Raw, Stencil},
    geometry::{Field, Mode, Prepared},
    grid::Grid,
    hierarchy::{Choice, Model, Plan, Roll, X},
    previous::{Point, Task},
    ISSUE,
};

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

pub struct Space {
    pub plan: Plan,
    pub shared: [Vec<f64>; 3],
    stencils: Vec<Stencil>,
    contexts: Vec<Context>,
    center: Vec<X>,
}
impl Space {
    // There is no label path into the feature constructor.
    pub fn inputs(&self, fields: &[Field]) -> Vec<X> {
        self.stencils
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let x = self.contexts[i].lift(s.raw(fields));
                std::array::from_fn(|j| x[j] - self.center[i][j])
            })
            .collect()
    }
    pub fn refs(&mut self, fields: &[Field]) {
        for (i, s) in self.stencils.iter().enumerate() {
            let x = self.contexts[i].lift(s.raw(fields));
            for (v, q) in self.center[i].iter_mut().zip(x) {
                *v += q / 12.;
            }
        }
    }
}
pub fn center(prep: &Prepared, spaces: &mut [&mut Space]) {
    for seed in REFS {
        let fields = prep.evaluate(Mode::Shuffle(seed)).0;
        for s in spaces.iter_mut() {
            s.refs(&fields);
        }
    }
}

#[derive(Default)]
pub struct Baseline {
    roll: [Roll; 3],
}
pub struct Data {
    pub base: Task,
    pub tiles: Vec<Stencil>,
    pub group: Vec<usize>,
    pub groups: usize,
    pub magnitudes: Vec<f32>,
}
impl Data {
    fn run(
        self,
        issue: i64,
        flat: &[Field],
        actual: &[Field],
        mut predict: impl FnMut(usize, &Plan, &[X]) -> Vec<f64>,
    ) -> Space {
        let Task {
            points,
            prior,
            y,
            mass,
            size,
        } = self.base;
        let mut plan = Plan::new(
            Choice {
                prior,
                y,
                mass,
                size,
                group: self.group,
                groups: self.groups,
            },
            issue,
        );
        let mut shared = [vec![], vec![], vec![]];
        for (k, out) in shared.iter_mut().enumerate() {
            let features: Vec<_> = points
                .iter()
                .enumerate()
                .map(|(i, p)| match k {
                    0 => history(p),
                    1 => {
                        let mut x = horizontal(p, &flat[p.cell]);
                        let raw = self.tiles[i].raw(flat);
                        x[6] = raw[6];
                        x[7] = raw[7] * p.common[3];
                        x
                    }
                    _ => summary(p, &actual[p.cell]),
                })
                .collect();
            *out = predict(k, &plan, &features);
            plan = Plan::new(plan.take(out.clone()), issue);
        }
        let contexts = points
            .iter()
            .enumerate()
            .map(|(i, p)| Context::new(p, &actual[p.cell], self.magnitudes.get(i / 100).copied()))
            .collect();
        Space {
            plan,
            shared,
            stencils: self.tiles,
            contexts,
            center: vec![[0.; 16]; points.len()],
        }
    }
    pub fn replay(mut self, flat: &[Field], actual: &[Field], models: &[Model; 3]) -> Space {
        // The caller retains the observed class separately for scoring.
        self.base.y.fill(0.);
        self.base.mass.fill(0.);
        self.run(ISSUE, flat, actual, |k, p, x| p.predict(x, &models[k]))
    }
}
impl Baseline {
    pub fn train(&mut self, d: Data, issue: i64, flat: &[Field], actual: &[Field]) -> Space {
        d.run(issue, flat, actual, |k, p, x| {
            self.roll[k].advance(issue, p, x, true)
        })
    }
    pub fn finish(&self) -> [Model; 3] {
        std::array::from_fn(|k| self.roll[k].finish())
    }
}
