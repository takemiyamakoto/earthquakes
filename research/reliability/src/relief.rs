//! Historical shape features from whole-cell kernels. Kernel membership and
//! weights are constant within each contributing cell. There is no sampling:
//! both nulls preserve the entire weighted depth histogram at every site.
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

#[derive(Clone, Copy, Default, Debug)]
pub struct Field {
    /// Fitted center depth and weighted raw depth SD in km, positive down.
    pub depth: f32,
    pub spread: f32,
    /// Gradient in km per km. Rotations preserve the dip.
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
}

struct Row {
    point: V3,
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
    size: usize,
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
    for e in history.iter().take_while(|e| e.year < issue) {
        let Some(z) = e.depth else { continue };
        if e.year < 1973 || e.mag < 4. || !(0. ..=700.).contains(&z) || pinned(z) {
            continue;
        }
        let cell = grid.index(e.lat, e.lon);
        let [a, b] = grid.latlon[cell];
        let quadrant =
            usize::from((e.lon - b + 180.).rem_euclid(360.) >= 180.) + 2 * usize::from(e.lat >= a);
        let key = cell * STRATA + 2 * ((e.year - 1970) as usize / 10) + usize::from(e.mag >= 4.8);
        points.push((
            key,
            z,
            Row {
                point: unit(e.lat, e.lon),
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
    for group in points.chunk_by(|a, b| a.0 == b.0) {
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
        grid.near(lat, lon, 150., |j, d| {
            let id = ids[j];
            if id == usize::MAX {
                return;
            }
            let w = (-0.5 * (d / H).powi(2)).exp();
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
    Prepared {
        size: grid.len(),
        depths,
        rows,
        groups,
        cells,
        links,
        patches,
    }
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
    pub fn evaluate(&self, mode: Mode) -> Vec<Field> {
        let depths = self.assigned(mode);
        let moments: Vec<_> = self
            .cells
            .iter()
            .map(|cell| {
                let mut s = Summary::default();
                for j in cell.range.clone() {
                    let p = &self.rows[j];
                    let z = depths[j];
                    s.band[usize::from(z >= 60.)].push(p.point, z);
                    s.age[p.era].push(p.point, z);
                }
                s
            })
            .collect();
        let mut fields = vec![Field::default(); self.size];
        for patch in &self.patches {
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
            let mut east = beta[0] / H;
            let mut north = beta[1] / H;
            if let Mode::Rotate(seed) = mode {
                let mut rng = Rng::new(seed ^ ((patch.index as u64) << 32));
                let (a, b) = (std::f64::consts::TAU * rng.unit()).sin_cos();
                (east, north) = (east * b - north * a, east * a + north * b);
            }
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
            fields[patch.index] = Field {
                depth: (patch.avg - dot(beta, patch.mean)).clamp(0., 700.) as f32,
                spread: patch.variance.sqrt() as f32,
                east: east as f32,
                north: north as f32,
                bend: (beta[2] / (30. + beta[2].abs())) as f32,
                crossing: crossing as f32,
                neighbor: neighbor as f32,
                mask_azimuth: false,
                density: patch.density as f32,
                support: support as f32,
                reliability: (support / (1. + residual / 900.)) as f32,
            };
        }
        fields
    }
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
        for mode in [Mode::Shuffle(800001), Mode::Tight(800001)] {
            for (a, b) in actual.iter().zip(p.evaluate(mode)) {
                assert_eq!(
                    (a.support, a.density, a.spread),
                    (b.support, b.density, b.spread)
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
    fn east_dip_wraps_and_rotation_keeps_size() {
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
        let b = p.evaluate(Mode::Rotate(3))[i];
        assert!((a.east - 0.25).abs() < 0.025 && (a.north + 0.14).abs() < 0.025);
        assert_ne!(a.east, b.east);
        assert!((a.east.hypot(a.north) - b.east.hypot(b.north)).abs() < 1e-6);
        assert_eq!((a.depth, a.bend, a.crossing), (b.depth, b.bend, b.crossing));
        let before = a.neighbor;
        assert!(before > 0.);
        rows.retain(|e| g.index(e.lat, e.lon) != i);
        let c = prepare(&g, &rows, 2024).evaluate(Mode::Real)[i];
        assert_eq!(before, c.neighbor);
        assert_eq!(c.density, 0.);
    }
}
