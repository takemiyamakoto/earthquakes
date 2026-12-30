//! Overlapping local depth surfaces. Sampling, kernels and permutation
//! strata are fixed before using any assigned depth to fit a surface.
use crate::{data::pinned, geo, grid::Grid, Event};
use curved_patches::{add, cross, dot, linalg::M3, rng::Rng, scale, sub, V3};
use serde::{Deserialize, Serialize};
use std::ops::Range;
#[path = "quadrics.rs"]
mod quadrics;
pub use quadrics::Quad;

const WIDTH: f64 = 75.;
const LIMIT: usize = 48;
const BROAD: f64 = 150.;
const BROAD_LIMIT: usize = 64;
const NOISE2: f64 = 25.; // 5 km floor for comparing fits, not catalog uncertainty
const STRATA: usize = 6 * 2; // 1970s through 2020s, two magnitude classes

#[derive(Clone, Copy)]
pub enum Mode {
    Real,
    Flat,
    Shuffle(u64),
}

/// Depth in km, positive down, at east/north offset r in km is
/// z + slope · r + 0.5 bend |r|². An absent branch has zero weight.
#[derive(Clone, Copy, Default)]
pub struct Sheet {
    pub z: f32,
    pub slope: [f32; 2],
    pub bend: f32,
    pub reliability: f32,
    pub weight: f32,
}

#[derive(Clone, Copy, Default)]
pub struct Field {
    pub mix: [f32; 3],
    pub summary: [f32; 2],
    pub sheets: [Sheet; 2],
    pub fabric: [f32; 2],
    pub broad: Sheet,
    pub stability: f32,
    pub quad: Quad,
}

impl Field {
    // All real, empty-neighbor and exact source fields use a fixed stride.
    pub fn fingerprint(&self, chunk: &mut Vec<u8>) {
        for v in self
            .mix
            .into_iter()
            .chain(self.summary)
            .chain(self.fabric)
            .chain([self.stability])
        {
            chunk.extend(v.to_le_bytes());
        }
        for s in self.sheets.into_iter().chain([self.broad]) {
            for v in [s.z, s.slope[0], s.slope[1], s.bend, s.reliability, s.weight] {
                chunk.extend(v.to_le_bytes());
            }
        }
        for v in self.quad.bytes() {
            chunk.extend(v.to_le_bytes());
        }
    }
}
#[derive(Clone, Copy, Serialize, Deserialize, Default)]
pub struct DepthTrace {
    pub patches: usize,
    pub held: usize,
    pub mae_km: f64,
    pub mean_skill: f64,
}

fn summaries(depths: &[f64]) -> ([f32; 3], [f32; 2]) {
    let n = depths.len() as f64;
    let mut counts = [0.; 3];
    let mean = depths.iter().sum::<f64>() / n;
    let mut variance = 0.;
    for &z in depths {
        counts[usize::from(z >= 70.) + usize::from(z >= 300.)] += 1.;
        variance += (z - mean).powi(2) / n;
    }
    let weight = n / (n + 8.);
    let summary = [((mean + 30.) / 60.).ln(), (variance.sqrt() / 30.).ln_1p()];
    (
        counts.map(|c| (c / n) as f32),
        summary.map(|v| (v * weight) as f32),
    )
}

#[derive(Clone, Copy)]
struct Sample {
    row: usize,
    w: f64,
    x: V3, // east, north and squared radius, in units of one kernel width
}

#[derive(Clone, Copy, Default)]
struct Moments {
    w: f64,
    w2: f64,
    x: V3,
    xx: M3,
    z: f64,
    zz: f64,
    xz: V3,
}
impl Moments {
    fn observe(&mut self, p: &Sample, z: f64) {
        self.w += p.w;
        self.w2 += p.w * p.w;
        let wx = scale(p.x, p.w);
        self.x = add(self.x, wx);
        for (row, v) in self.xx.iter_mut().zip(p.x) {
            *row = add(*row, scale(wx, v));
        }
        self.response(p, z);
    }
    fn response(&mut self, p: &Sample, z: f64) {
        let wz = p.w * z;
        self.z += wz;
        self.zz += wz * z;
        self.xz = add(self.xz, scale(p.x, wz));
    }
    fn without(self, b: Self) -> Self {
        Self {
            w: self.w - b.w,
            w2: self.w2 - b.w2,
            x: sub(self.x, b.x),
            xx: std::array::from_fn(|i| sub(self.xx[i], b.xx[i])),
            z: self.z - b.z,
            zz: self.zz - b.zz,
            xz: sub(self.xz, b.xz),
        }
    }
    fn effective(&self) -> f64 {
        self.w * self.w / self.w2.max(1e-12)
    }
    fn covariance(&self, i: usize, j: usize) -> f64 {
        (self.xx[i][j] - self.x[i] * self.x[j] / self.w) / self.w
    }
    fn fabric(&self) -> [f32; 2] {
        if self.effective() < 6. {
            return [0.; 2];
        }
        let (ee, nn) = (self.covariance(0, 0), self.covariance(1, 1));
        [ee - nn, 2. * self.covariance(0, 1)].map(|v| (v / (ee + nn + 0.04)) as f32)
    }
    // Unpenalized intercept, ridge on all three normalized coordinates.
    fn fit(&self) -> Option<Fit> {
        let n = self.effective();
        if n < 6. {
            return None;
        }
        let center = scale(self.x, 1. / self.w);
        let mut gram = self.xx;
        for (row, v) in gram.iter_mut().zip(self.x) {
            *row = sub(*row, scale(center, v));
        }
        let trace = (gram[0][0] + gram[1][1]) / self.w;
        if trace < 1e-8 {
            return None;
        }
        let ridge = 0.12 + 0.02 * self.w;
        for (j, row) in gram.iter_mut().enumerate() {
            row[j] += ridge;
        }
        let rhs = sub(self.xz, scale(center, self.z));
        let [a, b, c] = gram;
        let cofactors = [cross(b, c), cross(c, a), cross(a, b)];
        let inv = 1. / dot(a, cofactors[0]);
        let beta = cofactors.map(|r| dot(r, rhs) * inv);
        let z = self.z / self.w - dot(center, beta);
        let scatter = self.zz - self.z * self.z / self.w;
        let explained = dot(beta, rhs) + ridge * dot(beta, beta);
        let sse = (scatter - explained).max(0.);
        // Reduce the influence of sparse, nearly coincident, one-sided or
        // noisy samples. This support score is not an error probability.
        let offset2 = center[0].powi(2) + center[1].powi(2);
        let support = n / (n + 8.) * trace / (trace + 0.04 + offset2);
        let reliability = support / (1. + sse / (400. * self.w + 0.25 * explained)).sqrt();
        Some(Fit {
            z,
            beta,
            sse,
            w: self.w,
            reliability,
        })
    }
}

#[derive(Clone, Copy)]
struct Fit {
    z: f64, // relative to 30 km for exact zero slopes in the fixed control
    beta: V3,
    sse: f64,
    w: f64,
    reliability: f64,
}
impl Fit {
    fn at(&self, x: V3) -> f64 {
        self.z + dot(x, self.beta)
    }
    fn sheet(&self, total: f64, width: f64) -> Sheet {
        Sheet {
            z: (self.z + 30.) as f32,
            slope: [(self.beta[0] / width) as f32, (self.beta[1] / width) as f32],
            bend: (2. * self.beta[2] / width.powi(2)) as f32,
            reliability: self.reliability as f32,
            weight: (self.w / total) as f32,
        }
    }
}

fn pair(all: Moments, left: Moments) -> Option<[Fit; 2]> {
    if left.w.min(all.w - left.w) < 0.15 * all.w {
        return None;
    }
    Some([left.fit()?, all.without(left).fit()?])
}

fn sheets(samples: &[Sample], mut all: Moments, depths: &[f64]) -> [Sheet; 2] {
    if all.effective() < 6. {
        return [Sheet::default(); 2];
    }
    for p in samples {
        all.response(p, depths[p.row] - 30.);
    }
    let Some(one) = all.fit() else {
        return [Sheet::default(); 2];
    };
    let single = [one.sheet(all.w, WIDTH), Sheet::default()];
    if all.effective() < 14. || one.sse < NOISE2 * all.w {
        return single;
    }

    // Two initializations. A split by signed residual captures parallel
    // branches. For crossings allow the ordering to reverse across the
    // center along the axis of greatest residual-weighted spatial spread.
    let mean = scale(all.x, 1. / all.w);
    let mut low = Moments::default();
    let (mut xx, mut xy) = (0., 0.);
    for p in samples {
        let z = depths[p.row] - 30.;
        let residual = z - one.at(p.x);
        if residual < 0. {
            low.observe(p, z);
        }
        let [x, y, _] = sub(p.x, mean);
        let w = p.w * residual * residual;
        xx += w * (x * x - y * y);
        xy += w * 2. * x * y;
    }
    let (s, c) = (0.5 * xy.atan2(xx)).sin_cos();
    let mut crossing = Moments::default();
    for p in samples {
        let z = depths[p.row] - 30.;
        let [x, y, _] = sub(p.x, mean);
        if (z - one.at(p.x)) * (c * x + s * y) < 0. {
            crossing.observe(p, z);
        }
    }
    let error = |p: &[Fit; 2]| p[0].sse + p[1].sse;
    let initial = [pair(all, low), pair(all, crossing)]
        .into_iter()
        .flatten()
        .min_by(|a, b| error(a).total_cmp(&error(b)));
    let Some(mut best) = initial else {
        return single;
    };
    // Reassign historical reports to the closer fitted surface once.
    let mut left = Moments::default();
    for p in samples {
        let z = depths[p.row] - 30.;
        if (z - best[0].at(p.x)).abs() <= (z - best[1].at(p.x)).abs() {
            left.observe(p, z);
        }
    }
    if let Some(refined) = pair(all, left) {
        if error(&refined) < error(&best) {
            best = refined;
        }
    }
    // Penalized hard-assignment Gaussian score. Pay the branch entropy
    // and five extra parameters (four coefficients and the mixing share).
    let n = all.effective();
    let p = best[0].w / all.w;
    let gain = ((one.sse + NOISE2 * all.w) / (error(&best) + NOISE2 * all.w)).ln()
        + 2. * (p * p.ln() + (1. - p) * (1. - p).ln());
    if n * gain <= 5. * n.ln() {
        return single;
    }
    if best[0].z > best[1].z {
        best.swap(0, 1);
    }
    best.map(|b| b.sheet(all.w, WIDTH))
}

// Refit the pooled local sheet on two interleaved geographic subsamples.
// Compare depths at the center and four cardinal points one kernel width
// away. The mean square of these five differences has this analytic form.
// A half with too few observations supplies no evidence of stability.
fn stability(samples: &[Sample], mut halves: [Moments; 2], depths: &[f64]) -> f32 {
    if halves.iter().any(|m| m.effective() < 6.) {
        return 0.;
    }
    for (i, p) in samples.iter().enumerate() {
        halves[i % 2].response(p, depths[p.row] - 30.);
    }
    let [Some(a), Some(b)] = halves.map(|m| m.fit()) else {
        return 0.;
    };
    let z = a.z - b.z;
    let [dx, dy, bend] = sub(a.beta, b.beta);
    let mse = (z * z + 4. * (z + bend).powi(2) + 2. * (dx * dx + dy * dy)) / 5.;
    (1. / (1. + mse / 225.)) as f32
}

fn broad_sheet(samples: &[Sample], mut design: Moments, depths: &[f64]) -> Sheet {
    for p in samples {
        design.response(p, depths[p.row] - 30.);
    }
    design
        .fit()
        .map(|f| f.sheet(design.w, BROAD))
        .unwrap_or_default()
}

struct Cell {
    index: usize,
    mix: [f32; 3],
    summary: [f32; 2],
    samples: Range<usize>,
    design: Moments,
    halves: [Moments; 2],
    wide: Range<usize>,
    wide_design: Moments,
    fabric: [f32; 2],
}

pub struct Prepared {
    pub eligible: usize,
    size: usize,
    depths: Vec<f64>,
    groups: Vec<(usize, Range<usize>)>,
    cells: Vec<Cell>,
    samples: Box<[Sample]>,
    wide: Box<[Sample]>,
}
impl Prepared {
    fn assigned(&self, mode: Mode) -> Vec<f64> {
        let mut depths = self.depths.clone();
        match mode {
            Mode::Real => {}
            Mode::Flat => depths.fill(30.),
            Mode::Shuffle(seed) => {
                // The full stratum key stays fixed when another cell grows,
                // when a singleton becomes a group, and across issue years.
                // Each competitor and reference uses a separate seed.
                for (key, group) in &self.groups {
                    let mut rng = Rng::new(seed ^ ((*key as u64) << 32));
                    let values = &mut depths[group.clone()];
                    // Forward Fisher–Yates on the entire eligible stratum.
                    // At every prefix the new value occupies a uniform slot
                    // and moves at most one old assignment. Closed decades
                    // are unchanged. No future depth or group size is needed.
                    for j in 1..values.len() {
                        values.swap(j, rng.below(j + 1));
                    }
                }
            }
        }
        depths
    }
    pub fn evaluate(&self, mode: Mode) -> (Vec<Field>, usize) {
        let (fields, changed, _) = self.evaluate_with_trace(mode);
        (fields, changed)
    }
    pub fn evaluate_with_trace(&self, mode: Mode) -> (Vec<Field>, usize, DepthTrace) {
        let depths = self.assigned(mode);
        let changed = depths
            .iter()
            .zip(&self.depths)
            .filter(|(a, b)| a != b)
            .count();
        // Use only predefined occupied grid sites, never a sampled or
        // observed sequence start, to learn how well geometry recovers
        // historical depths. The 1-in-8 site design fixes compute cost.
        let mut pretrain = quadrics::Pretrain::default();
        for cell in &self.cells {
            if cell.mix != [0.; 3] && cell.index.is_multiple_of(8) {
                pretrain.example(&self.samples[cell.samples.clone()], &depths);
            }
        }
        let learn = pretrain.learn();
        let mut out = vec![Field::default(); self.size];
        for cell in &self.cells {
            let (mix, summary) = match mode {
                Mode::Flat if cell.mix != [0.; 3] => ([1., 0., 0.], [0.; 2]),
                _ => (cell.mix, cell.summary),
            };
            let samples = &self.samples[cell.samples.clone()];
            let mut quad = quadrics::fit(samples, cell.design, &depths);
            quad.skill = learn(&quad);
            out[cell.index] = Field {
                quad,
                mix,
                summary,
                fabric: cell.fabric,
                sheets: sheets(samples, cell.design, &depths),
                stability: stability(samples, cell.halves, &depths),
                broad: broad_sheet(&self.wide[cell.wide.clone()], cell.wide_design, &depths),
            };
        }
        (out, changed, pretrain.trace())
    }
}

#[cfg(test)]
fn prepare(grid: &Grid, rows: &[Event], issue: i64) -> Prepared {
    prepare_with_sources(grid, rows, issue, &[])
}

// All exact positions are auxiliary evaluation sites, never observations
// in the historical fit. They follow the grid fields in caller order.
pub fn prepare_with_sources(
    grid: &Grid,
    rows: &[Event],
    issue: i64,
    sources: &[[f64; 2]],
) -> Prepared {
    assert!(issue <= 2024, "directional geometry ends in 2023");
    let mut observations: Vec<_> = rows
        .iter()
        .take_while(|r| r.year < issue)
        .filter(|r| r.year >= 1973 && r.mag >= 4.)
        .filter_map(|r| {
            let z = r.depth?;
            if !(0. ..=700.).contains(&z) || pinned(z) {
                return None;
            }
            let cell = grid.index(r.lat, r.lon);
            let decade = (r.year - 1970) as usize / 10;
            let key = cell * STRATA + 2 * decade + usize::from(r.mag >= 4.8);
            Some((key, z, geo::unit(r.lat, r.lon)))
        })
        .collect();
    // Stable sort preserves the chronological catalog order within each
    // stratum, including input tie order for simultaneous reports.
    observations.sort_by_key(|v| v.0);
    let eligible = observations.len();
    let depths: Vec<_> = observations.iter().map(|v| v.1).collect();
    let mut groups = vec![];
    let mut ranges = vec![0..0; grid.len()];
    let mut start = 0;
    let mut max_offset = 0_f64;
    for group in observations.chunk_by(|a, b| a.0 == b.0) {
        let index = group[0].0 / STRATA;
        let end = start + group.len();
        if group.len() > 1 {
            groups.push((group[0].0, start..end));
        }
        if ranges[index].is_empty() {
            ranges[index].start = start;
        }
        ranges[index].end = end;
        for &(_, _, point) in group {
            max_offset = max_offset.max(geo::arc(grid.centers[index], point));
        }
        start = end;
    }
    // Visit neighboring cells in grid order and reports within each cell
    // in geographic order. Sample at systematic midpoints of that list.
    let mut order: Vec<_> = (0..eligible).collect();
    for r in &ranges {
        order[r.clone()].sort_unstable_by(|&i, &j| {
            let a = observations[i].2;
            let b = observations[j].2;
            a[2].total_cmp(&b[2])
                .then(a[0].total_cmp(&b[0]))
                .then(a[1].total_cmp(&b[1]))
                .then(i.cmp(&j))
        });
    }
    let mut cells = Vec::with_capacity(ranges.iter().filter(|r| !r.is_empty()).count());
    let mut samples = vec![];
    let mut wide = vec![];
    let mut nearby = vec![];
    let mut farther = vec![];
    // Search only empty sites with at least a chance of a supported
    // neighborhood. The second pass enforces the exact spherical radius.
    let mut possible = vec![0; grid.len()];
    for (i, r) in ranges.iter().enumerate() {
        if !r.is_empty() {
            let [lat, lon] = grid.latlon[i];
            grid.near(lat, lon, 2. * WIDTH + max_offset + 1e-5, |j, _| {
                possible[j] += r.len()
            });
        }
    }
    for (index, &[lat, lon]) in grid.latlon.iter().chain(sources).enumerate() {
        let r = ranges.get(index).cloned().unwrap_or_default();
        let empty = index < grid.len() && r.is_empty();
        if empty && possible[index] < 8 {
            continue;
        }
        let (mix, summary) = if r.is_empty() {
            ([0.; 3], [0.; 2])
        } else {
            summaries(&depths[r])
        };

        let [east, north, up] = geo::enu(lat, lon);
        nearby.clear();
        farther.clear();
        let search = if empty { WIDTH } else { BROAD };
        grid.near(lat, lon, 2. * search + max_offset + 1e-5, |j, _| {
            for &i in &order[ranges[j].clone()] {
                let d = geo::arc(up, observations[i].2);
                if !empty && d <= 2. * BROAD {
                    farther.push((i, d));
                }
                if d <= 2. * WIDTH {
                    nearby.push((i, d));
                }
            }
        });
        // Empty grid sites get a local fit only and never acquire
        // observed depth proportions or a global activity count.
        if empty && nearby.len() < 8 {
            continue;
        }
        let kernel = |points: &[(usize, f64)], output: &mut Vec<Sample>, width: f64, limit| {
            let start = output.len();
            let count = points.len().min(limit);
            let mut design = Moments::default();
            for j in 0..count {
                let (row, d) = points[(2 * j + 1) * points.len() / (2 * count)];
                let v = observations[row].2;
                let (e, n) = (dot(v, east), dot(v, north));
                let radius = d / width;
                let factor = radius / e.hypot(n).max(1e-15);
                let p = Sample {
                    row,
                    w: (-0.5 * radius * radius).exp(),
                    x: [e * factor, n * factor, radius * radius],
                };
                design.observe(&p, 0.);
                output.push(p);
            }
            (start..output.len(), design)
        };
        let (local, design) = kernel(&nearby, &mut samples, WIDTH, LIMIT);
        let (broad, wide_design) = kernel(&farther, &mut wide, BROAD, BROAD_LIMIT);
        let mut halves = [Moments::default(); 2];
        for (i, p) in samples[local.clone()].iter().enumerate() {
            halves[i % 2].observe(p, 0.);
        }
        cells.push(Cell {
            index,
            mix,
            summary,
            samples: local,
            halves,
            wide: broad,
            wide_design,
            fabric: design.fabric(),
            design,
        });
    }
    Prepared {
        eligible,
        size: grid.len() + sources.len(),
        depths,
        groups,
        cells,
        samples: samples.into_boxed_slice(),
        wide: wide.into_boxed_slice(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(year: i64, lat: f64, lon: f64, z: f64) -> Event {
        Event {
            year,
            time: year as f64 * 365.,
            lat,
            lon,
            mag: 5.,
            depth: Some(z),
            independent: true,
        }
    }

    fn synthetic(layers: usize, depth: impl Fn(f64, f64, usize) -> f64) -> [Sheet; 2] {
        let mut samples = vec![];
        let mut depths = vec![];
        let mut design = Moments::default();
        for x in [-60., -40., -20., 20., 40., 60.] {
            for y in [-30., -10., 10., 30.] {
                for j in 0..layers {
                    let r2 = (x * x + y * y) / WIDTH.powi(2);
                    let p = Sample {
                        row: samples.len(),
                        w: (-0.5 * r2).exp(),
                        x: [x / WIDTH, y / WIDTH, r2],
                    };
                    design.observe(&p, 0.);
                    samples.push(p);
                    depths.push(depth(x, y, j));
                }
            }
        }
        sheets(&samples, design, &depths)
    }

    #[test]
    fn one_curved_sheet_has_physical_slopes_and_bend() {
        let [a, b] = synthetic(1, |x, y, _| {
            90. + 0.4 * x - 0.2 * y + 0.002 * (x * x + y * y)
        });
        assert_eq!((a.weight, b.weight), (1., 0.));
        assert!((a.z - 90.).abs() < 2.);
        assert!((a.slope[0] - 0.4).abs() < 0.06);
        assert!((a.slope[1] + 0.2).abs() < 0.07);
        assert!(a.bend > 0.002 && a.bend < 0.0041);
        assert!(a.reliability > 0. && a.reliability < 1.);
    }

    #[test]
    fn resolves_parallel_and_crossing_surfaces_but_rejects_tiny_separation() {
        let [a, b] = synthetic(2, |x, _, j| 60. + 0.2 * x + j as f64 * 100.);
        assert!((a.z - 60.).abs() < 1. && (b.z - 160.).abs() < 1.);
        assert!((a.weight + b.weight - 1.).abs() < 1e-6);
        let [a, b] = synthetic(2, |x, _, j| 130. + if j == 0 { x } else { -x });
        assert!(a.slope[0] * b.slope[0] < -0.75);
        assert!((a.z - b.z).abs() < 1.);
        let [a, b] = synthetic(2, |_, _, j| 50. + j as f64 * 2.);
        assert_eq!((a.weight, b.weight), (1., 0.));
    }

    #[test]
    fn shuffle_preserves_all_strata_before_subsampling() {
        let grid = Grid::new(240);
        let i = grid.index(0., 179.99);
        let [lat, lon] = grid.latlon[i];
        let mut rows = vec![event(1972, lat, lon, 20.), event(1973, lat, lon, 10.)];
        for year in [2009, 2010] {
            for mag in [4.79, 4.8] {
                for k in 0..32 {
                    let [a, b] = geo::offset(lat, lon, k as f64 - 16., 0.);
                    rows.push(Event {
                        mag,
                        ..event(year, a, b, 20.5 + rows.len() as f64)
                    });
                }
            }
        }
        rows.push(event(2014, lat, lon, 550.5));
        let p = prepare(&grid, &rows, 2014);
        assert_eq!(p.eligible, 128);
        assert_eq!(
            p.cells.iter().find(|s| s.index == i).unwrap().samples.len(),
            LIMIT
        );
        assert_eq!(p.groups.len(), 4);
        let assigned = p.assigned(Mode::Shuffle(10));
        assert_eq!(assigned, p.assigned(Mode::Shuffle(10)));
        assert_ne!(assigned, p.assigned(Mode::Shuffle(11)));
        for (_, r) in &p.groups {
            let mut values = assigned[r.clone()].to_vec();
            values.sort_by(f64::total_cmp);
            assert_eq!(values, p.depths[r.clone()]);
        }
        let real = p.evaluate(Mode::Real).0[i];
        let (shuffled, n) = p.evaluate(Mode::Shuffle(10));
        assert!(n > LIMIT);
        assert_eq!(real.mix, shuffled[i].mix);
        assert_eq!(real.summary, shuffled[i].summary);
        assert_eq!(real.fabric, shuffled[i].fabric);
        let flat = p.evaluate(Mode::Flat).0[i];
        assert_eq!(flat.mix, [1., 0., 0.]);
        assert_eq!(flat.summary, [0.; 2]);
        assert_eq!(flat.sheets[0].slope, [0.; 2]);
        assert_eq!(flat.sheets[0].weight, 1.);
        assert_eq!(flat.sheets[0].z, 30.);
        assert_eq!(flat.broad.slope, [0.; 2]);
        assert_eq!(flat.broad.z, 30.);
        assert_eq!(flat.stability, 1.);
    }

    #[test]
    fn rolling_permutations_keep_closed_strata_and_insert_new_depths_causally() {
        let grid = Grid::new(24);
        let [lat, lon] = grid.latlon[grid.index(0., 90.)];
        let [a, b] = grid.latlon[grid.index(-50., -90.)];
        let mut events = vec![event(1998, a, b, 15.5)];
        for j in 0..8 {
            events.push(event(1999, lat, lon, 40.5 + j as f64));
        }
        for j in 0..8 {
            events.push(event(2001, lat, lon, 60.5 + j as f64));
        }
        // This new group precedes both of the old groups after sorting.
        events.push(event(2004, a, b, 21.5));
        events.push(event(2004, a, b, 22.5));
        events.push(event(2005, lat, lon, 88.5));
        events.push(event(2006, lat, lon, 99.5));
        let first = prepare(&grid, &events, 2004);
        let second = prepare(&grid, &events, 2006);
        let truncated = prepare(&grid, &events[..17], 2006);
        assert_eq!((first.eligible, second.eligible), (17, 20));
        for seed in 800001..=800999 {
            let mode = Mode::Shuffle(seed);
            let before = first.assigned(mode);
            let after = second.assigned(mode);
            assert_eq!(before, truncated.assigned(mode));
            assert_eq!(before[1..9], after[3..11]);
            // Removing the new depth and restoring the displaced value
            // must recover the full old permutation in its original order.
            let mut open = after[11..].to_vec();
            let j = open.iter().position(|&z| z == 88.5).unwrap();
            open.swap_remove(j);
            assert_eq!(before[9..], open);
        }
    }

    #[test]
    fn regional_context_and_split_sample_agreement_are_distinct() {
        let grid = Grid::new(240);
        let center = grid.index(0., 179.999);
        let [lat, lon] = grid.latlon[center];
        let rows: Vec<_> = (0..36)
            .map(|k| {
                let x = 3. * (k as f64 - 17.5);
                let [a, b] = geo::offset(lat, lon, x, 0.);
                event(2010, a, b, 60.23)
            })
            .collect();
        let mut distant = rows.clone();
        for k in 0..16 {
            let [a, b] = geo::offset(lat, lon, 180. + k as f64, 0.);
            distant.push(event(2010, a, b, 180.23));
        }
        let local = prepare(&grid, &rows, 2012).evaluate(Mode::Real).0[center];
        let regional = prepare(&grid, &distant, 2012).evaluate(Mode::Real).0[center];
        assert_eq!(local.sheets[0].slope, regional.sheets[0].slope);
        assert!(regional.broad.slope[0] > local.broad.slope[0] + 0.1);
        assert_eq!(local.stability, 1.);
        let mut conflict = rows.clone();
        for e in conflict.iter_mut().step_by(2) {
            e.depth = Some(185.23);
        }
        let altered = prepare(&grid, &conflict, 2012).evaluate(Mode::Real).0[center];
        assert!(altered.stability < 0.1);
    }

    #[test]
    fn overlapping_kernels_include_neighbors_across_dateline() {
        let grid = Grid::new(240);
        let center = grid.index(0., 179.99);
        let [lat, lon] = grid.latlon[center];
        let mut rows = vec![event(2002, lat, lon, 20.5)];
        for j in 0..24 {
            let x = 50. + 2. * j as f64;
            let [a, b] = geo::offset(lat, lon, x, 0.);
            assert!(b < 0.);
            rows.push(event(2003, a, b, 20.5 + x * 0.5));
        }
        let p = prepare(&grid, &rows, 2004);
        let field = p.evaluate(Mode::Real).0[center];
        assert_eq!(field.mix, [1., 0., 0.]);
        assert!(field.sheets[0].slope[0] > 0.);
        assert!(field.fabric[0] > 0.);
        let sparse = prepare(&grid, &rows[..1], 2004);
        assert_eq!(sparse.evaluate(Mode::Real).0[center].sheets[0].weight, 0.);
    }

    #[test]
    #[should_panic(expected = "directional geometry ends in 2023")]
    fn rejects_post_cutoff_issues() {
        prepare(&Grid::new(10), &[], 2025);
    }

    #[test]
    fn empty_center_and_extra_sources_preserve_grid_and_depth_marginals() {
        let grid = Grid::new(240);
        let i = grid.index(0., 179.99);
        let [lat, lon] = grid.latlon[i];
        let mut rows = vec![];
        for e in [-80., -60., 60., 80.] {
            for n in [-40., -20., 0., 20., 40.] {
                let [a, b] = geo::offset(lat, lon, e, n);
                assert_ne!(grid.index(a, b), i);
                rows.push(event(2002, a, b, 90.26 + e * 0.2 + n * 0.1));
            }
        }
        let slots = [
            geo::offset(lat, lon, 30., 15.),
            geo::offset(lat, lon, -30., 15.),
        ];
        let base = prepare(&grid, &rows, 2004);
        let with_sources = prepare_with_sources(&grid, &rows, 2004, &slots);
        let a = base.evaluate(Mode::Real).0;
        let b = with_sources.evaluate(Mode::Real).0;
        assert_eq!(b.len(), grid.len() + slots.len());
        assert_eq!(a[i].mix, [0.; 3]);
        assert_eq!(a[i].summary, [0.; 2]);
        assert!(a[i].quad.support > 0.);
        assert!(a[i].sheets[0].weight > 0.);
        assert!((b[grid.len()].quad.z - 97.76).abs() < 0.08);
        assert!((b[grid.len() + 1].quad.z - 85.76).abs() < 0.08);
        for (standard, extended) in a.iter().zip(&b) {
            assert_eq!(standard.quad.bytes(), extended.quad.bytes());
        }
        let fixed = with_sources.evaluate(Mode::Flat).0;
        assert_eq!(fixed[i].mix, [0.; 3]);
        assert_eq!(fixed[i].quad.z, 30.);
        assert_eq!(fixed[i].quad.normal, [0., 0., 1.]);
        let mut bytes = vec![];
        a[i].fingerprint(&mut bytes);
        assert_eq!(bytes.len(), 164);
    }
}
