//! Integer search proposes features. Only the second stage sees count exposure.
//! Group identical issue-time transforms for reuse, never merge outcomes.
use crate::inputs::{Row, F, MASK_DETECTION, MASK_LAG, MASK_OCEAN, MASK_TIDE, X};
use curved_patches::rng::Rng;
use makoto_learn::{search, Architecture, Bounds, Config, Model, Objective, Sample};
use serde::{Deserialize, Serialize};

const RIDGE: f64 = 120.;
const SCALE: f64 = 512.;
const LIMIT: f64 = 0.8;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum Method {
    Ridge,
    Affine,
    Rectified,
    Trees,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Spec {
    pub name: &'static str,
    pub learner: Method,
    pub omit: u16,
    pub seed: u64,
    pub shift: bool,
    pub shuffle: u16,
}
const fn spec(name: &'static str, learner: Method, omit: u16) -> Spec {
    Spec {
        name,
        learner,
        omit,
        seed: 731,
        shift: false,
        shuffle: 0,
    }
}
use Method::*;
pub const SPECS: &[Spec] = &[
    spec("history", Rectified, MASK_TIDE),
    spec("physical", Rectified, 0),
    spec("ridge-history", Ridge, MASK_TIDE),
    spec("ridge", Ridge, 0),
    spec("affine-history", Affine, MASK_TIDE),
    spec("affine", Affine, 0),
    spec("boost-history", Trees, MASK_TIDE),
    spec("boost", Trees, 0),
    spec("no-detection", Rectified, MASK_DETECTION),
    spec("no-ocean", Rectified, MASK_OCEAN),
    spec("no-transfer", Rectified, MASK_LAG),
    Spec {
        shift: true,
        ..spec("clock", Rectified, 0)
    },
    Spec {
        shuffle: MASK_TIDE,
        ..spec("shuffle-tides", Rectified, 0)
    },
    Spec {
        shuffle: !MASK_TIDE,
        ..spec("shuffle-history", Rectified, MASK_TIDE)
    },
    Spec {
        seed: 1731,
        ..spec("history-1731", Rectified, MASK_TIDE)
    },
    Spec {
        seed: 2731,
        ..spec("history-2731", Rectified, MASK_TIDE)
    },
    Spec {
        seed: 1731,
        ..spec("physical-1731", Rectified, 0)
    },
    Spec {
        seed: 2731,
        ..spec("physical-2731", Rectified, 0)
    },
];
pub fn named(name: &str) -> Spec {
    *SPECS
        .iter()
        .find(|s| s.name == name)
        .expect("undeclared candidate")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rule {
    pub weights: Vec<i64>,
    pub bias: i64,
    pub divisor: i64,
    pub rectified: bool,
    pub proposed_output: i64,
    pub draw: u64,
    pub norm: f64,
}
impl Rule {
    fn value(&self, z: &[f32]) -> f64 {
        let mut v = if self.rectified {
            self.bias as f64 / SCALE
        } else {
            0.
        };
        for (&w, &x) in self.weights.iter().zip(z) {
            v += w as f64 * x as f64;
        }
        if self.rectified {
            v = v.max(0.);
        }
        v / self.norm
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Split {
    k: usize,
    cut: f32,
    left: f64,
    right: f64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Boost {
    root: Split,
    leaves: [Option<Split>; 2],
}
impl Boost {
    fn value(&self, z: &[f32]) -> f64 {
        let dir = usize::from(z[self.root.k] > self.root.cut);
        let s = self.leaves[dir].as_ref().unwrap_or(&self.root);
        if z[s.k] <= s.cut {
            s.left
        } else {
            s.right
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fit {
    pub name: String,
    pub indices: Vec<usize>,
    pub center: Vec<f64>,
    pub sd: Vec<f64>,
    pub rules: Vec<Rule>,
    pub beta: Vec<f64>,
    pub trees: Vec<Boost>,
    pub strength: f64,
    pub training_cells: usize,
    pub training_events: u64,
    pub training_due: f64,
    pub objective: Vec<f64>,
}
fn bounded(z: f64) -> f64 {
    z.clamp(-LIMIT, LIMIT)
}
impl Fit {
    fn z(&self, x: &X) -> [f32; F] {
        let mut a = [0.; F];
        for (j, &k) in self.indices.iter().enumerate() {
            a[j] = ((x.v[k] as f64 - self.center[j]) / self.sd[j]).clamp(-4., 4.) as f32;
        }
        a
    }
    fn terms(&self, x: &X, values: &mut Vec<f32>) {
        let z = self.z(x);
        values.push(x.support);
        if named(&self.name).learner == Ridge {
            for &v in &z[..self.indices.len()] {
                values.push(x.support * v);
            }
        } else {
            for r in &self.rules {
                values.push(x.support * r.value(&z) as f32);
            }
        }
    }
    pub fn terms_for(&self, x: &X) -> Vec<f64> {
        let mut a = vec![];
        self.terms(x, &mut a);
        let mut out = self
            .beta
            .iter()
            .zip(a)
            .map(|(b, v)| b * v as f64)
            .collect::<Vec<_>>();
        if !self.trees.is_empty() {
            let z = self.z(x);
            out.extend(self.trees.iter().map(|t| x.support as f64 * t.value(&z)));
        }
        out
    }
    pub fn log(&self, x: &X) -> f64 {
        let z = self.z(x);
        let mut v = self.beta[0] * x.support as f64;
        if !self.trees.is_empty() {
            for t in &self.trees {
                v += x.support as f64 * t.value(&z);
            }
        } else if self.rules.is_empty() {
            for (&b, &u) in self.beta[1..].iter().zip(&z) {
                v += b * (u * x.support) as f64;
            }
        } else {
            for (r, b) in self.rules.iter().zip(&self.beta[1..]) {
                v += b * (x.support * r.value(&z) as f32) as f64;
            }
        }
        bounded(v) * self.strength
    }
}
pub fn transform(spec: Spec, rows: &mut [Row]) {
    if spec.shift {
        for r in rows.iter_mut() {
            r.x.v[12..].copy_from_slice(&r.x.shifted);
        }
    }
    if spec.shuffle != 0 {
        for group in rows.chunk_by_mut(|a, b| a.day == b.day) {
            let mut rng = Rng::new(spec.seed ^ (group[0].day as u64));
            for i in (1..group.len()).rev() {
                let j = rng.below(i + 1);
                for k in 0..F {
                    if spec.shuffle & (1 << k) == 0 {
                        continue;
                    }
                    let old = group[i].x.v[k];
                    group[i].x.v[k] = group[j].x.v[k];
                    group[j].x.v[k] = old;
                }
            }
        }
    }
}
fn propose(f: &Fit, rows: &[Row], spec: Spec) -> Vec<Rule> {
    let mut out = vec![];
    let mut target = vec![];
    let mut mass = Vec::with_capacity(rows.len());
    let mut total = 0.;
    for (i, r) in rows.iter().enumerate() {
        target.extend(std::iter::repeat_n(i, r.y as usize));
        total += r.mu;
        mass.push(total);
    }
    assert!(!target.is_empty());
    let d = f.indices.len();
    for draw in 0..2 {
        let seed = spec.seed + 10007 * draw;
        let mut rng = Rng::new(seed);
        let sample: Vec<Sample> = (0..4096)
            .map(|n| {
                let hit = n % 2 == 0;
                let i = if hit {
                    target[rng.below(target.len())]
                } else {
                    let u = total * rng.unit();
                    mass.partition_point(|x| *x <= u).min(rows.len() - 1)
                };
                Sample {
                    x: f.z(&rows[i].x)[..d]
                        .iter()
                        .map(|v| (*v as f64 * SCALE).round() as i64)
                        .collect(),
                    y: if hit { 65536 } else { -65536 },
                }
            })
            .collect();
        let kinds = if spec.learner == Rectified { 2 } else { 1 };
        for &architecture in &[Architecture::Affine, Architecture::Relu][..kinds] {
            let config = Config {
                architecture,
                objective: Objective::Accuracy,
                max_error: u32::MAX,
            };
            let found = search(
                &sample,
                &vec![
                    Bounds {
                        min: -2048,
                        max: 2048
                    };
                    d
                ],
                Bounds {
                    min: -131072,
                    max: 131072,
                },
                config,
            )
            .expect("valid integer search");
            assert_eq!(found.refit_rows, sample.len());
            let mut add =
                |w: Vec<i64>, bias: i64, divisor: i64, rectified: bool, proposed_output: i64| {
                    let norm = w.iter().map(|&a| (a as f64).powi(2)).sum::<f64>().sqrt();
                    if norm > 0.
                        && !out.iter().any(|r: &Rule| {
                            r.weights == w && r.bias == bias && r.rectified == rectified
                        })
                    {
                        out.push(Rule {
                            weights: w,
                            bias,
                            divisor,
                            rectified,
                            proposed_output,
                            draw: seed,
                            norm,
                        });
                    }
                };
            for c in found.ranked {
                match c.model {
                    Model::Affine { linear, divisor } if architecture == Architecture::Affine => {
                        add(linear.weights, linear.bias, divisor, false, 1);
                        break;
                    }
                    Model::Relu {
                        hidden, divisor, ..
                    } if architecture == Architecture::Relu && !hidden.is_empty() => {
                        for (u, w) in hidden.into_iter().take(6) {
                            add(u.weights, u.bias, divisor, true, w);
                        }
                        break;
                    }
                    _ => {}
                }
            }
        }
    }
    out
}
pub fn fit(spec: Spec, rows: &[Row]) -> Fit {
    let mut f = Fit {
        name: spec.name.into(),
        indices: (0..F).filter(|&i| spec.omit & (1 << i) == 0).collect(),
        center: vec![],
        sd: vec![],
        rules: vec![],
        beta: vec![],
        trees: vec![],
        strength: 1.,
        training_cells: rows.len(),
        training_events: 0,
        training_due: 0.,
        objective: vec![],
    };
    let mut stats = [[0.; 2]; F];
    for r in rows {
        f.training_due += r.mu;
        f.training_events += r.y as u64;
        for &k in &f.indices {
            let v = r.x.v[k] as f64;
            stats[k][0] += r.mu * v;
            stats[k][1] += r.mu * v * v;
        }
    }
    assert!(f.training_due > 0.);
    for &k in &f.indices {
        let mean = stats[k][0] / f.training_due;
        f.center.push(mean);
        f.sd.push(
            (stats[k][1] / f.training_due - mean * mean)
                .max(1e-15)
                .sqrt(),
        );
    }
    match spec.learner {
        Affine | Rectified => f.rules = propose(&f, rows, spec),
        Trees => {
            boost(&mut f, rows);
            return f;
        }
        Ridge => {}
    }
    let d = 1 + if spec.learner == Ridge {
        f.indices.len()
    } else {
        f.rules.len()
    };
    let mut basis = Vec::with_capacity(rows.len() * d);
    for r in rows {
        f.terms(&r.x, &mut basis);
    }
    // Newton preconditioner at the unmodified forecast. It stays fixed. The
    // objective and gradient use every cell on each step, including zeros.
    let mut h = vec![0.; d * d];
    for (x, r) in basis.chunks_exact(d).zip(rows) {
        for j in 0..d {
            let w = r.mu * x[j] as f64;
            for k in 0..=j {
                h[j * d + k] += w * x[k] as f64;
            }
        }
    }
    for k in 0..d {
        h[k * d + k] += RIDGE;
    }
    let mut beta = vec![0.; d];
    let mut g = vec![0.; d];
    let mut best = f64::NEG_INFINITY;
    let mut prev = beta.clone();
    for _ in 0..15 {
        g.fill(0.);
        let mut score = 0.;
        for (x, r) in basis.chunks_exact(d).zip(rows) {
            let eta = beta
                .iter()
                .zip(x)
                .map(|(b, v)| b * (*v as f64))
                .sum::<f64>();
            let e = bounded(eta);
            let a = r.mu * e.exp();
            score += r.y as f64 * e - (a - r.mu);
            if eta == e {
                let diff = r.y as f64 - a;
                for k in 0..d {
                    g[k] += diff * x[k] as f64;
                }
            }
        }
        for k in 0..d {
            g[k] -= RIDGE * beta[k];
            score -= 0.5 * RIDGE * beta[k] * beta[k];
        }
        assert!(score.is_finite());
        if score < best {
            for k in 0..d {
                beta[k] = (beta[k] + prev[k]) * 0.5;
            }
            continue;
        }
        f.objective.push(score);
        prev.clone_from(&beta);
        if score - best < 1e-6 {
            break;
        }
        best = score;
        let step = solve(&h, &g);
        for k in 0..d {
            beta[k] += step[k];
        }
    }
    f.beta = prev;
    f
}
fn solve(h: &[f64], g: &[f64]) -> Vec<f64> {
    let d = g.len();
    let mut a = h.to_vec();
    let mut x = g.to_vec();
    for i in 0..d {
        for j in 0..=i {
            for k in 0..j {
                a[i * d + j] -= a[i * d + k] * a[j * d + k];
            }
            if i == j {
                a[i * d + j] = a[i * d + j].sqrt()
            } else {
                a[i * d + j] /= a[j * d + j];
            }
        }
        for j in 0..i {
            x[i] -= a[i * d + j] * x[j];
        }
        x[i] /= a[i * d + i];
    }
    for i in (0..d).rev() {
        for j in i + 1..d {
            x[i] -= a[j * d + i] * x[j];
        }
        x[i] /= a[i * d + i];
    }
    x
}
// Histogram boosting. Each split maximizes the penalized second-order
// Poisson improvement on all rows, with a minimum of 12 effective events.
const BINS: usize = 32;
const RATE: f64 = 0.16;
const LEAF: f64 = 35.;
fn bin(v: f32) -> usize {
    ((v + 4.) * 4.).clamp(0., 31.) as usize
}
type Hist = [[[f64; 2]; BINS]; F];
fn best(hist: &Hist, d: usize) -> Option<Split> {
    let mut best = None;
    let mut value = 0.;
    for (k, bins) in hist[..d].iter().enumerate() {
        let [g, w] = bins.iter().fold([0.; 2], |[a, b], v| [a + v[0], b + v[1]]);
        let (mut x, mut y) = (0., 0.);
        for (j, p) in bins[..BINS - 1].iter().enumerate() {
            x += p[0];
            y += p[1];
            if y < 12. || w - y < 12. {
                continue;
            }
            let a = x / (y + LEAF);
            let b = (g - x) / (w - y + LEAF);
            let gain = x * a + (g - x) * b - g * g / (w + LEAF);
            if gain > value {
                best = Some(Split {
                    k,
                    cut: ((j + 1) as f32 / 4. - 4.).next_down(),
                    left: RATE * a,
                    right: RATE * b,
                });
                value = gain;
            }
        }
    }
    best
}
fn boost(f: &mut Fit, rows: &[Row]) {
    let d = f.indices.len();
    let z = rows.iter().map(|r| f.z(&r.x)).collect::<Vec<_>>();
    let bins: Vec<[u8; F]> = z.iter().map(|x| x.map(|u| bin(u) as u8)).collect();
    let mut eta = vec![0.; rows.len()];
    let mut grad = vec![[0.; 2]; rows.len()];
    f.beta = vec![0.];
    for _ in 0..36 {
        let mut hist = [[[0.; 2]; BINS]; F];
        let mut score = 0.;
        let add = |h: &mut Hist, i: usize, [a, b]: [f64; 2]| {
            for k in 0..d {
                let pair = &mut h[k][bins[i][k] as usize];
                pair[0] += a;
                pair[1] += b;
            }
        };
        for (i, r) in rows.iter().enumerate() {
            let a = bounded(eta[i]);
            let m = r.mu * a.exp();
            let s = r.x.support as f64;
            grad[i] = [(r.y as f64 - m) * s, m * s * s];
            score += r.y as f64 * a - m + r.mu;
            add(&mut hist, i, grad[i]);
        }
        f.objective.push(score);
        let Some(root) = best(&hist, d) else { break };
        let mut child = [[[[0.; 2]; BINS]; F]; 2];
        for i in 0..rows.len() {
            let side = usize::from(z[i][root.k] > root.cut);
            add(&mut child[side], i, grad[i]);
        }
        let tree = Boost {
            root,
            leaves: child.each_ref().map(|h| best(h, d)),
        };
        for i in 0..rows.len() {
            eta[i] += tree.value(&z[i]) * rows[i].x.support as f64;
        }
        f.trees.push(tree);
    }
}
pub fn tune(f: &Fit, previous: &[Row]) -> f64 {
    let mut diff = 0.;
    for r in previous {
        let x = f.log(&r.x) / f.strength;
        diff += r.y as f64 * 0.5 * x - r.mu * (x.exp() - (0.5 * x).exp());
    }
    if diff > 0. {
        1.
    } else {
        0.5
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn synthetic() -> Vec<Row> {
        let mut rng = Rng::new(31);
        (0..12000)
            .map(|i| {
                let x: [f32; 16] = std::array::from_fn(|_| rng.normal() as f32);
                let y = if x[0] + x[1] > 0.75 {
                    2
                } else if x[0] < -0.7 {
                    0
                } else {
                    1
                };
                Row {
                    x: X {
                        v: x,
                        shifted: [0.; 4],
                        support: 1.,
                    },
                    mu: 1.,
                    y,
                    day: 10000 + (i / 100) as u16,
                    cell: i,
                }
            })
            .collect()
    }
    #[test]
    fn makoto_generates_both_architectures() {
        let rows = synthetic();
        for name in ["affine", "physical", "ridge", "boost"] {
            let spec = named(name);
            let f = fit(spec, &rows[..10000]);
            eprintln!(
                "{name} rules {} creases {}",
                f.rules.len(),
                f.rules.iter().filter(|r| r.rectified).count()
            );
            if name == "affine" {
                assert!(f.rules.iter().any(|r| !r.rectified))
            }
            if name == "physical" {
                assert!(f.rules.iter().any(|r| r.rectified))
            }
            let mut gain = 0.;
            for r in &rows[10000..] {
                let v = f.log(&r.x);
                assert!((v - bounded(f.terms_for(&r.x).iter().sum())).abs() < 1e-9);
                assert!(v.abs() <= LIMIT);
                gain += r.y as f64 * v - r.mu * v.exp_m1();
            }
            assert!(gain > 0., "{name} {gain}");
        }
    }
    #[test]
    fn shuffle_is_confined_to_issue() {
        let mut a = synthetic();
        let mut b = a[..300].to_vec();
        transform(named("shuffle-tides"), &mut a);
        transform(named("shuffle-tides"), &mut b);
        for i in 0..300 {
            assert_eq!(a[i].x, b[i].x);
        }
    }
}
