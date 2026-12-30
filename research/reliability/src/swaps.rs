//! Static residuals learned from earlier map errors. A near-cutoff transfer
//! from neighboring cells must also survive re-estimation on disjoint sets
//! of years and resampling whole connected earthquake groups.
use crate::{grid::Grid, relief::Field, Obs};
use curved_patches::{regress, rng::Rng};
use serde::{Deserialize, Serialize};

const D: usize = 16;
const DRAWS: usize = 16;
const REQUIRE: usize = 13;
const FISHER: usize = 4096;
const LIMIT: f64 = 0.45;
type Row = [f64; D];

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Roll {
    years: Vec<Row>,
    // Sum of annual coefficients for each paired bootstrap resample.
    bootstrap: [Row; DRAWS],
}

// The neighbor estimate excludes this cell from both geometry fits. Its
// strength near the decision boundary and in sparsely observed cells is
// learned against observed mass minus the earlier summary prior.
fn features(f: Field, prior: f64, cutoff: f64) -> Row {
    let g = f.support as f64;
    let r = f.reliability as f64;
    let e = f.east as f64;
    let n = f.north as f64;
    let h = e * e + n * n;
    let dip = h.sqrt();
    let (e, n) = if f.mask_azimuth { (0., 0.) } else { (e, n) };
    let slope = g * dip / (1. + dip);
    let depth = g * (f.depth as f64 - 30.) / (60. + f.depth as f64);
    let curve = g * f.bend as f64;
    let cross = f.crossing as f64;
    let transfer = f.neighbor as f64;
    let sparse = 1. - f.density as f64;
    let near = prior.min(cutoff) / prior.max(cutoff);
    [
        depth,
        g * f.spread as f64 / (30. + f.spread as f64),
        slope,
        g * e / (1. + dip),
        g * n / (1. + dip),
        g * (e * e - n * n) / (1. + h),
        g * 2. * e * n / (1. + h),
        curve,
        curve.abs() * r,
        cross,
        cross * near,
        slope * r * near,
        transfer,
        transfer * sparse,
        transfer * sparse * near,
        transfer * (1. - r),
    ]
}

fn add(a: &mut Row, b: Row, scale: f64) {
    for (v, x) in a.iter_mut().zip(b) {
        *v += x * scale;
    }
}

fn mean(rows: &[Row]) -> Row {
    let mut out = [0.; D];
    for &r in rows {
        add(&mut out, r, 1. / rows.len() as f64);
    }
    out
}

fn effect(x: Row, beta: &Row) -> f64 {
    x.iter()
        .zip(beta)
        .map(|(x, b)| x * b)
        .sum::<f64>()
        .clamp(-LIMIT, LIMIT)
}

// Upper triangular factor R of the standardized multinomial information
// per event plus a ridge penalty. Only the curvature estimate is sampled.
struct Information {
    scales: Row,
    r: [Row; D],
}

impl Information {
    fn new(prior: &[f64], fields: &[Field], cutoff: f64, center: Row, mass: f64) -> Self {
        let mut sample = Vec::with_capacity(FISHER);
        let mut scales = [0.; D];
        let mut i = 0;
        let mut cdf = prior[0];
        for j in 0..FISHER {
            let q = mass * (j as f64 + 0.5) / FISHER as f64;
            while cdf < q && i + 1 < prior.len() {
                i += 1;
                cdf += prior[i];
            }
            let mut x = features(fields[i], prior[i], cutoff);
            for k in 0..D {
                x[k] -= center[k];
                scales[k] += x[k] * x[k];
            }
            sample.push(x);
        }
        scales = scales.map(|x| (x / FISHER as f64).sqrt().max(0.05));
        let mut r = [[0.; D]; D];
        for mut x in sample {
            for j in 0..D {
                x[j] = (x[j] / scales[j]).clamp(-8., 8.);
            }
            for j in 0..D {
                for k in j..D {
                    r[j][k] += x[j] * x[k];
                }
            }
        }
        for j in 0..D {
            for k in j..D {
                let mut v = r[j][k] / FISHER as f64;
                for row in &r[..j] {
                    v -= row[j] * row[k];
                }
                r[j][k] = if j == k { (v + 2.).sqrt() } else { v / r[j][j] };
            }
        }
        Self { scales, r }
    }

    fn response(&self, gradient: Row) -> Row {
        let mut y = [0.; D];
        for j in 0..D {
            let mut v = gradient[j] / self.scales[j];
            for (k, z) in y[..j].iter().enumerate() {
                v -= self.r[k][j] * z;
            }
            y[j] = v / self.r[j][j];
        }
        y
    }

    // Signed pairs encode R'R and R'y without fitting an intercept.
    fn fit(&self, gradient: Row) -> Row {
        let y = self.response(gradient);
        let unit = 1600. / y.iter().map(|v| v.abs()).fold(0.1, f64::max);
        let mut x = [[0.; D]; 2 * D];
        let mut z = [0.; 2 * D];
        for j in 0..D {
            x[2 * j] = self.r[j].map(|v| 16. * v);
            x[2 * j + 1] = x[2 * j].map(|v| -v);
            z[2 * j] = y[j] * unit;
            z[2 * j + 1] = -z[2 * j];
        }
        let (w, _) = regress::fit(&x, &z, &[1.; 2 * D], [0.; D], 2 * D)
            .expect("Makoto static transfer slopes");
        std::array::from_fn(|j| 16. * w[j] / (unit * self.scales[j]))
    }

    // With the issued prior and design fixed, a bootstrap sample alters
    // the gradient alone. Perturb the Makoto solution by the resulting
    // change in ridge coefficients, ignoring integer quantization noise.
    fn shift(&self, change: Row) -> Row {
        let mut b = self.response(change);
        for j in (0..D).rev() {
            for k in j + 1..D {
                b[j] -= b[k] * self.r[j][k];
            }
            b[j] /= self.r[j][j];
        }
        std::array::from_fn(|j| b[j] / self.scales[j])
    }
}

#[derive(Default, Clone)]
struct Block {
    sum: Row,
    mass: f64,
}

// Return the top 5% in export precision. Ties always favor the lower
// cell index. The last element is the weakest member of the selected set.
fn top(q: &[f64]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..q.len()).collect();
    let n = q.len().div_ceil(20);
    order.select_nth_unstable_by(n - 1, |&a, &b| {
        (q[b] as f32).total_cmp(&(q[a] as f32)).then(a.cmp(&b))
    });
    order.truncate(n);
    order
}

impl Roll {
    pub fn fit_year(&mut self, grid: &Grid, fields: &[Field], prior: &[f64], events: &[Obs]) {
        assert_eq!(grid.len(), fields.len());
        assert_eq!(prior.len(), fields.len());
        if events.is_empty() {
            return;
        }
        let cutoff = prior[*top(prior).last().unwrap()];
        let mut center = [0.; D];
        let mut mass = 0.;
        for (&p, &f) in prior.iter().zip(fields) {
            mass += p;
            add(&mut center, features(f, p, cutoff), p);
        }
        center = center.map(|x| x / mass);
        let info = Information::new(prior, fields, cutoff, center, mass);
        let mut groups: Vec<_> = events.iter().map(|e| (e.cluster, e)).collect();
        groups.sort_unstable_by_key(|e| e.0);
        let mut blocks = Vec::new();
        let mut total = Block::default();
        for chunk in groups.chunk_by(|a, b| a.0 == b.0) {
            let mut block = Block::default();
            for (_, e) in chunk {
                let x = features(fields[e.cell], prior[e.cell], cutoff);
                block.mass += e.weight;
                add(&mut block.sum, x, e.weight);
            }
            if block.mass > 0. {
                add(&mut total.sum, block.sum, 1.);
                total.mass += block.mass;
                blocks.push(block);
            }
        }
        if blocks.is_empty() {
            return;
        }
        let observed = total.sum.map(|v| v / total.mass);
        let beta = info.fit(std::array::from_fn(|j| observed[j] - center[j]));
        let mut rng = Rng::new(5_300_029 + self.years.len() as u64);
        self.years.push(beta);
        for replicate in &mut self.bootstrap {
            let mut draw = Block::default();
            for _ in 0..blocks.len() {
                let b = &blocks[rng.below(blocks.len())];
                draw.mass += b.mass;
                add(&mut draw.sum, b.sum, 1.);
            }
            let delta = info.shift(std::array::from_fn(|j| {
                draw.sum[j] / draw.mass - observed[j]
            }));
            add(replicate, beta, 1.);
            add(replicate, delta, 1.);
        }
    }

    pub fn forecasts(
        &self,
        grid: &Grid,
        fields: &[Field],
        prior: &[f64],
        steps: &[f64],
    ) -> Vec<Vec<f64>> {
        assert_eq!(fields.len(), grid.len());
        assert_eq!(prior.len(), fields.len());
        if self.years.is_empty() {
            return vec![prior.to_vec(); steps.len()];
        }
        let mut inside = vec![false; prior.len()];
        let original = top(prior);
        for &i in &original {
            inside[i] = true;
        }
        let cutoff = prior[*original.last().unwrap()];
        let beta = mean(&self.years);
        let offsets: Vec<_> = fields
            .iter()
            .zip(prior)
            .map(|(&f, &p)| effect(features(f, p, cutoff), &beta))
            .collect();
        let mid = self.years.len() / 2;
        let eras = [mean(&self.years[..mid]), mean(&self.years[mid..])];
        let draws = self
            .bootstrap
            .map(|x| x.map(|v| v / self.years.len() as f64));
        steps
            .iter()
            .map(|&step| {
                if step == 0. {
                    return prior.to_vec();
                }
                let mut q = normalize(prior, &offsets, step);
                let mut selected = top(&q);
                let threshold = q[*selected.last().unwrap()] as f32;
                // An exact tie across the cutoff could invalidate an exchange.
                // Keep the summary in that exceptional case.
                let mut next = vec![false; prior.len()];
                for &i in &selected {
                    next[i] = true;
                }
                selected.retain(|&i| !inside[i]);
                if selected.is_empty() {
                    return q;
                }
                let mut lost: Vec<_> = original.iter().copied().filter(|&i| !next[i]).collect();
                assert_eq!(selected.len(), lost.len());
                // Strongest proposed promotions compensate weakest removals.
                selected.sort_unstable_by(|&a, &b| q[b].total_cmp(&q[a]).then(a.cmp(&b)));
                lost.sort_unstable_by(|&a, &b| q[a].total_cmp(&q[b]).then(b.cmp(&a)));
                let mut restored = false;
                for (&a, &b) in selected.iter().zip(&lost) {
                    let x = features(fields[a], prior[a], cutoff);
                    let y = features(fields[b], prior[b], cutoff);
                    let gap = (prior[b] / prior[a]).ln();
                    let supports = |w: &Row| step * (effect(x, w) - effect(y, w)) > gap;
                    if mid == 0
                        || !eras.iter().all(supports)
                        || draws.iter().filter(|&w| supports(w)).count() < REQUIRE
                    {
                        // Swap the two assigned probabilities back. This preserves
                        // the total and leaves all unchallenged cells unchanged.
                        q.swap(a, b);
                        restored = true;
                    }
                }
                if restored && q.iter().filter(|&&v| v as f32 == threshold).take(2).count() > 1 {
                    return prior.to_vec();
                }
                q
            })
            .collect()
    }

    pub fn unguarded(&self, grid: &Grid, fields: &[Field], prior: &[f64], step: f64) -> Vec<f64> {
        assert_eq!(fields.len(), grid.len());
        if self.years.is_empty() || step == 0. {
            return prior.to_vec();
        }
        let cutoff = prior[*top(prior).last().unwrap()];
        let beta = mean(&self.years);
        let offsets: Vec<_> = fields
            .iter()
            .zip(prior)
            .map(|(&f, &p)| effect(features(f, p, cutoff), &beta))
            .collect();
        normalize(prior, &offsets, step)
    }
}

fn normalize(prior: &[f64], offsets: &[f64], step: f64) -> Vec<f64> {
    let mut q: Vec<_> = prior
        .iter()
        .zip(offsets)
        .map(|(&p, &z)| p * (step * z).exp())
        .collect();
    let total = q.iter().sum::<f64>();
    for v in &mut q {
        *v /= total;
    }
    q
}

#[cfg(test)]
mod tests {
    use super::*;

    // The grid with 3 bands contains 12 cells, so its cutoff is one cell.
    fn probe() -> (Grid, Vec<Field>, Vec<f64>) {
        let grid = Grid::new(3);
        let mut fields = vec![Field::default(); grid.len()];
        fields[1].neighbor = 1.;
        let mut prior = vec![0.05; grid.len()];
        prior[0] = 0.26;
        prior[1] = 0.24;
        assert_eq!(prior.len(), 12);
        (grid, fields, prior)
    }

    fn slope(level: f64) -> Row {
        let mut row = [0.; D];
        row[12] = level;
        row
    }

    #[test]
    fn sparse_cell_uses_neighbors_only_when_they_predict_earlier_residuals() {
        let (grid, fields, prior) = probe();
        let mut roll = Roll::default();
        let events: Vec<_> = (0..20)
            .map(|i| Obs {
                cell: 1,
                month: 1,
                cluster: i / 2,
                weight: 0.5,
            })
            .collect();
        for _ in 0..2 {
            roll.fit_year(&grid, &fields, &prior, &events);
        }
        let q = roll.forecasts(&grid, &fields, &prior, &[0., 1.]);
        assert_eq!(q[0], prior);
        assert!(q[1][1] > prior[1]);
        assert!((q[1].iter().sum::<f64>() - 1.).abs() < 1e-12);
        let masked = vec![Field::default(); grid.len()];
        let control = roll.forecasts(&grid, &masked, &prior, &[1.]);
        assert_eq!(top(&control[0]), top(&prior));
        assert!(control[0]
            .iter()
            .zip(&prior)
            .all(|(x, y)| (x - y).abs() < 1e-12));
    }

    #[test]
    fn either_era_or_cluster_instability_can_prevent_a_swap() {
        let (grid, fields, prior) = probe();
        let mut roll = Roll {
            years: vec![slope(0.3), slope(0.3)],
            bootstrap: [slope(0.6); DRAWS],
        };
        let selected = |model: &Roll| top(&model.forecasts(&grid, &fields, &prior, &[1.])[0]);
        assert_eq!(selected(&roll), [1]);
        roll.years[0] = slope(-0.01);
        assert_eq!(top(&roll.unguarded(&grid, &fields, &prior, 1.)), [1]);
        assert_eq!(selected(&roll), [0]);
        roll.years[0] = slope(0.3);
        roll.bootstrap[..3].fill(slope(-0.6));
        assert_eq!(selected(&roll), [1]);
        roll.bootstrap[3] = slope(-0.6);
        assert_eq!(selected(&roll), [0]);
        let q = roll.forecasts(&grid, &fields, &prior, &[1.]);
        assert!((q[0].iter().sum::<f64>() - 1.).abs() < 1e-12);
    }

    #[test]
    fn no_support_and_export_ties_are_deterministic() {
        let (grid, fields, prior) = probe();
        let mut roll = Roll::default();
        roll.fit_year(&grid, &fields, &prior, &[]);
        assert_eq!(roll.forecasts(&grid, &fields, &prior, &[1.])[0], prior);
        assert_eq!(top(&[0.5, 0.5 + 1e-10]), [0]);
        assert_eq!(effect(slope(2.), &slope(1.)), LIMIT);
        assert_eq!(effect(slope(-2.), &slope(1.)), -LIMIT);
    }

    #[test]
    fn bootstrap_samples_whole_clusters() {
        let (grid, fields, prior) = probe();
        let mut one = Roll::default();
        let mut events: Vec<_> = (0..16)
            .map(|i| Obs {
                cell: i % 2,
                cluster: 0,
                month: 1,
                weight: 1.,
            })
            .collect();
        one.fit_year(&grid, &fields, &prior, &events);
        assert!(one.bootstrap.iter().all(|v| *v == one.years[0]));
        let mut two = Roll::default();
        for e in &mut events {
            e.cluster = e.cell;
        }
        two.fit_year(&grid, &fields, &prior, &events);
        assert!(two.bootstrap.iter().any(|v| *v != two.years[0]));
    }
}
