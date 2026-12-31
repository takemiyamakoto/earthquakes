//! Five laws for aftershock counts, fitted with one likelihood.
//! mean = background + share * exp(b + s (M - 6) + g(x)), negative binomial.
use curved_patches::rng::Rng;
use makoto_learn::{search, Architecture, Bounds, Config, Model, Objective, Sample};
use serde::{Deserialize, Serialize};

const LIMIT: f64 = 4.;
const UNIT: f64 = 1000.;
/// Makoto fits at most 4,096 rows, so each proposal sees its own draw.
const DRAW: usize = 4096;
const DRAWS: usize = 3;
/// Makoto reads at most 16 inputs.
const WIDEST: usize = 16;

/// Columns each draw reads. When there are too many, draws leave out separate
/// sets, so any two columns still meet in at least one draw.
fn views(d: usize) -> Vec<Vec<usize>> {
    let out = d.saturating_sub(WIDEST);
    assert!(DRAWS * out < d, "too many inputs");
    (0..DRAWS)
        .map(|k| {
            (0..d)
                .filter(|&c| c == 0 || c <= k * out || c > (k + 1) * out)
                .collect()
        })
        .collect()
}

#[derive(Clone, Debug)]
pub struct Case {
    pub y: f64,
    pub ground: f64,
    pub share: f64,
    /// Column 0 is size.
    pub x: Vec<f64>,
}

pub fn gamma(x: f64) -> f64 {
    const G: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        return (std::f64::consts::PI / (std::f64::consts::PI * x).sin()).ln() - gamma(1. - x);
    }
    let x = x - 1.;
    let t = x + 7.5;
    let s = G[1..]
        .iter()
        .enumerate()
        .fold(G[0], |s, (i, g)| s + g / (x + i as f64 + 1.));
    0.5 * std::f64::consts::TAU.ln() + (x + 0.5) * t.ln() - t + s.ln()
}

/// Log probability of a count under a negative binomial with mean m, size k.
pub fn chance(y: f64, m: f64, k: f64) -> f64 {
    gamma(y + k) - gamma(k) - gamma(y + 1.) + k * (k / (m + k)).ln() + y * (m / (m + k)).ln()
}

fn mean(c: &Case, eta: f64) -> f64 {
    c.ground + c.share * eta.clamp(-12., 8.).exp() + 1e-6
}

/// Slope and expected curvature of the likelihood in eta.
fn push(c: &Case, eta: f64, k: f64) -> (f64, f64) {
    let m = mean(c, eta);
    let own = m - c.ground - 1e-6;
    (
        own * (c.y / m - (c.y + k) / (m + k)),
        (own * own * k / (m * (m + k))).max(1e-9),
    )
}

pub fn solve(h: &[f64], g: &[f64]) -> Vec<f64> {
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

fn total(cases: &[Case], eta: &[f64], k: f64) -> f64 {
    cases
        .iter()
        .zip(eta)
        .map(|(c, e)| chance(c.y, mean(c, *e), k))
        .sum()
}

fn spread(cases: &[Case], eta: &[f64]) -> f64 {
    let (mut a, mut b) = (-4f64, 4f64);
    let g = 0.618_033_988_75;
    for _ in 0..28 {
        let (u, v) = (b - g * (b - a), a + g * (b - a));
        if total(cases, eta, u.exp()) > total(cases, eta, v.exp()) {
            b = v;
        } else {
            a = u;
        }
    }
    ((a + b) / 2.).exp()
}

/// Penalized fit by damped scoring steps. Columns 0 and 1 (constant, size) are free.
fn weigh(cases: &[Case], basis: &[Vec<f64>], from: &[f64], ridge: f64, k: &mut f64) -> Vec<f64> {
    let d = basis.len();
    let mut beta = from.to_vec();
    beta.resize(d, 0.);
    let line = |beta: &[f64]| -> Vec<f64> {
        let mut out = vec![0.; cases.len()];
        for (b, column) in beta.iter().zip(basis) {
            out.iter_mut().zip(column).for_each(|(o, v)| *o += b * v);
        }
        out
    };
    let cost = |beta: &[f64]| 0.5 * ridge * beta.iter().skip(2).map(|b| b * b).sum::<f64>();
    for _ in 0..3 {
        let mut eta = line(&beta);
        *k = spread(cases, &eta);
        let mut best = total(cases, &eta, *k) - cost(&beta);
        for _ in 0..40 {
            let (mut g, mut h) = (vec![0.; d], vec![0.; d * d]);
            for (i, c) in cases.iter().enumerate() {
                let (s, w) = push(c, eta[i], *k);
                for a in 0..d {
                    g[a] += s * basis[a][i];
                    let v = w * basis[a][i];
                    for b in 0..=a {
                        h[a * d + b] += v * basis[b][i];
                    }
                }
            }
            for a in 0..d {
                let r = if a < 2 { 1e-6 } else { ridge };
                h[a * d + a] += r;
                if a > 1 {
                    g[a] -= ridge * beta[a];
                }
            }
            let step = solve(&h, &g);
            let (mut size, mut gain) = (1., 0.);
            while size > 1e-3 {
                let trial: Vec<f64> = beta.iter().zip(&step).map(|(b, s)| b + size * s).collect();
                let e = line(&trial);
                let v = total(cases, &e, *k) - cost(&trial);
                if v > best {
                    gain = v - best;
                    (beta, eta, best) = (trial, e, v);
                    break;
                }
                size /= 2.;
            }
            if gain < 1e-5 {
                break;
            }
        }
    }
    beta
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Fold {
    /// Direction in standard units, by column.
    pub axes: Vec<(usize, f64)>,
    pub bias: f64,
}
impl Fold {
    fn lift(&self, z: &[f64]) -> f64 {
        (self.axes.iter().map(|&(i, a)| a * z[i]).sum::<f64>() + self.bias).max(0.)
    }
}

#[derive(Clone, Debug)]
struct Split {
    column: usize,
    at: f64,
}
/// Two levels, four leaves.
#[derive(Clone, Debug)]
struct Tree {
    top: Split,
    low: Split,
    high: Split,
    leaf: [f64; 4],
}
impl Tree {
    fn value(&self, z: &[f64]) -> f64 {
        let right = z[self.top.column] > self.top.at;
        let s = if right { &self.high } else { &self.low };
        self.leaf[2 * usize::from(right) + usize::from(z[s.column] > s.at)]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    /// Size only.
    Universal,
    /// Every column given, linear.
    Linear { ridge: f64 },
    /// Linear, plus folds that Makoto proposes.
    Makoto { ridge: f64, folds: usize },
    /// Boosted trees, from size alone or from the linear fit.
    Trees { rounds: usize, ridge: Option<f64> },
}

#[derive(Clone, Debug)]
pub struct Law {
    pub mid: Vec<f64>,
    pub scale: Vec<f64>,
    pub beta: Vec<f64>,
    pub folds: Vec<Fold>,
    trees: Vec<Tree>,
    pub k: f64,
}

impl Law {
    pub fn standard(&self, x: &[f64]) -> Vec<f64> {
        x.iter()
            .enumerate()
            .map(|(i, v)| ((v - self.mid[i]) / self.scale[i]).clamp(-LIMIT, LIMIT))
            .collect()
    }
    pub fn eta(&self, x: &[f64]) -> f64 {
        let z = self.standard(x);
        let d = z.len();
        let flat = self.beta[0]
            + self.beta[1..self.beta.len().min(d + 1)]
                .iter()
                .zip(&z)
                .map(|(b, z)| b * z)
                .sum::<f64>();
        let bent = self
            .folds
            .iter()
            .zip(self.beta.iter().skip(d + 1))
            .map(|(f, b)| b * f.lift(&z))
            .sum::<f64>();
        flat + bent + self.trees.iter().map(|t| t.value(&z)).sum::<f64>()
    }
    pub fn mean(&self, c: &Case) -> f64 {
        mean(c, self.eta(&c.x))
    }
    pub fn score(&self, c: &Case) -> f64 {
        chance(c.y, self.mean(c), self.k)
    }
}

/// Directions and creases that Makoto finds in what the linear law gets wrong.
/// Rows are drawn by their weight in the likelihood.
fn propose(z: &[Vec<f64>], pushes: &[(f64, f64)], seed: u64) -> Vec<Fold> {
    let bounds = Bounds {
        min: (-LIMIT * UNIT) as i64,
        max: (LIMIT * UNIT) as i64,
    };
    let mut sum = 0.;
    let sums: Vec<f64> = pushes
        .iter()
        .map(|p| {
            sum += p.1;
            sum
        })
        .collect();
    let mut out: Vec<Fold> = vec![];
    for (draw, columns) in views(z[0].len()).iter().enumerate() {
        let mut rng = Rng::new(seed ^ (draw as u64 + 1).wrapping_mul(0x9e37_79b9));
        let rows: Vec<Sample> = (0..DRAW)
            .map(|_| {
                let u = rng.unit() * sum;
                let i = sums.partition_point(|&s| s <= u).min(sums.len() - 1);
                let y = (pushes[i].0 / pushes[i].1).clamp(-LIMIT, LIMIT);
                Sample {
                    x: columns
                        .iter()
                        .map(|&c| (z[i][c] * UNIT).round() as i64)
                        .collect(),
                    y: (y * UNIT) as i64,
                }
            })
            .collect();
        let config = Config {
            architecture: Architecture::Relu,
            objective: Objective::Accuracy,
            max_error: u32::MAX,
        };
        let found = search(&rows, &vec![bounds; columns.len()], bounds, config).unwrap();
        for c in found.ranked {
            let Model::Relu { hidden, .. } = c.model else {
                continue;
            };
            for (unit, _) in hidden {
                let f = Fold {
                    axes: unit
                        .weights
                        .iter()
                        .enumerate()
                        .filter(|(_, w)| **w != 0)
                        .map(|(i, w)| (columns[i], *w as f64))
                        .collect(),
                    bias: unit.bias as f64 / UNIT,
                };
                if !out.contains(&f) {
                    out.push(f);
                }
            }
        }
    }
    out
}

fn split(z: &[Vec<f64>], pushes: &[(f64, f64)], ids: &[usize]) -> Option<(f64, Split)> {
    const LEAST: usize = 30;
    const LEAF: f64 = 5.;
    let worth = |g: f64, h: f64| g * g / (h + LEAF);
    let mut best: Option<(f64, Split)> = None;
    for column in 0..z[0].len() {
        let mut order = ids.to_vec();
        order.sort_by(|&a, &b| z[a][column].total_cmp(&z[b][column]));
        let (g, h) = ids
            .iter()
            .fold((0., 0.), |s, &i| (s.0 + pushes[i].0, s.1 + pushes[i].1));
        let (mut u, mut v) = (0., 0.);
        for n in 1..order.len() {
            let i = order[n - 1];
            u += pushes[i].0;
            v += pushes[i].1;
            let (a, b) = (z[i][column], z[order[n]][column]);
            if n < LEAST || order.len() - n < LEAST || a == b {
                continue;
            }
            let gain = worth(u, v) + worth(g - u, h - v) - worth(g, h);
            if best.as_ref().is_none_or(|b| gain > b.0) {
                best = Some((
                    gain,
                    Split {
                        column,
                        at: (a + b) / 2.,
                    },
                ));
            }
        }
    }
    best
}

fn grow(z: &[Vec<f64>], pushes: &[(f64, f64)]) -> Option<Tree> {
    const PACE: f64 = 0.1;
    let all: Vec<usize> = (0..z.len()).collect();
    let (_, top) = split(z, pushes, &all)?;
    let (right, left): (Vec<usize>, Vec<usize>) =
        all.iter().partition(|&&i| z[i][top.column] > top.at);
    let none = Split {
        column: 0,
        at: f64::INFINITY,
    };
    let low = split(z, pushes, &left).map_or(none.clone(), |s| s.1);
    let high = split(z, pushes, &right).map_or(none, |s| s.1);
    let mut tree = Tree {
        top,
        low,
        high,
        leaf: [0., 1., 2., 3.],
    };
    let mut sums = [(0., 0.); 4];
    for i in 0..z.len() {
        let at = tree.value(&z[i]) as usize;
        sums[at].0 += pushes[i].0;
        sums[at].1 += pushes[i].1;
    }
    tree.leaf = sums.map(|(g, h)| PACE * (g / (h + 5.)).clamp(-3., 3.));
    Some(tree)
}

pub fn fit(cases: &[Case], kind: Kind, seed: u64) -> Law {
    path(cases, kind, seed).pop().unwrap()
}

/// The law after each fold or tree, ending with the one asked for. A shorter
/// law is a prefix of a longer one, so a search over lengths needs one fit.
pub fn path(cases: &[Case], kind: Kind, seed: u64) -> Vec<Law> {
    let mut steps = vec![];
    let d = cases[0].x.len();
    let n = cases.len() as f64;
    let mid: Vec<f64> = (0..d)
        .map(|i| cases.iter().map(|c| c.x[i]).sum::<f64>() / n)
        .collect();
    let scale = (0..d)
        .map(|i| {
            let v = cases.iter().map(|c| (c.x[i] - mid[i]).powi(2)).sum::<f64>() / n;
            v.sqrt().max(1e-6)
        })
        .collect();
    let mut law = Law {
        mid,
        scale,
        beta: vec![],
        folds: vec![],
        trees: vec![],
        k: 1.,
    };
    let z: Vec<Vec<f64>> = cases.iter().map(|c| law.standard(&c.x)).collect();
    let columns = |to: usize| -> Vec<Vec<f64>> {
        std::iter::once(vec![1.; cases.len()])
            .chain((0..to).map(|i| z.iter().map(|z| z[i]).collect()))
            .collect()
    };
    let start = [-1., 1.];
    let mut k = 1.;
    let eta = |beta: &[f64], basis: &[Vec<f64>]| -> Vec<f64> {
        (0..cases.len())
            .map(|i| beta.iter().zip(basis).map(|(b, v)| b * v[i]).sum())
            .collect()
    };
    match kind {
        Kind::Universal => law.beta = weigh(cases, &columns(1), &start, 0., &mut k),
        Kind::Linear { ridge } => law.beta = weigh(cases, &columns(d), &start, ridge, &mut k),
        Kind::Makoto { ridge, folds } => {
            let mut basis = columns(d);
            let mut beta = weigh(cases, &basis, &start, ridge, &mut k);
            let errors = |e: &[f64], k: f64| -> Vec<(f64, f64)> {
                cases.iter().zip(e).map(|(c, e)| push(c, *e, k)).collect()
            };
            let keep = |law: &mut Law, beta: &[f64], k: f64| {
                law.beta = beta.to_vec();
                law.k = k;
                law.clone()
            };
            if folds > 0 {
                steps.push(keep(&mut law, &beta, k));
                let now = errors(&eta(&beta, &basis), k);
                let mut pool: Vec<(Fold, Vec<f64>)> = propose(&z, &now, seed)
                    .into_iter()
                    .map(|f| {
                        let v = z.iter().map(|z| f.lift(z)).collect();
                        (f, v)
                    })
                    .collect();
                for _ in 0..folds {
                    let now = errors(&eta(&beta, &basis), k);
                    // The gain each fold would bring once the others adjust.
                    let m = basis.len();
                    let mut h = vec![0.; m * m];
                    for a in 0..m {
                        for b in 0..=a {
                            h[a * m + b] = (0..now.len())
                                .map(|i| now[i].1 * basis[a][i] * basis[b][i])
                                .sum();
                        }
                        h[a * m + a] += if a < 2 { 1e-6 } else { ridge };
                    }
                    let best = (0..pool.len())
                        .map(|p| {
                            let v = &pool[p].1;
                            let g: f64 = now.iter().zip(v).map(|(n, v)| n.0 * v).sum();
                            let own: f64 = now.iter().zip(v).map(|(n, v)| n.1 * v * v).sum();
                            let side: Vec<f64> = basis
                                .iter()
                                .map(|b| (0..now.len()).map(|i| now[i].1 * v[i] * b[i]).sum())
                                .collect();
                            let taken: f64 =
                                solve(&h, &side).iter().zip(&side).map(|(a, b)| a * b).sum();
                            (p, g * g / (own - taken + ridge).max(1e-9))
                        })
                        .max_by(|a, b| a.1.total_cmp(&b.1));
                    let Some((p, _)) = best else { break };
                    let (f, v) = pool.swap_remove(p);
                    basis.push(v);
                    law.folds.push(f);
                    beta = weigh(cases, &basis, &beta, ridge, &mut k);
                    steps.push(keep(&mut law, &beta, k));
                }
                // The last step is pushed again below.
                steps.pop();
            }
            law.beta = beta;
        }
        Kind::Trees { rounds, ridge } => {
            let basis = columns(if ridge.is_some() { d } else { 1 });
            law.beta = weigh(cases, &basis, &start, ridge.unwrap_or(0.), &mut k);
            let mut now = eta(&law.beta, &basis);
            for r in 0..rounds {
                law.k = k;
                steps.push(law.clone());
                let p: Vec<(f64, f64)> = cases
                    .iter()
                    .zip(&now)
                    .map(|(c, e)| push(c, *e, k))
                    .collect();
                let Some(tree) = grow(&z, &p) else { break };
                now.iter_mut()
                    .zip(&z)
                    .for_each(|(e, z)| *e += tree.value(z));
                law.trees.push(tree);
                if r % 10 == 9 {
                    k = spread(cases, &now);
                }
            }
        }
    }
    law.k = k;
    steps.push(law);
    steps
}

/// A count drawn from the negative binomial, through its gamma mixture.
pub fn draw(m: f64, k: f64, rng: &mut Rng) -> f64 {
    let u = rng.unit();
    let (mut sum, mut y) = (0., 0.);
    while y < 5000. {
        sum += chance(y, m, k).exp();
        if sum >= u {
            break;
        }
        y += 1.;
    }
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(n: usize, bend: f64) -> Vec<Case> {
        let mut rng = Rng::new(3);
        (0..n)
            .map(|_| {
                let mut x: Vec<f64> = (0..6).map(|_| rng.normal()).collect();
                x[0] = -rng.unit().max(1e-3).ln() / 2.3;
                let eta = -0.5 + 2. * x[0] + bend * (x[2] - x[4]).max(0.);
                let y = draw(0.05 + eta.exp(), 0.8, &mut rng);
                Case {
                    y,
                    ground: 0.05,
                    share: 1.,
                    x,
                }
            })
            .collect()
    }
    fn gain(train: &[Case], test: &[Case], kind: Kind) -> f64 {
        let (a, b) = (fit(train, kind, 5), fit(train, Kind::Universal, 5));
        test.iter().map(|c| a.score(c) - b.score(c)).sum::<f64>() / test.len() as f64
    }

    #[test]
    fn chances_sum_to_one() {
        let s: f64 = (0..4000).map(|y| chance(f64::from(y), 3., 0.4).exp()).sum();
        assert!((s - 1.).abs() < 1e-9);
        assert!((gamma(5.) - 24f64.ln()).abs() < 1e-9);
        assert!((gamma(0.5) - std::f64::consts::PI.sqrt().ln()).abs() < 1e-9);
    }
    #[test]
    fn slopes_match_finite_differences() {
        let c = Case {
            y: 4.,
            ground: 0.3,
            share: 0.7,
            x: vec![],
        };
        let f = |e: f64| chance(c.y, mean(&c, e), 0.6);
        let slope = (f(0.4 + 1e-5) - f(0.4 - 1e-5)) / 2e-5;
        assert!((slope - push(&c, 0.4, 0.6).0).abs() < 1e-5);
    }
    #[test]
    fn makoto_finds_a_planted_fold_that_a_line_misses() {
        let all = world(4000, 1.);
        let (train, test) = all.split_at(2500);
        let line = gain(train, test, Kind::Linear { ridge: 10. });
        let bent = gain(
            train,
            test,
            Kind::Makoto {
                ridge: 10.,
                folds: 1,
            },
        );
        assert!(bent > line + 0.01, "{line} {bent}");
        let f = &fit(
            train,
            Kind::Makoto {
                ridge: 10.,
                folds: 1,
            },
            5,
        )
        .folds[0];
        let axes: Vec<usize> = f.axes.iter().map(|a| a.0).collect();
        assert_eq!(axes, [2, 4]);
    }
    #[test]
    fn wide_tables_keep_every_pair_together() {
        let v = views(19);
        assert!(v.iter().all(|v| v.len() == 16 && v[0] == 0));
        for a in 0..19 {
            for b in 0..19 {
                assert!(
                    v.iter().any(|v| v.contains(&a) && v.contains(&b)),
                    "{a} {b}"
                );
            }
        }
        assert!(views(13).iter().all(|v| v.len() == 13));
    }
    #[test]
    fn a_path_holds_every_shorter_law() {
        let all = world(700, 1.);
        let long = path(
            &all,
            Kind::Makoto {
                ridge: 10.,
                folds: 3,
            },
            5,
        );
        let short = fit(
            &all,
            Kind::Makoto {
                ridge: 10.,
                folds: 2,
            },
            5,
        );
        assert_eq!(long.len(), 4);
        assert_eq!((&long[2].beta, long[2].k), (&short.beta, short.k));
        let long = path(
            &all,
            Kind::Trees {
                rounds: 20,
                ridge: None,
            },
            5,
        );
        let short = fit(
            &all,
            Kind::Trees {
                rounds: 10,
                ridge: None,
            },
            5,
        );
        assert_eq!(long.len(), 21);
        assert!((long[10].score(&all[3]) - short.score(&all[3])).abs() < 1e-12);
    }
    #[test]
    fn nothing_is_gained_from_noise() {
        let all = world(4000, 0.);
        let (train, test) = all.split_at(2500);
        for kind in [
            Kind::Linear { ridge: 30. },
            Kind::Makoto {
                ridge: 30.,
                folds: 2,
            },
            Kind::Trees {
                rounds: 20,
                ridge: None,
            },
        ] {
            let g = gain(train, test, kind);
            assert!(g < 0.004, "{kind:?} {g}");
        }
    }
}
