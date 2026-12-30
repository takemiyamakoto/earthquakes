//! Two independent normalized residual fits per representation.
//! One predicts regional or radial mass, one predicts conditional location.
//! An extra representation comes from a separately learned cutoff comparison.
//! Each validation forecast uses earlier slopes trained on the other
//! geographic half. Shared prior probabilities remain issued forecasts.
use crate::{
    clusters::{Groups, Metrics},
    hierarchy::{Choice, X},
    ISSUE, SECOND, VALIDATE,
};
use curved_patches::{regress, rng::Rng};
use serde::{Deserialize, Serialize};

#[path = "stability.rs"]
pub mod stability;

type B = [f64; 16];
const DRAWS: usize = 1024;
const RIDGE: f64 = 0.5;
const LIMIT: f64 = 0.7;
const STEPS: [f64; 5] = [0., 0.25, 0.5, 0.75, 1.];
const AREAS: [usize; 5] = [2, 4, 5, 6, 10];

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Head {
    pub weights: Vec<B>,
    pub factor: Vec<f64>,
    pub gradient: Vec<f64>,
    pub information: Vec<f64>,
    pub heterogeneity: Vec<f64>,
    pub blend: Vec<f64>,
    pub selected: usize,
}
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Trial {
    pub log_gain: f64,
    pub weighted_gain: f64,
    pub hit_change: [f64; 5],
    pub coverage: f64,
    pub eligible: bool,
    pub stable_coverage: f64,
    pub month: f64,
    pub block: f64,
    pub peak_month: f64,
    pub peak_block: f64,
    pub changed: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub windows: Vec<(f64, [Metrics; 5])>,
    pub positive_windows: usize,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Factors {
    pub parent: Vec<f64>,
    pub local: Vec<f64>,
    pub index: usize,
}
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    // Slopes are fitted independently for each expert. Seven-expert variants
    // reuse these slopes with the last factor fixed to zero, refitting the blend.
    pub original: Factors,
    pub clustered: Factors,
    pub joint: Factors,
    pub bearing: Factors,
    pub distance: Factors,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub earlier_trials: Vec<Trial>,
    pub parent: Head,
    pub local: Head,
    // Row-major, parent step then local step.
    pub trials: Vec<Trial>,
}
fn logit(row: &X, beta: &B) -> f64 {
    row.iter()
        .zip(beta)
        .map(|(&a, b)| f64::from(a) * b)
        .sum::<f64>()
        .clamp(-LIMIT, LIMIT)
}

// Every active group occurs in a single cap. Every static group belongs
// to one geographic sector. Omit no cells, even when an outcome is absent.
fn aggregate(c: &Choice, values: &[f64]) -> Vec<f64> {
    let mut total = vec![0.; c.groups];
    for (&g, &x) in c.group.iter().zip(values) {
        total[g] += x;
    }
    total
}
fn parents(c: &Choice, train: bool) -> Choice {
    let mut group = vec![0; c.groups];
    let mut sectors = vec![0; c.groups];
    for (i, &g) in c.group.iter().enumerate() {
        group[g] = i / c.size;
        sectors[g] = c.sectors[i];
    }
    debug_assert!(c
        .group
        .iter()
        .enumerate()
        .all(|(i, &g)| group[g] == i / c.size && sectors[g] == c.sectors[i]));
    Choice {
        prior: aggregate(c, &c.prior),
        y: if train { aggregate(c, &c.y) } else { vec![] },
        mass: if train { aggregate(c, &c.mass) } else { vec![] },
        group,
        groups: c.prior.len() / c.size,
        sectors,
        size: if c.size == 100 { 5 } else { c.groups },
    }
}
fn pooled(c: &Choice, pc: &Choice, x: &[X]) -> Vec<X> {
    let mut sums = vec![[0.; 16]; c.groups];
    for (i, &g) in c.group.iter().enumerate() {
        let w = c.prior[i] / pc.prior[g];
        for (s, &f) in sums[g].iter_mut().zip(&x[i]) {
            *s += w * f as f64;
        }
    }
    sums.into_iter().map(|row| row.map(|v| v as f32)).collect()
}

// Compute exact multiplicative tilts with no change to the total
// probability of any conditioning set, including small or singleton sets.
fn tilt(prior: &[f64], group: &[usize], z: &[f64], mass: &[f64], step: f64) -> Vec<f64> {
    if step == 0. {
        return vec![1.; prior.len()];
    }
    let mut denom = vec![0.; mass.len()];
    let mut ratio = Vec::with_capacity(prior.len());
    for i in 0..prior.len() {
        let v = (step * z[i]).exp();
        ratio.push(v);
        denom[group[i]] += v * prior[i];
    }
    for (i, &g) in group.iter().enumerate() {
        if mass[g] > 0. {
            ratio[i] *= mass[g] / denom[g];
        }
    }
    ratio
}

pub fn predict(c: &Choice, x: &[Vec<X>], m: &Model) -> Vec<f64> {
    if m.parent
        .factor
        .iter()
        .chain(&m.local.factor)
        .all(|&b| b == 0.)
    {
        return c.prior.clone();
    }
    let p = parents(c, false);
    let mut top = vec![0.; c.groups];
    let mut low = vec![0.; c.prior.len()];
    for (k, expert) in x.iter().enumerate() {
        if m.parent.factor[k] > 0. {
            let xp = pooled(c, &p, expert);
            for (z, t) in top.iter_mut().zip(&xp) {
                *z += m.parent.factor[k] * logit(t, &m.parent.weights[k]);
            }
        }
        if m.local.factor[k] > 0. {
            for (z, t) in low.iter_mut().zip(expert) {
                *z += m.local.factor[k] * logit(t, &m.local.weights[k]);
            }
        }
    }
    let a = tilt(&p.prior, &p.group, &top, &aggregate(&p, &p.prior), 1.);
    let b = tilt(&c.prior, &c.group, &low, &p.prior, 1.);
    c.prior
        .iter()
        .enumerate()
        .map(|(i, v)| v * a[c.group[i]] * b[i])
        .collect()
}

struct Split {
    order: Vec<usize>,
    prob: Vec<f64>,
    totals: Vec<f64>,
    draws: Vec<usize>,
}
impl Split {
    fn new(c: &Choice, half: usize, issue: i64) -> Self {
        let order: Vec<_> = c
            .sectors
            .iter()
            .enumerate()
            .filter_map(|(i, &k)| (k % 2 == half).then_some(i))
            .collect();
        let mut totals = vec![0.; c.groups];
        let mut mass = vec![0.; c.groups];
        for &i in &order {
            totals[c.group[i]] += c.mass[i];
            mass[c.group[i]] += c.prior[i];
        }
        let prob = order
            .iter()
            .map(|&i| {
                let m = mass[c.group[i]];
                if m > 0. {
                    c.prior[i] / m
                } else {
                    0.
                }
            })
            .collect::<Vec<_>>();
        // Sample only the Fisher matrix, with one shared stratified draw
        // per interval for all expert groups and all depth assignments.
        let mut draws = Vec::with_capacity(DRAWS);
        let total = totals.iter().sum::<f64>();
        if total > 0. {
            let mut rng = Rng::new(1048331 + 2 * issue as u64 + half as u64);
            let mut t = rng.unit();
            let mut edge = 0.;
            for (i, p) in prob.iter().enumerate() {
                edge += p * totals[c.group[order[i]]] * (DRAWS as f64 / total);
                while t < edge && draws.len() < DRAWS {
                    draws.push(i);
                    t = draws.len() as f64 + rng.unit();
                }
            }
            assert_eq!(draws.len(), DRAWS);
        }
        Self {
            order,
            prob,
            totals,
            draws,
        }
    }

    fn fit(&self, c: &Choice, x: &[X]) -> B {
        if self.draws.is_empty() {
            return [0.; 16];
        }
        let mut grad = [0.; 16];
        let mut means = vec![[0.; 16]; self.totals.len()];
        let total = self.totals.iter().sum::<f64>();

        for (j, &i) in self.order.iter().enumerate() {
            let g = c.group[i];
            if self.totals[g] == 0. {
                continue;
            }
            let p = self.prob[j];
            let delta = c.mass[i] - p * self.totals[g];
            for k in 0..16 {
                let v = f64::from(x[i][k]);
                grad[k] += delta * v;
                means[g][k] += p * v;
            }
        }
        let mut sample = Vec::<B>::with_capacity(DRAWS);
        let mut squares = [0.; 16];
        for &i in &self.draws {
            let r = &x[self.order[i]];
            let d = std::array::from_fn(|k| {
                let v = f64::from(r[k]) - means[c.group[self.order[i]]][k];
                squares[k] += v * v;
                v
            });
            sample.push(d);
        }
        let n = DRAWS as f64;
        let scales = squares.map(|v| (v / n).sqrt().max(0.025));
        for row in &mut sample {
            for j in 0..16 {
                row[j] = (row[j] / scales[j]).clamp(-8., 8.);
            }
        }
        // Represent the sampled Fisher matrix by a square root, keeping
        // its normal equations but avoiding a 2048-row affine search for
        // every fold. Put half the ridge inside the square root for
        // numerical stability. Makoto alone fits the slopes.
        let mut fisher = [[0.; 16]; 16];
        for row in &sample {
            for j in 0..16 {
                for k in j..16 {
                    fisher[j][k] += row[j] * row[k];
                }
            }
        }
        sample.clear();
        const SCALE: f64 = 6.;
        let d = (RIDGE * 0.5).sqrt();
        for j in 0..16 {
            for k in j..16 {
                let mut v = fisher[j][k] / n;
                for a in 0..j {
                    v -= fisher[a][j] * fisher[a][k];
                }
                fisher[j][k] = if j == k {
                    (v + d * d).sqrt()
                } else {
                    v / fisher[j][j]
                };
            }
            let r = fisher[j].map(|v| v * SCALE);
            sample.push(r);
            sample.push(r.map(|v| -v));
        }
        // Paired +/- pseudo-observations encode the likelihood gradient
        // and remaining ridge. X'X=2*SCALE²*(F+ridge I), X'y=2*SCALE*unit*g
        // before Makoto's integer quantization. Sign pairs cancel bias.
        let mut y = vec![0.; sample.len()];
        let max = grad
            .iter()
            .zip(scales)
            .map(|(g, s)| g.abs() / (total * s))
            .fold(0., f64::max);
        let unit = (1800. * d / max.max(1e-12)).min(16384.);
        for j in 0..16 {
            let mut r = [0.; 16];
            r[j] = d * SCALE;
            let z = unit * grad[j] / (total * scales[j] * d);
            sample.push(r);
            sample.push(r.map(|v| -v));
            y.push(z);
            y.push(-z);
        }
        let count = sample.len();
        let (b, _) = regress::fit(&sample, &y, &vec![1.; count], [0.; 16], count)
            .expect("normalized Makoto expert");
        std::array::from_fn(|k| SCALE * b[k] / (unit * scales[k]))
    }
}

#[derive(Default)]
struct Statistic {
    g: f64,
    info: f64,
}
#[derive(Default)]
struct Calibration {
    time: [Statistic; 4],
    region: [Statistic; 6],
}
fn heterogeneity(a: &[Statistic]) -> f64 {
    let info = a.iter().map(|v| v.info).sum::<f64>();
    if info <= 1e-12 {
        return 0.;
    }
    let rate = a.iter().map(|v| v.g).sum::<f64>() / info;
    let mut df = 0.;
    let mut q = 0.;
    for s in a {
        if s.info > 1e-12 {
            // Under a common effect, expected gain scales with information.
            // Discount very weak strata, including their expected noise.
            q += (s.g - rate * s.info).powi(2) / (s.info + 0.1);
            df += (1. - s.info / info) * s.info / (s.info + 0.1);
        }
    }
    ((q - df) / df.max(1.)).max(0.)
}

#[derive(Default)]
struct PathFit {
    folds: usize,
    sums: [Vec<B>; 2],
    calibration: Vec<Calibration>,
    fisher: Vec<Vec<f64>>,
}
impl PathFit {
    // Assemble all held sectors first. The static normalizer and ranking
    // therefore cover the whole world. Each cap uses one opposite-half fit.
    fn observe(&mut self, c: &Choice, x: &[Vec<X>], period: usize) -> Vec<Vec<f32>> {
        assert!(period < 4);
        let groups = aggregate(c, &c.prior);
        let labels = aggregate(c, &c.y);
        let mut prob = Vec::with_capacity(c.prior.len());
        for (i, &g) in c.group.iter().enumerate() {
            prob.push(if groups[g] > 0. {
                c.prior[i] / groups[g]
            } else {
                0.
            });
        }
        let mut directions: Vec<Vec<f32>> = Vec::new();
        for (k, expert) in x.iter().enumerate() {
            let slopes: [B; 2] =
                std::array::from_fn(|h| self.sums[1 - h][k].map(|v| v / self.folds as f64));
            let mut means = vec![0.; c.groups];
            let mut z = Vec::with_capacity(c.prior.len());
            for (i, row) in expert.iter().enumerate() {
                let v = logit(row, &slopes[c.sectors[i] % 2]);
                means[c.group[i]] += prob[i] * v;
                z.push(v as f32);
            }
            let mut cross = vec![0.; k];
            let cc = &mut self.calibration[k];
            for (i, &g) in c.group.iter().enumerate() {
                let v = f64::from(z[i]) - means[g];
                z[i] = v as f32;
                let w = prob[i] * labels[g];
                let delta = (c.y[i] - w) * v;
                for stat in [&mut cc.time[period], &mut cc.region[c.sectors[i]]] {
                    stat.g += delta;
                    stat.info += w * v * v;
                }
                for (s, other) in cross.iter_mut().zip(&directions) {
                    *s += w * v * f64::from(other[i]);
                }
            }
            for (l, &v) in cross.iter().enumerate() {
                self.fisher[k][l] += v;
                self.fisher[l][k] += v;
            }
            directions.push(z);
        }
        directions
    }
    fn advance(&mut self, issue: i64, c: &Choice, x: &[Vec<X>], first: i64) -> Vec<Vec<f32>> {
        assert_eq!(issue, SECOND + 2 * self.folds as i64);
        assert!(issue < ISSUE);
        assert!(!x.is_empty() && x.iter().all(|e| e.len() == c.prior.len()));
        assert_eq!(c.prior.len(), c.sectors.len());
        if self.folds == 0 {
            self.sums = std::array::from_fn(|_| vec![[0.; 16]; x.len()]);
            self.fisher = vec![vec![0.; x.len()]; x.len()];
            self.calibration = (0..x.len()).map(|_| Calibration::default()).collect();
        }
        assert_eq!(self.calibration.len(), x.len());
        let split = [0, 1].map(|h| Split::new(c, h, issue));

        let dirs = if issue >= first {
            self.observe(c, x, ((issue - first) / 2) as usize)
        } else {
            Vec::new()
        };
        for (h, s) in split.iter().enumerate() {
            for (k, expert) in x.iter().enumerate() {
                let b = s.fit(c, expert);
                for (sum, w) in self.sums[h][k].iter_mut().zip(b) {
                    *sum += w;
                }
            }
        }
        self.folds += 1;
        dirs
    }

    fn head(&self, n: usize) -> Head {
        let mut m = Head {
            weights: self.sums[0]
                .iter()
                .zip(&self.sums[1])
                .map(|(a, b)| std::array::from_fn(|k| (a[k] + b[k]) / (2 * self.folds) as f64))
                .collect(),
            ..Default::default()
        };
        for c in &self.calibration {
            m.gradient.push(c.time.iter().map(|v| v.g).sum());
            m.information.push(c.time.iter().map(|v| v.info).sum());
            m.heterogeneity
                .push(heterogeneity(&c.time).max(heterogeneity(&c.region)));
        }
        m.blend = vec![0.; n];
        // Coordinate updates for the joint nonnegative quadratic score.
        // Retain cross terms so similar experts do not double count
        // the same improvement. Instability raises the ridge penalty.
        for _ in 0..32 {
            for j in 0..n {
                let cross: f64 = self.fisher[j]
                    .iter()
                    .zip(&m.blend)
                    .map(|(a, b)| a * b)
                    .sum();
                let h = m.information[j] + 2. * (1. + m.heterogeneity[j]);
                m.blend[j] = ((m.gradient[j] - cross) / h).clamp(0., 1.);
            }
        }
        let weight = m.blend.iter().sum::<f64>().max(1.);
        for b in &mut m.blend {
            *b /= weight;
        }

        m
    }
}

struct Held {
    groups: Groups,
    group: Vec<usize>,
    parent: Vec<usize>,
    mass: Vec<f64>,
    labels: Vec<f64>,
    prior: Vec<f64>,
    weight: Vec<f64>,
    size: usize,
    top: Vec<Vec<f32>>,
    low: Vec<Vec<f32>>,
}
#[derive(Default)]
pub struct Roll {
    parent: PathFit,
    local: PathFit,
    held: Vec<Held>,
}
impl Roll {
    pub fn advance(&mut self, issue: i64, c: &Choice, x: &[Vec<X>], groups: &Groups) {
        self.advance_from(issue, c, x, groups, VALIDATE);
    }
    fn advance_from(&mut self, issue: i64, c: &Choice, x: &[Vec<X>], groups: &Groups, first: i64) {
        assert!(issue < ISSUE);
        assert_eq!(c.prior.len() % c.size, 0);
        if c.size == 100 {
            assert!(c
                .sectors
                .chunks_exact(c.size)
                .all(|t| t.iter().all(|&v| v == t[0])));
        } else {
            assert_eq!(c.size, c.prior.len());
        }
        let p = parents(c, true);
        let xp = x.iter().map(|v| pooled(c, &p, v)).collect::<Vec<_>>();
        let top = self.parent.advance(issue, &p, &xp, first);
        let low = self.local.advance(issue, c, x, first);
        if issue >= first {
            self.held.push(Held {
                groups: groups.clone(),
                group: c.group.clone(),
                parent: p.group,
                mass: p.prior,
                labels: c.y.clone(),
                prior: c.prior.clone(),
                weight: c.mass.clone(),
                size: c.size,
                top,
                low,
            });
        }
    }

    fn evaluate(&self, n: usize, detail: bool) -> Model {
        let mut m = Model {
            parent: self.parent.head(n),
            local: self.local.head(n),
            trials: vec![Trial::default(); 25],
            ..Default::default()
        };
        for h in &self.held {
            h.evaluate(&mut m, detail);
        }
        m
    }
    pub fn finish(&self, detail: bool) -> Model {
        assert_eq!(self.local.folds as i64 * 2 + SECOND, ISSUE);
        self.calibrated(detail)
    }
    fn calibrated(&self, detail: bool) -> Model {
        assert_eq!(self.held.len(), 4);
        let size = self.local.calibration.len();
        let active = self.held[0].size == 100;
        let mut early = self.evaluate(size.min(7), detail);
        let mut m = self.evaluate(size, detail);
        m.original = early.select(active, Rule::Original);
        m.clustered = early.select(active, Rule::Joint);
        if detail {
            m.earlier_trials = early.trials;
        }
        m.bearing = m.select(active, Rule::Local);
        m.distance = m.select(active, Rule::Parent);
        m.joint = m.select(active, Rule::Joint);
        let chosen = if active {
            m.select(active, Rule::Local)
        } else {
            m.joint.clone()
        };
        m.parent.selected = chosen.index / 5;
        m.local.selected = chosen.index % 5;
        m.parent.factor = chosen.parent;
        m.local.factor = chosen.local;
        m
    }
}
impl Model {
    fn select(&mut self, active: bool, rule: Rule) -> Factors {
        let index = choose(&mut self.trials, active, rule);
        let factors = |h: &Head, j: usize| {
            let mut out: Vec<_> = h.blend.iter().map(|v| v * STEPS[j]).collect();
            out.resize(h.weights.len(), 0.);
            out
        };
        Factors {
            parent: factors(&self.parent, index / 5),
            local: factors(&self.local, index % 5),
            index,
        }
    }
    pub fn variant(&self, f: &Factors) -> Model {
        let mut m = Model::default();
        m.parent.weights.clone_from(&self.parent.weights);
        m.local.weights.clone_from(&self.local.weights);
        m.parent.factor.clone_from(&f.parent);
        m.local.factor.clone_from(&f.local);
        m
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Rule {
    Original,
    Joint,
    Local,
    Parent,
}

// Compare every step with zero. Removing any one earlier cell-month or
// connected group must leave nonnegative weighted hits at the 5% cutoff.
// Keep the original raw-hit choice for the controlled first comparison.
fn choose(t: &mut [Trial], active: bool, rule: Rule) -> usize {
    let mut best = 0;
    let valid = |a: &Trial, minimum| {
        a.log_gain > 1e-10 && a.weighted_gain >= 0. && a.positive_windows >= minimum
    };
    let utility = |a: &Trial| {
        if rule == Rule::Original {
            a.coverage
        } else {
            a.stable_coverage
        }
    };
    t[0].eligible = true;
    for i in 1..t.len() {
        let parent = i / 5 * 5;
        let local = i % 5;
        let v = &t[i];
        let hits = if rule == Rule::Original {
            v.hit_change[2] >= 0.
        } else {
            v.month + 1e-10 >= v.peak_month && v.block + 1e-10 >= v.peak_block
        };
        t[i].eligible = (rule != Rule::Local || parent == 0)
            && (rule != Rule::Parent || local == 0)
            && (parent == 0 || valid(&t[parent], if active { 2 } else { 3 }))
            && (local == 0 || valid(&t[local], 2))
            && valid(&t[i], 2)
            && hits
            && utility(&t[i]) >= 0.;
        if t[i].eligible
            && (utility(&t[i]) > utility(&t[best])
                || (utility(&t[i]) == utility(&t[best]) && t[i].log_gain > t[best].log_gain))
        {
            best = i;
        }
    }
    best
}

// Write the smallest selected budget index at each occupied candidate.
// Unselected and empty candidates keep the sentinel five.
fn selections(p: &[f64], y: &[f64], out: &mut [u8]) {
    out.fill(5);
    if p.len() == 100 {
        if let Some(i) = y.iter().position(|v| *v > 0.) {
            let rank = 1 + p
                .iter()
                .enumerate()
                .filter(|&(j, &q)| q > p[i] || (q == p[i] && j < i))
                .count();
            out[i] = AREAS.partition_point(|&k| k < rank) as u8;
        }
        return;
    }
    let mut order: Vec<_> = (0..p.len()).collect();
    for j in (0..AREAS.len()).rev() {
        let k = (p.len() * AREAS[j]).div_ceil(100);
        if k < order.len() {
            order.select_nth_unstable_by(k - 1, |&a, &b| p[b].total_cmp(&p[a]).then(a.cmp(&b)));
            order.truncate(k);
        }
        for &i in &order {
            out[i] = j as u8;
        }
    }
}
fn blend(directions: &[Vec<f32>], head: &Head) -> Vec<f64> {
    let mut z = vec![0.; directions[0].len()];
    for (v, &w) in directions.iter().zip(&head.blend) {
        if w > 0. {
            for (a, &b) in z.iter_mut().zip(v) {
                *a += w * f64::from(b);
            }
        }
    }
    z
}

impl Held {
    // Log gains add under the chain rule. Coverage does not, so rank
    // the assembled distribution at every pair of multipliers.
    fn evaluate(&self, m: &mut Model, detail: bool) {
        let top = blend(&self.top, &m.parent);
        let low = blend(&self.low, &m.local);
        let mut totals = vec![0.; self.labels.len() / self.size];
        for (i, &g) in self.parent.iter().enumerate() {
            totals[g] += self.mass[i];
        }
        let a = STEPS.map(|s| tilt(&self.mass, &self.parent, &top, &totals, s));
        let b = STEPS.map(|s| tilt(&self.prior, &self.group, &low, &self.mass, s));
        let mut log = [[0.; 2]; 5];
        let mut weighted = [[0.; 2]; 5];
        for i in 0..self.labels.len() {
            if self.labels[i] == 0. && self.weight[i] == 0. {
                continue;
            }
            for j in 1..5 {
                for (k, v) in [a[j][self.group[i]], b[j][i]].into_iter().enumerate() {
                    let change = v.ln();
                    log[j][k] += self.labels[i] * change;
                    weighted[j][k] += self.weight[i] * change;
                }
            }
        }
        let mut q = vec![0.; self.size];
        let scale = (0.1 * self.labels.iter().sum::<f64>().sqrt()).max(1.);
        let mut baseline = vec![5; self.labels.len()];
        let mut membership = baseline.clone();
        let mut delta = vec![0_i8; self.labels.len()];
        let (months, blocks) = self.groups.counts();
        let scales = [months, blocks].map(|n| (0.1 * (n as f64).sqrt()).max(1.));
        let occupied: Vec<_> = self
            .labels
            .iter()
            .enumerate()
            .filter_map(|(i, y)| (*y > 0.).then_some(i))
            .collect();
        for (j, trial) in m.trials.iter_mut().enumerate() {
            let h = j / 5;
            let l = j % 5;
            let gain = log[h][0] + log[l][1];
            trial.log_gain += gain;
            trial.weighted_gain += weighted[h][0] + weighted[l][1];
            trial.positive_windows += usize::from(gain > 1e-10);

            for (i, y) in self.labels.chunks_exact(self.size).enumerate() {
                for (k, v) in q.iter_mut().enumerate() {
                    let r = i * self.size + k;
                    let prob = self.prior[r] * a[h][self.group[r]] * b[l][r];
                    // Match serialized map precision and cap score precision.
                    *v = if self.size == 100 {
                        prob
                    } else {
                        prob as f32 as f64
                    };
                }

                selections(&q, y, &mut membership[i * self.size..(i + 1) * self.size]);
            }
            if j == 0 {
                baseline.clone_from(&membership);
            }
            let mut metrics = [Metrics::default(); 5];
            for (k, m) in metrics.iter_mut().enumerate() {
                for &i in &occupied {
                    delta[i] =
                        i8::from(membership[i] <= k as u8) - i8::from(baseline[i] <= k as u8);
                }
                *m = self.groups.metrics(&delta);
                let change = m.raw as f64;
                trial.hit_change[k] += change;
                trial.coverage += (change / scale).tanh() / 5.;
                trial.stable_coverage +=
                    ((m.month / scales[0]).tanh() + (m.block / scales[1]).tanh()) / 10.;
            }
            let primary = metrics[2];
            trial.month += primary.month;
            trial.block += primary.block;
            trial.peak_month = trial.peak_month.max(primary.month - primary.worst_month);
            trial.peak_block = trial.peak_block.max(primary.block - primary.worst_block);
            trial.changed += primary.changed;
            if detail {
                trial.windows.push((gain, metrics));
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> (Choice, Vec<Vec<X>>) {
        let c = Choice {
            size: 4,
            groups: 2,
            group: vec![0, 0, 1, 1],
            sectors: vec![0, 0, 1, 1],
            prior: vec![0.25; 4],
            y: vec![3., 1., 4., 0.],
            mass: vec![3., 1., 4., 0.],
        };
        let mut x = vec![[0.; 16]; 4];
        x[0][0] = 1.;
        x[1][0] = -1.;
        x[2][0] = 1.;
        x[3][0] = -1.;
        (c, vec![x])
    }

    #[test]
    fn normalized_fisher_step_matches_binary_solution_and_excludes_other_regions() {
        let (mut c, x) = example();
        let fit = |c: &Choice| Split::new(c, 0, SECOND).fit(c, &x[0]);
        let w = fit(&c);
        // score derivative = 1/2 per event, information = 1.
        assert!((w[0] - 0.5 / (1. + RIDGE)).abs() < 1e-4);
        c.mass[3] = 500.;
        c.y[3] = 500.;
        assert_eq!(fit(&c), w);
    }

    #[test]
    fn validation_direction_comes_from_earlier_opposite_half_only() {
        let (c, x) = example();
        let mut roll = Roll::default();
        for issue in (SECOND..VALIDATE).step_by(2) {
            roll.advance(issue, &c, &x, &Groups::default());
        }

        let beta: [f64; 2] =
            std::array::from_fn(|h| roll.local.sums[h][0][0] / roll.local.folds as f64);
        assert!(beta[1] > beta[0]);
        roll.advance(VALIDATE, &c, &x, &Groups::default());
        assert_eq!(roll.held.len(), 1);
        assert_eq!(roll.held[0].low[0].len(), 4);
        assert!((roll.held[0].low[0][0] as f64 - beta[1].min(LIMIT)).abs() < 1e-6);
        assert!((roll.held[0].low[0][2] as f64 - beta[0]).abs() < 1e-6);
        for i in ((VALIDATE + 2)..ISSUE).step_by(2) {
            roll.advance(i, &c, &x, &Groups::default());
        }
        let m = roll.finish(true);
        assert!(m.local.factor[0] > 0.);
        assert_eq!(m.parent.selected, 0);
        assert!(m.trials[m.local.selected].log_gain > 0.);
    }

    #[test]
    fn full_map_ranking_uses_one_budget_and_exact_normalization() {
        // Cell 2 can win the sole global spot from the other geographic
        // half. Separate geographic quotas would necessarily hide this.
        let h = Held {
            groups: Groups::default(),
            group: vec![0, 0, 1, 1],
            parent: vec![0, 0],
            mass: vec![0.6, 0.4],
            prior: vec![0.4, 0.2, 0.3, 0.1],
            labels: vec![0., 0., 2., 0.],
            weight: vec![0., 0., 1., 0.],
            size: 4,
            top: vec![vec![-0.5, 0.5]],
            low: vec![vec![0.; 4]],
        };
        let head = Head {
            blend: vec![1.],
            ..Default::default()
        };
        let mut m = Model {
            parent: head.clone(),
            local: head,
            trials: vec![Trial::default(); 25],
            ..Model::default()
        };
        h.evaluate(&mut m, true);
        let v = &m.trials[20];
        let mut sel = [5; 4];
        selections(
            &[
                0.4 / std::f64::consts::E,
                0.2 / std::f64::consts::E,
                0.3,
                0.1,
            ],
            &h.labels,
            &mut sel,
        );
        assert_eq!(sel, [5, 5, 0, 5]);
        let expected = (1. / (0.4 + 0.6 * (-1_f64).exp())).ln();
        assert!((v.log_gain - 2. * expected).abs() < 1e-12);
        assert!((v.weighted_gain - expected).abs() < 1e-12);
    }

    #[test]
    fn zero_remains_available_when_coverage_or_weighted_score_declines() {
        let mut trials = vec![Trial::default(); 25];
        trials[5] = Trial {
            log_gain: 10.,
            weighted_gain: 0.1,
            positive_windows: 2,
            coverage: 1.,
            ..Trial::default()
        };
        assert_eq!(choose(&mut trials, false, Rule::Original), 0);
        assert_eq!(choose(&mut trials, true, Rule::Original), 5);
        trials[5].positive_windows = 4;
        trials[5].hit_change[2] = -1.;
        assert_eq!(choose(&mut trials, false, Rule::Original), 0);
        trials[5].hit_change[2] = 1.;
        trials[5].weighted_gain = -0.1;
        assert_eq!(choose(&mut trials, true, Rule::Original), 0);
        trials[5].weighted_gain = 0.1;
        trials[5].coverage = -0.1;
        assert_eq!(choose(&mut trials, true, Rule::Original), 0);
    }

    #[test]
    fn protect_against_one_group_and_keep_bearings_conditional() {
        let mut t = vec![Trial::default(); 25];
        t[1] = Trial {
            log_gain: 1.,
            weighted_gain: 0.1,
            positive_windows: 3,
            stable_coverage: 2.,
            month: 1.,
            block: 0.7,
            peak_month: 1.,
            peak_block: 1.,
            ..Default::default()
        };
        assert_eq!(choose(&mut t, true, Rule::Joint), 0);
        t[1].block = 1.;
        t[5] = t[1].clone();
        t[5].stable_coverage = 3.;
        assert_eq!(choose(&mut t, true, Rule::Joint), 5);
        assert_eq!(choose(&mut t, true, Rule::Local), 1);
        assert_eq!(choose(&mut t, true, Rule::Parent), 5);
    }

    fn model(parent: f64, local: f64) -> Model {
        let head = |s| Head {
            weights: vec![[0.5; 16]],
            factor: vec![s],
            ..Head::default()
        };
        Model {
            parent: head(parent),
            local: head(local),
            ..Model::default()
        }
    }

    #[test]
    fn local_head_preserves_parent_mass_and_parent_head_preserves_local_odds() {
        let (mut c, mut x) = example();
        c.groups = 3; // One group has no grid cell
        c.prior = vec![0.1, 0.5, 0.2, 0.2];
        x[0][0][0] = 3.;
        let local = predict(&c, &x, &model(0., 1.));
        let parent = predict(&c, &x, &model(1., 0.));
        let joint = predict(&c, &x, &model(1., 1.));
        assert_eq!(predict(&c, &x, &model(0., 0.)), c.prior);
        assert!((local[0] + local[1] - 0.6).abs() < 1e-14);
        assert!(local[0] / local[1] > 0.2);
        assert!((parent[0] / parent[1] - 0.2).abs() < 1e-14);
        assert!((parent[0] + parent[1] - 0.6).abs() > 1e-4);
        for i in 0..4 {
            assert!((joint[i] * c.prior[i] - parent[i] * local[i]).abs() < 1e-14);
        }
    }
    #[test]
    fn correction_does_not_use_test_labels_or_other_caps() {
        let mut c = Choice {
            size: 100,
            groups: 10,
            group: (0..200).map(|i| i / 20).collect(),
            sectors: (0..200).map(|i| i / 100).collect(),
            y: vec![0.; 200],
            mass: vec![0.; 200],
            prior: vec![0.01; 200],
        };
        let m = model(0.5, 0.5);
        let mut x = vec![vec![[0.; 16]; 200]];
        x[0][0][0] = 1.;
        let q = predict(&c, &x, &m);
        assert!(q[0] > q[1]);
        assert!(q
            .chunks(100)
            .all(|g| (g.iter().sum::<f64>() - 1.).abs() < 1e-12));
        c.y[5] = 1.;
        c.mass[5] = 1.;
        x[0][105][0] = 2.;
        assert_eq!(q[..100], predict(&c, &x, &m)[..100]);
        let mut selected = [5; 100];
        selections(&[0.01; 100], &c.y[..100], &mut selected);
        assert_eq!(selected[5], 3);
    }

    #[test]
    fn concentration_in_proportion_to_information_has_no_excess_penalty() {
        let mut s = [
            Statistic { g: 2., info: 2. },
            Statistic { g: 50., info: 50. },
        ];
        assert_eq!(heterogeneity(&s), 0.);
        s[0].g = -10.;
        assert!(heterogeneity(&s) > 1.);
    }

    #[test]
    #[should_panic]
    fn refuses_test_window() {
        let (c, x) = example();
        let mut r = Roll::default();
        r.advance(ISSUE, &c, &x, &Groups::default());
    }
}
