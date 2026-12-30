//! Transport component marks through the curved ECEF fit. The reference rotates
//! each accepted sample about the local vertical, preserving angular distance,
//! the depth restriction, the component's activity and all of its mass.
use super::*;
use curved_patches::{add, cross, dot, scale, sub, Patch, V3};

pub(super) const LABELS: [&str; D] = [
    "curved vs radial mass",
    "through-thickness contrast",
    "along vs across contrast",
    "deep sample contrast",
    "down-dip contrast",
    "vertical bend contrast",
    "persistent activity contrast",
    "concentrated activity contrast",
    "recent activity contrast",
    "M4.8+ activity contrast",
    "M5.5+ activity contrast",
    "toward aligned neighbors",
    "toward oblique neighbors",
    "linked persistence gradient",
    "linked recent activity gradient",
    "linked M4.8+ gradient",
];

// Ignore counts and every previously issued probability in the cache.
#[derive(serde::Deserialize)]
struct Volume {
    issue: i64,
    seeds: [Vec<Seed>; 2],
}
#[derive(serde::Deserialize)]
struct Seed {
    patch: Patch,
    // direct::seeds stores standardized persistence, concentration, recent,
    // M4.8+ and M5.5+ activity from the patch's own members at positions 8..13.
    x: [f64; 15],
}

#[derive(Clone, Copy, Default)]
struct Flow {
    exposure: f64,
    slope: [[f64; 2]; 5],
}
impl Flow {
    fn toward(&mut self, a: &Seed, b: &Seed, weight: f64, alignment: f64) {
        let [u, v, _] = a.patch.local(b.patch.origin);
        let len = u.hypot(v).hypot(20.);
        let delta = |i: usize| alignment * (b.x[i] - a.x[i]);
        let marks = [alignment, 1. - alignment, delta(8), delta(10), delta(11)];
        for (s, value) in self.slope.iter_mut().zip(marks) {
            s[0] += weight * value * u / len;
            s[1] += weight * value * v / len;
        }
        self.exposure += weight;
    }

    // The derivative of a normalized exponential tilt of the existing
    // component has mean zero. Center after truncation at 0 and 700 km.
    fn tilt(&self, du: f64, dv: f64) -> [f64; 5] {
        self.slope
            .map(|[u, v]| (du * u + dv * v) / (1. + self.exposure))
    }
}

// Compare normals at the same midpoint. Squaring their dot product removes
// the arbitrary normal signs. The 12 km floor softens uncertain thin fits.
fn contact(p: &Patch, at: V3) -> (f64, V3) {
    let [u, v, _] = p.local(at);
    let across = p.distance(at) / p.sigma.hypot(12.);
    (p.reach(u, v).powi(2) + across * across, p.normal(u, v))
}
fn flows(seeds: &[Seed]) -> Vec<Flow> {
    let mut result = vec![Flow::default(); seeds.len()];
    for (i, a) in seeds.iter().enumerate() {
        for (j, b) in seeds[..i].iter().enumerate() {
            let (p, q) = (&a.patch, &b.patch);
            let d = sub(p.origin, q.origin);
            let d2 = dot(d, d);
            if d2 > 200. * 200. {
                continue;
            }
            let mid = scale(add(p.origin, q.origin), 0.5);
            let (s, n) = contact(p, mid);
            let (t, m) = contact(q, mid);
            let w = (-0.5 * (s + t + d2 / (125. * 125.))).exp();
            let alignment = dot(n, m).powi(2).min(1.);
            result[i].toward(a, b, w, alignment);
            result[j].toward(b, a, w, alignment);
        }
    }
    result
}

fn reverse(mut i: usize, base: usize) -> f64 {
    let mut place = 1.;
    let mut v = 0.;
    while i > 0 {
        place /= base as f64;
        v += place * (i % base) as f64;
        i /= base;
    }
    v
}
fn stencil() -> Vec<V3> {
    // Halton normal triples, reflected along all three principal axes.
    let mut nodes = Vec::with_capacity(192);
    for i in 1..=24 {
        let r = (-2. * reverse(i, 2).ln()).sqrt();
        let (s, c) = (std::f64::consts::TAU * reverse(i, 3)).sin_cos();
        let h = (-2. * reverse(i, 5).ln()).sqrt() * (std::f64::consts::TAU * reverse(i, 7)).cos();
        for mask in 0..8 {
            let sign = |b| if mask & b == 0 { 1. } else { -1. };
            nodes.push([sign(1) * r * c, sign(2) * r * s, sign(4) * h]);
        }
    }
    // Sign reflections give exactly zero means and cross moments. A short
    // Halton sequence still has unequal marginal variances. Match the
    // fitted width and thickness before depth truncation.
    let rms = [0, 1, 2]
        .map(|k| (nodes.iter().map(|v| v[k] * v[k]).sum::<f64>() / nodes.len() as f64).sqrt());
    for v in &mut nodes {
        for (x, s) in v.iter_mut().zip(rms) {
            *x /= s;
        }
    }
    nodes
}

struct Sample {
    position: V3,
    depth: f64,
    node: V3,
    bend: f64,
}

// In km, a positive bend takes the sheet deeper than the tangent at its
// center. Reversing the third principal axis reverses both factors.
fn sample(p: &Patch, node: V3, up: V3) -> Option<Sample> {
    let u = p.spread[0] * node[0];
    let v = p.spread[1] * node[1];
    let [lat, lon, depth] = geo::geodetic(p.world([u, v, p.height(u, v) + p.sigma * node[2]]));
    if !(0. ..=700.).contains(&depth) {
        return None;
    }
    let [_, _, _, d, e, f] = p.coef;
    let bend = -(d * u * u + e * u * v + f * v * v) * dot(up, p.axes[2]);
    Some(Sample {
        position: geo::unit(lat, lon),
        depth,
        node,
        bend,
    })
}

// Rotate the geographic direction on the unit sphere. Every control node
// has exactly the same great-circle distance to the component center.
fn ring(grid: &Grid, up: V3, site: V3) -> [usize; 8] {
    let axial = scale(up, dot(site, up));
    let x = sub(site, axial);
    let y = cross(up, x);
    const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
    [
        (1., 0.),
        (H, H),
        (0., 1.),
        (-H, H),
        (-1., 0.),
        (-H, -H),
        (0., -1.),
        (H, -H),
    ]
    .map(|(c, s)| {
        let [a, b, z] = add(axial, add(scale(x, c), scale(y, s)));
        grid.index(z.atan2(a.hypot(b)).to_degrees(), b.atan2(a).to_degrees())
    })
}

#[derive(Default, Clone)]
struct Cell {
    mass: f64,
    radial: f64,
    difference: Row,
}
impl Cell {
    fn finish(&self, prior: f64) -> Row {
        // One uniform cell of shrinkage. Contrast signed transported mass
        // against the same marks averaged over azimuth at the same radius.
        let support = prior + 0.5 * (self.mass + self.radial);
        let mut out = self.difference.map(|v| v / support);
        out[0] = ((self.mass + prior) / (self.radial + prior)).ln();
        // Directional gradients include one neutral neighbor of shrinkage.
        for v in &mut out[11..] {
            *v *= 4.;
        }
        out.map(|v| {
            assert!(v.is_finite());
            v.clamp(-3., 3.)
        })
    }
}

fn deposit(g: &Grid, s: &Seed, flow: Flow, nodes: &[V3], cells: &mut [Cell]) {
    let p = &s.patch;
    let [lat, lon, center] = geo::geodetic(p.surface(0., 0.));
    let up = geo::unit(lat, lon);
    let samples: Vec<_> = nodes
        .iter()
        .filter_map(|&node| sample(p, node, up))
        .collect();
    if samples.is_empty() {
        return;
    }
    let n = samples.len() as f64;
    let mean = |k: usize| samples.iter().map(|v| v.node[k]).sum::<f64>() / n;
    let (mu, mv) = (mean(0), mean(1));
    let weight = p.weight / n;
    let vertical = 15_f64
        .hypot(p.sigma)
        .hypot(p.spread[0] * dot(p.axes[0], up))
        .hypot(p.spread[1] * dot(p.axes[1], up));
    for v in samples {
        let [x, y, z] = v.node;
        let mut marks = [0.; D];
        marks[1] = (z * z - 1.).clamp(-3., 3.);
        marks[2] = (0.5 * (x * x - y * y)).clamp(-3., 3.);
        marks[3] = if v.depth > 70. { 1. } else { -1. };
        marks[4] = ((v.depth - center) / vertical).clamp(-3., 3.);
        marks[5] = (v.bend / 15.).clamp(-3., 3.);
        marks[6..11].copy_from_slice(&s.x[8..13]);
        marks[11..].copy_from_slice(&flow.tilt(x - mu, y - mv));
        let ids = ring(g, up, v.position);
        let main = &mut cells[ids[0]];
        main.mass += weight;
        for (t, m) in main.difference.iter_mut().zip(marks) {
            *t += weight * m;
        }
        // Include the original bearing in the eight-point radial average.
        for i in ids {
            let c = &mut cells[i];
            c.radial += weight / 8.;
            for (t, m) in c.difference.iter_mut().zip(marks) {
                *t -= weight * m / 8.;
            }
        }
    }
}

pub(super) fn build(grid: &Grid, issue: i64, flat: bool) -> Result<Vec<Row>> {
    if issue > ISSUE {
        return Err("volume requested beyond the issue date".into());
    }
    let file = root().join(format!(".cache/footprint/direct/{issue}.json"));
    let mut v: Volume = serde_json::from_slice(&fs::read(file)?)?;
    if v.issue != issue {
        return Err("wrong issue in geometry cache".into());
    }
    let seeds = std::mem::take(&mut v.seeds[usize::from(flat)]);
    let links = flows(&seeds);
    let nodes = stencil();
    let mut cells = vec![Cell::default(); grid.len()];
    for (s, flow) in seeds.iter().zip(links) {
        deposit(grid, s, flow, &nodes, &mut cells);
    }
    let prior = 1. / grid.len() as f64;
    Ok(cells.iter().map(|c| c.finish(prior)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seed(lon: f64) -> Seed {
        Seed {
            patch: Patch {
                weight: 1.,
                n: 64.,
                origin: geo::ecef(0., lon, 60.),
                axes: geo::enu(0., lon),
                coef: [0., 0., 0., -0.0005, 0., 0.],
                spread: [95., 18.],
                sigma: 5.,
            },
            x: [0.; 15],
        }
    }

    #[test]
    fn stencil_preserves_unit_scale_and_uncorrelated_axes() {
        let nodes = stencil();
        let n = nodes.len() as f64;
        for j in 0..3 {
            assert!((nodes.iter().map(|v| v[j]).sum::<f64>() / n).abs() < 1e-12);
            for k in 0..3 {
                let moment = nodes.iter().map(|v| v[j] * v[k]).sum::<f64>() / n;
                let target = if j == k { 1. } else { 0. };
                assert!((moment - target).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn bend_is_positive_down_in_km_and_invariant_to_normal_sign() {
        let mut p = seed(179.8).patch;
        let up = geo::unit(0., 179.8);
        let a = sample(&p, [1., 0., 1.], up).unwrap();
        assert!((a.bend - 4.5125).abs() < 1e-9);
        assert!(sample(&p, [0., 0., 20.], up).is_none());
        assert!(sample(&p, [0., 0., -140.], up).is_none());
        p.axes[2] = scale(p.axes[2], -1.);
        p.coef = p.coef.map(|c| -c);
        let b = sample(&p, [1., 0., -1.], up).unwrap();
        assert_eq!(a.bend, b.bend);
        assert_eq!(a.depth, b.depth);
        assert_eq!(a.position, b.position);
    }

    #[test]
    fn control_conserves_mass_and_marks_across_the_dateline() {
        let mut s = seed(179.8);
        s.x[8..13].copy_from_slice(&[1., -1., 0.4, 2., 5.]);
        s.patch.origin = geo::ecef(0., 179.8, 2.);
        let g = Grid::new(240);
        let mut cells = vec![Cell::default(); g.len()];
        let links = flows(&[seed(179.8), seed(-179.6)]);
        let nodes = stencil();
        assert_eq!(nodes.len(), 192);
        deposit(&g, &s, links[0], &nodes, &mut cells);
        assert!((cells.iter().map(|c| c.mass).sum::<f64>() - 1.).abs() < 1e-10);
        assert!((cells.iter().map(|c| c.radial).sum::<f64>() - 1.).abs() < 1e-10);
        for j in 0..D {
            assert!(cells.iter().map(|c| c.difference[j]).sum::<f64>().abs() < 1e-10);
        }
        for side in [-1., 1.] {
            assert!(cells
                .iter()
                .enumerate()
                .any(|(i, c)| c.mass > 0. && side * g.latlon[i][1] > 177.));
        }
        let prior = 1. / g.len() as f64;
        assert!(cells.iter().any(|c| c.finish(prior)[0] > 0.1));
        assert!(cells.iter().any(|c| c.finish(prior)[0] < -0.1));
        assert!(cells
            .iter()
            .all(|c| c.finish(prior).iter().all(|v| v.abs() <= 3.)));
        assert_eq!(Cell::default().finish(prior), [0.; D]);
    }

    #[test]
    fn aligned_link_moves_toward_recent_activity_but_ignores_distant_sources() {
        let a = seed(179.8);
        let mut b = seed(-179.6);
        b.x[10] = 1.;
        let links = flows(&[a, b, seed(0.)]);
        let east = links[0].tilt(1., 0.);
        assert!(east[0] > 0. && east[3] > 0.);
        assert_eq!(east[3], -links[0].tilt(-1., 0.)[3]);
        assert_eq!(links[2].tilt(1., 0.), [0.; 5]);
        assert!(flows(&[]).is_empty());
    }
}
