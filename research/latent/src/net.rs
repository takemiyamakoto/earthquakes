//! An encoder that learns its own features from the raw past.
//!
//! Each latent channel is the logarithm of a kernel sum,
//!
//!   z_k = ln(1 + sum over bins b of n_b exp(g_k(b))),
//!
//! with g_k a smooth learned function of distance, age, size and role.
//! ETAS is one such sum with a fixed form, so a channel can repeat it, correct
//! it or measure something else, such as quiet at 300 km. A small decoder
//! reads the channels, the known features and a learned embedding of the
//! place, and returns the log ratio of the true rate to a reference rate. Every
//! row adds `hit * ln r - mass * r`, as for the folded surface.
use crate::history::{self, F};
use curved_patches::rng::Rng;

/// Rows of one window.
#[derive(Default)]
pub struct Data {
    /// Known features, `d` per row.
    pub d: usize,
    pub dense: Vec<f32>,
    /// Fixed random waves over the sphere, `PLACES` per row.
    pub place: Vec<f32>,
    pub hit: Vec<f32>,
    pub mass: Vec<f32>,
    /// Earthquakes that struck the same region in the same window, for hits.
    pub crowd: Vec<f32>,
    /// Bins of row i are `bins[from[i]..from[i + 1]]`.
    pub from: Vec<u32>,
    pub bins: Vec<(u16, f32)>,
    pub from_plain: Vec<u32>,
    pub plain: Vec<(u16, f32)>,
}
impl Data {
    pub fn len(&self) -> usize {
        self.hit.len()
    }
    /// Rows in a new order, with repeats allowed.
    pub fn pick(&self, rows: &[usize]) -> Self {
        let mut out = Self {
            d: self.d,
            from: vec![0],
            ..Default::default()
        };
        for &i in rows {
            out.dense.extend(&self.dense[i * self.d..(i + 1) * self.d]);
            out.place.extend(&self.place[i * PLACES..(i + 1) * PLACES]);
            out.hit.push(self.hit[i]);
            out.mass.push(self.mass[i]);
            out.crowd.push(self.crowd[i]);
            out.bins
                .extend(&self.bins[self.from[i] as usize..self.from[i + 1] as usize]);
            out.from.push(out.bins.len() as u32);
        }
        out.merge();
        out
    }
    /// How hard each hit pulls. Fifty aftershocks on one day are not fifty
    /// lessons, so a crowd of n shares n^(1 - calm) among its members. The
    /// total stays the number of hits.
    fn pull(&self, calm: f32) -> Vec<f32> {
        let raw: Vec<f32> = (0..self.len())
            .map(|i| {
                if self.hit[i] > 0. {
                    self.crowd[i].powf(-calm)
                } else {
                    0.
                }
            })
            .collect();
        let scale = self.hit.iter().sum::<f32>() / raw.iter().sum::<f32>().max(1e-9);
        raw.iter().map(|v| v * scale).collect()
    }
    /// What fills the bins of a row, with roles kept or merged.
    fn row(&self, i: usize, rich: bool) -> &[(u16, f32)] {
        let (from, bins) = if rich {
            (&self.from, &self.bins)
        } else {
            (&self.from_plain, &self.plain)
        };
        &bins[from[i] as usize..from[i + 1] as usize]
    }
    /// Fill the merged bins. Call once after the rows are complete.
    pub fn merge(&mut self) {
        (self.from_plain, self.plain) = (vec![0], vec![]);
        for i in 0..self.len() {
            let first = self.plain.len();
            for &(b, n) in &self.bins[self.from[i] as usize..self.from[i + 1] as usize] {
                match self.plain[first..].last_mut() {
                    Some(p) if p.0 == b / 2 => p.1 += n,
                    _ => self.plain.push((b / 2, n)),
                }
            }
            self.from_plain.push(self.plain.len() as u32);
        }
    }
}
pub const PLACES: usize = 96;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// Latent channels.
    pub k: usize,
    /// Size of the place embedding.
    pub place: usize,
    pub hidden: usize,
    pub ridge: f32,
    /// Let channels tell background from followers.
    pub rich: bool,
    /// Zero counts every earthquake alike. One counts every crowd alike.
    pub calm: f32,
    /// Updates, with a step size that falls to zero. The same number for every
    /// window, however many rows it has. Letting the latest window decide when
    /// to stop proved fragile: one odd window can end training at once.
    pub steps: usize,
}
const INNER: usize = 16;
/// Channels are summed this many at a time, in registers.
const LANES: usize = 8;
type Lane = [f32; LANES];
/// Largest log weight of one earthquake.
const TOP: f32 = 7.;
const LIMIT: f32 = 3.;
const BATCH: usize = 1024;
/// One simulated point in this many is used in each pass.
const PART: f64 = 2.;
/// Largest step size.
const RATE: f32 = 0.004;

/// Offsets of each group of weights in one long vector.
#[derive(Clone, Debug)]
struct Plan {
    a: usize,
    a0: usize,
    b: usize,
    skip: usize,
    b0: usize,
    p: usize,
    u: usize,
    u0: usize,
    v: usize,
    w: usize,
    o: usize,
    len: usize,
    /// Inputs of the decoder.
    m: usize,
}
impl Plan {
    fn new(s: &Shape, d: usize) -> Self {
        let m = d + s.k + s.place;
        let mut at = 0;
        let mut take = |n: usize| {
            at += n;
            at - n
        };
        let a = take(INNER * F);
        let a0 = take(INNER);
        let b = take(s.k * INNER);
        let skip = take(s.k * F);
        let b0 = take(s.k);
        let p = take(s.place * PLACES);
        let u = take(s.hidden * m);
        let u0 = take(s.hidden);
        let v = take(s.hidden);
        let w = take(m);
        let o = take(1);
        Self {
            a,
            a0,
            b,
            skip,
            b0,
            p,
            u,
            u0,
            v,
            w,
            o,
            len: at,
            m,
        }
    }
}

#[derive(Clone)]
pub struct Net {
    shape: Shape,
    plan: Plan,
    d: usize,
    mean: Vec<f32>,
    deviation: Vec<f32>,
    start: Vec<f32>,
    x: Vec<f32>,
    nodes: Vec<[f32; F]>,
    /// Shift and stretch of the output.
    level: [f64; 2],
}

fn inner(a: &[f32], b: &[f32]) -> f32 {
    let mut lanes = [0_f32; 8];
    let (x, y) = (a.chunks_exact(8), b.chunks_exact(8));
    let rest: f32 = x
        .remainder()
        .iter()
        .zip(y.remainder())
        .map(|(p, q)| p * q)
        .sum();
    for (p, q) in x.zip(y) {
        for i in 0..8 {
            lanes[i] += p[i] * q[i];
        }
    }
    lanes.iter().sum::<f32>() + rest
}
/// An S-shaped curve that vectorizes, and its slope at the value it returned.
fn bend(x: f32) -> f32 {
    x / (1. + x * x).sqrt()
}
fn bent(h: f32) -> f32 {
    let u = 1. - h * h;
    u * u.max(0.).sqrt()
}
fn add(to: &mut [f32], k: f32, from: &[f32]) {
    to.iter_mut().zip(from).for_each(|(t, f)| *t += k * f);
}

impl Net {
    fn new(shape: Shape, train: &[&Data], seed: u64) -> Self {
        let d = train[0].d;
        let plan = Plan::new(&shape, d);
        let mut rng = Rng::new(seed);
        let mut x = vec![0_f32; plan.len];
        let mut fill = |from: usize, n: usize, s: f64| {
            for v in &mut x[from..from + n] {
                *v = (s * rng.normal()) as f32;
            }
        };
        fill(plan.a, INNER * F, 0.7);
        fill(plan.a0, INNER, 0.7);
        fill(plan.b, shape.k * INNER, 0.05);
        fill(plan.p, shape.place * PLACES, 0.02);
        fill(plan.u, shape.hidden * plan.m, 1. / (plan.m as f64).sqrt());
        fill(plan.u0, shape.hidden, 0.5);
        for k in 0..shape.k {
            // Begin with a spread of plausible aftershock kernels: weight falls
            // with distance and age and rises with size.
            let s = plan.skip + k * F;
            x[s] = (-3. * rng.unit()) as f32;
            x[s + 1] = (-3. * rng.unit()) as f32;
            x[s + 2] = (1.5 * rng.unit()) as f32;
            x[s + 3] = -1.;
            x[plan.b0 + k] = (-1.5 - rng.unit()) as f32;
        }
        let n: usize = train.iter().map(|t| t.len()).sum();
        let (mut mean, mut deviation) = (vec![0.; d], vec![1.; d]);
        for c in 0..d {
            let all = || {
                train
                    .iter()
                    .flat_map(|t| t.dense.iter().skip(c).step_by(d))
                    .map(|v| f64::from(*v))
            };
            let m = all().sum::<f64>() / n as f64;
            let s = (all().map(|v| (v - m).powi(2)).sum::<f64>() / n as f64).sqrt();
            (mean[c], deviation[c]) = (m as f32, s.max(1e-6) as f32);
        }
        let nodes = if shape.rich {
            (0..history::FULL).map(history::node).collect()
        } else {
            (0..history::PLAIN)
                .map(|b| {
                    let f = history::node(2 * b);
                    [f[0], f[1], f[2], f[3], 0.]
                })
                .collect()
        };
        Self {
            shape,
            plan,
            d,
            mean,
            deviation,
            start: x.clone(),
            x,
            nodes,
            level: [0., 1.],
        }
    }

    /// exp(g_k(b)) for every bin, eight channels at a time, and the inner
    /// layer that produced it.
    fn kernels(&self) -> (Vec<Vec<Lane>>, Vec<f32>) {
        let (p, k, x) = (&self.plan, self.shape.k, &self.x);
        if k == 0 {
            return (vec![], vec![]);
        }
        let mut inside = vec![0_f32; self.nodes.len() * INNER];
        let mut out = vec![vec![[0_f32; LANES]; self.nodes.len()]; k.div_ceil(LANES)];
        for (b, f) in self.nodes.iter().enumerate() {
            let h = &mut inside[b * INNER..(b + 1) * INNER];
            for j in 0..INNER {
                h[j] = bend(inner(&x[p.a + j * F..p.a + (j + 1) * F], f) + x[p.a0 + j]);
            }
            for j in 0..k {
                let g = x[p.b0 + j]
                    + inner(&x[p.b + j * INNER..p.b + (j + 1) * INNER], h)
                    + inner(&x[p.skip + j * F..p.skip + (j + 1) * F], f);
                out[j / LANES][b][j % LANES] = g.min(TOP).exp();
            }
        }
        (out, inside)
    }

    /// Decoder inputs of one row: known features, channels, place.
    fn read(&self, t: &Data, i: usize, kernels: &[Vec<Lane>], sums: &mut [f32], z: &mut [f32]) {
        let k = self.shape.k;
        for c in 0..self.d {
            z[c] = ((t.dense[i * self.d + c] - self.mean[c]) / self.deviation[c]).clamp(-4., 4.);
        }
        if k > 0 {
            for (table, out) in kernels.iter().zip(sums.chunks_mut(LANES)) {
                let mut sum = [1_f32; LANES];
                for &(b, n) in t.row(i, self.shape.rich) {
                    let g = &table[b as usize];
                    for l in 0..LANES {
                        sum[l] += n * g[l];
                    }
                }
                out.copy_from_slice(&sum[..out.len()]);
            }
            for j in 0..k {
                z[self.d + j] = 0.5 * (sums[j].ln() - 1.);
            }
        }
        for j in 0..self.shape.place {
            let from = self.plan.p + j * PLACES;
            z[self.d + k + j] = inner(
                &self.x[from..from + PLACES],
                &t.place[i * PLACES..(i + 1) * PLACES],
            );
        }
    }

    /// Log ratio, with the raw output and the hidden layer.
    fn decode(&self, z: &[f32], h: &mut [f32]) -> (f32, f32) {
        let (p, x) = (&self.plan, &self.x);
        let n = self.shape.hidden;
        h.copy_from_slice(&x[p.u0..p.u0 + n]);
        for (c, z) in z.iter().enumerate() {
            add(h, *z, &x[p.u + c * n..p.u + (c + 1) * n]);
        }
        h.iter_mut().for_each(|h| *h = bend(*h));
        let raw =
            x[p.o] + inner(&x[p.w..p.w + p.m], z) + inner(&x[p.v..p.v + self.shape.hidden], h);
        (LIMIT * (raw / LIMIT).tanh(), raw)
    }

    /// Adds the slope of the loss over some rows and returns the loss. Masses
    /// count `more` times, to stand for points left out.
    fn slope(
        &self,
        train: &[&Data],
        pull: &[Vec<f32>],
        rows: &[(u32, u32)],
        more: f32,
        g: &mut [f32],
    ) -> f64 {
        let (p, k, s) = (&self.plan, self.shape.k, self.shape);
        let (kernels, inside) = self.kernels();
        let mut turn: Vec<Vec<Lane>> = kernels.iter().map(|t| vec![[0.; LANES]; t.len()]).collect();
        let (mut z, mut h, mut sums) = (vec![0_f32; p.m], vec![0_f32; s.hidden], vec![0_f32; k]);
        let mut back = vec![0_f32; p.m];
        let mut loss = 0.;
        for &(w, i) in rows {
            let (t, i) = (train[w as usize], i as usize);
            self.read(t, i, &kernels, &mut sums, &mut z);
            let (eta, _) = self.decode(&z, &mut h);
            let r = more * t.mass[i] * eta.exp();
            let hit = pull[w as usize][i];
            loss += f64::from(r - hit * eta);
            let e = (r - hit) * (1. - (eta / LIMIT).powi(2));
            g[p.o] += e;
            add(&mut g[p.w..p.w + p.m], e, &z);
            add(&mut g[p.v..p.v + s.hidden], e, &h);
            back.copy_from_slice(&self.x[p.w..p.w + p.m]);
            back.iter_mut().for_each(|b| *b *= e);
            for (h, v) in h.iter_mut().zip(&self.x[p.v..p.v + s.hidden]) {
                *h = e * v * bent(*h);
            }
            add(&mut g[p.u0..p.u0 + s.hidden], 1., &h);
            for c in 0..p.m {
                let at = p.u + c * s.hidden;
                add(&mut g[at..at + s.hidden], z[c], &h);
                back[c] += inner(&self.x[at..at + s.hidden], &h);
            }
            if k > 0 {
                for j in 0..k {
                    sums[j] = 0.5 * back[self.d + j] / sums[j];
                }
                for (table, part) in turn.iter_mut().zip(sums.chunks(LANES)) {
                    let mut own = [0_f32; LANES];
                    own[..part.len()].copy_from_slice(part);
                    for &(b, n) in t.row(i, s.rich) {
                        let g = &mut table[b as usize];
                        for l in 0..LANES {
                            g[l] += n * own[l];
                        }
                    }
                }
            }
            for j in 0..s.place {
                let from = p.p + j * PLACES;
                add(
                    &mut g[from..from + PLACES],
                    back[self.d + k + j],
                    &t.place[i * PLACES..(i + 1) * PLACES],
                );
            }
        }
        // Through the kernels, once for the whole batch.
        let top = TOP.exp();
        for (b, f) in self
            .nodes
            .iter()
            .enumerate()
            .take(if k > 0 { self.nodes.len() } else { 0 })
        {
            let hid = &inside[b * INNER..(b + 1) * INNER];
            let mut down = [0_f32; INNER];
            for j in 0..k {
                let v = kernels[j / LANES][b][j % LANES];
                let q = turn[j / LANES][b][j % LANES] * if v < top { v } else { 0. };
                if q == 0. {
                    continue;
                }
                g[p.b0 + j] += q;
                add(&mut g[p.b + j * INNER..p.b + (j + 1) * INNER], q, hid);
                add(&mut g[p.skip + j * F..p.skip + (j + 1) * F], q, f);
                add(
                    &mut down,
                    q,
                    &self.x[p.b + j * INNER..p.b + (j + 1) * INNER],
                );
            }
            for j in 0..INNER {
                let q = down[j] * bent(hid[j]);
                g[p.a0 + j] += q;
                add(&mut g[p.a + j * F..p.a + (j + 1) * F], q, f);
            }
        }
        loss
    }

    /// Pull of the priors: the decoder toward the reference, the kernels toward where
    /// they began.
    fn prior(&self, scale: f32, g: &mut [f32]) {
        let (p, r) = (&self.plan, self.shape.ridge * scale);
        for i in p.a..p.p {
            g[i] += 0.1 * r * (self.x[i] - self.start[i]);
        }
        for i in p.p..p.o {
            g[i] += r * self.x[i];
        }
    }

    pub fn logs(&self, t: &Data) -> Vec<f64> {
        let kernels = self.kernels().0;
        let mut z = vec![0_f32; self.plan.m];
        let (mut h, mut sums) = (vec![0_f32; self.shape.hidden], vec![0_f32; self.shape.k]);
        (0..t.len())
            .map(|i| {
                self.read(t, i, &kernels, &mut sums, &mut z);
                let raw = f64::from(self.decode(&z, &mut h).0);
                self.level[0] + self.level[1] * raw
            })
            .collect()
    }
    /// The learned channels and place embedding of every row.
    pub fn latents(&self, t: &Data) -> Vec<Vec<f64>> {
        let kernels = self.kernels().0;
        let (mut z, mut sums) = (vec![0_f32; self.plan.m], vec![0_f32; self.shape.k]);
        (0..t.len())
            .map(|i| {
                self.read(t, i, &kernels, &mut sums, &mut z);
                z[self.d..].iter().map(|v| f64::from(*v)).collect()
            })
            .collect()
    }
}

#[cfg(test)]
fn likelihood(hit: &[f32], mass: &[f32], logs: &[f64]) -> f64 {
    logs.iter()
        .zip(hit.iter().zip(mass))
        .map(|(l, (h, m))| f64::from(*h) * l - f64::from(*m) * l.exp())
        .sum()
}

/// Shift and stretch of the log ratio that best explain every earthquake.
fn calibrate(train: &[&Data], logs: &[Vec<f64>]) -> [f64; 2] {
    let (mut a, mut b) = (0., 1.);
    for _ in 0..30 {
        // A weak prior keeps the stretch near one.
        let (mut g, mut h) = ([0., 100. * (1. - b)], [1e-9, 0., 100.]);
        for (t, l) in train.iter().zip(logs) {
            for (i, l) in l.iter().enumerate() {
                let r = f64::from(t.mass[i]) * (a + b * l).exp();
                let e = f64::from(t.hit[i]) - r;
                g[0] += e;
                g[1] += e * l;
                h[0] += r;
                h[1] += r * l;
                h[2] += r * l * l;
            }
        }
        let det = h[0] * h[2] - h[1] * h[1];
        let step = [
            (h[2] * g[0] - h[1] * g[1]) / det,
            (h[0] * g[1] - h[1] * g[0]) / det,
        ];
        a += step[0].clamp(-0.5, 0.5);
        b += step[1].clamp(-0.5, 0.5);
        if step[0].abs() + step[1].abs() < 1e-6 {
            break;
        }
    }
    [a, b]
}

/// Adam with a falling step size and averaged weights.
fn descend(train: &[&Data], shape: Shape, seed: u64) -> Net {
    let mut net = Net::new(shape, train, seed);
    let every: Vec<(u32, u32)> = train
        .iter()
        .enumerate()
        .flat_map(|(w, t)| (0..t.len() as u32).map(move |i| (w as u32, i)))
        .collect();
    let hits: f32 = train.iter().flat_map(|t| &t.hit).sum();
    let pull: Vec<Vec<f32>> = train.iter().map(|t| t.pull(shape.calm)).collect();
    let mut rng = Rng::new(seed ^ 0xa5a5);
    let n = net.x.len();
    let (mut m, mut v, mut kept) = (vec![0_f32; n], vec![0_f32; n], net.x.clone());
    let mut step = 0;
    while step < shape.steps {
        let mut rows = every.clone();
        rows.retain(|&(w, i)| train[w as usize].hit[i as usize] > 0. || rng.unit() * PART < 1.);
        for i in (1..rows.len()).rev() {
            rows.swap(i, rng.below(i + 1));
        }
        for batch in rows.chunks(BATCH).take(shape.steps - step) {
            let mut g = vec![0_f32; n];
            net.slope(train, &pull, batch, PART as f32, &mut g);
            let share = batch.len() as f32 / rows.len() as f32;
            net.prior(share, &mut g);
            let k = 1. / (share * hits);
            step += 1;
            let done = step as f32 / shape.steps as f32;
            let rate = RATE
                * (step as f32 / 100.).min(1.)
                * 0.5
                * (1. + (std::f32::consts::PI * done).cos());
            let (a, b) = (
                1. - 0.9_f32.powi(step as i32),
                1. - 0.999_f32.powi(step as i32),
            );
            for i in 0..n {
                let g = g[i] * k;
                m[i] = 0.9 * m[i] + 0.1 * g;
                v[i] = 0.999 * v[i] + 0.001 * g * g;
                net.x[i] -= rate * (m[i] / a) / ((v[i] / b).sqrt() + 1e-8);
                kept[i] += 0.01_f32.max(1. / step as f32) * (net.x[i] - kept[i]);
            }
        }
    }
    net.x = kept;
    net
}

pub fn fit(train: &[&Data], shape: Shape, seed: u64) -> Net {
    let mut net = descend(train, shape, seed);
    if shape.calm > 0. {
        let logs: Vec<Vec<f64>> = train.iter().map(|t| net.logs(t)).collect();
        net.level = calibrate(train, &logs);
    }
    net
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rows whose true ratio depends on one hidden kernel sum.
    fn world(n: usize, seed: u64, ratio: impl Fn(f32) -> f32) -> Data {
        let mut rng = Rng::new(seed);
        let mut t = Data {
            d: 2,
            from: vec![0],
            ..Default::default()
        };
        while t.len() < n {
            let mut sum = 0.;
            for _ in 0..rng.below(12) {
                let b = rng.below(history::FULL);
                let f = history::node(b);
                t.bins.push((b as u16, 1.));
                // Old, near earthquakes matter here, unlike in ETAS.
                sum += f32::from(u8::from(f[0] < 0. && f[1] > 0.));
            }
            t.from.push(t.bins.len() as u32);
            t.dense.extend([rng.normal() as f32, rng.normal() as f32]);
            t.place
                .extend((0..PLACES).map(|_| rng.normal() as f32 / 10.));
            t.hit.push(f32::from(u8::from(
                rng.unit() < f64::from(0.1 * ratio(sum)),
            )));
            t.mass.push(0.1);
            t.crowd.push(1. + rng.below(4) as f32);
        }
        t.merge();
        t
    }
    const SMALL: Shape = Shape {
        k: 3,
        place: 2,
        hidden: 5,
        ridge: 1.,
        rich: true,
        calm: 0.5,
        steps: 0,
    };

    #[test]
    fn slopes_match_finite_differences() {
        let t = world(60, 1, |s| 1. + s);
        let mut net = Net::new(SMALL, &[&t], 2);
        let mut rng = Rng::new(5);
        for i in net.plan.u..net.plan.len {
            net.x[i] = 0.3 * rng.normal() as f32;
        }
        let rows: Vec<(u32, u32)> = (0..60).map(|i| (0, i)).collect();
        let mut g = vec![0.; net.x.len()];
        let pull = [t.pull(SMALL.calm)];
        assert!((pull[0].iter().sum::<f32>() - t.hit.iter().sum::<f32>()).abs() < 1e-3);
        net.slope(&[&t], &pull, &rows, 1., &mut g);
        let mut junk = vec![0.; net.x.len()];
        for i in (0..net.x.len()).step_by(3) {
            let x = net.x[i];
            net.x[i] = x + 5e-3;
            let a = net.slope(&[&t], &pull, &rows, 1., &mut junk);
            net.x[i] = x - 5e-3;
            let b = net.slope(&[&t], &pull, &rows, 1., &mut junk);
            net.x[i] = x;
            let n = ((a - b) / 1e-2) as f32;
            assert!((n - g[i]).abs() < 0.02 * (1. + n.abs()), "{i} {} {n}", g[i]);
        }
    }

    #[test]
    fn learns_a_hidden_kernel_and_ignores_noise() {
        let shape = Shape {
            k: 4,
            place: 0,
            hidden: 8,
            ridge: 3.,
            rich: false,
            calm: 0.,
            steps: 1000,
        };
        let truth = |s: f32| 0.5 + s;
        let [a, b, c] = [1, 2, 3].map(|s| world(30_000, s, truth));
        let gain = |t: &Data, l: &[f64]| {
            let hits: f32 = t.hit.iter().sum();
            (likelihood(&t.hit, &t.mass, l) - likelihood(&t.hit, &t.mass, &vec![0.; t.len()]))
                / f64::from(hits)
        };
        let g = gain(&c, &fit(&[&a, &b], shape, 1).logs(&c));
        // Without the history nothing but the mean can be learned.
        let blind = gain(&c, &fit(&[&a, &b], Shape { k: 0, ..shape }, 1).logs(&c));
        assert!(g > blind + 0.1, "{g} {blind}");
        // Calibration undoes a known shift and stretch.
        let l: Vec<f64> = (0..c.len())
            .map(|i| 0.5 * f64::from(c.dense[2 * i]))
            .collect();
        let e: Vec<f32> = l
            .iter()
            .map(|l| 0.1 * (0.4 + 1.5 * l).exp() as f32)
            .collect();
        let shifted = Data {
            hit: e,
            mass: c.mass.clone(),
            ..Default::default()
        };
        let [p, q] = calibrate(&[&shifted], &[l]);
        assert!((p - 0.4).abs() < 0.05 && (q - 1.5).abs() < 0.05, "{p} {q}");
        let [a, b, c] = [4, 5, 6].map(|s| world(30_000, s, |_| 1.));
        let g = gain(&c, &fit(&[&a, &b], shape, 1).logs(&c));
        assert!(g.abs() < 0.01, "{g}");
    }
}
