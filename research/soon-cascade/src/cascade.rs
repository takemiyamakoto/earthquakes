//! Aftershocks of earthquakes that will strike inside the forecast window.
//!
//! The direct count D(a) = S(a) - S(a + h) of an earthquake of age a leaves
//! out what its aftershocks trigger before the window closes. An expected
//! event at time v into the window goes on to have U(h - v) descendants that
//! count, where U(s) is the mean number within s days over all generations:
//!
//!   U(s) = n F(s) + n int_0^s f(u) U(s - u) du,    F = 1 - S,  f = F'.
//!
//! n is the mean number of direct M5+ aftershocks started by each M5+ event
//! and its share of smaller ones, averaged over the magnitudes on record. It
//! follows the typical depth of the place, as productivity does. Written out
//! by generation, U = sum_g n^g F_g with F_1 = F and F_{g+1} = f * F_g. So
//! an earthquake sends D + E to a window and the background sends mu (h + B):
//!
//!   E(a) = int_0^h f(a + v) U(h - v) dv,    B = int_0^h U(s) ds.
//!
//! The likelihood needs the sum of E over every issue of a span. Summing f
//! first gives a Hurwitz zeta function, so W(a) = sum_k E(a + k h) has the
//! same form as E and a parent sends W(first age) - W(last age) in all.
//!
//! D falls around the parent as in the engine. E may spread wider, because each
//! generation adds a step. The distance kernels are close to Cauchy laws, whose
//! scales add, so descendants of an event of scale d fall as from one of scale
//! d + G d', with G the mean generation and d' the mean scale of a triggering
//! event. In simulated steps the cumulative share by distance is right to 0.015
//! around an M5 and to 0.035 around an M7. Each event keeps the share `inside`
//! its own reach, so totals do not depend on the spread. The background's
//! descendants do not spread.
//!
//! The decay law must not depend on magnitude.
use crate::engine::{position, Book, Theta, Vector, LATE, P, SOON};
use crate::reference::{M0, MEMORY};

/// Lifts are rounded to steps this wide, which moves n by at most 2%.
const STEP: f64 = 0.1;
const LOWEST: f64 = -2.2;
pub const NODES: usize = 68;
/// Ages in the table of sums reach past the end of any window.
const LATEST: f64 = MEMORY + 1000.;
/// Steps of the generations in ln(1 + s/c), and quadrature points per half.
const GRID: usize = 160;
const POINTS: usize = 24;
const MOST: usize = 60;

pub fn node(lift: f64) -> usize {
    ((lift - LOWEST) / STEP)
        .round()
        .clamp(0., (NODES - 1) as f64) as usize
}
fn lift(node: usize) -> f64 {
    LOWEST + STEP * node as f64
}

/// Earthquakes of each size for each one of M5 or more, among those before a
/// time, and whether descendants spread beyond their ancestor's own reach.
pub struct Sizes {
    weight: Vec<f64>,
    spread: bool,
}
impl Sizes {
    pub fn new(book: &Book, time: f64, smallest: f64, spread: bool) -> Self {
        let mut count = vec![0.; book.sizes.len()];
        for i in 0..book.before(time) {
            count[book.class[i] as usize] += 1.;
        }
        let of = |least: f64| -> f64 {
            let all = count.iter().zip(&book.sizes);
            all.filter(|v| *v.1 >= least).map(|v| v.0).sum()
        };
        let all = of(M0).max(1.);
        Self {
            weight: count
                .iter()
                .zip(&book.sizes)
                .map(|(n, m)| if *m >= smallest { n / all } else { 0. })
                .collect(),
            spread,
        }
    }
    /// Direct aftershocks per M5+ event at lift zero, with the slopes of its
    /// logarithm.
    pub fn branch(&self, book: &Book, t: &Theta) -> (f64, Vector) {
        let (mut n, mut g) = (0., [0.; P]);
        let all = self.weight.iter().zip(&book.sizes);
        for (w, &m) in all.filter(|v| *v.0 > 0.) {
            let own = w * t.own(m, [0.; 2]);
            let ([v, size, q], over) = (t.inside(m), m - M0);
            n += own * v;
            g[1] += own * v;
            g[2] += own * v * over;
            g[5] += 2. * own * size;
            g[6] += own * size * over;
            g[7] += own * q;
        }
        (n, g.map(|v| v / n.max(1e-300)))
    }
    /// Mean distance scale of a triggering event, by the aftershocks it has,
    /// with the slopes of its logarithm.
    fn scale(&self, book: &Book, t: &Theta) -> (f64, Vector) {
        let ((n, by), mut sum, mut g) = (self.branch(book, t), 0., [0.; P]);
        let all = self.weight.iter().zip(&book.sizes);
        for (w, &m) in all.filter(|v| *v.0 > 0.) {
            let own = w * t.own(m, [0.; 2]) * t.size(m).sqrt();
            let ([v, size, q], over) = (t.inside(m), m - M0);
            sum += own * v;
            g[1] += own * v;
            g[2] += own * v * over;
            g[5] += own * (2. * size + v);
            g[6] += own * (size + 0.5 * v) * over;
            g[7] += own * q;
        }
        let slopes = std::array::from_fn(|k| g[k] / sum.max(1e-300) - by[k]);
        (sum / n.max(1e-300), slopes)
    }
}

/// The distance scale of an event's descendants, squared, and the slopes of
/// its logarithm: in the logarithm of the event's own scale, and by `Cascade`'s
/// shared slopes.
#[derive(Clone, Copy)]
pub struct Wide {
    pub size: f64,
    pub own: f64,
    pub shared: f64,
}

/// Nodes and weights of Gauss-Legendre quadrature on [0, 1].
fn legendre(n: usize) -> Vec<(f64, f64)> {
    (0..n)
        .map(|i| {
            let mut x = (std::f64::consts::PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
            let mut slope = 1.;
            for _ in 0..50 {
                let (mut a, mut b) = (1., x);
                for k in 2..=n {
                    let k = k as f64;
                    (a, b) = (b, ((2. * k - 1.) * x * b - (k - 1.) * a) / k);
                }
                slope = n as f64 * (x * b - a) / (x * x - 1.);
                let step = b / slope;
                x -= step;
                if step.abs() < 1e-15 {
                    break;
                }
            }
            (0.5 * (1. - x), 1. / ((1. - x * x) * slope * slope))
        })
        .collect()
}

/// Points v in [0, s] as (v, s - v, weight), dense near both ends, where the
/// decay law and the generations change on the scale of c.
fn points(c: f64, s: f64, rule: &[(f64, f64)]) -> Vec<[f64; 3]> {
    let top = (0.5 * s / c).ln_1p();
    let half = rule.iter().map(|&(x, w)| {
        let v = c * (x * top).exp_m1();
        [v, s - v, w * top * (c + v)]
    });
    let other = half.clone().map(|[v, r, w]| [r, v, w]);
    half.chain(other).collect()
}

/// sum over k >= 0 of the decay law's density at u + k h.
fn combed([c, p]: [f64; 2], h: f64, u: f64) -> f64 {
    const N: i32 = 4;
    let (s, q) = (p + 1., (c + u) / h);
    let first: f64 = (0..N).map(|k| (q + f64::from(k)).powf(-s)).sum();
    let z = q + f64::from(N);
    let tail = z.powf(-s)
        * (z / p + 0.5 + s / (12. * z) - s * (s + 1.) * (s + 2.) / (720. * z.powi(3))
            + s * (s + 1.) * (s + 2.) * (s + 3.) * (s + 4.) / (30240. * z.powi(5)));
    p * (p * (c / h).ln()).exp() / h * (first + tail)
}

/// What each generation adds for one decay law and window: E and W by age,
/// and B.
struct Series {
    due: Vec<Vec<f64>>,
    rest: Vec<Vec<f64>>,
    quiet: Vec<Vec<f64>>,
}

/// Four weights of cubic interpolation at a position on the grid of
/// generations.
fn cubic(at: f64) -> (usize, [f64; 4]) {
    let i = (at as usize).clamp(1, GRID - 2);
    let x = at - i as f64;
    let w = [
        -x * (x - 1.) * (x - 2.) / 6.,
        (x + 1.) * (x - 1.) * (x - 2.) / 2.,
        -(x + 1.) * x * (x - 2.) / 2.,
        (x + 1.) * x * (x - 1.) / 6.,
    ];
    (i - 1, w)
}

/// F_g at the quadrature points of the window, for each generation until the
/// largest n adds nothing more.
fn generations([c, p]: [f64; 2], h: f64, most: f64, ends: &[[f64; 3]]) -> Vec<Vec<f64>> {
    let rule = legendre(POINTS);
    let step = (h / c).ln_1p() / GRID as f64;
    let at = |s: f64| (s / c).ln_1p() / step;
    // One generation follows from the last by a fixed matrix.
    let mut next = vec![0.; (GRID + 1) * (GRID + 1)];
    for (j, row) in next.chunks_mut(GRID + 1).enumerate().skip(1) {
        let s = c * (j as f64 * step).exp_m1();
        for [v, r, w] in points(c, s, &rule) {
            let f = w * p / (c + v) * (-p * (v / c).ln_1p()).exp();
            let (i, near) = cubic(at(r));
            (0..4).for_each(|k| row[i + k] += f * near[k]);
        }
    }
    let read = |f: &[f64]| -> Vec<f64> {
        let one = |e: &[f64; 3]| {
            let (i, near) = cubic(at(e[1]));
            (0..4).map(|k| near[k] * f[i + k]).sum()
        };
        ends.iter().map(one).collect()
    };
    let mut f: Vec<f64> = (0..=GRID)
        .map(|j| -(-p * j as f64 * step).exp_m1())
        .collect();
    let (mut out, mut power) = (vec![read(&f)], most);
    while out.len() < MOST {
        f = next
            .chunks(GRID + 1)
            .map(|row| row.iter().zip(&f).map(|(a, b)| a * b).sum())
            .collect();
        power *= most;
        out.push(read(&f));
        if power * f[GRID] < 1e-7 {
            break;
        }
    }
    out
}

impl Series {
    fn new(d: [f64; 2], h: f64, most: f64) -> Self {
        let [c, p] = d;
        let ends = points(c, h, &legendre(POINTS));
        let every = generations(d, h, most, &ends);
        let fold = |kernel: &dyn Fn(f64) -> f64, top: f64| -> Vec<Vec<f64>> {
            let mut out = vec![vec![0.; LATE + 2]; every.len()];
            for i in 0..LATE + 2 {
                let a = age(i, top);
                let row: Vec<f64> = ends.iter().map(|e| e[2] * kernel(a + e[0])).collect();
                for (o, f) in out.iter_mut().zip(&every) {
                    o[i] = row.iter().zip(f).map(|(a, b)| a * b).sum();
                }
            }
            out
        };
        Self {
            due: fold(&|u| p / (c + u) * (-p * (u / c).ln_1p()).exp(), MEMORY + 1.),
            rest: fold(&|u| combed(d, h, u), LATEST),
            quiet: every
                .iter()
                .map(|f| vec![ends.iter().zip(f).map(|(e, f)| e[2] * f).sum()])
                .collect(),
        }
    }
}

/// Age at a place in a table that ends at `top`.
fn age(i: usize, top: f64) -> f64 {
    let (a, z) = (SOON.ln(), top.ln());
    (a + (z - a) * i as f64 / LATE as f64).exp() - SOON
}

/// Expected counts with every generation, for one set of parameters and one
/// window length. Each entry holds a value and its slopes in ln c, ln (p-1)
/// and ln n.
pub struct Cascade {
    /// Spread of descendants, for each magnitude in the book.
    pub wide: Vec<Wide>,
    /// Slopes of what `wide` shares.
    pub shared: Vector,
    /// E by lift and age.
    due: Vec<Vec<[f32; 4]>>,
    /// W by lift and age.
    rest: Vec<Vec<[f32; 4]>>,
    /// h + B by lift, in days of plain background.
    quiet: Vec<[f64; 4]>,
    pub branch: f64,
    /// Slopes of ln n at lift zero.
    slopes: Vector,
    lean: f64,
}

impl Cascade {
    pub fn new(book: &Book, t: &Theta, sizes: &Sizes, h: f64) -> Self {
        let (branch, slopes) = sizes.branch(book, t);
        let (d, lean) = (t.decay(M0), t.lean());
        assert_eq!(d, t.decay(M0 + 1.), "one decay law for every magnitude");
        let ln = |k: usize| branch.ln() + lean * lift(k);
        // Slopes of the tables in ln c and ln (p-1) are central differences.
        // The tables cost little and are smooth.
        const TINY: f64 = 1e-3;
        // Enough generations for the most productive place that can occur.
        let most = ln(0).max(ln(NODES - 1)).exp();
        let turned = [
            [d[0], d[1]],
            [d[0] * TINY.exp(), d[1]],
            [d[0] * (-TINY).exp(), d[1]],
            [d[0], d[1] * TINY.exp()],
            [d[0], d[1] * (-TINY).exp()],
        ];
        let s = curved_patches::parallel::map(&turned, |&d| Series::new(d, h, most));
        let s: [Series; 5] = s.try_into().unwrap_or_else(|_| unreachable!());
        // Weigh generations by powers of n.
        let weigh = |k: usize, of: &dyn Fn(&Series) -> &[Vec<f64>]| -> Vec<[f64; 4]> {
            let n = ln(k).exp();
            let sum = |s: &Series, slope: bool| -> Vec<f64> {
                let (mut w, mut sum) = (1., vec![0.; of(s)[0].len()]);
                for (g, row) in of(s).iter().enumerate() {
                    w *= n;
                    let by = if slope { w * (g + 1) as f64 } else { w };
                    sum.iter_mut().zip(row).for_each(|(a, b)| *a += by * b);
                }
                sum
            };
            let plain = s.each_ref().map(|s| sum(s, false));
            let more = sum(&s[0], true);
            (0..more.len())
                .map(|i| {
                    [
                        plain[0][i],
                        (plain[1][i] - plain[2][i]) / (2. * TINY),
                        (plain[3][i] - plain[4][i]) / (2. * TINY),
                        more[i],
                    ]
                })
                .collect()
        };
        let nodes: Vec<usize> = (0..NODES).collect();
        let small = |v: [f64; 4]| v.map(|x| x as f32);
        let found = curved_patches::parallel::map(&nodes, |&k| {
            let due = weigh(k, &|s| &s.due);
            let rest = weigh(k, &|s| &s.rest);
            let mut quiet = weigh(k, &|s| &s.quiet)[0];
            quiet[0] += h;
            let small = |v: Vec<[f64; 4]>| -> Vec<[f32; 4]> { v.into_iter().map(small).collect() };
            (small(due), small(rest), quiet)
        });
        let (mut due, mut rest, mut quiet) = (vec![], vec![], vec![]);
        for (a, b, c) in found {
            due.push(a);
            rest.push(b);
            quiet.push(c);
        }
        // Mean generation of the background's descendants at lift zero, and
        // its slopes in ln c, ln (p-1) and ln n.
        let steps = |s: &Series| -> [f64; 2] {
            let (mut w, mut sums) = (1., [0.; 3]);
            for (g, b) in s.quiet.iter().enumerate() {
                w *= branch;
                let g = (g + 1) as f64;
                (0..3).for_each(|k| sums[k] += w * b[0] * g.powi(k as i32));
            }
            let mean = sums[1] / sums[0].max(1e-300);
            [mean, sums[2] / sums[0].max(1e-300) - mean * mean]
        };
        let [mean, turn] = steps(&s[0]);
        let (far, mut shared) = sizes.scale(book, t);
        for (g, s) in shared.iter_mut().zip(slopes) {
            *g += turn / mean * s;
        }
        shared[3] += (steps(&s[1])[0] - steps(&s[2])[0]) / (2. * TINY * mean);
        shared[4] += (steps(&s[3])[0] - steps(&s[4])[0]) / (2. * TINY * mean);
        let more = if sizes.spread { mean * far } else { 0. };
        let wide = (book.sizes.iter())
            .map(|&m| {
                let own = t.size(m).sqrt();
                Wide {
                    size: (own + more).powi(2),
                    own: 2. * own / (own + more),
                    shared: 2. * more / (own + more),
                }
            })
            .collect();
        Self {
            wide,
            shared,
            due,
            rest,
            quiet,
            branch,
            slopes,
            lean,
        }
    }
    /// Days of plain background worth as much as one window at a lift.
    pub fn quiet(&self, node: usize) -> [f64; 4] {
        self.quiet[node]
    }
    /// Later generations due in the window that opens at an age, for each
    /// aftershock an event has ever, given the age's place in the engine's
    /// table.
    #[inline]
    pub fn due(&self, node: usize, at: f32) -> [f64; 4] {
        between(&self.due[node], at)
    }
    pub fn due_at(&self, node: usize, age: f64) -> f64 {
        self.due(node, position(age, MEMORY + 1.))[0]
    }
    /// `due` summed over every window from the one that opens at age `from` to
    /// the one that closes at `to`.
    pub fn rest(&self, node: usize, from: f64, to: f64) -> [f64; 4] {
        let at = |age| between(&self.rest[node], position(age, LATEST));
        let (a, z) = (at(from), at(to));
        std::array::from_fn(|k| a[k] - z[k])
    }
    /// Pass slopes in ln n on to the parameters. `sum` holds the total slope
    /// and the same weighted by lift.
    pub fn pass(&self, g: &mut Vector, sum: [f64; 2]) {
        for (g, s) in g.iter_mut().zip(self.slopes) {
            *g += sum[0] * s;
        }
        g[10] += sum[1];
    }
    pub fn lift(&self, node: usize) -> f64 {
        lift(node)
    }
    /// Mean direct aftershocks per M5+ event at a lift, ever.
    #[allow(dead_code)]
    pub fn ratio(&self, node: usize) -> f64 {
        self.branch * (self.lean * lift(node)).exp()
    }
}

#[inline]
fn between(table: &[[f32; 4]], at: f32) -> [f64; 4] {
    let i = at as usize;
    let (w, a, b) = (at - i as f32, &table[i], &table[i + 1]);
    std::array::from_fn(|k| f64::from(a[k] + w * (b[k] - a[k])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::left_slopes;
    use crate::reference::{cutoff, tests::quake};
    use curved_patches::rng::Rng;

    /// Descendants of one event within s days, on a plain fine grid.
    fn volterra([c, p]: [f64; 2], n: f64, s: f64, steps: usize) -> Vec<f64> {
        let dt = s / steps as f64;
        let f = |u: f64| 1. - (1. + u / c).powf(-p);
        let mass: Vec<f64> = (0..steps)
            .map(|k| f((k + 1) as f64 * dt) - f(k as f64 * dt))
            .collect();
        let mut u = vec![0.; steps + 1];
        for j in 1..=steps {
            // Each parcel of delays sits mid-step. The newest one is implicit.
            let mut sum = f(j as f64 * dt);
            for k in 1..j {
                sum += mass[k] * 0.5 * (u[j - k] + u[j - k - 1]);
            }
            sum += mass[0] * 0.5 * u[j - 1];
            u[j] = n * sum / (1. - 0.5 * n * mass[0]);
        }
        u
    }

    fn whole(s: &Series, n: f64, of: &dyn Fn(&Series, usize) -> f64) -> f64 {
        (0..s.quiet.len())
            .map(|g| n.powi(g as i32 + 1) * of(s, g))
            .sum()
    }

    #[test]
    fn generations_solve_the_renewal_equation() {
        let (d, h, n) = ([0.4, 0.5], 7., 1.1);
        let steps = 4000;
        let u = volterra(d, n, h, steps);
        let s = Series::new(d, h, n);
        let dt = h / steps as f64;
        // Background: the integral of U.
        let b: f64 = (0..steps).map(|j| 0.5 * dt * (u[j] + u[j + 1])).sum();
        let got = whole(&s, n, &|s, g| s.quiet[g][0]);
        assert!((got / b - 1.).abs() < 1e-3, "{got} {b}");
        // A parent of any age: the integral of its direct rate times U.
        for i in [0, 300, 500, 700] {
            let a = age(i, MEMORY + 1.);
            let left = |t: f64| (1. + t / d[0]).powf(-d[1]);
            let e: f64 = (0..steps)
                .map(|j| {
                    let v = j as f64 * dt;
                    (left(a + v) - left(a + v + dt)) * 0.5 * (u[steps - j] + u[steps - j - 1])
                })
                .sum();
            let got = whole(&s, n, &|s, g| s.due[g][i]);
            assert!((got / e - 1.).abs() < 1e-3, "age {a}: {got} {e}");
        }
    }

    #[test]
    fn generations_match_simulated_sequences() {
        // The steep decay law that the fits find, over a day and a month.
        let d = [6e-3, 0.08];
        let mut rng = Rng::new(5);
        for (h, n) in [(1., 1.4), (30., 1.2)] {
            let start = age(420, MEMORY + 1.);
            let share = left_slopes(d, start)[0] - left_slopes(d, start + h)[0];
            let (runs, mut all) = (60_000, 0_usize);
            for _ in 0..runs {
                // One direct aftershock in the window, then its descendants.
                let u = left_slopes(d, start)[0] - rng.unit() * share;
                let first = d[0] * ((-u.ln() / d[1]).exp() - 1.) - start;
                let mut open = vec![first];
                while let Some(v) = open.pop() {
                    // A Poisson number of children by unit waiting times.
                    let mut sum = -(1. - rng.unit()).ln();
                    while sum < n {
                        let w = d[0] * ((-(1. - rng.unit()).ln() / d[1]).exp() - 1.);
                        if v + w < h {
                            all += 1;
                            open.push(v + w);
                        }
                        sum -= (1. - rng.unit()).ln();
                    }
                }
            }
            let s = Series::new(d, h, n);
            let got = whole(&s, n, &|s, g| s.due[g][420]) / share;
            let seen = all as f64 / runs as f64;
            assert!((got / seen - 1.).abs() < 0.03, "{h} days: {got} {seen}");
        }
    }

    #[test]
    fn sums_over_issues_match_the_terms() {
        for (d, h) in [([6e-3, 0.08], 1.), ([0.4, 0.5], 30.)] {
            let s = Series::new(d, h, 1.2);
            let ends = points(d[0], h, &legendre(POINTS));
            let every = generations(d, h, 1.2, &ends);
            for i in [0, 350, 600] {
                let a = age(i, LATEST);
                for g in [0, 2] {
                    let e = |a: f64| -> f64 {
                        ends.iter()
                            .zip(&every[g])
                            .map(|(e, f)| {
                                let u = a + e[0];
                                e[2] * f * d[1] / (d[0] + u) * (1. + u / d[0]).powf(-d[1])
                            })
                            .sum()
                    };
                    let sum: f64 = (0..500).map(|k| e(a + f64::from(k) * h)).sum();
                    let z = a + 500. * h;
                    let ends: f64 = ends
                        .iter()
                        .zip(&every[g])
                        .map(|(e, f)| e[2] * f * combed(d, h, z + e[0]))
                        .sum();
                    let got = s.rest[g][i] - ends;
                    assert!((got / sum - 1.).abs() < 1e-6, "{a} {g}: {got} {sum}");
                }
            }
        }
    }

    #[test]
    fn a_step_farther_falls_like_a_wider_kernel() {
        // Aftershocks of aftershocks against the rule that scales add.
        let sizes = [4.8, 5., 5.5, 6., 7., 8.];
        let events = sizes.map(|m| quake(0., 10. * m, 0., m)).to_vec();
        let book = Book::new(&crate::grid::Grid::new(180), events);
        let mut x = [0.; P];
        x[..9].copy_from_slice(&[0., -1., 1.2, -5., -2.5, 2.1, 0.9, -0.7, 0.]);
        let t = Theta::new(&x);
        let q = x[7].exp();
        let s = Sizes {
            weight: vec![1.5, 0.7, 0.2, 0.09, 0.009, 0.0009],
            spread: true,
        };
        let (more, _) = s.scale(&book, &t);
        let mut sums = vec![];
        let mut sum = 0.;
        for (w, &m) in s.weight.iter().zip(&book.sizes) {
            sum += w * t.own(m, [0.; 2]) * t.inside(m)[0];
            sums.push(sum);
        }
        let mut rng = Rng::new(8);
        for m in [5., 7.] {
            let far = cutoff(m);
            let step = |rng: &mut Rng, m: f64| -> [f64; 2] {
                let u = 1. - rng.unit() * t.inside(m)[0];
                let r = (t.size(m) * (u.powf(-1. / q) - 1.)).sqrt();
                let turn = std::f64::consts::TAU * rng.unit();
                [r * turn.cos(), r * turn.sin()]
            };
            let mut found: Vec<f64> = (0..60_000)
                .map(|_| {
                    let a = step(&mut rng, m);
                    let u = rng.unit() * sum;
                    let b = step(&mut rng, book.sizes[sums.partition_point(|s| *s <= u)]);
                    (a[0] + b[0]).hypot(a[1] + b[1])
                })
                .filter(|r| *r < far)
                .collect();
            found.sort_by(f64::total_cmp);
            let size = (t.size(m).sqrt() + more).powi(2);
            let law = |size: f64, r: f64| 1. - (1. + r * r / size).powf(-q);
            for r in [15., 31., 62., 100.] {
                let share = found.partition_point(|v| *v < r) as f64 / found.len() as f64;
                let [plain, wide] = [t.size(m), size].map(|s| law(s, r) / law(s, far));
                // Good to 0.015 for small events. A large one reaches so far that
                // the cut in its aftershocks' own reach shows.
                let most = if m < 6. { 0.015 } else { 0.035 };
                assert!((wide - share).abs() < most, "M{m} {r} km: {wide} {share}");
                assert!(
                    r > 62. || plain > share + 0.04,
                    "M{m} {r} km: {plain} {share}"
                );
            }
        }
    }
}
