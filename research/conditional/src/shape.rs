//! Conditional geometry experiment. The geographic design and perturbations
//! depend only on the eligible pre-issue reports, never their depth ordering.
use crate::{data::pinned, geo, grid::Grid, Event};
use curved_patches::{add, cross, dot, linalg::M3, rng::Rng, scale, sub, V3};
use std::ops::Range;

const WIDTH: [f64; 2] = [45., 90.];
const JITTER: f64 = 5.; // km, a sensitivity setting, not reported uncertainty
const FOLDS: usize = 4;
const STRATA: usize = 6 * 2; // 1970s through 2020s, two magnitude ranges

#[derive(Clone, Copy)]
pub enum Mode {
    Real,
    Flat,
    Shuffle(u64),
}

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct Scale {
    /// Positive down, km/km toward east and north at the cell center.
    pub slope: [f32; 2],
    /// Twice the coefficient of east² + north² in inverse km.
    pub bend: f32,
    pub reliability: f32,
    pub fit: f32,
    pub fabric: [f32; 2],
}

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct Field {
    pub mix: [f32; 3],
    pub summary: [f32; 2],
    pub scales: [Scale; 2],
}

// Cell-only summaries are computed once and copied bit for bit under every
// permutation. A constant 30 km input has zero centered summary.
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

// One row per neighboring report, shared by both scales. Keep the compact
// design in f32 and accumulate the normal equations and responses in f64.
struct Sample {
    row: u32,
    offset: [f32; 2],
    weights: [f32; 2],
}
impl Sample {
    fn basis(&self, k: usize) -> V3 {
        let [x, y] = self.offset.map(|v| v as f64 / WIDTH[k]);
        [x, y, x * x + y * y]
    }
}

#[derive(Clone, Copy, Default)]
struct Response {
    z: f64,
    xz: V3,
}
impl Response {
    fn push(&mut self, x: V3, wz: f64) {
        self.z += wz;
        self.xz = add(self.xz, scale(x, wz));
    }
    fn without(self, other: Self) -> Self {
        Self {
            z: self.z - other.z,
            xz: sub(self.xz, other.xz),
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Design {
    weight: f64,
    squares: f64,
    sum: V3,
    gram: M3,
}
impl Design {
    fn push(&mut self, x: V3, w: f64) {
        self.weight += w;
        self.squares += w * w;
        self.sum = add(self.sum, scale(x, w));
        for (row, v) in self.gram.iter_mut().zip(x) {
            *row = add(*row, scale(x, v * w));
        }
    }
}

// Weighted ridge regression with an unpenalized intercept. The response
// changes between permutations, but the centered design and inverse do not.
struct System {
    center: V3,
    inverse: M3,
    noise: V3,
}
impl System {
    fn new(design: Design, jitter: Response) -> Self {
        let center = scale(design.sum, 1. / design.weight);
        let mut gram = design.gram;
        for (i, row) in gram.iter_mut().enumerate() {
            *row = sub(*row, scale(center, design.sum[i]));
            row[i] += ridge(design.weight);
        }
        let [a, b, c] = gram;
        let determinant = dot(a, cross(b, c));
        assert!(determinant > 0.);
        let inverse = [cross(b, c), cross(c, a), cross(a, b)].map(|r| scale(r, 1. / determinant));
        let noise = sub(jitter.xz, scale(center, jitter.z));
        Self {
            center,
            inverse,
            noise,
        }
    }
    fn rhs(&self, r: Response) -> V3 {
        add(sub(r.xz, scale(self.center, r.z)), self.noise)
    }
    fn solve(&self, rhs: V3) -> V3 {
        self.inverse.map(|row| dot(row, rhs))
    }
}
fn ridge(weight: f64) -> f64 {
    0.25 + 0.03 * weight
}

struct Model {
    full: System,
    refits: [System; FOLDS],
    weight: f64,
    support: f64,
    fabric: [f32; 2],
}
impl Model {
    fn prepare(samples: &[Sample], tags: &[u8], k: usize) -> Option<Self> {
        let mut full = Design::default();
        let mut parts = [Design::default(); FOLDS];
        let mut jitter = [Response::default(); FOLDS];
        for sample in samples {
            let w = sample.weights[k] as f64;
            if w == 0. {
                continue;
            }
            let x = sample.basis(k);
            let tag = tags[sample.row as usize];
            full.push(x, w);
            // Each row is left out once. Other refits use independent
            // symmetric additive perturbations fixed across all arms.
            for (j, design) in parts.iter_mut().enumerate() {
                if j != tag as usize % FOLDS {
                    design.push(x, w);
                    let sign = if tag & (4 << j) == 0 { -1. } else { 1. };
                    jitter[j].push(x, sign * JITTER * w);
                }
            }
        }
        if full.weight == 0. || parts.iter().any(|p| p.weight == 0.) {
            return None;
        }
        let effective = full.weight.powi(2) / full.squares;
        if effective < 8. {
            return None;
        }
        let covariance = |i: usize, j: usize| {
            (full.gram[i][j] - full.sum[i] * full.sum[j] / full.weight) / full.weight
        };
        let (ee, nn, en) = (covariance(0, 0), covariance(1, 1), covariance(0, 1));
        let trace = (ee + nn).max(0.);
        if trace < 1e-10 {
            return None;
        }
        let fabric = [ee - nn, 2. * en].map(|v| (v / (trace + 0.04)) as f32);
        let support = effective / (effective + 12.) * trace / (trace + 0.04);
        Some(Self {
            full: System::new(full, Response::default()),
            refits: std::array::from_fn(|j| System::new(parts[j], jitter[j])),
            weight: full.weight,
            support,
            fabric,
        })
    }

    fn evaluate(&self, samples: &[Sample], tags: &[u8], depths: &[f64], k: usize) -> Scale {
        let mut sums = [Response::default(); FOLDS];
        let mut squares = 0.;
        for sample in samples {
            let w = sample.weights[k] as f64;
            if w == 0. {
                continue;
            }
            let i = sample.row as usize;
            let z = depths[i] - 30.; // intercept absorbs the shift, exact zero in flat arm
            sums[tags[i] as usize % FOLDS].push(sample.basis(k), w * z);
            squares += w * z * z;
        }
        let mut all = Response::default();
        for part in sums {
            all.z += part.z;
            all.xz = add(all.xz, part.xz);
        }
        let rhs = self.full.rhs(all);
        let beta = self.full.solve(rhs);
        // Reduction in weighted squared error compared to a constant,
        // normalized by the total scatter with a 5 km noise floor.
        let explained = dot(beta, rhs) + ridge(self.weight) * dot(beta, beta);
        let scatter = (squares - all.z.powi(2) / self.weight).max(0.);
        let fit = explained / (scatter + self.weight * JITTER.powi(2));
        let mut drift = 0.;
        for (system, omitted) in self.refits.iter().zip(sums) {
            let delta = sub(system.solve(system.rhs(all.without(omitted))), beta);
            drift += dot(delta, delta) / FOLDS as f64;
        }
        // Coefficients are in km at one kernel width. Discount changes
        // larger than the jitter scale and a quarter of the fitted signal.
        let tolerance = JITTER.powi(2) + dot(beta, beta) / 16.;
        Scale {
            slope: [(beta[0] / WIDTH[k]) as f32, (beta[1] / WIDTH[k]) as f32],
            bend: (2. * beta[2] / WIDTH[k].powi(2)) as f32,
            reliability: (self.support / (1. + drift / tolerance)) as f32,
            fit: fit.clamp(0., 1.) as f32,
            fabric: self.fabric,
        }
    }
}

struct Cell {
    index: usize,
    mix: [f32; 3],
    summary: [f32; 2],
    samples: Range<usize>,
    models: [Option<Model>; 2],
}

pub struct Prepared {
    pub eligible: usize,
    issue: i64,
    size: usize,
    depths: Vec<f64>,
    tags: Vec<u8>,
    groups: Vec<Range<usize>>,
    cells: Vec<Cell>,
    samples: Box<[Sample]>,
}

impl Prepared {
    fn assigned(&self, mode: Mode) -> Vec<f64> {
        let mut depths = self.depths.clone();
        match mode {
            Mode::Real => {}
            Mode::Flat => depths.fill(30.),
            Mode::Shuffle(seed) => {
                let mut rng = Rng::new(seed ^ ((self.issue as u64) << 32));
                for group in &self.groups {
                    let values = &mut depths[group.clone()];
                    for j in (1..values.len()).rev() {
                        values.swap(j, rng.below(j + 1));
                    }
                }
            }
        }
        depths
    }

    pub fn evaluate(&self, mode: Mode) -> (Vec<Field>, usize) {
        let depths = self.assigned(mode);
        let changed = depths
            .iter()
            .zip(&self.depths)
            .filter(|(a, b)| a != b)
            .count();
        let mut out = vec![Field::default(); self.size];
        for c in &self.cells {
            let (mix, summary) = match mode {
                Mode::Flat => ([1., 0., 0.], [0.; 2]),
                _ => (c.mix, c.summary),
            };
            let samples = &self.samples[c.samples.clone()];
            let scales = std::array::from_fn(|k| {
                c.models[k].as_ref().map_or_else(Scale::default, |m| {
                    m.evaluate(samples, &self.tags, &depths, k)
                })
            });
            out[c.index] = Field {
                mix,
                summary,
                scales,
            };
        }
        (out, changed)
    }
}

pub fn prepare(grid: &Grid, rows: &[Event], issue: i64) -> Prepared {
    assert!(issue <= 2024, "conditional geometry ends in 2023");
    // Sort only after the time and eligibility cuts. Contiguous slices
    // then define both cell summaries and the finer permutation groups.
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
    observations.sort_by_key(|v| v.0);
    let eligible = observations.len();
    let depths: Vec<_> = observations.iter().map(|v| v.1).collect();
    let mut rng = Rng::new(0x65e4_1130 ^ issue as u64);
    let tags: Vec<_> = (0..eligible).map(|_| rng.draw() as u8).collect();
    let mut groups = vec![];
    let mut ranges = vec![0..0; grid.len()];
    let mut start = 0;
    let mut max_offset = 0_f64;
    for group in observations.chunk_by(|a, b| a.0 == b.0) {
        let index = group[0].0 / STRATA;
        let end = start + group.len();
        if group.len() > 1 {
            groups.push(start..end);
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

    let mut cells = Vec::with_capacity(ranges.iter().filter(|r| !r.is_empty()).count());
    let mut samples = Vec::new();
    let limit = 2. * WIDTH[1];
    for (index, r) in ranges.iter().enumerate() {
        if r.is_empty() {
            continue;
        }
        let (mix, summary) = summaries(&depths[r.clone()]);
        let [lat, lon] = grid.latlon[index];
        let [east, north, up] = geo::enu(lat, lon);
        let start = samples.len();
        // Search far enough to include a neighbor report near any cell
        // edge. Distances and azimuths below refer to actual epicenters.
        grid.near(lat, lon, limit + max_offset + 1e-5, |j, _| {
            for i in ranges[j].clone() {
                let p = observations[i].2;
                let d = geo::arc(up, p);
                if d > limit {
                    continue;
                }
                let (x, y) = (dot(p, east), dot(p, north));
                let norm = d / x.hypot(y).max(1e-15);
                let weights = WIDTH.map(|width| {
                    if d <= 2. * width {
                        (-0.5 * (d / width).powi(2)).exp() as f32
                    } else {
                        0.
                    }
                });
                samples.push(Sample {
                    row: i as u32,
                    offset: [(norm * x) as f32, (norm * y) as f32],
                    weights,
                });
            }
        });
        let range = start..samples.len();
        let models = std::array::from_fn(|k| Model::prepare(&samples[range.clone()], &tags, k));
        cells.push(Cell {
            index,
            mix,
            summary,
            samples: range,
            models,
        });
    }
    Prepared {
        eligible,
        issue,
        size: grid.len(),
        depths,
        tags,
        groups,
        cells,
        samples: samples.into_boxed_slice(),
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

    #[test]
    fn eligibility_and_depth_classes_are_local_and_causal() {
        let grid = Grid::new(60);
        let i = grid.index(5., 10.);
        let mut rows = vec![event(1972, 5., 10., 80.)];
        rows.push(Event {
            depth: None,
            ..event(1973, 5., 10., 20.)
        });
        for z in [
            5.,
            10.,
            33.,
            35.,
            150.,
            -1.,
            701.,
            f64::NAN,
            30.,
            70.,
            299.,
            301.,
        ] {
            rows.push(event(1973, 5., 10., z));
        }
        rows.push(event(1974, 5., 10., 420.));
        let p = prepare(&grid, &rows, 1974);
        assert_eq!(p.eligible, 4);
        let (real, changes) = p.evaluate(Mode::Real);
        assert_eq!(changes, 0);
        assert_eq!(real[i].mix, [0.25, 0.5, 0.25]);
        assert_eq!(summaries(&[300.]).0, [0., 0., 1.]);
        let (flat, changes) = p.evaluate(Mode::Flat);
        assert_eq!(changes, 3);
        assert_eq!(flat[i].mix, [1., 0., 0.]);
        assert_eq!(flat[i].summary, [0.; 2]);
        assert_eq!(flat[(i + 1) % grid.len()].mix, [0.; 3]);
        assert_eq!(real[i].scales[1].reliability, 0.);
    }

    #[test]
    #[should_panic(expected = "conditional geometry ends in 2023")]
    fn blocks_post_holdout_preparation() {
        prepare(&Grid::new(12), &[], 2025);
    }

    #[test]
    fn permutations_keep_cell_decade_and_magnitude_marginals() {
        let grid = Grid::new(30);
        let mut rows = vec![];
        for year in [2009, 2010] {
            for (lat, lon) in [(10., 40.), (-20., 50.)] {
                for mag in [4.79, 4.8] {
                    for _ in 0..16 {
                        rows.push(Event {
                            mag,
                            ..event(year, lat, lon, 20.5 + rows.len() as f64)
                        });
                    }
                }
            }
        }
        let p = prepare(&grid, &rows, 2014);
        let shuffled = p.assigned(Mode::Shuffle(5));
        assert_eq!(p.groups.len(), 8);
        assert_eq!(shuffled, p.assigned(Mode::Shuffle(5)));
        assert_ne!(shuffled, p.assigned(Mode::Shuffle(6)));
        for g in &p.groups {
            assert_eq!(g.len(), 16);
            let mut values = shuffled[g.clone()].to_vec();
            values.sort_by(f64::total_cmp);
            assert_eq!(values, p.depths[g.clone()]);
        }
        rows.push(event(2015, 10., 40., 450.5));
        assert_eq!(
            shuffled,
            prepare(&grid, &rows, 2014).assigned(Mode::Shuffle(5))
        );
        let (a, _) = p.evaluate(Mode::Real);
        let (b, n) = p.evaluate(Mode::Shuffle(5));
        assert!(n > 0);
        for (x, y) in a.iter().zip(b) {
            assert_eq!(x.mix, y.mix);
            assert_eq!(x.summary, y.summary);
        }
    }

    #[test]
    fn recovers_a_downward_gradient_and_positive_radial_bend() {
        let grid = Grid::new(240);
        let i = grid.index(0., 90.);
        let [lat, lon] = grid.latlon[i];
        let mut rows = vec![];
        for j in -6..=6 {
            for k in -6..=6 {
                let (x, y) = (5. * j as f64, 4. * k as f64);
                let [a, b] = geo::offset(lat, lon, x, y);
                let z = 120.23 + 0.55 * x - 0.25 * y + 0.003 * (x * x + y * y);
                rows.push(event(2013, a, b, z));
            }
        }
        let p = prepare(&grid, &rows, 2014);
        assert_eq!(p.cells.len(), 1);
        let real = p.evaluate(Mode::Real).0[i];
        let flat = p.evaluate(Mode::Flat).0[i];
        let null = p.evaluate(Mode::Shuffle(5)).0[i];
        let local = real.scales[0];
        assert!((local.slope[0] - 0.55).abs() < 0.15);
        assert!((local.slope[1] + 0.25).abs() < 0.10);
        assert!(local.bend > 0.001 && local.bend < 0.0061);
        assert!(local.fit > 0.65 && local.fit > null.scales[0].fit);
        assert!(local.fabric[0] > 0. && local.fabric[1].abs() < 1e-5);
        for k in 0..2 {
            let a = real.scales[k];
            assert!(a.reliability > 0. && a.reliability < 1.);
            assert_eq!(a.fabric, flat.scales[k].fabric);
            assert_eq!(a.fabric, null.scales[k].fabric);
            assert_eq!(flat.scales[k].slope, [0.; 2]);
            assert_eq!(flat.scales[k].bend, 0.);
            assert_eq!(flat.scales[k].fit, 0.);
        }
    }

    #[test]
    fn wide_fit_crosses_dateline_without_changing_cell_depth_mix() {
        let grid = Grid::new(240);
        let i = grid.index(0., 179.99);
        let [lat, lon] = grid.latlon[i];
        let mut rows: Vec<_> = (0..4).map(|_| event(2011, lat, lon, 30.)).collect();
        for j in 0..80 {
            let x = 100. + (j % 8) as f64 * 5.;
            let y = (j / 8) as f64 * 4. - 18.;
            let [a, b] = geo::offset(lat, lon, x, y);
            assert!(b < 0.);
            rows.push(event(2012, a, b, 30.5 + x / 2.));
        }
        let p = prepare(&grid, &rows, 2014);
        let field = p.evaluate(Mode::Real).0[i];
        assert_eq!(field.mix, [1., 0., 0.]);
        assert_eq!(field.scales[0].reliability, 0.);
        assert!(field.scales[1].slope[0] > 0.);
        assert!(field.scales[1].reliability > 0.);
    }

    #[test]
    fn refits_discount_an_identical_mean_slope_when_subsets_disagree() {
        let mut samples = vec![];
        let mut tags = vec![];
        let mut stable = vec![];
        let mut unstable = vec![];
        for x in -4..=4 {
            for fold in 0..4 {
                samples.push(Sample {
                    row: samples.len() as u32,
                    offset: [x as f32 * 10., 0.],
                    weights: [1., 1.],
                });
                tags.push(fold);
                let z = 150. + 3. * x as f64;
                stable.push(z);
                let delta = if fold < 2 { 15. } else { -15. };
                unstable.push(z + delta * x as f64);
            }
        }
        let fit = Model::prepare(&samples, &tags, 0).unwrap();
        let a = fit.evaluate(&samples, &tags, &stable, 0);
        let b = fit.evaluate(&samples, &tags, &unstable, 0);
        assert_eq!(a.slope, b.slope);
        assert!(a.reliability > 2. * b.reliability);
    }
}
