//! Prequential training data. Rebuild a history-only map before every
//! two-year period and keep only the epicenter counts as forecast targets.
use super::*;
use curved_patches::regress;
use serde::Deserialize;
use std::collections::HashMap;

#[path = "trust.rs"]
pub mod trust;

const START: i64 = 2000;
const D: usize = 15;
const NAMES: [&str; D] = [
    "length",
    "width",
    "thickness",
    "aspect",
    "depth",
    "deep",
    "dip",
    "bend",
    "years active",
    "concentration",
    "recent fraction",
    "larger fraction",
    "large events",
    "prior density",
    "prior contrast",
];

#[derive(Serialize, Deserialize)]
struct Seed {
    patch: Patch,
    x: [f64; D],
}

#[derive(Serialize, Deserialize)]
struct Packet {
    issue: i64,
    counts: Vec<usize>,
    prior: Vec<f64>,
    smooth: Vec<f64>,
    eligible: usize,
    seeds: [Vec<Seed>; 2],
}

fn packet_path(issue: i64) -> std::path::PathBuf {
    root()
        .join(".cache/footprint/direct")
        .join(format!("{issue}.json"))
}

// Keep the original grouping and give each initial component a descriptor
// vector from its own events. Duplicated locations consume one record each.
fn seeds(grid: &Grid, w: &Window, level: bool) -> Vec<Seed> {
    let events = w.before.iter().filter(|e| measured(e));
    let points = positions(w.before, level);
    let patches = fit_volume(
        points.clone(),
        Design {
            capacity: 96,
            along: 1.,
        },
    );
    let mut membership: HashMap<_, Vec<_>> = HashMap::new();
    for (&p, e) in points.iter().zip(events) {
        membership.entry(p.map(f64::to_bits)).or_default().push(e);
    }
    let mut points = points;
    let mut groups = vec![];
    split(&mut points, 96, &mut groups);
    let mut patches = patches.into_iter();
    let mut result = vec![];
    for group in groups {
        let mut years = [0.; 51];
        let (mut big, mut large, mut recent) = (0., 0., 0.);
        let n = group.len() as f64;
        for &p in group {
            let e = membership
                .get_mut(&p.map(f64::to_bits))
                .unwrap()
                .pop()
                .unwrap();
            years[(e.year() - 1973) as usize] += 1. / n;
            if e.year() >= w.issue - 6 {
                recent += 1. / n
            }
            if e.mag >= 4.8 {
                big += 1. / n
            }
            if e.mag >= 5.5 {
                large += 1. / n
            }
        }
        // Reapply the original spread guard before consuming a patch.
        let (_, origin, cov) = moments(group, &vec![1.; group.len()]).unwrap();
        if eigen(cov).0[0].sqrt() > 600. {
            continue;
        }
        let p = patches.next().unwrap();
        assert_eq!(p.origin, origin);
        let [lat, lon, depth] = geodetic(origin);
        let [a, b] = p.spread;
        let i = grid.index(lat, lon);
        let x = &w.history.x[i];
        let active = years.iter().filter(|&&v| v > 0.).count() as f64 / (w.issue - 1973) as f64;
        let concentration = years.iter().map(|v| v * v).sum::<f64>();
        let dip = dot(p.normal(0., 0.), geo::unit(lat, lon))
            .abs()
            .min(1.)
            .acos();
        let bend = (100. * p.curvatures(0., 0.)[0].abs()).ln_1p();
        let desc = [
            (a / 60.).ln(),
            (b / 25.).ln(),
            (p.sigma / 10.).ln(),
            (a / b).ln() - 1.,
            (depth.max(0.) / 40.).ln_1p() - 0.6,
            f64::from(u8::from(depth > 70.)),
            dip - 0.5,
            bend,
            3. * (active - 0.5),
            4. * (concentration - 0.15),
            3. * (recent - 0.25),
            5. * (big - 0.2),
            12. * (large - 0.04),
            0.45 * (x[0] - 3.),
            x[0] - x[1],
        ];
        result.push(Seed {
            patch: p,
            x: desc.map(|v| v.clamp(-3., 3.)),
        });
    }
    assert!(patches.next().is_none());
    result
}

pub fn prepare(grid: &Grid, catalog: &[Quake], inputs: &[Epicenter]) -> Result<()> {
    let clock = std::time::Instant::now();
    let periods = windows(grid, catalog, inputs)?;
    fs::create_dir_all(packet_path(START).parent().unwrap())?;
    for (idx, w) in periods.iter().enumerate().filter(|(_, w)| w.issue >= START) {
        let issue = w.issue;
        // Last two pairs for fold count, one for the shortest history.
        // At 2024 use precisely the published history-only specification.
        let cut = if issue == ISSUE {
            2018
        } else if idx == 2 {
            issue - 2
        } else {
            issue - 4
        };
        let (mut train, mut check) = (vec![], vec![]);
        for h in &periods[..idx] {
            assert!(h.targets.iter().all(|e| e.time < year(issue)));
            rows(
                grid,
                Map {
                    x: h.history.x.clone(),
                    prior: h.history.prior.clone(),
                },
                h.targets,
                if h.issue < cut {
                    &mut train
                } else {
                    &mut check
                },
            );
        }
        let model = fold::fit(
            &train.iter().collect::<Vec<_>>(),
            Some(&check.iter().collect::<Vec<_>>()),
            &(0..BASE).collect::<Vec<_>>(),
            SEED,
        );
        let prior = forecast(&w.history, &model);
        let mut counts = vec![0; grid.len()];
        for e in w.targets {
            counts[grid.index(e.lat, e.lon)] += 1;
        }
        assert_eq!(w.targets.is_empty(), issue == ISSUE);
        let packet = Packet {
            issue,
            counts,
            prior,
            smooth: w.smooth.clone(),
            eligible: w.before.iter().filter(|e| measured(e)).count(),
            seeds: [seeds(grid, w, false), seeds(grid, w, true)],
        };
        fs::write(packet_path(issue), serde_json::to_vec(&packet)?)?;
        eprintln!(
            "{} s · {issue}: {} measured, {} components, {} targets",
            clock.elapsed().as_secs(),
            packet.eligible,
            packet.seeds[0].len(),
            w.targets.len()
        );
    }
    Ok(())
}

// The last parameter changes productivity. All nine preceding it alter
// the actual density in Earth-centered coordinates, before projection.
const K: usize = 10;
const OUTPUTS: [&str; K] = [
    "log length",
    "log width",
    "log thickness",
    "height",
    "slope u",
    "slope v",
    "bend uu",
    "bend uv",
    "bend vv",
    "log mass",
];
const LIMIT: [f64; K] = [0.55, 0.55, 0.4, 0.55, 0.36, 0.36, 0.16, 0.23, 0.16, 1.2];
const POWER: f64 = 0.6;
const TEMP: f64 = 0.35;
const ROUNDS: usize = 16;
type Params = [f64; K];

#[derive(Clone, Serialize, Default)]
struct Rule {
    intercept: Params,
    weights: [[f64; D]; K],
}
impl Rule {
    fn mass_only(&self) -> Self {
        let mut initial = Self::default();
        initial.intercept[9] = self.intercept[9];
        initial.weights[9] = self.weights[9];
        initial
    }

    fn raw(&self, x: &[f64; D]) -> Params {
        std::array::from_fn(|j| {
            self.intercept[j]
                + self.weights[j]
                    .iter()
                    .zip(x)
                    .map(|(a, b)| a * b)
                    .sum::<f64>()
        })
    }
    fn step(&self, direction: &Rule, scale: f64) -> Self {
        let mut p = self.clone();
        for j in 0..K {
            p.intercept[j] += scale * direction.intercept[j];
            for k in 0..D {
                p.weights[j][k] += scale * direction.weights[j][k];
            }
        }
        p
    }
}
fn bounded(raw: Params) -> Params {
    std::array::from_fn(|k| LIMIT[k] * raw[k].tanh())
}

// Local coordinates in the initial component's standard deviations.
// Center the quadratic basis under its Gaussian, decoupling the mean.
fn basis(u: f64, v: f64) -> [f64; 6] {
    [1., u, v, u * u - 1., u * v, v * v - 1.]
}
fn deform(p: &Patch, d: &Params) -> Patch {
    let mut q = p.clone();
    let [a, b] = p.spread;
    q.spread = [a * d[0].exp(), b * d[1].exp()];
    q.sigma *= d[2].exp();
    for (coef, delta) in q.coef.iter_mut().zip([
        d[3] - d[6] - d[8],
        d[4] / a,
        d[5] / b,
        d[6] / (a * a),
        d[7] / (a * b),
        d[8] / (b * b),
    ]) {
        *coef += p.sigma * delta;
    }
    q.weight *= d[9].exp();
    q
}

// Reuse the same integration points throughout optimization. Each point
// stays in one grid cell while its likelihood under the *moving* 3D
// surface changes continuously. The proposal is wider than the seed.
const XY: f64 = 1.2;
const Z: f64 = 1.5;
#[derive(Clone, Copy)]
struct Node {
    u: f64,
    v: f64,
    z: f64,
    base: f64,
}
fn nodes(n: usize) -> Vec<Node> {
    use layers::reverse;
    (1..=n)
        .map(|i| {
            let r = XY * (-2. * reverse(i, 2).ln()).sqrt();
            let (s, c) = (std::f64::consts::TAU * reverse(i, 3)).sin_cos();
            let z = Z
                * (-2. * reverse(i, 5).ln()).sqrt()
                * (std::f64::consts::TAU * reverse(i, 7)).cos();
            Node {
                u: r * c,
                v: r * s,
                z,
                base: 0.5 * ((r / XY).powi(2) + (z / Z).powi(2)),
            }
        })
        .collect()
}

struct Body {
    seed: Seed,
    // (node index, local cell index). Retain physical depths only.
    sample: Vec<(u16, u16)>,
    cells: Vec<usize>,
}
fn body(grid: &Grid, seed: Seed, nodes: &[Node]) -> Body {
    let p = &seed.patch;
    let mut cells = vec![];
    let mut index = HashMap::new();
    let mut sample = vec![];
    for (j, h) in nodes.iter().enumerate() {
        let (u, v) = (p.spread[0] * h.u, p.spread[1] * h.v);
        let [lat, lon, z] = geodetic(p.world([u, v, p.height(u, v) + p.sigma * h.z]));
        if !(0. ..=700.).contains(&z) {
            continue;
        }
        let i = grid.index(lat, lon);
        let slot = index.entry(i).or_insert_with(|| {
            cells.push(i);
            (cells.len() - 1) as u16
        });
        sample.push((j as u16, *slot));
    }
    Body {
        seed,
        sample,
        cells,
    }
}

#[derive(Clone, Default)]
struct Cell {
    mass: f64,
    grad: Params,
}

// Differentiate the integrated density, including the conditional
// normalization over physical samples. The Gaussian volume prefactors
// cancel within a component. Grid assignment itself is never differentiated.
fn integral(b: &Body, nodes: &[Node], d: Params, back: bool) -> Vec<Cell> {
    let mut parts = vec![Cell::default(); b.cells.len()];
    let inv = [d[0], d[1], d[2]].map(|v| (-2. * v).exp());
    for &(j, i) in &b.sample {
        let h = nodes[j as usize];
        let f = basis(h.u, h.v);
        let r = h.z - f.iter().zip(&d[3..9]).map(|(v, w)| v * w).sum::<f64>();
        let q = [h.u * h.u * inv[0], h.v * h.v * inv[1], r * r * inv[2]];
        let w = (h.base - 0.5 * (q[0] + q[1] + q[2])).exp();
        let c = &mut parts[i as usize];
        c.mass += w;
        if back {
            for k in 0..3 {
                c.grad[k] += w * q[k];
            }
            for k in 0..6 {
                c.grad[k + 3] += w * r * inv[2] * f[k];
            }
        }
    }
    let sum = parts.iter().map(|c| c.mass).sum::<f64>();
    assert!(sum.is_finite() && sum > 0.);
    let mut mean = [0.; K];
    if back {
        for c in &parts {
            for k in 0..K - 1 {
                mean[k] += c.grad[k] / sum;
            }
        }
    }
    for c in &mut parts {
        c.mass /= sum;
        if back {
            for k in 0..K - 1 {
                c.grad[k] = c.grad[k] / sum - c.mass * mean[k];
            }
        }
    }
    parts
}

struct Example {
    issue: i64,
    prior: Vec<f64>,
    smooth: Vec<f64>,
    counts: Vec<usize>,
    n: usize,
    eligible: usize,
    bodies: Vec<Body>,
}

fn read(grid: &Grid, issue: i64, level: bool, nodes: &[Node]) -> Result<Example> {
    let mut p: Packet = serde_json::from_slice(&fs::read(packet_path(issue))?)?;
    let n = p.counts.iter().sum::<usize>();
    assert_eq!(p.issue, issue);
    assert_eq!(n == 0, issue == ISSUE);
    assert_eq!(p.counts.len(), grid.len());
    for map in [&p.prior, &p.smooth] {
        assert_eq!(map.len(), grid.len());
        assert!(map.iter().all(|&p| p.is_finite() && p >= 0.));
        assert!((map.iter().sum::<f64>() - 1.).abs() < 1e-6);
    }
    let seeds = std::mem::take(&mut p.seeds[usize::from(level)]);
    let bodies = parallel::map(&seeds, |s| {
        body(
            grid,
            Seed {
                patch: s.patch.clone(),
                x: s.x,
            },
            nodes,
        )
    })
    .into_iter()
    .filter(|b| !b.sample.is_empty())
    .collect();
    Ok(Example {
        issue,
        prior: p.prior,
        smooth: p.smooth,
        counts: p.counts,
        n,
        eligible: p.eligible,
        bodies,
    })
}

// Expected fraction of hits under a smooth rank cutoff. Solve the
// intercept so coverage is always exactly K cells, including empty cells.
// Implicit differentiation of this constraint gives the centered term.
fn objective(p: &[f64], counts: &[usize]) -> (f64, Vec<f64>) {
    let n = counts.iter().sum::<usize>() as f64;
    let k = (p.len() as f64 * AREA).ceil();
    let x: Vec<_> = p.iter().map(|v| v.ln()).collect();
    let mut sorted = x.clone();
    let mut cut = *sorted
        .select_nth_unstable_by(k as usize - 1, |a, b| b.total_cmp(a))
        .1;
    let mut s = vec![0.; x.len()];
    let mut slope = vec![0.; x.len()];
    for _ in 0..20 {
        let (mut total, mut sum) = (0., 0.);
        for (i, &z) in x.iter().enumerate() {
            s[i] = 1. / (1. + ((cut - z) / TEMP).exp());
            slope[i] = s[i] * (1. - s[i]) / TEMP;
            total += s[i];
            sum += slope[i];
        }
        if (total - k).abs() < 1e-7 {
            break;
        }
        cut += ((total - k) / sum.max(1e-12)).clamp(-2., 2.);
    }
    assert!((s.iter().sum::<f64>() - k).abs() < 1e-7);
    let mean = slope
        .iter()
        .zip(counts)
        .map(|(a, &c)| a * c as f64)
        .sum::<f64>()
        / slope.iter().sum::<f64>().max(1e-12);
    let mut value = 0.;
    let residual = counts
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let y = c as f64;
            value += y * (x[i] + s[i]);
            y - n * p[i] + slope[i] * (y - mean)
        })
        .collect();
    (value, residual)
}

struct Forecast {
    p: Vec<f64>,
    mass: Vec<f64>,
    gradients: Vec<Params>,
    objective: f64,
}

// Blend the ratio of projected density to a 45 km map of the same
// eligible epicenters into the pre-issue history forecast. There is no
// learned post-projection readout: the only trainable path is via the 3D fit.
fn forward(w: &Example, nodes: &[Node], rule: &Rule, back: bool) -> Forecast {
    let size = w.prior.len() as f64;
    let raw: Vec<_> = w.bodies.iter().map(|b| rule.raw(&b.seed.x)).collect();
    let shifts: Vec<_> = raw.iter().copied().map(bounded).collect();
    let mut mass: Vec<_> = w
        .bodies
        .iter()
        .zip(&shifts)
        .map(|(b, d)| b.seed.patch.weight * d[9].exp())
        .collect();
    let total = mass.iter().sum::<f64>();
    assert!(total.is_finite() && total > 0.);
    for v in &mut mass {
        *v /= total;
    }
    let mut projected = vec![0.; w.prior.len()];
    let mut all = vec![];
    for (j, b) in w.bodies.iter().enumerate() {
        let parts = integral(b, nodes, shifts[j], back);
        for (&i, c) in b.cells.iter().zip(&parts) {
            projected[i] += mass[j] * c.mass;
        }
        if back {
            all.push(parts)
        }
    }
    let mut p: Vec<_> = projected
        .iter()
        .enumerate()
        .map(|(i, v)| w.prior[i] * ((1. + size * v) / (1. + size * w.smooth[i])).powf(POWER))
        .collect();
    let sum = p.iter().sum::<f64>();
    assert!(sum.is_finite() && sum > 0.);
    p.iter_mut().for_each(|v| *v /= sum);
    let (objective, mut error) = if w.n == 0 {
        (0., vec![])
    } else {
        objective(&p, &w.counts)
    };
    let mut gradients = vec![];
    if back {
        assert!(w.issue < ISSUE && w.n > 0);
        for (v, g) in error.iter_mut().zip(&projected) {
            *v *= POWER / (g + 1. / size);
        }
        let center = projected
            .iter()
            .zip(&error)
            .map(|(g, r)| g * r)
            .sum::<f64>();
        for (j, b) in w.bodies.iter().enumerate() {
            let mut grad = [0.; K];
            for (&i, c) in b.cells.iter().zip(&all[j]) {
                for k in 0..K - 1 {
                    grad[k] += error[i] * c.grad[k];
                }
                grad[9] += error[i] * c.mass;
            }
            grad[9] -= center;
            for k in 0..K {
                grad[k] *= mass[j] * LIMIT[k] * (1. - raw[j][k].tanh().powi(2));
            }
            gradients.push(grad);
        }
    }
    Forecast {
        p,
        mass,
        gradients,
        objective,
    }
}

// Project the exact derivatives onto a shared function of pre-issue
// descriptors. The Makoto fit is inside each update, not a post-fit score.
// Scale targets before the pinned learner's integer conversion.
fn direction(w: &Example, pass: &Forecast) -> Rule {
    let x: Vec<_> = w.bodies.iter().map(|b| b.seed.x).collect();
    let wt: Vec<_> = w
        .bodies
        .iter()
        .map(|b| w.n as f64 * b.seed.patch.weight)
        .collect();
    let mut result = Rule::default();
    for k in 0..K {
        let y: Vec<_> = pass
            .gradients
            .iter()
            .zip(&wt)
            .map(|(g, a)| 100. * g[k] / a)
            .collect();
        let (coef, bias) = regress::fit(&x, &y, &wt, [0.03 * w.n as f64; D], 4000)
            .expect("makoto affine gradient projection");
        result.intercept[k] = bias / 100.;
        result.weights[k] = coef.map(|c| c / 100.);
    }
    result
}

#[derive(Serialize, Default, Debug, Clone)]
struct Metrics {
    events: usize,
    hits: usize,
    history: usize,
    gain: f64,
    objective: f64,
}
fn metric(w: &Example, pass: &Forecast) -> Metrics {
    let count = |p: &[f64]| {
        top(p)
            .iter()
            .zip(&w.counts)
            .filter(|(hit, _)| **hit)
            .map(|(_, c)| *c)
            .sum()
    };
    let gain = pass
        .p
        .iter()
        .zip(&w.prior)
        .zip(&w.counts)
        .map(|((p, q), &c)| c as f64 * (p / q).ln())
        .sum::<f64>();
    Metrics {
        events: w.n,
        hits: count(&pass.p),
        history: count(&w.prior),
        gain: gain / w.n as f64,
        objective: pass.objective / w.n as f64,
    }
}
fn pool(values: &[Metrics]) -> Metrics {
    let n = values.iter().map(|v| v.events).sum::<usize>();
    Metrics {
        events: n,
        hits: values.iter().map(|v| v.hits).sum(),
        history: values.iter().map(|v| v.history).sum(),
        gain: values.iter().map(|v| v.gain * v.events as f64).sum::<f64>() / n as f64,
        objective: values
            .iter()
            .map(|v| v.objective * v.events as f64)
            .sum::<f64>()
            / n as f64,
    }
}

fn step(train: &[Example], nodes: &[Node], rule: &Rule, iter: usize) -> (Rule, f64) {
    let projections = parallel::map(train, |w| {
        let pass = forward(w, nodes, rule, true);
        let d = direction(w, &pass);
        (d, pass.objective)
    });
    let n = train.iter().map(|w| w.n).sum::<usize>() as f64;
    let mut delta = Rule::default();
    for (w, (d, _)) in train.iter().zip(&projections) {
        delta = delta.step(d, w.n as f64 / n);
    }
    // Bound the RMS shared update on each output. No fitting of individual
    // patch IDs and no learning-rate calibration on test-period outcomes.
    let mut rms = [0.; K];
    for b in train.iter().flat_map(|w| &w.bodies) {
        for (k, v) in delta.raw(&b.seed.x).iter().enumerate() {
            rms[k] += v * v * b.seed.patch.weight / train.len() as f64;
        }
    }
    for k in 0..K {
        let rate = 0.12 / (1. + 0.12 * iter as f64).sqrt() / rms[k].sqrt().max(0.004);
        delta.intercept[k] *= rate;
        for v in &mut delta.weights[k] {
            *v *= rate;
        }
    }
    (
        rule.step(&delta, 1.),
        projections.iter().map(|(_, v)| *v).sum::<f64>() / n,
    )
}

fn train(examples: &[Example], nodes: &[Node], level: bool) -> (Rule, Value) {
    let (train, validate) = examples.split_at(examples.partition_point(|e| e.issue < VALIDATE));
    assert_eq!(validate.last().unwrap().issue, 2022);
    let mut trace = vec![];
    let mut rule = Rule::default();
    let mut best = (f64::NEG_INFINITY, 0);
    for iter in 0..=ROUNDS {
        let per = parallel::map(validate, |w| metric(w, &forward(w, nodes, &rule, false)));
        let scores = pool(&per);
        let (next, obj) = step(train, nodes, &rule, iter);
        eprintln!(
            "{} update {iter} fit {obj:.6} validation {} vs {} log {:+.6} objective {:.6}",
            if level { "30 km" } else { "3D" },
            scores.hits,
            scores.history,
            scores.gain,
            scores.objective
        );
        // Same smooth objective in validation. Stop both branches independently.
        if scores.objective > best.0 {
            best = (scores.objective, iter);
        }
        trace.push(json!({"step":iter,"trainingObjective":obj,"validation":scores,"windows":per}));
        rule = next;
    }
    let mut final_rule = Rule::default();
    for iter in 0..best.1 {
        final_rule = step(examples, nodes, &final_rule, iter).0;
    }
    eprintln!("selected {} updates, refit through 2023", best.1);
    let report = json!({"steps":best.1,"trace":trace,"rule":final_rule});
    (final_rule, report)
}

fn train_set(grid: &Grid, level: bool, nodes: &[Node]) -> Result<Vec<Example>> {
    (START..ISSUE)
        .step_by(2)
        .map(|issue| read(grid, issue, level, nodes))
        .collect()
}

const SAMPLES: usize = 512;
pub fn run(grid: &Grid, export: bool) -> Result<()> {
    let nodes = nodes(SAMPLES);
    let mut fits = vec![];
    for level in [false, true] {
        let data = train_set(grid, level, &nodes)?;
        let (rule, report) = train(&data, &nodes, level);
        fits.push((rule, report));
    }
    if !export {
        return Ok(());
    }
    let w = read(grid, ISSUE, false, &nodes)?;
    let flat = read(grid, ISSUE, true, &nodes)?;
    let rule = &fits[0].0;
    let primary = forward(&w, &nodes, rule, false);
    let fixed = forward(&flat, &nodes, &fits[1].0, false);
    // Change geometry alone: hold all per-component learned weights fixed.
    let ablated = rule.mass_only();
    let initial = forward(&w, &nodes, &ablated, false);
    assert_eq!(initial.mass, primary.mass);
    let patches: Vec<_> = w
        .bodies
        .iter()
        .zip(&primary.mass)
        .map(|(b, &m)| {
            let mut p = deform(&b.seed.patch, &bounded(rule.raw(&b.seed.x)));
            p.weight = m;
            p.origin = geodetic(p.origin);
            p
        })
        .collect();
    let model = json!({
        "bands":BANDS,"area":AREA,"issue":ISSUE,"through":2025,"minimum":4.8,
        "trainingFrom":START,"trainingThrough":VALIDATE-1,"validationThrough":ISSUE-1,
        "features":NAMES,"outputs":OUTPUTS,"bounds":LIMIT,"power":POWER,"temperature":TEMP,"samples":SAMPLES,
        "geometry":fits[0].1,"constantDepth":fits[1].1,"eligible":w.eligible,"components":patches.len()
    });
    let folder = root().join("public/data");
    let reference = fs::read(folder.join("footprint.bin"))?;
    let history: Vec<u8> = w
        .prior
        .iter()
        .flat_map(|&p| (p as f32).to_le_bytes())
        .collect();
    assert_eq!(reference.len(), 2 * history.len());
    assert!(
        history == reference[history.len()..],
        "history forecast changed"
    );
    let volume = json!({"fit":{"events":w.eligible,"years":[1973,2023]},"patches":patches});
    let maps: Vec<u8> = [&primary.p, &fixed.p, &initial.p]
        .into_iter()
        .flatten()
        .flat_map(|&v| (v as f32).to_le_bytes())
        .collect();
    fs::write(folder.join("direct.bin"), maps)?;
    fs::write(
        folder.join("direct-model.json"),
        serde_json::to_vec_pretty(&model)?,
    )?;
    fs::write(
        folder.join("direct-volume.json"),
        serde_json::to_vec(&volume)?,
    )?;
    Ok(())
}

// Diagnostic only. Rebuild the selected rule on 2000–15 and vary integration
// accuracy in validation without changing the proposal, fit or stopping rule.
// These control maps never replace the exported 2024 probabilities.
pub fn audit(grid: &Grid) -> Result<()> {
    let folder = root().join("public/data");
    let model: Value = serde_json::from_slice(&fs::read(folder.join("direct-model.json"))?)?;
    let steps = model["geometry"]["steps"].as_u64().unwrap() as usize;
    assert!(steps <= ROUNDS);
    let mut rule = Rule::default();
    let base = nodes(SAMPLES);
    let train: Vec<_> = (START..VALIDATE)
        .step_by(2)
        .map(|issue| read(grid, issue, false, &base))
        .collect::<Result<_>>()?;
    for iter in 0..steps {
        rule = step(&train, &base, &rule, iter).0;
    }
    drop(train);
    let mut checks = vec![];
    for samples in [SAMPLES, 8 * SAMPLES] {
        let points = nodes(samples);
        let mut fitted = vec![];
        let mut original = vec![];
        let mut weights = vec![];
        for issue in (VALIDATE..ISSUE).step_by(2) {
            let w = read(grid, issue, false, &points)?;
            let score = |r: &Rule| metric(&w, &forward(&w, &points, r, false));
            fitted.push(score(&rule));
            original.push(score(&Rule::default()));
            weights.push(score(&rule.mass_only()));
        }
        let result = pool(&fitted);
        if samples == SAMPLES {
            let expected = model["geometry"]["trace"][steps]["validation"]["objective"]
                .as_f64()
                .unwrap();
            assert!((result.objective - expected).abs() < 1e-10);
        }
        checks.push(json!({"samples":samples,"initial":pool(&original),"massOnly":pool(&weights),"fitted":result}));
    }
    let audit = json!({"trainingThrough":VALIDATE-1,"validationThrough":ISSUE-1,"steps":steps,"checks":checks});
    fs::write(
        folder.join("direct-validation.json"),
        serde_json::to_vec_pretty(&audit)?,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example(nodes: &[Node]) -> Example {
        let grid = Grid::new(60);
        let n = grid.len();
        let mut counts = vec![0; n];
        let mut prior = vec![1.; n];
        let bodies: Vec<_> = (0..24)
            .map(|j| {
                let lon = 179.5 - 12. * j as f64;
                let origin = ecef(0., lon, 200.);
                let [e, n, u] = geo::enu(0., lon);
                let axes = [
                    e,
                    curved_patches::add(
                        curved_patches::scale(n, 0.8),
                        curved_patches::scale(u, 0.6),
                    ),
                    curved_patches::add(
                        curved_patches::scale(n, -0.6),
                        curved_patches::scale(u, 0.8),
                    ),
                ];
                let patch = Patch {
                    weight: 1. / 24.,
                    n: 60.,
                    origin,
                    axes,
                    coef: [6., -0.05, 0.08, 0.0004, 0.0005, -0.0003],
                    spread: [180., 110.],
                    sigma: 50.,
                };
                let x = std::array::from_fn(|k| ((j + 1) as f64 * (k + 1) as f64).sin());
                let b = body(&grid, Seed { patch, x }, nodes);
                assert!(b.sample.len() < nodes.len());
                for &i in &b.cells {
                    prior[i] = 12.;
                }
                counts[grid.index(0.1, lon + 0.5)] += 1 + j % 4;
                counts[grid.index(1., lon - 1.)] += j % 2;
                b
            })
            .collect();
        let total = prior.iter().sum::<f64>();
        prior.iter_mut().for_each(|v| *v /= total);
        Example {
            issue: 2010,
            eligible: 1440,
            n: counts.iter().sum(),
            counts,
            prior,
            smooth: vec![1. / n as f64; n],
            bodies,
        }
    }

    #[test]
    fn every_geometry_derivative_matches_forecast_loss_finite_differences() {
        let nodes = nodes(256);
        let w = example(&nodes);
        let mut rule = Rule {
            intercept: [0.13; K],
            ..Rule::default()
        };
        rule.weights[4][1] = 0.15;
        let pass = forward(&w, &nodes, &rule, true);
        let eps = 1e-5;
        for k in 0..K {
            // Check a nonconstant weight. A shared intercept for mass
            // cancels when all components have the same response.
            let j = k % D;
            let value = |offset: f64| {
                let mut r = rule.clone();
                r.weights[k][j] += offset;
                forward(&w, &nodes, &r, false).objective
            };
            let numeric = (value(eps) - value(-eps)) / (2. * eps);
            let derivative = w
                .bodies
                .iter()
                .zip(&pass.gradients)
                .map(|(b, g)| b.seed.x[j] * g[k])
                .sum::<f64>();
            assert!(derivative.abs() > 1e-7);
            assert!(
                (numeric - derivative).abs() < 1e-5,
                "{}: {numeric} vs {derivative}",
                OUTPUTS[k]
            );
        }
    }

    #[test]
    fn serialized_geometry_has_the_density_used_in_training() {
        let nodes = nodes(512);
        let w = example(&nodes);
        let b = &w.bodies[0];
        let p = &b.seed.patch;
        let d = bounded([0.35; K]);
        let q = deform(p, &d);
        let projection = integral(b, &nodes, d, false);
        let mut by_density = vec![0.; b.cells.len()];
        for &(index, slot) in &b.sample {
            let h = nodes[index as usize];
            let (u, v) = (h.u * p.spread[0], h.v * p.spread[1]);
            let at = p.world([u, v, p.height(u, v) + p.sigma * h.z]);
            by_density[slot as usize] += (q.log_density(at, None) + h.base).exp();
        }
        let sum = by_density.iter().sum::<f64>();
        for (c, &v) in projection.iter().zip(&by_density) {
            assert!((c.mass - v / sum).abs() < 1e-10);
        }
        let grid = Grid::new(60);
        assert!(b.cells.iter().any(|&i| b
            .cells
            .iter()
            .any(|&j| { (grid.latlon[i][1] - grid.latlon[j][1]).abs() > 350. })));
    }

    #[test]
    fn changing_the_forecast_errors_changes_the_learned_bends() {
        let nodes = nodes(256);
        let mut w = example(&nodes);
        let rule = Rule::default();
        let update = |w: &Example| {
            let pass = forward(w, &nodes, &rule, true);
            let (new, _) = step(std::slice::from_ref(w), &nodes, &rule, 0);
            let after = forward(w, &nodes, &new, false);
            assert!(after.objective > pass.objective);
            assert!((after.p.iter().sum::<f64>() - 1.).abs() < 1e-12);
            let g = &w.bodies[0].seed;
            deform(&g.patch, &bounded(new.raw(&g.x)))
        };
        let first = update(&w);
        w.counts.fill(0);
        for (i, b) in w.bodies.iter().enumerate() {
            w.counts[b.cells[i % b.cells.len()]] += 2;
        }
        w.n = w.counts.iter().sum();
        let second = update(&w);
        assert_ne!(first.coef[3..], second.coef[3..]);
        assert_ne!(first.spread, second.spread);
        assert_ne!(first.sigma, second.sigma);
    }
}
