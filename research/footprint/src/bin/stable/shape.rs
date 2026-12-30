//! A smooth approximation to each quadratic volume. Integrate the first
//! two moments analytically before projecting, with no Monte Carlo draws.
use super::*;
use curved_patches::{add, dot, scale, Patch, V3};

pub(super) const LABELS: [&str; D] = [
    "fine vs broad volume",
    "volume vs depth statistics",
    "effective overlapping components",
    "conditional depth",
    "within-component depth spread",
    "between-component depth spread",
    "depth shift under smoothing",
    "intrinsic thickness",
    "bend share of residual variance",
    "projected elongation",
    "persistence",
    "concentration in time",
    "M4.8+ fraction",
    "concentration in space × persistence",
    "concentration in space × depth agreement",
    "reshaping × stable support",
];

#[derive(serde::Deserialize)]
struct Seeds {
    issue: i64,
    seeds: [Vec<Seed>; 2],
}

#[derive(serde::Deserialize)]
struct Seed {
    patch: Patch,
    x: [f64; 15],
}

struct Moments {
    lat: f64,
    lon: f64,
    depth: f64,
    frame: [V3; 3],
    cov: [V3; 3],
    bend: f64,
}

fn moments(p: &Patch) -> Moments {
    let [u, v, n] = p.axes;
    let [a, b] = p.spread;
    let [_, s, t, d, e, f] = p.coef;
    let (xx, xy, yy) = (d * a * a, e * a * b, f * b * b);
    // Centered Gaussian quadratic terms have zero covariance with
    // either linear term. Var(X²) = 2 for a unit normal X.
    let bend = 2. * (xx * xx + yy * yy) + xy * xy;
    let residual = p.sigma * p.sigma + bend;
    let [lat, lon, depth] = geo::geodetic(add(p.surface(0., 0.), scale(n, xx + yy)));
    let [east, north, up] = geo::enu(lat, lon);
    let frame = [east, north, scale(up, -1.)];
    let factors = [
        scale(add(u, scale(n, s)), a),
        scale(add(v, scale(n, t)), b),
        scale(n, residual.sqrt()),
    ];
    let rows = frame.map(|axis| factors.map(|q| dot(axis, q)));
    let cov = rows.map(|r| rows.map(|s| dot(r, s)));
    Moments {
        lat,
        lon,
        depth,
        frame,
        cov,
        bend: bend / (residual + 25.),
    }
}

struct Kernel {
    inverse: [f64; 3],
    slope: [f64; 2],
    variance: f64,
    radius: f64,
    elongation: f64,
}
impl Kernel {
    fn new(c: [V3; 3], width: f64) -> Self {
        let a = c[0][0] + width * width;
        let b = c[0][1];
        let d = c[1][1] + width * width;
        let det = a * d - b * b;
        let inverse = [d / det, -b / det, a / det];
        let [i, j, k] = inverse;
        let [u, v, z] = c[2];
        // Normal conditioning for depth given horizontal position.
        let slope = [i * u + j * v, j * u + k * v];
        let variance = (z - u * slope[0] - v * slope[1]).max(0.);
        let diff = (a - d).hypot(2. * b);
        let radius = 3.5 * ((a + d + diff) * 0.5).sqrt();
        Self {
            inverse,
            slope,
            variance,
            radius,
            elongation: diff / (a + d),
        }
    }
    fn at(&self, x: f64, y: f64) -> (f64, f64) {
        let [i, j, k] = self.inverse;
        let q = i * x * x + 2. * j * x * y + k * y * y;
        let weight = if q <= 3.5 * 3.5 { (-0.5 * q).exp() } else { 0. };
        (weight, x * self.slope[0] + y * self.slope[1])
    }
}

#[derive(Default, Clone)]
struct Cell {
    mass: f64,
    squared: f64,
    first: f64,
    second: f64,
    variance: f64,
    broad: f64,
    broad_depth: f64,
    marks: [f64; 6],
}

fn deposit(g: &Grid, s: &Seed, cells: &mut [Cell]) {
    let p = &s.patch;
    let m = moments(p);
    let fine = Kernel::new(m.cov, 30.);
    let broad = Kernel::new(m.cov, 100.);
    let marks = [
        (p.sigma / 10.).ln_1p(),
        m.bend,
        fine.elongation,
        s.x[8],
        s.x[9],
        s.x[11],
    ];
    let mut samples = vec![];
    let (mut z, mut wide) = (0., 0.);
    g.near(m.lat, m.lon, broad.radius, |i, km| {
        // Resolve the geodesic displacement in the local tangent frame.
        let u = dot(g.centers[i], m.frame[0]);
        let v = dot(g.centers[i], m.frame[1]);
        let scale = km / u.hypot(v).max(1e-12);
        let (x, y) = (scale * u, scale * v);
        let (w, h) = fine.at(x, y);
        let (r, t) = broad.at(x, y);
        z += w;
        wide += r;
        samples.push((i, w, h, r, t));
    });
    assert!(z > 0. && wide > 0.);
    for (i, w, h, r, t) in samples {
        let c = &mut cells[i];
        let f = p.weight * w / z;
        let b = p.weight * r / wide;
        let depth = (m.depth + h).clamp(0., 700.);
        c.mass += f;
        c.squared += f * f;
        c.first += f * depth;
        c.second += f * depth * depth;
        c.variance += f * fine.variance;
        c.broad += b;
        c.broad_depth += b * (m.depth + t).clamp(0., 700.);
        for (v, x) in c.marks.iter_mut().zip(marks) {
            *v += f * x;
        }
    }
}

impl Cell {
    fn row(&self, prior: f64, stats: f64, reshape: f64) -> Row {
        let m = self.mass.max(1e-20);
        let support = self.mass / (self.mass + prior);
        let focal = ((self.mass + prior) / (self.broad + prior)).ln();
        let depth = self.first / m;
        let diffuse = self.broad_depth / self.broad.max(1e-20);
        let within = (self.variance / m).sqrt();
        let between = (self.second / m - depth * depth).max(0.).sqrt();
        let agreement = 20. / 20_f64.hypot(between).hypot(within);
        let count = m * m / self.squared.max(1e-40);
        let [thick, bend, elong, active, burst, large] = self.marks.map(|x| x / m);
        let repeat = (active - burst).tanh();
        let stable = agreement * (1. + repeat) * 0.5;
        [
            focal,
            ((self.mass + prior) / (stats + prior)).ln(),
            support * count.ln_1p(),
            support * (depth / 40.).ln_1p(),
            support * (within / 15.).ln_1p(),
            support * (between / 15.).ln_1p(),
            support * ((depth - diffuse) / 40.).asinh(),
            support * thick,
            support * bend,
            support * elong,
            support * active,
            support * burst,
            support * large,
            support * focal * repeat,
            support * focal * (agreement - 0.5),
            support * reshape * stable,
        ]
    }
}

fn standardize(rows: &mut [Row], p: &[f64]) {
    let sum = p.iter().sum::<f64>();
    for j in 0..D {
        let mean = rows.iter().zip(p).map(|(r, q)| q * r[j]).sum::<f64>() / sum;
        let var = rows
            .iter()
            .zip(p)
            .map(|(r, q)| q * (r[j] - mean).powi(2))
            .sum::<f64>()
            / sum;
        // Guard near-constant columns in the fixed-depth control.
        let divisor = 1.25 * var.sqrt().max(0.05);
        for r in rows.iter_mut() {
            r[j] = ((r[j] - mean) / divisor).clamp(-3., 3.);
            assert!(r[j].is_finite());
        }
    }
}

pub(super) fn build(g: &Grid, w: &inputs::Window, flat: bool) -> Result<Vec<Row>> {
    assert!(w.issue <= ISSUE);
    let path = root().join(format!(".cache/footprint/direct/{}.json", w.issue));
    let data: Seeds = serde_json::from_slice(&std::fs::read(path)?)?;
    assert_eq!(data.issue, w.issue);
    let mut cells = vec![Cell::default(); g.len()];
    for s in &data.seeds[usize::from(flat)] {
        deposit(g, s, &mut cells);
    }
    let prior = 1. / g.len() as f64;
    let mut rows: Vec<_> = cells
        .iter()
        .enumerate()
        .map(|(i, c)| c.row(prior, w.stats[i], w.x[2][i][1]))
        .collect();
    standardize(&mut rows, &w.stats);
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tilt_predicts_depth_and_smoothing_weakens_it() {
        let cov = [[2500., 0., 1000.], [0., 400., 0.], [1000., 0., 500.]];
        let fine = Kernel::new(cov, 30.);
        let broad = Kernel::new(cov, 100.);
        assert!(fine.at(40., 0.).1 > broad.at(40., 0.).1);
        assert!(fine.at(-40., 0.).1 < 0.);
        assert!(fine.variance < broad.variance);
        assert_eq!(fine.at(1000., 0.).0, 0.);
    }
    #[test]
    fn curved_moments_and_mass_at_dateline() {
        let s = Seed {
            patch: Patch {
                origin: geo::ecef(0., 179.95, 50.),
                axes: geo::enu(0., 179.95),
                spread: [50., 20.],
                sigma: 5.,
                weight: 0.8,
                n: 60.,
                coef: [0., 0., 0., -0.002, 0., 0.],
            },
            x: [0.; 15],
        };
        let m = moments(&s.patch);
        assert!((m.depth - 55.).abs() < 1e-8);
        assert!((m.cov[2][2] - 75.).abs() < 1e-8);
        let g = Grid::new(240);
        let mut cells = vec![Cell::default(); g.len()];
        deposit(&g, &s, &mut cells);
        assert!((cells.iter().map(|c| c.mass).sum::<f64>() - 0.8).abs() < 1e-10);
        assert!((cells.iter().map(|c| c.broad).sum::<f64>() - 0.8).abs() < 1e-10);
        assert!(cells[g.index(0., -179.9)].mass > 0.);
        assert!(cells[g.index(0., 179.9)].mass > 0.);
    }
    #[test]
    fn unsupported_cells_and_constant_columns_are_finite() {
        let row = Cell::default().row(0.1, 0.2, 1.);
        let mut rows = vec![row; 2];
        standardize(&mut rows, &[0.5, 0.5]);
        assert_eq!(rows, vec![[0.; D]; 2]);
    }
}
