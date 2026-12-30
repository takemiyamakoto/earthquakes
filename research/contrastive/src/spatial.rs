//! Historical shape features from whole-cell kernels. Kernel membership and
//! weights are constant within each contributing cell. There is no sampling:
//! both nulls preserve the entire weighted depth histogram at every site.
//! Within each assignment, decompose the moment of location times depth
//! into the expectation under the quadrant permutation and the remaining
//! within-quadrant covariance. Fit both surfaces using the same design.
//! No start or follow-up measurements go into either surface.
use crate::{
    data::pinned,
    geo::{enu, unit, R},
    grid::Grid,
    Event,
};
use curved_patches::{add, cross, dot, norm, rng::Rng, scale, sub, V3};
use std::ops::Range;

const H: f64 = 100.; // length unit for the local quadratic
const K: f64 = R / H;
const STRATA: usize = 12;

#[derive(Clone, Copy)]
pub enum Mode {
    Real,
    Shuffle(u64),
    Tight(u64),
    Rotate(u64),
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Field {
    /// Fitted center depth and weighted raw depth SD in km, positive down.
    pub depth: f32,
    pub spread: f32,
    /// Gradient in km per km.
    pub east: f32,
    pub north: f32,
    /// Signed quadratic rise over 100 km, squashed at scale 30 km.
    pub bend: f32,
    /// Proximity to the line of intersection of two depth-band planes.
    pub crossing: f32,
    /// Weighted count shrinkage in the full kernel and in the center cell.
    pub support: f32,
    pub density: f32,
    /// Support discounted for unexplained vertical variation.
    pub reliability: f32,
    /// Stable neighboring dip, estimated without the center cell.
    pub neighbor: f32,
    pub mask_azimuth: bool,
    /// Fraction reported at default depths among earlier M4+ reports.
    pub pinned_share: f32,
    /// Same units as the principal fields. Transformations (e.g. clipping)
    /// are applied AFTER fitting to the conditional expected moments.
    pub shared_depth: f32,
    pub shared_east: f32,
    pub shared_north: f32,
    pub shared_bend: f32,
    pub shared_crossing: f32,
    pub shared_neighbor: f32,
    pub shared_reliability: f32,
    /// Full minus shared at this position.
    pub residual_depth: f32,
    pub residual_east: f32,
    pub residual_north: f32,
    pub residual_bend: f32,
    /// Keep the unsquashed quadratic coefficients and depth clipping
    /// adjustments to evaluate the original surfaces away from the center.
    pub rise: f32,
    pub shared_rise: f32,
    pub excess: f32,
    pub shared_excess: f32,
}

impl Field {
    fn set_shared(&mut self, q: Surface) {
        self.shared_depth = q.depth;
        self.shared_east = q.east;
        self.shared_north = q.north;
        self.shared_bend = q.bend;
        self.shared_rise = q.rise;
        self.shared_excess = q.excess;
        self.shared_crossing = q.crossing;
        self.shared_neighbor = q.neighbor;
        self.shared_reliability = q.reliability;
        self.spread = q.spread;
        self.density = q.density;
        self.support = q.support;
    }

    pub fn shared(self) -> Self {
        Self {
            depth: self.shared_depth,
            east: self.shared_east,
            north: self.shared_north,
            bend: self.shared_bend,
            crossing: self.shared_crossing,
            neighbor: self.shared_neighbor,
            reliability: self.shared_reliability,
            rise: self.shared_rise,
            excess: self.shared_excess,
            residual_depth: 0.,
            residual_east: 0.,
            residual_north: 0.,
            residual_bend: 0.,
            ..self
        }
    }

    fn contrast(mut self) -> Self {
        self.residual_depth = self.depth - self.shared_depth;
        self.residual_east = self.east - self.shared_east;
        self.residual_north = self.north - self.shared_north;
        self.residual_bend = self.bend - self.shared_bend;
        self
    }

    /// Evaluate both surfaces and their derivatives at the start or tile.
    /// Input is azimuthal equidistant east/north in km from the cell center
    /// (the same coordinates as sequences::Case.origin). Always apply to a
    /// grid field, never to an already localized result.
    #[inline]
    pub fn at(mut self, [east, north]: [f32; 2]) -> Self {
        let (x, y) = (f64::from(east), f64::from(north));
        let r2 = x * x + y * y;
        let u = r2 / (R * R);
        // Exact spherical basis in local coordinates is x,y times sinc(r/R)
        // and chord^2/H^2. d_sinc is the radial derivative divided by r.
        // Taylor expansions at these short distances avoid cancellation
        // and are accurate beyond f32 precision throughout the search area.
        let (sinc, d_sinc, chord2) = if u < 0.01 {
            (
                1. + u * (-1. / 6. + u * (1. / 120. - u / 5040.)),
                (-1. / 3. + u * (1. / 30. - u / 840.)) / (R * R),
                r2 * (1. + u * (-1. / 12. + u * (1. / 360. - u / 20160.))),
            )
        } else {
            let a = u.sqrt();
            let (sin, cos) = a.sin_cos();
            (sin / a, (cos - sin / a) / r2, 2. * R * R * (1. - cos))
        };
        let local = |z: f32, extra: f32, e: f32, n: f32, rise: f32| {
            let (e, n, b) = (f64::from(e), f64::from(n), f64::from(rise) / (H * H));
            let linear = x * e + y * n;
            let raw = f64::from(z) + f64::from(extra) + linear * sinc + b * chord2;
            let grad = linear * d_sinc + 2. * b * sinc;
            let depth = raw.clamp(0., 700.);
            (
                depth as f32,
                (raw - depth) as f32,
                (e * sinc + grad * x) as f32,
                (n * sinc + grad * y) as f32,
            )
        };
        (self.depth, self.excess, self.east, self.north) =
            local(self.depth, self.excess, self.east, self.north, self.rise);
        (
            self.shared_depth,
            self.shared_excess,
            self.shared_east,
            self.shared_north,
        ) = local(
            self.shared_depth,
            self.shared_excess,
            self.shared_east,
            self.shared_north,
            self.shared_rise,
        );
        self.contrast()
    }

    /// Case.offsets are relative to the start in the same cell frame.
    #[inline]
    pub fn tile(self, origin: [f32; 2], offset: [f32; 2]) -> Self {
        self.at([origin[0] + offset[0], origin[1] + offset[1]])
    }
}

struct Row {
    point: V3,
    /// Mean position vector in the cell, decade, magnitude and quadrant.
    /// This is an arithmetic mean, deliberately not projected onto a sphere.
    center: V3,
    quadrant: usize,
    era: usize,
}

struct Cell {
    index: usize,
    range: Range<usize>,
}

struct Patch {
    index: usize,
    axes: [V3; 3],
    links: Range<usize>,
    mean: V3,
    inverse: [V3; 3],
    weight: f64,
    avg: f64,
    variance: f64,
    density: f64,
}
pub struct Prepared {
    template: Vec<Field>,
    depths: Vec<f64>,
    rows: Vec<Row>,
    groups: Vec<(usize, Range<usize>)>,
    cells: Vec<Cell>,
    links: Vec<(usize, f64)>,
    patches: Vec<Patch>,
}

// Tangent offsets x,y and squared chord distance. These are all affine
// in the geocentric unit vector. The radial term agrees with x²+y² to
// second order, and all three can use a single vector of response moments.
fn basis([e, n, u]: [V3; 3], p: V3) -> V3 {
    [K * dot(e, p), K * dot(n, p), 2. * K * K * (1. - dot(u, p))]
}

pub fn prepare(grid: &Grid, history: &[Event], issue: i64) -> Prepared {
    assert!(issue <= 2024);
    let mut points = Vec::new();
    let mut counts = vec![[0.; 2]; grid.len()];
    let (mut reported, mut defaults) = (0., 0.);
    for e in history.iter().take_while(|e| e.year < issue) {
        let Some(z) = e.depth else { continue };
        if e.year < 1973 || e.mag < 4. || !(0. ..=700.).contains(&z) {
            continue;
        }
        let cell = grid.index(e.lat, e.lon);
        counts[cell][0] += 1.;
        reported += 1.;
        if pinned(z) {
            defaults += 1.;
            counts[cell][1] += 1.;
            continue;
        }
        let [a, b] = grid.latlon[cell];
        let quadrant =
            usize::from((e.lon - b + 180.).rem_euclid(360.) >= 180.) + 2 * usize::from(e.lat >= a);
        let key = cell * STRATA + 2 * ((e.year - 1970) as usize / 10) + usize::from(e.mag >= 4.8);
        points.push((
            key,
            z,
            Row {
                point: unit(e.lat, e.lon),
                center: [0.; 3],
                quadrant,
                era: usize::from(e.year >= 2000),
            },
        ));
    }
    // Stable chronological insertion order, including ties, as in Partition.
    points.sort_by_key(|x| x.0);
    let mut cells: Vec<Cell> = vec![];
    let mut ids = vec![usize::MAX; grid.len()];
    let mut groups = vec![];
    let mut start = 0;
    for group in points.chunk_by_mut(|a, b| a.0 == b.0) {
        // Every row has the same depth-assignment probability as every
        // other row in its quadrant stratum. For position vector p, depth z,
        // E[sum p*z] = mean(p)*sum(z). Thus the unexplained term is
        // sum (p-mean(p))*(z-mean(z)), exactly zero for a singleton.
        let mut centers = [[0.; 3]; 4];
        let mut sizes = [0; 4];
        for (_, _, row) in group.iter() {
            let q = row.quadrant;
            centers[q] = add(centers[q], row.point);
            sizes[q] += 1;
        }
        for (_, _, row) in group.iter_mut() {
            let q = row.quadrant;
            row.center = scale(centers[q], 1. / sizes[q] as f64);
        }
        let k = group[0].0;
        let i = k / STRATA;
        let end = start + group.len();
        if ids[i] == usize::MAX {
            ids[i] = cells.len();
            cells.push(Cell {
                index: i,
                range: start..end,
            });
        } else {
            cells[ids[i]].range.end = end;
        }
        if group.len() > 1 {
            groups.push((k, start..end));
        }
        start = end;
    }
    let (depths, rows): (Vec<_>, Vec<_>) = points.into_iter().map(|(_, z, r)| (z, r)).unzip();
    let global = if reported > 0. {
        defaults / reported
    } else {
        0.
    };
    let mut template = vec![Field::default(); grid.len()];
    let mut links = vec![];
    let mut patches = vec![];
    for (i, &[lat, lon]) in grid.latlon.iter().enumerate() {
        let axes = enu(lat, lon);
        let first = links.len();
        let mut weight = 0.;
        let mut sum = [0.; 3];
        let mut gram = [[0.; 3]; 3];
        let (mut total, mut square) = (0., 0.);
        let mut count = 0;
        // Include pinned-only cells when estimating reporting practices.
        // Eight prior observations shrink sparse patches toward the issue's
        // global historical share. No pinned depth enters the fit.
        let (mut reports, mut default_count) = (8., 8. * global);
        grid.near(lat, lon, 150., |j, d| {
            let w = (-0.5 * (d / H).powi(2)).exp();
            reports += w * counts[j][0];
            default_count += w * counts[j][1];
            let id = ids[j];
            if id == usize::MAX {
                return;
            }
            links.push((id, w));
            for r in cells[id].range.clone() {
                let b = basis(axes, rows[r].point);
                sum = add(sum, scale(b, w));
                for h in 0..3 {
                    gram[h] = add(gram[h], scale(b, w * b[h]));
                }
                weight += w;
                total += w * depths[r];
                square += w * depths[r] * depths[r];
                count += 1;
            }
        });
        template[i].pinned_share = (default_count / reports) as f32;
        let local = if ids[i] == usize::MAX {
            0.
        } else {
            cells[ids[i]].range.len() as f64
        };
        if count == 0 {
            continue;
        }
        let mean = scale(sum, 1. / weight);
        for h in 0..3 {
            gram[h] = sub(gram[h], scale(sum, mean[h]));
            gram[h][h] += if h == 2 { 2. } else { 1. };
        }
        let adj = [
            cross(gram[1], gram[2]),
            cross(gram[2], gram[0]),
            cross(gram[0], gram[1]),
        ];
        let det = dot(gram[0], adj[0]);
        let inverse = adj.map(|v| scale(v, 1. / det));
        let avg = total / weight;
        patches.push(Patch {
            index: i,
            axes,
            links: first..links.len(),
            mean,
            inverse,
            weight,
            avg,
            variance: (square / weight - avg * avg).max(0.),
            density: local / (local + 16.),
        });
    }
    let mut prepared = Prepared {
        template,
        depths,
        rows,
        groups,
        cells,
        links,
        patches,
    };
    // The real and every tight assignment have the identical conditional
    // projection. Cache it once per issue, with bitwise-identical rounding.
    let shared = prepared.moments(&prepared.depths, true);
    for patch in &prepared.patches {
        let q = prepared.fit(patch, &shared);
        let f = &mut prepared.template[patch.index];
        f.set_shared(q);
    }
    prepared
}

// Weighted plane with isotropic horizontal second moment and ridge. The
// squared chord radius supplies the trace of the local scatter to second order.
#[derive(Default, Clone, Copy)]
struct Plane {
    point: V3,
    response: V3,
    mass: f64,
    sum: f64,
}
impl Plane {
    fn push(&mut self, p: V3, z: f64) {
        self.point = add(self.point, p);
        self.response = add(self.response, scale(p, z));
        self.mass += 1.;
        self.sum += z;
    }
    fn extend(&mut self, other: Self, w: f64) {
        self.point = add(self.point, scale(other.point, w));
        self.response = add(self.response, scale(other.response, w));
        self.mass += w * other.mass;
        self.sum += w * other.sum;
    }
    fn fit(&self, [e, n, _]: [V3; 3]) -> Option<V3> {
        if self.mass < 4. {
            return None;
        }
        let inv = 1. / self.mass;
        let z = self.sum * inv;
        let c = sub(self.response, scale(self.point, z));
        let var = (self.mass - dot(self.point, self.point) * inv).max(0.) * K * K;
        let m = K / (0.5 * var + 2.);
        let (a, b) = (m * dot(e, c), m * dot(n, c));
        Some([
            a,
            b,
            z - K * inv * (a * dot(e, self.point) + b * dot(n, self.point)),
        ])
    }
}

#[derive(Clone, Copy, Default)]
struct Summary {
    band: [Plane; 2],
    age: [Plane; 2],
}

impl Prepared {
    fn assigned(&self, mode: Mode) -> Vec<f64> {
        let mut out = self.depths.clone();
        match mode {
            Mode::Real | Mode::Rotate(_) => {}
            Mode::Shuffle(seed) => {
                for &(key, ref range) in &self.groups {
                    let mut rng = Rng::new(seed ^ ((key as u64) << 32));
                    let a = &mut out[range.clone()];
                    for j in 1..a.len() {
                        a.swap(j, rng.below(j + 1));
                    }
                }
            }
            Mode::Tight(seed) => {
                let mut indices: [Vec<usize>; 4] = Default::default();
                for &(key, ref range) in &self.groups {
                    for v in &mut indices {
                        v.clear();
                    }
                    for j in range.clone() {
                        indices[self.rows[j].quadrant].push(j);
                    }
                    for (q, v) in indices.iter().enumerate() {
                        let mut rng = Rng::new(seed ^ (((4 * key + q) as u64) << 32) ^ 0x58dc_3ba1);
                        for j in 1..v.len() {
                            out.swap(v[j], v[rng.below(j + 1)]);
                        }
                    }
                }
            }
        }
        out
    }
    fn moments(&self, depths: &[f64], shared: bool) -> Vec<Summary> {
        self.cells
            .iter()
            .map(|cell| {
                let mut s = Summary::default();
                for j in cell.range.clone() {
                    let p = &self.rows[j];
                    let z = depths[j];
                    // For both depth bands and both eras, these are the exact
                    // expected sufficient statistics in the shared fit. Fitting
                    // and the nonlinear summaries come after taking this mean.
                    let v = if shared { p.center } else { p.point };
                    s.band[usize::from(z >= 60.)].push(v, z);
                    s.age[p.era].push(v, z);
                }
                s
            })
            .collect()
    }

    fn fit(&self, patch: &Patch, moments: &[Summary]) -> Surface {
        let mut s = Summary::default();
        for &(j, w) in &self.links[patch.links.clone()] {
            let other = &moments[j];
            for k in 0..2 {
                s.band[k].extend(other.band[k], w);
                if self.cells[j].index != patch.index {
                    s.age[k].extend(other.age[k], w);
                }
            }
        }
        let [e, n, u] = patch.axes;
        let pz = add(s.band[0].response, s.band[1].response);
        let total = patch.weight * patch.avg;
        let rhs = sub(
            [
                K * dot(e, pz),
                K * dot(n, pz),
                2. * K * K * (total - dot(u, pz)),
            ],
            scale(patch.mean, total),
        );
        let beta = patch.inverse.map(|v| dot(v, rhs));
        let crossing = if let [Some(a), Some(b)] = s.band.map(|m| m.fit(patch.axes)) {
            let [x, y, z] = sub(a, b);
            let r = x * x + y * y;
            r / (r + z * z + 100.)
        } else {
            0.
        };
        let neighbor = if let [Some(a), Some(b)] = s.age.map(|m| m.fit(patch.axes)) {
            let diff = sub(a, b);
            let dip = 0.5 * norm([a[0] + b[0], a[1] + b[1], 0.]);
            dip / (dip + 25.) / (1. + dot(diff, diff) / 900.)
        } else {
            0.
        };
        let support = patch.weight / (patch.weight + 12.);
        let residual = (patch.variance - dot(beta, rhs) / patch.weight).max(0.);
        let raw = patch.avg - dot(beta, patch.mean);
        let depth = raw.clamp(0., 700.);
        Surface {
            depth: depth as f32,
            excess: (raw - depth) as f32,
            rise: beta[2] as f32,
            spread: patch.variance.sqrt() as f32,
            east: (beta[0] / H) as f32,
            north: (beta[1] / H) as f32,
            bend: (beta[2] / (30. + beta[2].abs())) as f32,
            crossing: crossing as f32,
            neighbor: neighbor as f32,
            density: patch.density as f32,
            support: support as f32,
            reliability: (support / (1. + residual / 900.)) as f32,
        }
    }

    pub fn evaluate(&self, mode: Mode) -> Vec<Field> {
        let depths = self.assigned(mode);
        let moments = self.moments(&depths, false);
        // A broader permutation can change quadrant histograms. Recompute
        // its own conditional projection, never borrow the real one.
        let expected = matches!(mode, Mode::Shuffle(_)).then(|| self.moments(&depths, true));
        let mut fields = self.template.clone();
        for patch in &self.patches {
            let q = self.fit(patch, &moments);
            let f = &mut fields[patch.index];
            if let Some(m) = &expected {
                f.set_shared(self.fit(patch, m));
            }
            f.depth = q.depth;
            f.east = q.east;
            f.north = q.north;
            f.bend = q.bend;
            f.rise = q.rise;
            f.excess = q.excess;
            f.crossing = q.crossing;
            f.neighbor = q.neighbor;
            f.reliability = q.reliability;
            if let Mode::Rotate(seed) = mode {
                // One angle per cell, held across issues. Turning both
                // gradients together preserves residual magnitude and
                // the relative angle between the two surfaces.
                let mut rng = Rng::new(seed ^ ((patch.index as u64) << 32));
                let (a, b) = (std::f64::consts::TAU * rng.unit()).sin_cos();
                let rot = |x: f32, y: f32| {
                    let (x, y) = (f64::from(x), f64::from(y));
                    ((x * b - y * a) as f32, (x * a + y * b) as f32)
                };
                (f.east, f.north) = rot(f.east, f.north);
                (f.shared_east, f.shared_north) = rot(f.shared_east, f.shared_north);
            }
            *f = f.contrast();
        }
        fields
    }
}

struct Surface {
    depth: f32,
    excess: f32,
    rise: f32,
    spread: f32,
    east: f32,
    north: f32,
    bend: f32,
    crossing: f32,
    neighbor: f32,
    density: f32,
    support: f32,
    reliability: f32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::offset;

    fn event(year: i64, [lat, lon]: [f64; 2], depth: f64) -> Event {
        Event {
            year,
            time: 0.,
            lat,
            lon,
            depth: Some(depth),
            mag: 5.,
            independent: false,
        }
    }

    #[test]
    fn both_nulls_keep_whole_histograms_and_match_their_strata() {
        let g = Grid::new(120);
        let i = g.index(13., 179.);
        let [lat, lon] = g.latlon[i];
        let cases: Vec<_> = (0..28)
            .map(|j| {
                event(
                    2010 + j / 4,
                    offset(
                        lat,
                        lon,
                        if j % 2 == 0 { 8. } else { -8. },
                        if j % 4 < 2 { 5. } else { -5. },
                    ),
                    12.3 + j as f64,
                )
            })
            .collect();
        let p = prepare(&g, &cases, 2024);
        assert_eq!(p.cells.len(), 1);
        let mut gold = p.depths.clone();
        let key = i * 12 + 2 * 4 + 1;
        let mut rng = Rng::new(800001 ^ ((key as u64) << 32));
        for j in 1..gold.len() {
            gold.swap(j, rng.below(j + 1));
        }
        assert_eq!(p.assigned(Mode::Shuffle(800001)), gold);
        let mut tight = p.assigned(Mode::Tight(800001));
        assert_ne!(tight, p.depths);
        for (j, &z) in tight.iter().enumerate() {
            let original = p.depths.iter().position(|v| *v == z).unwrap();
            assert_eq!(p.rows[j].quadrant, p.rows[original].quadrant);
        }
        tight.sort_by(f64::total_cmp);
        assert_eq!(tight, p.depths);
        let actual = p.evaluate(Mode::Real);
        for (a, b) in actual.iter().zip(p.evaluate(Mode::Tight(800001))) {
            assert_eq!(a.shared(), b.shared());
        }
        for mode in [Mode::Shuffle(800001), Mode::Tight(800001)] {
            for (a, b) in actual.iter().zip(p.evaluate(mode)) {
                assert_eq!(
                    (a.support, a.density, a.spread, a.pinned_share),
                    (b.support, b.density, b.spread, b.pinned_share)
                );
            }
        }
    }
    #[test]
    fn cutoff_defaults_and_closed_periods() {
        let g = Grid::new(24);
        let mut events = vec![event(1972, [1., 179.], 15.), event(1973, [1., 179.], 10.)];
        for i in 0..32 {
            events.push(event(1990 + i / 4, [1., 179.], 12.3 + i as f64));
        }
        events.push(event(2023, [1., 179.], 23.));
        events.push(event(2024, [1., 179.], 24.));
        let old = prepare(&g, &events, 2023);
        let later = prepare(&g, &events, 2024);
        assert_eq!(old.depths.len(), 32);
        assert_eq!(later.depths.len(), 33);
        for m in [Mode::Shuffle(800004), Mode::Tight(800004)] {
            assert_eq!(old.assigned(m), later.assigned(m)[..32]);
        }
        let none = prepare(&g, &events, 1974);
        assert!(none.evaluate(Mode::Real).iter().all(|f| f.support == 0.));
    }
    #[test]
    fn east_dip_wraps_and_neighbor_excludes_center() {
        let g = Grid::new(240);
        let i = g.index(-1., 179.9);
        let [lat, lon] = g.latlon[i];
        let mut rows = vec![];
        for year in [1990, 2010] {
            for a in -9..=9 {
                for b in -5..=5 {
                    let [x, y] = [a as f64 * 13., b as f64 * 15.];
                    rows.push(event(
                        year,
                        offset(lat, lon, x, y),
                        121.1 + 0.25 * x - 0.14 * y,
                    ));
                }
            }
        }
        assert!(rows.iter().any(|r| r.lon < -179.));
        let p = prepare(&g, &rows, 2024);
        let a = p.evaluate(Mode::Real)[i];
        assert!((a.east - 0.25).abs() < 0.025 && (a.north + 0.14).abs() < 0.025);
        assert!(a.at([15., 0.]).depth > a.at([-15., 0.]).depth);
        let b = p.evaluate(Mode::Rotate(3))[i];
        assert_ne!(a.east, b.east);
        assert!((a.east.hypot(a.north) - b.east.hypot(b.north)).abs() < 1e-6);
        assert!(
            (a.residual_east.hypot(a.residual_north) - b.residual_east.hypot(b.residual_north))
                .abs()
                < 1e-6
        );
        assert_eq!((a.depth, a.bend, a.crossing), (b.depth, b.bend, b.crossing));
        let before = a.neighbor;
        assert!(before > 0.);
        rows.retain(|e| g.index(e.lat, e.lon) != i);
        let c = prepare(&g, &rows, 2024).evaluate(Mode::Real)[i];
        assert_eq!(before, c.neighbor);
        assert_eq!(c.density, 0.);
    }

    #[test]
    fn quadrant_projection_matches_explicit_permutations_and_covariance() {
        let g = Grid::new(48);
        let i = g.index(0., -40.);
        let [a, b] = g.latlon[i];
        // Two interchangeable pairs in distinct quadrants, one singleton.
        let events: Vec<_> = [
            (5., 10., 21.),
            (45., 15., 95.),
            (-12., 21., 23.),
            (-40., 35., 39.),
            (-12., -14., 180.),
        ]
        .into_iter()
        .map(|(x, y, z)| event(2018, offset(a, b, x, y), z))
        .collect();
        let p = prepare(&g, &events, 2024);
        let f = p.evaluate(Mode::Real)[i];
        assert!(f.residual_east.abs() > 0.01);
        let patch = p.patches.iter().find(|p| p.index == i).unwrap();
        let enumerate = |mode| {
            let mut avg = [0_f64; 4];
            for j in 0..4 {
                let mut states = p.assigned(mode);
                if j & 1 != 0 {
                    states.swap(0, 1);
                }
                if j & 2 != 0 {
                    states.swap(2, 3);
                }
                let q = p.fit(patch, &p.moments(&states, false));
                for (m, v) in avg
                    .iter_mut()
                    .zip([q.depth + q.excess, q.east, q.north, q.rise])
                {
                    *m += 0.25 * f64::from(v);
                }
            }
            let f = p.evaluate(mode)[i];
            for (m, v) in avg.into_iter().zip([
                f.shared_depth + f.shared_excess,
                f.shared_east,
                f.shared_north,
                f.shared_rise,
            ]) {
                assert!((m - f64::from(v)).abs() < 1e-5);
            }
            f
        };
        assert_eq!(enumerate(Mode::Real), f);
        assert_ne!(enumerate(Mode::Shuffle(800007)).shared(), f.shared());
        assert_eq!(enumerate(Mode::Tight(800007)).shared(), f.shared());
        let single = prepare(&g, &events[4..], 2024).evaluate(Mode::Real)[i];
        assert_eq!(single, single.shared());
        let full = p.moments(&p.depths, false)[0];
        let shared = p.moments(&p.depths, true)[0];
        let observed = sub(full.age[1].response, shared.age[1].response);
        let mut actual = [0.; 3];
        for j in [0, 2] {
            let dp = sub(p.rows[j].point, p.rows[j + 1].point);
            actual = add(actual, scale(dp, 0.5 * (p.depths[j] - p.depths[j + 1])));
        }
        assert!(norm(sub(actual, observed)) < 1e-10);
    }

    #[test]
    fn local_tile_uses_spherical_basis_and_original_clipping() {
        let f = Field {
            depth: 48.,
            east: 0.5,
            north: -0.125,
            rise: 12.,
            shared_depth: 41.,
            shared_east: 0.25,
            shared_north: 0.125,
            shared_rise: -6.,
            ..Default::default()
        }
        .contrast();
        let origin = [23., 8.];
        let delta = [50., -26.];
        let target = f.tile(origin, delta);
        let start = f.at(origin);
        assert_eq!(target, f.at([73., -18.]));
        assert_ne!(target, start);
        assert_eq!(target.shared(), f.shared().tile(origin, delta));
        let [lat, lon] = offset(71., 179.9, 73., -18.);
        assert!(lon < 0.);
        let [x, y, q] = basis(enu(71., 179.9), unit(lat, lon));
        assert!((f64::from(target.depth) - (48. + 50. * x - 12.5 * y + 12. * q)).abs() < 1e-5);
        assert!(
            (f64::from(target.shared_depth) - (41. + 25. * x + 12.5 * y - 6. * q)).abs() < 1e-5
        );
        let dx = (f.at([73.25, -18.]).depth - f.at([72.75, -18.]).depth) / 0.5;
        let dy = (f.at([73., -17.75]).depth - f.at([73., -18.25]).depth) / 0.5;
        assert!((target.east - dx).abs() < 5e-5 && (target.north - dy).abs() < 5e-5);
        let low = Field {
            depth: 0.,
            excess: -15.,
            east: 0.5,
            ..Default::default()
        };
        assert_eq!(low.at([12., 0.]).depth, 0.);
        assert!((low.at([50., 0.]).depth - 10.).abs() < 0.001);
        let high = Field {
            depth: 700.,
            excess: 15.,
            east: 0.5,
            ..Default::default()
        };
        assert_eq!(high.at([12., 0.]).depth, 700.);
        assert!((high.at([-50., 0.]).depth - 690.).abs() < 0.001);
    }

    #[test]
    fn reporting_smoother_includes_default_only_cells_without_fitting_them() {
        let g = Grid::new(48);
        let i = g.index(-12., 21.);
        let j = g.index(12., 11.);
        let rows = vec![
            event(2019, g.latlon[i], 10.),
            event(2019, g.latlon[j], 22.),
            event(2023, g.latlon[i], 80.),
        ];
        let before = prepare(&g, &rows, 2023);
        let r = before.evaluate(Mode::Real);
        assert_eq!(r[i].support, 0.);
        assert_eq!(r[i].pinned_share, 5. / 9.);
        assert_eq!(r[j].pinned_share, 4. / 9.);
        assert_eq!(r[j].depth, 22.);
        assert_eq!(before.depths, vec![22.]);
    }
}
