//! Additional permutations are used only for earlier-year training. No
//! assignment from the two 999-member evaluation sets supplies a reference.
//! Only predict on calibration years, using the state BEFORE that update.
use super::*;
use crate::inputs::{ring, RINGS};

pub const SEED: u64 = 420001;
pub const SIZE: usize = 16;
const MAP: usize = 0;
const RADIAL: usize = 1;
const ANGLE: usize = 2;

pub struct Reference {
    map: Vec<f64>,
    d: Vec<f64>,
    b: Vec<f64>,
}
impl Reference {
    fn predict(fit: &Fit, plan: &maps::Prepared, f: &[Field], y: &Annual) -> Self {
        let (d, b) = fit.vectors(f, &y.starts, &y.active);
        let map = fit.map.forecasts(plan, f, &y.map, &[1.]).pop().unwrap();
        Self { map, d, b }
    }
    fn append(&mut self, other: Self) {
        let add = |x: &mut [f64], v: Vec<f64>| {
            assert_eq!(x.len(), v.len());
            for (to, a) in x.iter_mut().zip(v) {
                *to += a;
            }
        };
        add(&mut self.map, other.map);
        add(&mut self.d, other.d);
        add(&mut self.b, other.b);
    }
    fn mean(mut self) -> Self {
        for x in self.map.iter_mut().chain(&mut self.d).chain(&mut self.b) {
            *x /= SIZE as f64;
        }
        self
    }
    pub fn digest(&self) -> String {
        sha(&self
            .map
            .iter()
            .chain(&self.d)
            .chain(&self.b)
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>())
    }
}
pub struct Bank {
    pub years: Vec<Option<[Reference; 2]>>,
    sectors: Vec<usize>,
}
impl Bank {
    pub fn new(grid: &Grid, years: &[Annual], prep: &[Prep]) -> Self {
        assert!((SEED + SIZE as u64) <= FIRST_SEED);
        let mut fits = vec![Fit::default(); 2 * SIZE];
        let mut refs = vec![];
        for (y, p) in years.iter().zip(prep) {
            let role = Role::at(y.year);
            if matches!(role, Role::Select) {
                refs.push(None);
                continue;
            }
            let work = (0..2 * SIZE).collect::<Vec<_>>();
            let mut trials = parallel::map(&work, |&i| {
                let mut fit = fits[i].clone();
                let seed = SEED + (i % SIZE) as u64;
                let f = p.geom.evaluate(if i < SIZE {
                    Mode::Shuffle(seed)
                } else {
                    Mode::Tight(seed)
                });
                let predicted =
                    matches!(role, Role::Gate).then(|| Reference::predict(&fit, &p.plan, &f, y));
                fit.advance(&p.plan, &f, y);
                (fit, predicted)
            });
            // A fixed accumulation order makes the references independent of thread count.
            refs.push(matches!(role, Role::Gate).then(|| {
                std::array::from_fn(|h| {
                    trials[h * SIZE..(h + 1) * SIZE]
                        .iter_mut()
                        .map(|(_, r)| r.take().unwrap())
                        .reduce(|mut a, b| {
                            a.append(b);
                            a
                        })
                        .unwrap()
                        .mean()
                })
            }));
            fits = trials.into_iter().map(|(fit, _)| fit).collect();
        }
        let sectors = grid
            .latlon
            .iter()
            .map(|ll| ((ll[1] + 180.).rem_euclid(360.) / 60.) as usize)
            .collect();
        Self {
            years: refs,
            sectors,
        }
    }
}

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Calibration {
    // Ordered map, distance, bearing. Columns are original and tight controls.
    pub estimates: [[Estimate; 2]; 3],
    pub weight: [f64; 3],
}
#[derive(Default, Clone, Copy, Serialize, Deserialize)]
pub struct Estimate {
    information: f64,
    score: f64,
    sector: [f64; 6],
    positive_years: usize,
    years: usize,
    slope: f64,
}
#[derive(Default, Clone, Copy)]
struct Batch {
    information: f64,
    sector: [f64; 6],
}
impl Estimate {
    fn update(&mut self, b: Batch) -> f64 {
        if b.information < 1e-14 {
            return self.weight();
        }
        let delta = b.sector.iter().sum::<f64>();
        for (v, x) in self.sector.iter_mut().zip(b.sector) {
            *v += x;
        }
        self.score += delta;
        self.information += b.information;
        self.years += 1;
        self.positive_years += usize::from(delta > 0.);
        // One Fisher step for exponential tilting of the null forecast
        // by the centered log likelihood ratio, with 25% ridge shrinkage.
        self.slope = stable::ridge(
            [[self.information]],
            [self.score],
            [0.25 * self.information + 1e-6],
        )[0];
        self.weight()
    }
    fn weight(&self) -> f64 {
        if self.years == 0 {
            return 0.;
        }
        let time = self.positive_years as f64 / self.years as f64;
        let geography = self.sector.iter().filter(|&&x| x > 0.).count() as f64 / 6.;
        self.slope.clamp(0., 1.) * (time * geography).sqrt()
    }
}
// Return the centered gradient and expected squared gradient of a
// normalized tilt. p and reference may be masses within one ring.
fn observation(p: &[f64], reference: &[f64], target: usize) -> (f64, f64) {
    let (mut sum, mut a, mut b, mut observed) = (0., 0., 0., 0.);
    for (i, (&v, &u)) in p.iter().zip(reference).enumerate() {
        let x = (v / u).ln();
        sum += u;
        a += u * x;
        b += u * x * x;
        if i == target {
            observed = x;
        }
    }
    (observed - a / sum, (b / sum - (a / sum).powi(2)).max(0.))
}
fn compare(candidate: &Reference, null: &Reference, y: &Annual, sectors: &[usize]) -> [Batch; 3] {
    let mut stats = [Batch::default(); 3];
    // Static counts include zero-count cells in the normalizing integral.
    let weights = y.events.iter().map(|e| e.weight).sum::<f64>();
    let mass = null.map.iter().sum::<f64>();
    let mut m = 0.;
    let mut m2 = 0.;
    for (i, (&v, &u)) in candidate.map.iter().zip(&null.map).enumerate() {
        let z = (v / u).ln();
        stats[MAP].sector[sectors[i]] -= weights * u / mass * z;
        m += u / mass * z;
        m2 += u / mass * z * z;
    }
    for e in &y.events {
        stats[MAP].sector[sectors[e.cell]] +=
            e.weight * (candidate.map[e.cell] / null.map[e.cell]).ln();
    }
    stats[MAP].information = weights * (m2 - m * m).max(0.);
    assert_eq!(y.starts.len(), y.start_weights.len());
    for (j, (s, &w)) in y.starts.iter().zip(&y.start_weights).enumerate() {
        let i = 100 * j;
        let r = ring(s.label);
        let range = i + RINGS[r]..i + RINGS[r + 1];
        let dist = observation(&candidate.d[i..i + 100], &null.d[i..i + 100], s.label);
        let dir = observation(
            &candidate.b[range.clone()],
            &null.b[range],
            s.label - RINGS[r],
        );
        for (k, (z, info)) in [(RADIAL, dist), (ANGLE, dir)] {
            stats[k].sector[s.sector] += w * z;
            stats[k].information += w * info;
        }
    }
    stats
}
impl Fit {
    pub(super) fn calibrate(
        &mut self,
        plan: &maps::Prepared,
        f: &[Field],
        y: &Annual,
        bank: &Bank,
        j: usize,
    ) {
        let Some(refs) = &bank.years[j] else {
            return;
        };
        assert!(matches!(Role::at(y.year), Role::Gate));
        let candidate = Reference::predict(self, plan, f, y);
        let batches = refs
            .each_ref()
            .map(|v| compare(&candidate, v, y, &bank.sectors));
        for k in 0..3 {
            let est = &mut self.calibration.estimates[k];
            self.calibration.weight[k] = est[0]
                .update(batches[0][k])
                .min(est[1].update(batches[1][k]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn common_factors_cancel_from_conditional_rings() {
        let p = [0.03, 0.04, 0.01];
        let q = [0.04, 0.02, 0.03];
        let (a, b) = observation(&p, &q, 2);
        let (c, d) = observation(&p.map(|x| x * 11.), &q.map(|x| x * 2.), 2);
        assert!((a - c).abs() < 1e-12 && (b - d).abs() < 1e-12 && a < 0. && b > 0.);
        assert_eq!(observation(&q, &q, 0), (0., 0.));
    }
    #[test]
    fn poor_or_concentrated_gains_shrink() {
        let mut e = Estimate::default();
        assert_eq!(e.update(Batch::default()), 0.);
        let s = e.update(Batch {
            information: 1.,
            sector: [3., 0., 0., 0., 0., 0.],
        });
        assert!((s - 1. / 6_f64.sqrt()).abs() < 1e-9);
        assert_eq!(
            e.update(Batch {
                information: 1.,
                sector: [-1.; 6]
            }),
            0.
        );
    }
}
