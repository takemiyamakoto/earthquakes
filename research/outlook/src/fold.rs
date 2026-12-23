//! Folded surfaces in feature space, proposed by makoto-learn.
//!
//! A surface is a tilted hyperplane plus creases: ln r(x) = b + w·x +
//! sum of v max(0, a·x - t). Makoto's rectified search finds the directions
//! `a` and positions `t` that best separate earthquakes from simulated ones.
//! The likelihood on every row then decides which creases stay and refits all
//! weights. Each row adds `hit * ln r - mass * r`, which covers both a point
//! process (events hit, simulated points carry mass) and exponential sizes.
use curved_patches::{parallel, rng::Rng};
use makoto_learn::{search, Architecture, Bounds, Config, Model, Objective, Sample};
use serde::Serialize;

pub const LIMIT: f64 = 4.;
const UNIT: f64 = 1000.;
const RIDGE: f64 = 10.;
const DRAWS: u64 = 4;
/// Makoto fits at most 4,096 rows, so each proposal sees its own draw.
const ROWS: usize = 4096;
const MOST: usize = 8;

pub struct Row {
    pub x: Vec<f64>,
    pub hit: f64,
    pub mass: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Crease {
    /// Position of each direction in `Surface::columns`, with its sign.
    pub axes: Vec<(usize, f64)>,
    pub bias: f64,
    pub weight: f64,
}
impl Crease {
    fn lift(&self, z: &[f64]) -> f64 {
        (self.axes.iter().map(|&(i, a)| a * z[i]).sum::<f64>() + self.bias).max(0.)
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Surface {
    pub columns: Vec<usize>,
    pub mean: Vec<f64>,
    pub deviation: Vec<f64>,
    pub bias: f64,
    pub tilt: Vec<f64>,
    pub creases: Vec<Crease>,
}

impl Surface {
    fn standard(&self, x: &[f64]) -> Vec<f64> {
        self.columns
            .iter()
            .enumerate()
            .map(|(k, &c)| ((x[c] - self.mean[k]) / self.deviation[k]).clamp(-LIMIT, LIMIT))
            .collect()
    }
    /// Log ratio to the reference, held within a factor of twenty.
    pub fn log(&self, x: &[f64]) -> f64 {
        let z = self.standard(x);
        let flat = self.tilt.iter().zip(&z).map(|(a, b)| a * b).sum::<f64>();
        let bent = self
            .creases
            .iter()
            .map(|c| c.weight * c.lift(&z))
            .sum::<f64>();
        (self.bias + flat + bent).clamp(-3., 3.)
    }
}

/// Rows in standard coordinates, one basis column at a time.
struct Table<'a> {
    rows: Vec<&'a Row>,
    z: Vec<Vec<f64>>,
}

/// Sum of products over eight lanes, which the compiler can vectorize.
fn inner(a: &[f64], b: &[f64]) -> f64 {
    let mut lanes = [0.; 8];
    let (x, y) = (a.chunks_exact(8), b.chunks_exact(8));
    let rest: f64 = x
        .remainder()
        .iter()
        .zip(y.remainder())
        .map(|(p, q)| p * q)
        .sum();
    for (p, q) in x.zip(y) {
        for i in 0..8 {
            lanes[i] += p[i] * q[i];
        }
    }
    lanes.iter().sum::<f64>() + rest
}

/// Lower triangle of the curvature matrix, in blocks that fit in cache.
fn curvature(curve: &[f64], basis: &[Vec<f64>]) -> Vec<f64> {
    const BLOCK: usize = 1024;
    let d = basis.len();
    let mut h = vec![0.; d * d];
    let mut held = vec![0.; BLOCK];
    for from in (0..curve.len()).step_by(BLOCK) {
        let to = (from + BLOCK).min(curve.len());
        let c = &curve[from..to];
        for a in 0..d {
            let u = &mut held[..to - from];
            u.iter_mut()
                .zip(c.iter().zip(&basis[a][from..to]))
                .for_each(|(o, (c, v))| *o = c * v);
            for b in 0..=a {
                h[a * d + b] += inner(u, &basis[b][from..to]);
            }
        }
    }
    h
}

/// Penalized likelihood fit by damped Newton steps. Column 0 is constant.
/// `from` holds weights for the leading columns. The optimum is unique, so the
/// start only saves steps.
fn weigh(rows: &[&Row], basis: &[Vec<f64>], from: &[f64]) -> Vec<f64> {
    let d = basis.len();
    let mut beta = from.to_vec();
    beta.resize(d, 0.);
    let eta = |beta: &[f64]| -> Vec<f64> {
        let mut out = vec![0.; rows.len()];
        for (b, column) in beta.iter().zip(basis) {
            out.iter_mut().zip(column).for_each(|(o, v)| *o += b * v);
        }
        out
    };
    let value = |beta: &[f64], eta: &[f64]| {
        likelihood(rows, eta) - 0.5 * RIDGE * beta[1..].iter().map(|b| b * b).sum::<f64>()
    };
    let mut now = eta(&beta);
    let mut best = value(&beta, &now);
    for _ in 0..30 {
        let curve: Vec<f64> = rows
            .iter()
            .zip(&now)
            .map(|(r, e)| r.mass * e.exp())
            .collect();
        let left: Vec<f64> = rows.iter().zip(&curve).map(|(r, c)| r.hit - c).collect();
        let mut g: Vec<f64> = basis.iter().map(|v| inner(&left, v)).collect();
        let mut h = curvature(&curve, basis);
        for a in 0..d {
            if a > 0 {
                g[a] -= RIDGE * beta[a];
                h[a * d + a] += RIDGE;
            }
        }
        let step = solve(&h, &g);
        let mut k = 1.;
        let mut moved = false;
        while k > 1e-4 {
            let trial: Vec<f64> = beta.iter().zip(&step).map(|(b, s)| b + k * s).collect();
            let e = eta(&trial);
            let v = value(&trial, &e);
            if v > best {
                moved = v > best + 1e-4;
                (beta, now, best) = (trial, e, v);
                break;
            }
            k /= 2.;
        }
        if !moved {
            break;
        }
    }
    beta
}

/// Cholesky solve from the lower triangle.
fn solve(h: &[f64], g: &[f64]) -> Vec<f64> {
    let d = g.len();
    let (mut l, mut x) = (h.to_vec(), g.to_vec());
    for i in 0..d {
        for j in 0..=i {
            for k in 0..j {
                l[i * d + j] -= l[i * d + k] * l[j * d + k];
            }
            l[i * d + j] = if i == j {
                l[i * d + i].max(1e-9).sqrt()
            } else {
                l[i * d + j] / l[j * d + j]
            };
        }
        for j in 0..i {
            x[i] -= l[i * d + j] * x[j];
        }
        x[i] /= l[i * d + i];
    }
    for i in (0..d).rev() {
        for j in i + 1..d {
            x[i] -= l[j * d + i] * x[j];
        }
        x[i] /= l[i * d + i];
    }
    x
}

pub fn likelihood(rows: &[&Row], eta: &[f64]) -> f64 {
    rows.iter()
        .zip(eta)
        .map(|(r, e)| r.hit * e - r.mass * e.exp())
        .sum()
}

/// Creases from several independent draws of rows.
fn propose(t: &Table, seed: u64) -> Vec<Crease> {
    let d = t.z[0].len();
    let running = |f: &dyn Fn(&Row) -> f64| -> Vec<f64> {
        let mut s = 0.;
        t.rows
            .iter()
            .map(|r| {
                s += f(r);
                s
            })
            .collect()
    };
    // Points that only hit and points that only carry mass get equal numbers.
    // Rows with both, as for sizes, are drawn evenly and keep their residual.
    let both = t.rows.iter().any(|r| r.hit > 0. && r.mass > 0.);
    let (hits, mass) = (running(&|r| r.hit), running(&|r| r.mass));
    let draws: Vec<u64> = (0..DRAWS).collect();
    let bounds = Bounds {
        min: (-LIMIT * UNIT) as i64,
        max: (LIMIT * UNIT) as i64,
    };
    let found = parallel::map(&draws, |&k| {
        let mut rng = Rng::new(seed ^ (k + 1).wrapping_mul(0x9e37_79b9));
        let rows: Vec<Sample> = (0..ROWS)
            .map(|n| {
                let sums = if both || n % 2 == 0 { &hits } else { &mass };
                let u = rng.unit() * sums[sums.len() - 1];
                let i = sums.partition_point(|&s| s <= u).min(sums.len() - 1);
                let y = if both {
                    t.rows[i].hit - t.rows[i].mass
                } else {
                    f64::from(u8::from(n % 2 == 0))
                };
                Sample {
                    x: t.z[i].iter().map(|v| (v * UNIT).round() as i64).collect(),
                    y: (y.clamp(-LIMIT, LIMIT) * UNIT) as i64,
                }
            })
            .collect();
        let config = Config {
            architecture: Architecture::Relu,
            objective: Objective::Accuracy,
            max_error: u32::MAX,
        };
        let mut out: Vec<Crease> = vec![];
        for c in search(&rows, &vec![bounds; d], bounds, config).map_or(vec![], |s| s.ranked) {
            let Model::Relu { hidden, .. } = c.model else {
                continue;
            };
            for (unit, _) in hidden {
                let axes = unit
                    .weights
                    .iter()
                    .enumerate()
                    .filter(|(_, w)| **w != 0)
                    .map(|(i, w)| (i, *w as f64))
                    .collect();
                let crease = Crease {
                    axes,
                    bias: unit.bias as f64 / UNIT,
                    weight: 0.,
                };
                if !out.contains(&crease) {
                    out.push(crease);
                }
            }
        }
        out
    });
    found.into_iter().flatten().collect()
}

fn column(z: &[Vec<f64>], c: &Crease) -> Vec<f64> {
    z.iter().map(|z| c.lift(z)).collect()
}

/// Add creases one at a time, each the largest expected gain in likelihood.
/// `beta` holds the fitted weights of the current basis.
fn grow(
    t: &Table,
    basis: &mut Vec<Vec<f64>>,
    beta: &[f64],
    pool: &[(Crease, Vec<f64>)],
    used: &mut Vec<usize>,
) {
    let d = basis.len();
    let mut eta = vec![0.; t.rows.len()];
    for (b, c) in beta.iter().zip(basis.iter()) {
        eta.iter_mut().zip(c).for_each(|(o, v)| *o += b * v);
    }
    let curve: Vec<f64> = t
        .rows
        .iter()
        .zip(&eta)
        .map(|(r, e)| r.mass * e.exp())
        .collect();
    let left: Vec<f64> = t.rows.iter().zip(&curve).map(|(r, c)| r.hit - c).collect();
    let mut h = curvature(&curve, basis);
    for a in 1..d {
        h[a * d + a] += RIDGE;
    }
    let best = (0..pool.len())
        .filter(|i| !used.contains(i))
        .map(|i| {
            let v = &pool[i].1;
            let g = inner(&left, v);
            let w: Vec<f64> = curve.iter().zip(v).map(|(c, v)| c * v).collect();
            let side: Vec<f64> = basis.iter().map(|b| inner(&w, b)).collect();
            let taken = inner(&solve(&h, &side), &side);
            (i, g * g / (inner(&w, v) - taken + RIDGE).max(1e-9))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((i, _)) = best {
        basis.push(pool[i].1.clone());
        used.push(i);
    }
}

/// Fit on `train`. When `check` is given, it sets how many creases to keep and
/// then joins the final fit. Without it the surface stays flat.
pub fn fit(train: &[&Row], check: Option<&[&Row]>, columns: &[usize], seed: u64) -> Surface {
    let n = train.len() as f64;
    let mean: Vec<f64> = columns
        .iter()
        .map(|&c| train.iter().map(|r| r.x[c]).sum::<f64>() / n)
        .collect();
    let deviation = columns
        .iter()
        .zip(&mean)
        .map(|(&c, m)| {
            let v = train.iter().map(|r| (r.x[c] - m).powi(2)).sum::<f64>() / n;
            v.sqrt().max(1e-6)
        })
        .collect();
    let mut out = Surface {
        columns: columns.to_vec(),
        mean,
        deviation,
        bias: 0.,
        tilt: vec![],
        creases: vec![],
    };
    let table = |rows: &[&Row], s: &Surface| -> Vec<Vec<f64>> {
        rows.iter().map(|r| s.standard(&r.x)).collect()
    };
    let plain = |z: &[Vec<f64>]| -> Vec<Vec<f64>> {
        std::iter::once(vec![1.; z.len()])
            .chain((0..columns.len()).map(|k| z.iter().map(|z| z[k]).collect()))
            .collect()
    };
    let z = table(train, &out);
    let mut chosen = vec![];
    if let Some(check) = check {
        let t = Table {
            rows: train.to_vec(),
            z,
        };
        let pool: Vec<(Crease, Vec<f64>)> = propose(&t, seed)
            .into_iter()
            .map(|c| {
                let v = column(&t.z, &c);
                (c, v)
            })
            .collect();
        let other = table(check, &out);
        let (mut basis, mut used) = (plain(&t.z), vec![]);
        let mut trial = plain(&other);
        let judge = |beta: &[f64], trial: &[Vec<f64>]| {
            let mut eta = vec![0.; check.len()];
            for (b, c) in beta.iter().zip(trial) {
                eta.iter_mut().zip(c).for_each(|(o, v)| *o += b * v);
            }
            eta.iter_mut().for_each(|e| *e = e.clamp(-3., 3.));
            likelihood(check, &eta)
        };
        let mut beta = weigh(&t.rows, &basis, &[]);
        let mut best = (judge(&beta, &trial), 0);
        for k in 1..=MOST {
            grow(&t, &mut basis, &beta, &pool, &mut used);
            if used.len() < k {
                break;
            }
            trial.push(column(&other, &pool[used[k - 1]].0));
            beta = weigh(&t.rows, &basis, &beta);
            let v = judge(&beta, &trial);
            if v > best.0 {
                best = (v, k);
            }
        }
        chosen = used[..best.1].iter().map(|&i| pool[i].0.clone()).collect();
    }
    let all: Vec<&Row> = train.iter().chain(check.unwrap_or(&[])).copied().collect();
    let z = table(&all, &out);
    let mut basis = plain(&z);
    basis.extend(chosen.iter().map(|c| column(&z, c)));
    let beta = weigh(&all, &basis, &[]);
    out.bias = beta[0];
    out.tilt = beta[1..=columns.len()].to_vec();
    out.creases = chosen
        .into_iter()
        .zip(&beta[columns.len() + 1..])
        .map(|(c, &weight)| Crease { weight, ..c })
        .collect();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Events follow r(x) = exp(1.2 max(0, x0 - x3) - b) in ten dimensions.
    fn world(n: usize, seed: u64) -> Vec<Row> {
        let mut rng = Rng::new(seed);
        let truth = |x: &[f64]| (1.2 * (x[0] - x[3]).max(0.)).exp();
        let mut out = vec![];
        let mut points: Vec<Vec<f64>> = vec![];
        for _ in 0..4 * n {
            points.push((0..10).map(|_| rng.normal()).collect());
        }
        let mean = points.iter().map(|x| truth(x)).sum::<f64>() / points.len() as f64;
        for x in points {
            let mass = n as f64 / (4 * n) as f64;
            out.push(Row { x, hit: 0., mass });
        }
        while out.len() < 5 * n {
            let x: Vec<f64> = (0..10).map(|_| rng.normal()).collect();
            if rng.unit() * 60. < truth(&x) / mean {
                out.push(Row {
                    x,
                    hit: 1.,
                    mass: 0.,
                });
            }
        }
        out
    }

    #[test]
    fn a_crease_in_ten_dimensions_is_found_and_beats_a_flat_surface() {
        let (a, b, c) = (world(4000, 1), world(1500, 2), world(3000, 3));
        let refs = |v: &'static [Row]| v.iter().collect::<Vec<_>>();
        let leak = |v: Vec<Row>| -> &'static [Row] { Box::leak(v.into_boxed_slice()) };
        let (a, b, c) = (refs(leak(a)), refs(leak(b)), refs(leak(c)));
        let columns: Vec<usize> = (0..10).collect();
        let flat = fit(&a, None, &columns, 1);
        let bent = fit(&a, Some(&b), &columns, 1);
        let score = |s: &Surface| {
            likelihood(&c, &c.iter().map(|r| s.log(&r.x)).collect::<Vec<_>>())
                + c.iter().map(|r| r.mass).sum::<f64>()
        };
        assert!(flat.creases.is_empty());
        assert!(!bent.creases.is_empty(), "{bent:?}");
        let first = &bent.creases[0].axes;
        assert_eq!(
            first.iter().map(|a| a.0).collect::<Vec<_>>(),
            [0, 3],
            "{bent:?}"
        );
        assert!(first[0].1 * first[1].1 < 0.);
        assert!(
            score(&bent) > score(&flat) + 0.02 * 3000.,
            "{} {}",
            score(&bent),
            score(&flat)
        );
        assert!(score(&flat) > 0.);
    }

    #[test]
    fn a_warm_start_reaches_the_same_weights() {
        let data = world(2000, 5);
        let rows: Vec<&Row> = data.iter().collect();
        let mut basis = vec![vec![1.; rows.len()]];
        basis.extend((0..10).map(|k| rows.iter().map(|r| r.x[k]).collect::<Vec<_>>()));
        let part = weigh(&rows, &basis[..6], &[]);
        let (cold, warm) = (weigh(&rows, &basis, &[]), weigh(&rows, &basis, &part));
        for (a, b) in cold.iter().zip(&warm) {
            assert!((a - b).abs() < 1e-3, "{cold:?} {warm:?}");
        }
        // At the optimum the penalized slope vanishes.
        let eta: Vec<f64> = (0..rows.len())
            .map(|i| cold.iter().zip(&basis).map(|(b, v)| b * v[i]).sum())
            .collect();
        for (k, v) in basis.iter().enumerate() {
            let slope: f64 = (0..rows.len())
                .map(|i| (rows[i].hit - rows[i].mass * eta[i].exp()) * v[i])
                .sum();
            let pull = if k > 0 { RIDGE * cold[k] } else { 0. };
            assert!((slope - pull).abs() < 1., "{k} {slope} {pull}");
        }
    }

    #[test]
    fn pure_noise_earns_next_to_nothing() {
        let mut rng = Rng::new(8);
        let mut make = |n: usize| -> Vec<Row> {
            (0..5 * n)
                .map(|i| Row {
                    x: (0..10).map(|_| rng.normal()).collect(),
                    hit: f64::from(u8::from(i < n)),
                    mass: if i < n { 0. } else { 0.25 },
                })
                .collect()
        };
        let (a, b, c) = (make(3000), make(1000), make(3000));
        let [a, b, c] = [&a, &b, &c].map(|v| v.iter().collect::<Vec<_>>());
        let s = fit(&a, Some(&b), &(0..10).collect::<Vec<_>>(), 1);
        let gain = likelihood(&c, &c.iter().map(|r| s.log(&r.x)).collect::<Vec<_>>()) + 3000.;
        assert!(gain.abs() < 0.01 * 3000., "{gain}");
    }
}
