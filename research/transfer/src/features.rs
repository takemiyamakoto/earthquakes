//! Equal-area quadrature of curved sheets over global cells and cap tiles.
//! Directions point from a cell center (or sequence start) to each sample.
//! Only the start position enters the cap design.
use crate::{
    geo,
    geometry::{Field, Sheet},
    grid::Grid,
    sequences::Case,
    Event,
};
use curved_patches::{add, dot, V3};
use std::f64::consts::TAU;

pub type Raw = [f32; 16];
pub const NAMES: [&str; 16] = [
    "signed depth change",
    "extra distance along curved sheet",
    "along gradient vs along contour",
    "local steepness",
    "signed bend times distance",
    "proximity of nonparallel sheets",
    "depth agreement with neighboring sheets",
    "depth and slope agreement with neighboring sheets",
    "absolute depth change by branch",
    "source to midpoint to destination continuity",
    "broad absolute depth change",
    "broad gradient alignment",
    "broad steepness",
    "split sample stability",
    "stability weighted alignment",
    "stability weighted continuity",
];

// East and north kilometers in the tangent frame of a fitted cell.
fn project([lat, lon]: [f64; 2], p: V3) -> [f64; 2] {
    let [e, n, u] = geo::enu(lat, lon);
    let (x, y) = (dot(p, e), dot(p, n));
    let scale = geo::arc(u, p) / x.hypot(y).max(1e-15);
    [x * scale, y * scale]
}

#[derive(Clone, Copy)]
struct Frame {
    x: [f32; 2],
    dir: [f32; 2],
    half_r2: f32,
}

impl Frame {
    fn new(center: [f64; 2], start: V3, end: V3) -> (Self, f32) {
        let [x, y] = project(center, end);
        let [a, b] = project(center, start);
        let length = (x - a).hypot(y - b);
        let k = length.max(1e-12).recip();
        (
            Self {
                x: [x as f32, y as f32],
                dir: [((x - a) * k) as f32, ((y - b) * k) as f32],
                half_r2: (0.5 * (x * x + y * y)) as f32,
            },
            length as f32,
        )
    }
}

#[derive(Clone, Copy)]
struct Site {
    here: Frame,
    neighbor: u32,
    there: Frame,
    distance: f32,
    destination: u32,
    middle: u32,
    via: Frame,
}

impl Site {
    fn new(grid: &Grid, cell: usize, start: V3, [lat, lon]: [f64; 2]) -> Self {
        let end = geo::unit(lat, lon);
        let center = grid.latlon[cell];
        let (here, distance) = Frame::new(center, start, end);
        let destination = grid.index(lat, lon);
        let mut other = destination;
        // If both points are inside the same footprint, compare with the
        // next cell in the radial direction. Never count a fit as its own
        // neighbor. Evaluate both continuations at precisely the same site.
        if other == cell {
            let [mut x, mut y] = here.x.map(f64::from);
            if x.hypot(y) < 1e-8 {
                [x, y] = here.dir.map(f64::from);
            }
            let step = grid.km() / x.hypot(y).max(1e-12);
            let [a, b] = geo::offset(center[0], center[1], x * step, y * step);
            other = grid.index(a, b);
        }
        let (there, _) = Frame::new(grid.latlon[other], start, end);
        // The direction of the summed unit vectors is the great-circle
        // midpoint, including when the segment crosses longitude 180.
        let [x, y, z] = add(start, end);
        let middle = grid.index(z.atan2(x.hypot(y)).to_degrees(), y.atan2(x).to_degrees());
        let via = if middle == cell {
            here
        } else if middle == other {
            there
        } else {
            Frame::new(grid.latlon[middle], start, end).0
        };
        Self {
            here,
            distance,
            neighbor: other as u32,
            there,
            destination: destination as u32,
            middle: middle as u32,
            via,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Stencil {
    cell: u32,
    sites: [Site; 4],
}

// Midpoints of the four equal-area subtiles in the relevant coordinates.
const QUARTERS: [[f64; 2]; 4] = [[0.25, 0.25], [0.25, 0.75], [0.75, 0.25], [0.75, 0.75]];

pub fn globe(grid: &Grid) -> Vec<Stencil> {
    let mut out = Vec::with_capacity(grid.len());
    while out.len() < grid.len() {
        let first = out.len();
        let lat = grid.latlon[first][0];
        let width = grid.latlon[first..].partition_point(|p| p[0] == lat);
        // Global grid rings partition sin(latitude) in proportion to the
        // number of cells. This also handles both polar rings.
        for j in 0..width {
            let cell = first + j;
            let sites = QUARTERS.map(|[a, b]| {
                let sin_lat = 2. * (first as f64 + a * width as f64) / grid.len() as f64 - 1.;
                let lon = 360. * (j as f64 + b) / width as f64 - 180.;
                Site::new(
                    grid,
                    cell,
                    grid.centers[cell],
                    [sin_lat.asin().to_degrees(), lon],
                )
            });
            out.push(Stencil {
                cell: cell as u32,
                sites,
            });
        }
    }
    out
}

pub fn caps(grid: &Grid, cases: &[Case], targets: &[Event]) -> Vec<Stencil> {
    let mut out = Vec::with_capacity(100 * cases.len());
    for case in cases {
        let source = &targets[case.source];
        assert_eq!(case.cell, grid.index(source.lat, source.lon));
        cap(grid, case.cell, source.lat, source.lon, &mut out);
    }
    out
}

fn cap(grid: &Grid, cell: usize, lat: f64, lon: f64, out: &mut Vec<Stencil>) {
    let start = geo::unit(lat, lon);
    let scale = (100. / (2. * geo::R)).sin();
    for ring in 0..5 {
        let first = 4 * ring * ring;
        let k = 4 + 8 * ring;
        for j in 0..k {
            let sites = QUARTERS.map(|[a, b]| {
                // Area from cap center is proportional to sin²(r/2R).
                let fraction = (first as f64 + a * k as f64) / 100.;
                let r = 2. * geo::R * (scale * fraction.sqrt()).asin();
                let (e, n) = (TAU * (j as f64 + b) / k as f64).sin_cos();
                let position = geo::offset(lat, lon, e * r, n * r);
                Site::new(grid, cell, start, position)
            });
            out.push(Stencil {
                cell: cell as u32,
                sites,
            });
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Local {
    z: f32,
    gx: f32,
    gy: f32,
    rate: f32,
}

impl Local {
    #[inline(always)]
    fn at(frame: Frame, z: f32, slope: [f32; 2], bend: f32) -> Self {
        let [x, y] = frame.x;
        let gx = slope[0] + bend * x;
        let gy = slope[1] + bend * y;
        Self {
            z: z + slope[0] * x + slope[1] * y + bend * frame.half_r2,
            gx,
            gy,
            rate: frame.dir[0] * gx + frame.dir[1] * gy,
        }
    }
    // The radial quadratic is exactly quadratic along a straight line in
    // its tangent frame. Move backwards from the endpoint by d kilometers.
    #[inline(always)]
    fn back(self, bend: f32, d: f32) -> [f32; 2] {
        [
            self.z - d * (self.rate - 0.5 * d * bend),
            self.rate - d * bend,
        ]
    }
}

// Compact biweight on discrepancies, equal to one at a perfect join.
#[inline(always)]
fn join(x: f32) -> f32 {
    let q = (1. - x * x).max(0.);
    q * q
}

#[inline(always)]
fn compatible(a: [f32; 2], b: [f32; 2]) -> f32 {
    join((a[0] - b[0]) / 30.) * join((a[1] - b[1]) / 0.6)
}

// Integrate over the historical branches on both sides of a transition,
// with the *same* middle branch used at entry and exit. Each local sheet
// contributes its support exactly once. Repeated cells are one segment.
fn route(s: &Site, source: u32, fields: &[Field], local: [Local; 2], support: [f32; 2]) -> f32 {
    if s.middle == source && s.destination == source {
        return support[0] + support[1];
    }
    let start = &fields[source as usize].sheets;
    let end = &fields[s.destination as usize].sheets;
    let split = s.middle != source && s.middle != s.destination;
    let d = if split {
        0.25 * s.distance
    } else {
        0.5 * s.distance
    };
    let other = if source == s.destination {
        s.here
    } else {
        s.there
    };
    let terminal =
        |sheet: Sheet| Local::at(other, sheet.z, sheet.slope, sheet.bend).back(sheet.bend, d);
    let initial = |j: usize| local[j].back(start[j].bend, if split { 3. * d } else { d });
    let mut sum = 0.;
    if !split {
        for &b in end {
            let w = b.reliability * b.weight;
            if w <= 0. {
                continue;
            }
            let q = terminal(b);
            for j in 0..2 {
                if support[j] > 0. {
                    sum += support[j] * w * compatible(initial(j), q);
                }
            }
        }
        return sum;
    }
    for &m in &fields[s.middle as usize].sheets {
        let w = m.weight * m.reliability;
        if w <= 0. {
            continue;
        }
        let mid = Local::at(s.via, m.z, m.slope, m.bend);
        let entry = mid.back(m.bend, 3. * d);
        let exit = mid.back(m.bend, d);
        let mut left = 0.;
        let mut right = 0.;
        for j in 0..2 {
            if support[j] > 0. {
                left += support[j] * compatible(initial(j), entry);
            }
            let b = end[j];
            if b.weight > 0. {
                right += b.weight * b.reliability * compatible(exit, terminal(b));
            }
        }
        sum += w * left * right;
    }
    sum
}

impl Stencil {
    pub fn raw(&self, fields: &[Field]) -> Raw {
        self.integrate(fields, |v| v)
    }
    // Apply the full nonlinear basis at each site before averaging.
    #[inline]
    pub fn integrate<const N: usize>(
        &self,
        fields: &[Field],
        transform: impl Fn(Raw) -> [f32; N],
    ) -> [f32; N] {
        let field = &fields[self.cell as usize];
        let sheets = &field.sheets;
        let broad = field.broad;
        let reliability = |i: usize| sheets[i].weight * sheets[i].reliability;
        let w = [reliability(0), reliability(1)];
        if w[0] + w[1] + broad.reliability <= 0. {
            return transform([0.; 16]);
        }
        let mut result = [0.; N];
        for s in &self.sites {
            let mut out = [0.; 16];
            let mut local = [Local::default(); 2];
            for j in 0..2 {
                if w[j] <= 0. {
                    continue;
                }
                let f = &sheets[j];
                let a = Local::at(s.here, f.z, f.slope, f.bend);
                local[j] = a;
                // Along the straight horizontal path the fitted sheet's
                // derivative varies linearly. Integrate the length of
                // the lifted path by two-point Gauss-Legendre quadrature.
                let turn = f.bend * s.distance;
                let mean = a.rate - 0.5 * turn;
                let dz = mean * s.distance;
                let speed = |g: f32| (1. + g * g).sqrt();
                let delta = turn * 0.28867513;
                let cost = s.distance * (0.5 * (speed(mean - delta) + speed(mean + delta)) - 1.);
                let g2 = a.gx * a.gx + a.gy * a.gy;
                let h = w[j] / (g2 + 0.04);
                out[0] += w[j] * dz / (15. + dz.abs());
                out[1] += w[j] * cost / (5. + cost);
                out[2] += h * (2. * a.rate * a.rate - g2);
                out[3] += h * g2;
                out[4] += w[j] * turn / (0.2 + turn.abs());
                out[8] += w[j] * dz.abs() / (15. + dz.abs());
            }
            if w[0] * w[1] > 0. {
                // Distinct slopes and small separation provide evidence
                // of proximity to a crossing. Parallel sheets score zero.
                let [a, b] = local;
                let dx = a.gx - b.gx;
                let dy = a.gy - b.gy;
                let g2 = dx * dx + dy * dy;
                let dz = (a.z - b.z) * (1. / 30.);
                out[5] += 4. * w[0] * w[1] * g2 / (0.04 + g2 + dz * dz);
            }
            if w[0] + w[1] > 0. {
                out[9] = route(s, self.cell, fields, local, w);
            }
            if broad.reliability > 0. {
                let a = Local::at(s.here, broad.z, broad.slope, broad.bend);
                let dz = s.distance * (a.rate - 0.5 * broad.bend * s.distance).abs();
                let g2 = a.gx * a.gx + a.gy * a.gy;
                let h = broad.reliability / (g2 + 0.04);
                out[10] = broad.reliability * dz / (15. + dz);
                out[11] = h * (2. * a.rate * a.rate - g2);
                out[12] = h * g2;
            }
            out[13] = field.stability;
            out[14] = field.stability * out[2];
            out[15] = field.stability * out[9];
            if s.neighbor != self.cell {
                for neighbor in &fields[s.neighbor as usize].sheets {
                    let support = neighbor.weight * neighbor.reliability;
                    if support <= 0. {
                        continue;
                    }
                    let b = Local::at(s.there, neighbor.z, neighbor.slope, neighbor.bend);
                    // Marginalize over both possible sheet identities on each
                    // side. No branch is chosen by any observed target depth.
                    for j in 0..2 {
                        let dz = (local[j].z - b.z) * (1. / 30.);
                        let slope = (local[j].rate - b.rate) * (1. / 0.6);
                        let overlap = support * w[j] * join(dz);
                        out[6] += overlap;
                        out[7] += overlap * join(slope);
                    }
                }
            }
            for (a, b) in result
                .iter_mut()
                .zip(transform(out.map(|v| v.clamp(-1., 1.))))
            {
                *a += b;
            }
        }
        result.map(|v| 0.25 * v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(z: f32, east: f32) -> Sheet {
        Sheet {
            z,
            slope: [east, 0.],
            bend: 0.,
            weight: 1.,
            reliability: 1.,
        }
    }

    fn eastward() -> Stencil {
        let here = Frame {
            x: [20., 0.],
            dir: [1., 0.],
            half_r2: 200.,
        };
        let there = Frame {
            x: [-20., 0.],
            ..here
        };
        Stencil {
            cell: 0,
            sites: [Site {
                here,
                there,
                distance: 20.,
                neighbor: 1,
                destination: 1,
                middle: 0,
                via: here,
            }; 4],
        }
    }

    #[test]
    fn signed_depth_and_quadratic_path_cost() {
        let mut fields = [Field::default(); 2];
        let s = eastward();
        assert_eq!(s.raw(&fields), [0.; 16]);
        fields[0].sheets[0] = Sheet {
            bend: 0.02,
            ..sheet(20., 0.)
        };
        let a = s.raw(&fields);
        // z(t) = 20 + 0.01 t². At t=20, depth increases by 4 km
        // and the lifted path exceeds 20 km by about 0.52 km.
        assert!((a[0] - 4. / 19.).abs() < 1e-6);
        assert!((a[1] - 0.52 / 5.52).abs() < 0.001);
        assert!(a[2] > 0. && a[3] > 0. && a[4] > 0.);
        fields[0].sheets[0].bend = -0.02;
        let b = s.raw(&fields);
        assert_eq!((b[0], b[1], b[4]), (-a[0], a[1], -a[4]));
        fields[0].sheets[0] = Sheet {
            slope: [0., 1.],
            ..sheet(20., 0.)
        };
        let c = s.raw(&fields);
        assert!(c[2] < 0.);
        assert_eq!(c[1], 0.);
    }

    #[test]
    fn crossing_is_label_invariant_and_parallel_sheets_score_zero() {
        let mut fields = [Field::default(); 2];
        fields[0].sheets = [sheet(10., 0.5), sheet(30., -0.5)].map(|s| Sheet { weight: 0.5, ..s });
        let s = eastward();
        let a = s.raw(&fields);
        assert!(a[5] > 0.95);
        fields[0].sheets.swap(0, 1);
        assert_eq!(a, s.raw(&fields));
        fields[0].sheets[0].slope = [0.5, 0.];
        assert_eq!(s.raw(&fields)[5], 0.);
    }

    #[test]
    fn matching_depth_and_gradient_matter_separately_at_join() {
        let mut fields = [Field::default(); 2];
        fields[0].sheets[0] = sheet(10., 0.5);
        fields[1].sheets[0] = sheet(30., 0.5);
        let s = eastward();
        assert_eq!(&s.raw(&fields)[6..8], &[1., 1.]);
        fields[1].sheets[0] = sheet(10., -0.5);
        assert_eq!(&s.raw(&fields)[6..8], &[1., 0.]);
        fields[1].sheets[0] = sheet(110., -0.5);
        assert_eq!(&s.raw(&fields)[6..8], &[0., 0.]);
    }

    #[test]
    fn opposed_subpoints_do_not_cancel_in_the_nonlinear_basis() {
        let mut s = eastward();
        for point in &mut s.sites[2..] {
            point.here.x[0] *= -1.;
            point.here.dir[0] *= -1.;
        }
        let mut fields = [Field::default(); 2];
        fields[0].sheets[0] = sheet(100., 0.5);
        fields[0].broad = sheet(100., 0.25);
        fields[0].stability = 0.3;
        let v = s.raw(&fields);
        assert_eq!(v[0], 0.);
        assert!((v[8] - 0.4).abs() < 1e-6);
        assert!((v[10] - 0.25).abs() < 1e-6);
        assert!((v[14] - 0.3 * v[2]).abs() < 1e-6);
        let [m] = s.integrate(&fields, |r| [r[0].abs()]);
        assert!((m - 0.4).abs() < 1e-6);
    }

    #[test]
    fn continuity_uses_one_middle_branch_at_both_joins() {
        let mut fields = [Field::default(); 3];
        fields[0].sheets[0] = sheet(60., 0.);
        fields[1].sheets[0] = sheet(60., 0.);
        fields[0].stability = 0.8;
        let mut s = eastward();
        assert_eq!(s.raw(&fields)[9], 1.);
        for p in &mut s.sites {
            p.middle = 2;
        }
        assert_eq!(s.raw(&fields)[9], 0.);
        fields[2].sheets[0] = sheet(60., 0.);
        let v = s.raw(&fields);
        assert_eq!(v[9], 1.);
        assert_eq!(v[15], 0.8);
        fields[1].sheets[0] = sheet(160., 0.);
        fields[2].sheets = [sheet(60., 0.), sheet(160., 0.)].map(|a| Sheet { weight: 0.5, ..a });
        // A route allowed to switch branches at no cost would still join.
        assert_eq!(s.raw(&fields)[9], 0.);
        fields[2].sheets.swap(0, 1);
        assert_eq!(s.raw(&fields)[9], 0.);
    }

    #[test]
    fn globe_and_cap_sites_are_finite_at_poles_and_dateline() {
        let grid = Grid::new(48);
        let stencils = globe(&grid);
        assert_eq!(stencils.len(), grid.len());
        for (i, s) in stencils.iter().enumerate() {
            assert_eq!(s.cell as usize, i);
            for site in s.sites {
                assert!(site.distance > 0. && f64::from(site.distance) < grid.km());
                assert!((site.neighbor as usize) < grid.len());
            }
        }
        let grid = Grid::new(240);
        for (lat, lon) in [(0., 179.999), (89.99, -179.99), (-89.99, 0.)] {
            let mut out = vec![];
            let i = grid.index(lat, lon);
            cap(&grid, i, lat, lon, &mut out);
            assert_eq!(out.len(), 100);
            for s in out {
                for site in s.sites {
                    assert!(site.distance > 0. && site.distance < 100.01);
                    assert!((site.middle as usize) < grid.len());
                    assert!((site.destination as usize) < grid.len());
                    let [x, y] = site.here.dir;
                    assert!((x * x + y * y - 1.).abs() < 1e-5);
                }
            }
        }
    }
}
