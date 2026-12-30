//! Learn where months are active, how productive they are, and a separate
//! local correction at the area boundary. Only the reconciled map is scored.
use super::*;
use inputs::Window;

#[derive(Default, Clone, Serialize)]
pub(super) struct Fit {
    months: [Row; BLOCKS],
    repeats: [Row; BLOCKS],
    boundary: [Row; BLOCKS],
    intercept: f64,
    steps: usize,
}
#[derive(Clone, Copy, PartialEq)]
enum Task {
    Months,
    Repeats,
    Boundary,
}

fn dot(w: &Window, beta: &[Row; BLOCKS], i: usize) -> f64 {
    w.x.iter()
        .zip(beta)
        .map(|(b, t)| b[i].iter().zip(t).map(|(u, v)| u * v).sum::<f64>())
        .sum::<f64>()
}
impl Fit {
    pub fn start(train: &[Window]) -> Self {
        assert!(!train.is_empty() && train.iter().all(|w| w.issue + 2 <= ISSUE));
        let m = train.iter().flat_map(|w| &w.months).sum::<usize>();
        let n = train.iter().flat_map(|w| &w.y).sum::<usize>();
        assert!(n > m && m > 0);
        Self {
            intercept: ((n - m) as f64 / m as f64).ln(),
            ..Self::default()
        }
    }
    fn predict(&self, w: &Window, task: Task, strength: f64) -> Vec<f64> {
        let n = w.y.len();
        let (coef, base) = match task {
            Task::Months => (&self.months, &w.base),
            Task::Boundary => (&self.boundary, &w.network),
            Task::Repeats => {
                return (0..n)
                    .map(|i| {
                        1. / (1.
                            + (-(self.intercept + dot(w, &self.repeats, i)).clamp(-4., 2.)).exp())
                    })
                    .collect()
            }
        };
        normalize(
            (0..n)
                .map(|i| base[i] * (strength * dot(w, coef, i).clamp(-1.5, 1.5)).exp())
                .collect(),
        )
    }
    pub fn intensity(&self, w: &Window) -> (Vec<f64>, Vec<f64>) {
        let active = self.predict(w, Task::Months, 1.);
        let r = self.predict(w, Task::Repeats, 1.);
        let intensity = normalize(active.iter().zip(r).map(|(m, f)| m / (1. - f)).collect());
        (active, intensity)
    }
    pub fn rank(&self, w: &Window, strength: f64) -> Vec<f64> {
        self.predict(w, Task::Boundary, strength)
    }
    fn projection(&self, w: &Window, task: Task, k: usize) -> (Row, f64) {
        assert!(w.issue + 2 <= ISSUE);
        let mut p = self.predict(w, task, 1.);
        let cut = if task == Task::Boundary {
            let mut q = p.clone();
            *q.select_nth_unstable_by(selected(p.len()) - 1, |a, b| b.total_cmp(a))
                .1
        } else {
            1.
        };
        let mut y = Vec::with_capacity(p.len());
        let mut weights = Vec::with_capacity(p.len());
        let total = match task {
            Task::Months => w.months.iter().sum::<usize>(),
            Task::Boundary => w.y.iter().map(|&n| n.min(3)).sum(),
            Task::Repeats => 0,
        } as f64;
        for (i, q) in p.drain(..).enumerate() {
            let a = w.months[i] as f64;
            let n = w.y[i] as f64;
            let (residual, curvature, kernel) = match task {
                Task::Repeats => {
                    // Each active month supplies one first event, the rest
                    // are repeats. Estimate the repeat fraction among events.
                    (n - a - n * q, n * (q * (1. - q)).max(0.05), 1.)
                }
                Task::Months => (a - total * q, 0.5 * (a + total * q), 1.),
                Task::Boundary => {
                    let b = n.min(3.);
                    let focus = (-0.5 * ((q / cut).ln() / 0.60).powi(2)).exp();
                    (b - total * q, 0.5 * (b + total * q), focus)
                }
            };
            y.push(100. * (residual / curvature.max(1e-15)).clamp(-5., 5.));
            weights.push(curvature * kernel);
        }
        let ridge = weights.iter().sum::<f64>() * if task == Task::Months { 0.06 } else { 0.16 };
        let (s, b) = regress::fit(&w.x[k], &y, &weights, [ridge; D], 4000)
            .expect("Makoto recurrence regression");
        (s.map(|v| v / 100.), b / 100.)
    }
    pub fn advance(&mut self, train: &[Window], probability_steps: usize, rank_steps: usize) {
        while self.steps < probability_steps.max(rank_steps) {
            let k = self.steps % BLOCKS;
            let rate = 0.33 / (1. + 0.08 * self.steps as f64).sqrt() / train.len() as f64;
            for task in [Task::Months, Task::Repeats, Task::Boundary] {
                let stop = if task == Task::Boundary {
                    rank_steps
                } else {
                    probability_steps
                };
                if self.steps >= stop {
                    continue;
                }
                let fits = parallel::map(train, |w| self.projection(w, task, k));
                let coef = match task {
                    Task::Months => &mut self.months,
                    Task::Repeats => &mut self.repeats,
                    Task::Boundary => &mut self.boundary,
                };
                for (b, intercept) in fits {
                    if task == Task::Repeats {
                        self.intercept += rate * intercept;
                    }
                    for j in 0..D {
                        coef[k][j] += rate * b[j];
                    }
                }
            }
            self.steps += 1;
        }
    }
}

// Among distributions respecting the chosen set, minimize D(intensity || p).
// At the common boundary, mass raised inside equals mass removed outside.
// A tiny multiplicative gap keeps Float32 rounding from breaking membership.
pub(super) fn reconcile(intensity: &[f64], rank: &[f64]) -> Vec<f64> {
    assert_eq!(intensity.len(), rank.len());
    let chosen = top(rank);
    let gap = 1. + 1e-6;
    let mut lo = 0.;
    let mut hi = intensity.iter().copied().fold(0., f64::max);
    let clamp = |v: f64, yes: bool, b: f64| if yes { v.max(b * gap) } else { v.min(b) };
    for _ in 0..50 {
        let b = (lo + hi) * 0.5;
        let net = intensity
            .iter()
            .zip(&chosen)
            .map(|(&v, &yes)| clamp(v, yes, b) - v)
            .sum::<f64>();
        if net > 0. {
            hi = b;
        } else {
            lo = b;
        }
    }
    let p = normalize(
        intensity
            .iter()
            .zip(&chosen)
            .map(|(&v, &yes)| clamp(v, yes, hi))
            .collect(),
    );
    assert_eq!(top(&p), chosen);
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crossing_the_boundary_only_moves_the_conflicting_cells() {
        let mut q = vec![0.01; 20];
        q[0] = 0.5;
        q[1] = 0.32;
        let mut rank = q.clone();
        rank.swap(0, 1);
        let p = reconcile(&q, &rank);
        assert!(p[1] as f32 > p[0] as f32);
        assert!((p[0] - 0.41).abs() < 1e-6);
        assert!((p[2] - 0.01).abs() < 1e-10);
        assert!((p.iter().sum::<f64>() - 1.).abs() < 1e-12);
    }
    #[test]
    fn already_consistent_maps_are_unchanged() {
        let p = normalize((1..=100).map(|x| x as f64).collect());
        let q = reconcile(&p, &p);
        assert!(p.iter().zip(q).all(|(a, b)| (a - b).abs() < 1e-11));
    }
    #[test]
    fn tie_break_is_by_cell_number() {
        let p = reconcile(&[0.025; 40], &[0.025; 40]);
        assert_eq!(&top(&p)[..3], &[true, true, false]);
    }
}
