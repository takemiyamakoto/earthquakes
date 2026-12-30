//! Exposure-weighted partitions and partialling out the whole linear space.
use crate::{
    archive::{Row, Vector, D},
    search::{self, Basis, Family},
};
use serde::{Deserialize, Serialize};
type Group = (Vector, f64);
const P: usize = D + 1;
type Slope = [f64; P];
type Hess = [[f64; P]; P];
#[derive(Clone, Serialize, Deserialize)]
pub struct Model {
    pub rows: usize,
    pub events: u64,
    pub expected: f64,
    center: Vector,
    sd: Vector,
    beta: Slope,
    objective: Vec<f64>,
    extra: Vec<[Extension; 2]>,
}
#[derive(Clone, Serialize, Deserialize)]
struct Extension {
    basis: Feature,
    alpha: Vec<f64>,
    remove: Slope,
}
#[derive(Clone, Serialize, Deserialize)]
enum Feature {
    Cart(Cart, usize),
    Makoto(Basis),
}
#[derive(Clone, Serialize, Deserialize)]
enum Cart {
    Leaf(usize),
    Fork(usize, f64, Box<Cart>, Box<Cart>),
}
impl Cart {
    // Standard squared-error CART with at least 8 training groups per leaf.
    fn grow(data: &[Group], mut a: Vec<usize>, depth: usize, width: &mut usize) -> Self {
        let mut best = (0., 0, 0.);
        if depth > 0 && a.len() >= 16 {
            let total = a.iter().map(|&i| data[i].1).sum::<f64>();
            let n = a.len() as f64;
            for k in 0..D {
                a.sort_unstable_by(|&i, &j| data[i].0[k].total_cmp(&data[j].0[k]).then(i.cmp(&j)));
                let mut s = 0.;
                for j in 1..a.len() {
                    s += data[a[j - 1]].1;
                    if j < 8 || a.len() - j < 8 {
                        continue;
                    }
                    let t = data[a[j - 1]].0[k];
                    let u = data[a[j]].0[k];
                    if (t - u).abs() <= 1e-12 {
                        continue;
                    }
                    let value =
                        s * s / j as f64 + (total - s).powi(2) / (n - j as f64) - total * total / n;
                    if value > best.0 {
                        best = (value, k, (t + u) * 0.5);
                    }
                }
            }
        }
        if best.0 < 1e-10 {
            let slot = *width;
            *width += 1;
            return Self::Leaf(slot);
        }
        let (_, k, t) = best;
        let (l, r) = a.into_iter().partition(|&i| data[i].0[k] <= t);
        Self::Fork(
            k,
            t,
            Box::new(Self::grow(data, l, depth - 1, width)),
            Box::new(Self::grow(data, r, depth - 1, width)),
        )
    }
    fn leaf(&self, z: &Vector) -> usize {
        match self {
            Self::Leaf(i) => *i,
            Self::Fork(k, t, l, r) => if z[*k] <= *t { l } else { r }.leaf(z),
        }
    }
}
impl Feature {
    fn find(method: usize, g: &[Group]) -> Self {
        if method == 0 {
            let mut width = 0;
            let tree = Cart::grow(g, (0..g.len()).collect(), 3, &mut width);
            Self::Cart(tree, width)
        } else {
            Self::Makoto(search::discover(
                [Family::Tree, Family::Geometry, Family::Deep][method - 1],
                g,
            ))
        }
    }
    fn n(&self) -> usize {
        match self {
            Self::Cart(_, w) => *w,
            Self::Makoto(b) => b.width(),
        }
    }
    fn values(&self, z: &Vector) -> [f64; 8] {
        let mut x = [0.; 8];
        match self {
            Self::Cart(t, _) => x[t.leaf(z)] = 1.,
            Self::Makoto(b) => b.eval(z, &mut x),
        }
        x
    }
}
fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
fn solve<const K: usize>(mut h: [[f64; K]; K], mut rhs: [f64; K]) -> [f64; K] {
    for i in 0..K {
        for j in 0..=i {
            for k in 0..j {
                h[i][j] -= h[i][k] * h[j][k];
            }
            if i == j {
                assert!(h[i][j] > 0.);
                h[i][j] = h[i][j].sqrt();
            } else {
                h[i][j] /= h[j][j];
            }
        }
        for j in 0..i {
            rhs[i] -= h[i][j] * rhs[j];
        }
        rhs[i] /= h[i][i];
    }
    for i in (0..K).rev() {
        for j in i + 1..K {
            rhs[i] -= h[j][i] * rhs[j];
        }
        rhs[i] /= h[i][i];
    }
    rhs
}
fn slopes(z: &Vector) -> Slope {
    let mut a = [1.; P];
    a[1..].copy_from_slice(z);
    a
}
fn cap(x: f64) -> f64 {
    x.clamp(-0.8, 0.8)
}
fn outer(h: &mut Hess, x: &Slope, w: f64) {
    for i in 0..P {
        let a = x[i] * w;
        for j in 0..=i {
            h[i][j] += a * x[j];
        }
    }
}
impl Model {
    fn z(&self, r: &Row) -> Vector {
        std::array::from_fn(|i| ((r.x[i] as f64 - self.center[i]) / self.sd[i]).clamp(-4., 4.))
    }
    fn base(rows: &[Row]) -> Self {
        let mut m = Self {
            rows: rows.len(),
            events: 0,
            expected: 0.,
            center: [0.; D],
            sd: [0.; D],
            beta: [0.; P],
            objective: vec![],
            extra: vec![],
        };
        for r in rows {
            m.expected += r.mu;
            m.events += r.y as u64;
            for j in 0..D {
                let x = r.x[j] as f64;
                m.center[j] += r.mu * x;
                m.sd[j] += r.mu * x * x;
            }
        }
        for j in 0..D {
            m.center[j] /= m.expected;
            m.sd[j] = (m.sd[j] / m.expected - m.center[j].powi(2))
                .max(1e-12)
                .sqrt();
        }
        let mut h = [[0.; P]; P];
        for r in rows {
            outer(&mut h, &slopes(&m.z(r)), r.mu);
        }
        for j in 0..P {
            h[j][j] += 120.;
        }
        let mut b = m.beta;
        let mut best = f64::NEG_INFINITY;
        for _ in 0..18 {
            let mut val = -60. * dot(&b, &b);
            let mut g = b.map(|v| -120. * v);
            for r in rows {
                let x = slopes(&m.z(r));
                let eta = dot(&x, &b);
                let mu = r.mu * cap(eta).exp();
                val += r.y as f64 * cap(eta) - (mu - r.mu);
                if eta == cap(eta) {
                    let delta = r.y as f64 - mu;
                    for j in 0..P {
                        g[j] += x[j] * delta;
                    }
                }
            }
            if val < best {
                for j in 0..P {
                    b[j] = (b[j] + m.beta[j]) / 2.;
                }
                continue;
            }
            m.beta = b;
            m.objective.push(val);
            if val - best < 1e-6 {
                break;
            }
            best = val;
            let delta = solve(h, g);
            for j in 0..P {
                b[j] += delta[j];
            }
        }
        m
    }
}
// Each recursive split divides fitted mass exactly. Only the boundary
// observation can be fractional; it keeps the same fraction of its label.
#[derive(Clone, Copy)]
struct Piece {
    index: u32,
    key: f32,
    weight: f64,
}
fn partition(
    m: &Model,
    rows: &[Row],
    mu: &[f64],
    mut items: Vec<Piece>,
    axes: &[usize],
    total: f64,
    g: &mut Vec<Group>,
) {
    if axes.is_empty() {
        let mut z = [0.; D];
        let mut y = 0.;
        let mut w = 0.;
        for p in items {
            let i = p.index as usize;
            let r = &rows[i];
            let v = m.z(r);
            w += p.weight;
            y += r.y as f64 * (p.weight / mu[i]);
            for k in 0..D {
                z[k] += v[k] * p.weight;
            }
        }
        assert!((w / total - 1.).abs() < 1e-6);
        g.push((z.map(|v| v / w), ((y + 2.) / (w + 2.)).ln().clamp(-2., 2.)));
        return;
    }
    let k = axes[0];
    for a in &mut items {
        a.key = rows[a.index as usize].x[k];
    }
    let (mut start, mut end, mut target) = (0, items.len(), total / 2.);
    let (pos, f) = loop {
        let mid = (end + start) / 2;
        let (l, p, _) = items[start..end].select_nth_unstable_by(mid - start, |a, b| {
            a.key.total_cmp(&b.key).then(a.index.cmp(&b.index))
        });
        let w = l.iter().map(|p| p.weight).sum::<f64>();
        if target < w && mid > start {
            end = mid;
        } else if target > w + p.weight && mid + 1 < end {
            start = mid + 1;
            target -= w + p.weight;
        } else {
            break (mid, (target - w).clamp(0., p.weight));
        }
    };
    let mut middle = items[pos];
    let mut right = items.split_off(pos);
    if f > 0. {
        middle.weight = f;
        items.push(middle);
    }
    right[0].weight -= f;
    if right[0].weight <= 0. {
        right.swap_remove(0);
    }
    partition(m, rows, mu, items, &axes[1..], total / 2., g);
    partition(m, rows, mu, right, &axes[1..], total / 2., g);
}
fn groups(m: &Model, rows: &[Row], mu: &[f64], axes: &[usize]) -> Vec<Group> {
    let items = mu
        .iter()
        .enumerate()
        .filter(|&(_, &w)| w > 0.)
        .map(|(i, &w)| Piece {
            index: i as u32,
            key: 0.,
            weight: w,
        })
        .collect();
    let mut g = Vec::with_capacity(512);
    partition(m, rows, mu, items, axes, mu.iter().sum(), &mut g);
    g
}
impl Extension {
    // Schur complement projects out the intercept and all 16 slopes.
    fn train(basis: Feature, m: &Model, rows: &[Row], mus: &[f64], a: &Hess, dx: &Slope) -> Self {
        let d = basis.n();
        let mut b = [[0.; P]; 8];
        let mut c = [[0.; 8]; 8];
        let mut g = [0.; 8];
        for (r, &mu) in rows.iter().zip(mus) {
            let z = m.z(r);
            let u = basis.values(&z);
            for i in 0..d {
                if u[i] == 0. {
                    continue;
                }
                let w = u[i] * mu;
                g[i] += u[i] * (r.y as f64 - mu);
                b[i][0] += w;
                for j in 0..D {
                    b[i][j + 1] += w * z[j];
                }
                for j in 0..=i {
                    c[i][j] += w * u[j];
                }
            }
        }
        let project = b.map(|v| solve(*a, v));
        let mass = a[0][0];
        for i in 0..8 {
            g[i] -= dot(&project[i], dx);
            for j in 0..=i {
                c[i][j] -= dot(&project[i], &b[j]);
            }
            // Penalize small leaves as well as the variance-scaled coefficient.
            c[i][i] += 12. + 400. * c[i][i].max(0.) / mass;
        }
        let coeff = solve(c, g);
        let mut remove = [0.; P];
        for j in 0..P {
            for k in 0..d {
                remove[j] += project[k][j] * coeff[k];
            }
        }
        Self {
            basis,
            alpha: coeff[..d].to_vec(),
            remove,
        }
    }
    fn update(&self, z: &Vector, x: &Slope) -> f64 {
        (dot(&self.alpha, &self.basis.values(z)) - dot(x, &self.remove)).clamp(-0.35, 0.35)
    }
}
impl Model {
    pub fn train(part: &str, rows: &[Row]) -> Self {
        let mut m = Self::base(rows);
        let mut a = [[0.; P]; P];
        let mut dx = [0.; P];
        let mut mus = Vec::with_capacity(rows.len());
        for r in rows {
            let x = slopes(&m.z(r));
            let mu = r.mu * cap(dot(&m.beta, &x)).exp();
            mus.push(mu);
            outer(&mut a, &x, mu);
            for j in 0..P {
                dx[j] += (r.y as f64 - mu) * x[j];
            }
        }
        for k in 0..P {
            a[k][k] += 1e-7;
        }
        let axes = if part == "active" {
            [
                [0, 6, 1, 7, 10, 8, 3, 15, 14],
                [2, 4, 5, 9, 11, 12, 13, 6, 0],
            ]
        } else {
            [
                [0, 13, 12, 14, 7, 10, 3, 11, 9],
                [2, 5, 15, 4, 8, 1, 6, 0, 12],
            ]
        };
        let summary = axes.map(|ax| groups(&m, rows, &mus, &ax));
        assert!(summary.iter().all(|g| g.len() == 512));
        m.extra = (0..4)
            .map(|k| {
                std::array::from_fn(|j| {
                    Extension::train(Feature::find(k, &summary[j]), &m, rows, &mus, &a, &dx)
                })
            })
            .collect();
        m
    }
    // ridge, CART, Makoto tree, geometry, deep, geometry A/B, deep A/B
    pub fn predict(&self, r: &Row) -> [f64; 9] {
        let z = self.z(r);
        let x = slopes(&z);
        let v = cap(dot(&self.beta, &x));
        let mut result = [0.; 9];
        result[0] = 0.75 * v;
        for (k, e) in self.extra.iter().enumerate() {
            let (a, b) = (e[0].update(&z, &x), e[1].update(&z, &x));
            result[k + 1] = 0.75 * cap(v + (a + b) / 2.);
            if k >= 2 {
                result[5 + 2 * (k - 2)] = 0.75 * cap(v + a);
                result[6 + 2 * (k - 2)] = 0.75 * cap(v + b);
            }
        }
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use curved_patches::rng::Rng;
    fn synthetic(n: usize) -> Vec<Row> {
        let mut rng = Rng::new(812);
        (0..n)
            .map(|i| {
                let x: [f32; D] = std::array::from_fn(|_| (2. * rng.unit() - 1.) as f32);
                let y = if (x[0] - x[6]).abs() > 0.6 { 2 } else { 0 };
                Row {
                    x,
                    y,
                    day: 10000 + (i / 64) as u32,
                    cell: (i % 64) as u32,
                    mu: 1.,
                }
            })
            .collect()
    }
    #[test]
    fn weight_splits_and_pseudo_counts_conserve_mass() {
        let mut rows = synthetic(340);
        rows[0].mu = 1100.;
        let m = Model::base(&rows);
        let counts = rows.iter().map(|r| r.mu).collect::<Vec<_>>();
        let g = groups(&m, &rows, &counts, &[0, 1, 2, 3, 4]);
        let avg = m.expected / g.len() as f64;
        assert_eq!(g.len(), 32);
        for k in 0..D {
            let exact = rows.iter().map(|r| r.mu * m.z(r)[k]).sum::<f64>();
            let measured = g.iter().map(|(z, _)| z[k] * avg).sum::<f64>();
            assert!((exact - measured).abs() < 1e-6);
        }
        assert!(g.iter().all(|(_, v)| (-2.0..=2.0).contains(v)));
    }
    #[test]
    fn planted_band_is_recovered_on_later_rows() {
        let rows = synthetic(24000);
        let m = Model::train("active", &rows[..18000]);
        let frozen: Model = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        let mut gains = [0.; 9];
        for r in &rows[18000..] {
            let v = m.predict(r);
            assert_eq!(frozen.predict(r), v);
            assert_eq!(
                v,
                m.predict(&Row {
                    y: 301,
                    mu: 20.,
                    ..*r
                })
            );
            for j in 0..9 {
                assert!(v[j].is_finite() && v[j].abs() <= 0.601);
                gains[j] += v[j] * r.y as f64 - r.mu * v[j].exp_m1();
            }
        }
        eprintln!("Synthetic oblique signal, nats {gains:?}");
        assert!(gains[3] > gains[0] + 50.);
        let region = (0..64).map(|i| i / 9).collect::<Vec<_>>();
        let tail = &rows[18000..];
        let a = crate::fit::predict(&m, tail, &region, true);
        for part in tail.chunk_by(|p, q| p.day == q.day) {
            let i = tail.partition_point(|r| r.day < part[0].day);
            for j in 9..18 {
                for reg in 0..8 {
                    let sum = part
                        .iter()
                        .zip(&a[i..])
                        .filter(|(r, _)| region[r.cell as usize] == reg)
                        .map(|(r, v)| r.mu * v[j].exp_m1())
                        .sum::<f64>();
                    assert!(sum.abs() < 1e-9);
                }
            }
        }
    }
    #[test]
    fn training_is_stable_for_constant_inputs() {
        let mut rows = synthetic(1000);
        for r in &mut rows {
            r.x = [0.; 16];
            r.y = 1;
        }
        let m = Model::base(&rows);
        assert_eq!(m.predict(&rows[0]), [0.; 9]);
        assert!(m.objective.iter().all(|v| v.is_finite()));
    }
}
