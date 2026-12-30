//! Learn a local mixing rule on rolling out-of-sample forecasts. No geometry
//! example used as a gate target is part of that example's geometry fit.
use super::*;

#[path = "network.rs"]
pub mod network;

const GATE_STEPS: usize = 40;
const FIRST: i64 = START + 2;
const SUPPORT: [usize; 9] = [0, 1, 2, 5, 6, 7, 8, 9, 10];
#[derive(Serialize, Deserialize)]
struct Snapshot {
    issue: i64,
    fitted_through: i64,
    fixed: bool,
    updates: usize,
    history: Vec<f32>,
    geometry: Vec<f32>,
    initial: Vec<f32>,
    context: Vec<[f32; 10]>,
    counts: Vec<usize>,
}

fn updates(fixed: bool) -> usize {
    // Retain the established Direct 3D and Direct 30 km specifications.
    if fixed {
        6
    } else {
        5
    }
}

fn path(issue: i64, fixed: bool) -> std::path::PathBuf {
    let name = if fixed { "flat" } else { "3d" };
    root()
        .join(".cache/footprint/trust")
        .join(format!("{issue}-{name}.json"))
}

fn snapshot(w: &Example, rule: &Rule, fixed: bool, nodes: &[Node]) -> Snapshot {
    let fitted = forward(w, nodes, rule, false);
    let initial = forward(w, nodes, &rule.mass_only(), false);
    let mut context = vec![[0.; 10]; w.prior.len()];
    let mut volume = vec![0.; w.prior.len()];
    for (j, b) in w.bodies.iter().enumerate() {
        let x = &b.seed.x;
        let parts = integral(b, nodes, bounded(rule.raw(x)), false);
        for (&i, part) in b.cells.iter().zip(parts) {
            let mass = part.mass * fitted.mass[j];
            volume[i] += mass;
            for (k, &c) in SUPPORT.iter().enumerate() {
                context[i][k] += mass * x[c];
            }
            context[i][9] += mass * mass;
        }
    }
    let floor = 1. / w.prior.len() as f64;
    for (c, v) in context.iter_mut().zip(volume) {
        // One uniform cell of shrinkage suppresses unstable moments in tails.
        for y in &mut c[..9] {
            *y /= v + floor;
        }
        c[9] /= (v + floor).powi(2);
    }
    let to_float = |p: &[f64]| p.iter().map(|&v| v as f32).collect();
    Snapshot {
        issue: w.issue,
        fitted_through: w.issue - 1,
        fixed,
        updates: updates(fixed),
        history: to_float(&w.prior),
        geometry: to_float(&fitted.p),
        initial: to_float(&initial.p),
        counts: w.counts.clone(),
        context: context.into_iter().map(|c| c.map(|v| v as f32)).collect(),
    }
}

pub fn prepare(grid: &Grid) -> Result<()> {
    let points = nodes(SAMPLES);
    fs::create_dir_all(path(FIRST, false).parent().unwrap())?;
    for fixed in [false, true] {
        let mut earlier = vec![read(grid, START, fixed, &points)?];
        for issue in (FIRST..=ISSUE).step_by(2) {
            assert!(earlier.iter().all(|h| h.issue + 2 <= issue && h.n > 0));
            let mut rule = Rule::default();
            for iter in 0..updates(fixed) {
                rule = step(&earlier, &points, &rule, iter).0;
            }
            let w = read(grid, issue, fixed, &points)?;
            let s = snapshot(&w, &rule, fixed, &points);
            if issue == ISSUE {
                let bytes = fs::read(root().join("public/data/direct.bin"))?;
                let off = usize::from(fixed) * grid.len() * 4;
                assert!(
                    s.geometry
                        .iter()
                        .flat_map(|p| p.to_le_bytes())
                        .eq(bytes[off..off + grid.len() * 4].iter().copied()),
                    "rolling fit did not reproduce Direct"
                );
            }
            fs::write(path(issue, fixed), serde_json::to_vec(&s)?)?;
            eprintln!(
                "issue {issue} fixed={fixed}, {} earlier pairs, {} targets",
                earlier.len(),
                w.n
            );
            earlier.push(w);
        }
    }
    Ok(())
}

const F: usize = 26;
const FEATURES: [&str; F] = [
    "log history density",
    "distance from area cutoff",
    "past M4.8+ count",
    "M4.8+ share",
    "coverage of eligible depths",
    "years active",
    "peak year fraction",
    "recent six-year share",
    "log adjustment",
    "absolute adjustment",
    "reshaping term",
    "absolute reshaping",
    "previous local skill",
    "previous regional skill",
    "change in adjustment",
    "neighborhood adjustment",
    "length",
    "width",
    "thickness",
    "deep share",
    "dip",
    "bend",
    "component persistence",
    "component clustering",
    "recent component fraction",
    "component dominance",
];
const GROUPS: [&str; 6] = [
    "History",
    "Activity & coverage",
    "Map differences",
    "Local track record",
    "3D shape",
    "Component support",
];
const ENDS: [usize; 6] = [4, 8, 12, 16, 22, F];
type Input = [f64; F];
struct Period {
    issue: i64,
    x: Vec<Input>,
    h: Vec<f64>,
    d: Vec<f64>,
    y: Vec<usize>,
    events: usize,
}

// Keep the earlier point-process score locally: cells which were given
// too much probability must pay a cost even when they recorded zero hits.
#[derive(Default, Clone, Copy)]
struct Past {
    log: f64,
    expected: f64,
    adjustment: f64,
}
fn advance(past: &mut [Past], w: &Period) {
    assert!(w.issue < ISSUE && w.events > 0);
    for (i, p) in past.iter_mut().enumerate() {
        let expected = w.events as f64 * w.h[i];
        p.log += w.y[i] as f64 * w.d[i] - expected * w.d[i].exp_m1();
        p.expected += expected;
        p.adjustment = w.d[i];
    }
}

#[derive(Default, Clone)]
struct Activity {
    count: f64,
    eligible: f64,
    large: f64,
    active: f64,
    peak: f64,
    recent: f64,
}
fn activity(grid: &Grid, inputs: &[Epicenter], issue: i64) -> Vec<Activity> {
    let mut result = vec![Activity::default(); grid.len()];
    let mut years = vec![[0u32; 51]; grid.len()];
    for e in inputs
        .iter()
        .take_while(|e| e.year() < issue)
        .filter(|e| e.year() >= 1973)
    {
        let i = grid.index(e.latitude, e.longitude);
        let a = &mut result[i];
        let y = &mut years[i][(e.year() - 1973) as usize];
        if *y == 0 {
            a.active += 1.;
        }
        *y += 1;
        a.peak = a.peak.max(*y as f64);
        a.count += 1.;
        a.eligible += f64::from(u8::from(measured(e)));
        a.large += f64::from(u8::from(e.mag >= 4.8));
        a.recent += f64::from(u8::from(e.year() >= issue - 6));
    }
    result
}

fn period(grid: &Grid, inputs: &[Epicenter], past: &[Past], s: Snapshot) -> Period {
    let n = grid.len();
    assert_eq!(s.fitted_through, s.issue - 1);
    assert_eq!(s.updates, updates(s.fixed));
    for v in [&s.geometry, &s.history, &s.initial] {
        assert_eq!(v.len(), n);
        assert!(v.iter().all(|&x| x > 0. && x.is_finite()));
        assert!((v.iter().map(|&x| x as f64).sum::<f64>() - 1.).abs() < 1e-6);
    }
    assert_eq!(s.context.len(), n);
    assert_eq!(s.counts.len(), n);
    let events = s.counts.iter().sum::<usize>();
    assert_eq!(events == 0, s.issue == ISSUE);
    let h: Vec<_> = s.history.iter().map(|&v| v as f64).collect();
    let d: Vec<_> = s
        .geometry
        .iter()
        .zip(&h)
        .map(|(&a, b)| (a as f64 / b).ln())
        .collect();
    let mut sorted = h.clone();
    let cut = *sorted
        .select_nth_unstable_by((n as f64 * AREA).ceil() as usize - 1, |a, b| b.total_cmp(a))
        .1;
    let stats = activity(grid, inputs, s.issue);
    let x = parallel::map(&(0..n).collect::<Vec<_>>(), |&i| {
        let a = &stats[i];
        let [lat, lon] = grid.latlon[i];
        let (mut skill, mut exposure, mut g, mut r) = (0., 0., 0., 0.);
        grid.near(lat, lon, 360., |j, km| {
            let k = (-0.5 * (km / 120.).powi(2)).exp();
            skill += k * past[j].log;
            exposure += k * past[j].expected;
            r += k * h[j];
            g += k * s.geometry[j] as f64;
        });
        let shape = (s.geometry[i] as f64 / s.initial[i] as f64).ln();
        let span = (s.issue - 1973) as f64;
        let mut x = [0.; F];
        x[..16].copy_from_slice(&[
            0.5 * (n as f64 * h[i]).ln_1p() - 1.,
            (h[i] / cut).ln().abs() * 0.5,
            0.5 * a.large.ln_1p() - 1.,
            (a.large - 0.2 * a.count) * 4. / (8. + a.count),
            (a.eligible - 0.5 * a.count) * 3. / (8. + a.count),
            3. * (a.active / span - 0.3),
            (a.peak - a.count * 0.2) * 3. / (a.count + 8.),
            (a.recent - a.count * 6. / span) * 4. / (a.count + 8.),
            d[i] * 3.,
            d[i].abs() * 3.,
            shape * 8.,
            shape.abs() * 8.,
            8. * past[i].log / (past[i].expected + 8.),
            8. * skill / (exposure + 32.),
            if s.issue == FIRST {
                0.
            } else {
                3. * (d[i] - past[i].adjustment).abs()
            },
            4. * (g / r).ln(),
        ]);
        for (k, &v) in s.context[i].iter().enumerate() {
            x[16 + k] = v as f64;
        }
        x.map(|v| v.clamp(-3., 3.))
    });
    Period {
        issue: s.issue,
        x,
        h,
        d,
        y: s.counts,
        events,
    }
}

fn periods(grid: &Grid, inputs: &[Epicenter], fixed: bool, export: bool) -> Result<Vec<Period>> {
    let mut past = vec![Past::default(); grid.len()];
    let mut out = vec![];
    let end = if export { ISSUE } else { ISSUE - 2 };
    for issue in (FIRST..=end).step_by(2) {
        let s: Snapshot = serde_json::from_slice(&fs::read(path(issue, fixed))?)?;
        assert_eq!(s.issue, issue);
        assert_eq!(s.fixed, fixed);
        let w = period(grid, inputs, &past, s);
        if issue < ISSUE {
            advance(&mut past, &w);
        }
        out.push(w);
    }
    Ok(out)
}

#[derive(Clone, Default, Serialize)]
struct Gate {
    bias: f64,
    weights: Input,
}
impl Gate {
    fn raw(&self, x: &Input) -> f64 {
        self.bias + self.weights.iter().zip(x).map(|(w, v)| w * v).sum::<f64>()
    }
    fn trust(&self, x: &Input) -> f64 {
        1. / (1. + (-self.raw(x)).exp())
    }
    fn contributions(&self, x: &Input) -> [f64; 6] {
        let mut start = 0;
        ENDS.map(|end| {
            let contribution = (start..end).map(|j| self.weights[j] * x[j]).sum::<f64>();
            start = end;
            contribution
        })
    }
    fn add(&mut self, other: &Gate, scale: f64) {
        self.bias += scale * other.bias;
        for i in 0..F {
            self.weights[i] += scale * other.weights[i];
        }
    }
}
fn predict(w: &Period, trust: &[f64]) -> Vec<f64> {
    assert_eq!(trust.len(), w.h.len());
    let mut p: Vec<_> =
        w.h.iter()
            .zip(&w.d)
            .zip(trust)
            .map(|((&h, &d), &t)| h * (d * t).exp())
            .collect();
    let z = p.iter().sum::<f64>();
    assert!(z.is_finite() && z > 0.);
    p.iter_mut().for_each(|v| *v /= z);
    p
}
fn gradients(w: &Period, trust: &[f64], p: &[f64]) -> Vec<f64> {
    assert!(w.issue < ISSUE && w.events > 0);
    let (_, error) = objective(p, &w.y);
    error
        .into_iter()
        .zip(&w.d)
        .zip(trust)
        .map(|((r, &d), &t)| r * d * t * (1. - t))
        .collect()
}

// Project the score derivatives onto a shared function of pre-issue
// conditions. Balance recorded and expected counts for numerical scaling.
fn proposal(w: &Period, gate: &Gate) -> Gate {
    let t: Vec<_> = w.x.iter().map(|x| gate.trust(x)).collect();
    let p = predict(w, &t);
    let n = w.events as f64;
    let wt: Vec<_> = p
        .iter()
        .zip(&w.y)
        .map(|(&v, &c)| 0.5 * (n * v + c as f64))
        .collect();
    let y: Vec<_> = gradients(w, &t, &p)
        .into_iter()
        .zip(&wt)
        .map(|(v, a)| 100. * v / a)
        .collect();
    // The pinned affine learner takes at most 16 inputs. Fit the map and
    // activity block separately from the ten component descriptors and
    // average the two projected gradients before the next shared step.
    fn block<const M: usize>(
        w: &Period,
        start: usize,
        y: &[f64],
        wt: &[f64],
        n: f64,
    ) -> ([f64; M], f64) {
        let inputs: Vec<_> =
            w.x.iter()
                .map(|x| std::array::from_fn(|k| x[start + k]))
                .collect();
        regress::fit(&inputs, y, wt, [0.025 * n; M], 4000).expect("Makoto trust gradient")
    }
    let (map, b1) = block::<16>(w, 0, &y, &wt, n);
    let (shape, b2) = block::<10>(w, 16, &y, &wt, n);
    let mut weights = [0.; F];
    weights[..16].copy_from_slice(&map);
    weights[16..].copy_from_slice(&shape);
    Gate {
        bias: (b1 + b2) / 200.,
        weights: weights.map(|v| v / 200.),
    }
}
fn update(data: &[Period], gate: &mut Gate, iter: usize) {
    let directions = parallel::map(data, |w| proposal(w, gate));
    let n = data.iter().map(|w| w.events).sum::<usize>() as f64;
    let mut direction = Gate::default();
    for (w, delta) in data.iter().zip(directions) {
        direction.add(&delta, w.events as f64 / n);
    }
    let rms = (data
        .iter()
        .map(|w| {
            w.events as f64
                * w.h
                    .iter()
                    .zip(&w.x)
                    .map(|(p, x)| p * direction.raw(x).powi(2))
                    .sum::<f64>()
        })
        .sum::<f64>()
        / n)
        .sqrt();
    let rate = 0.28 / ((1. + 0.1 * iter as f64).sqrt() * rms.max(0.002));
    gate.add(&direction, rate);
}

#[derive(Serialize, Default)]
struct Scores {
    events: usize,
    hits: usize,
    history: usize,
    direct: usize,
    gain: f64,
    score: f64,
}

fn evaluate(w: &Period, gate: Option<&Gate>, constant: f64) -> Scores {
    assert!(w.issue < ISSUE && w.events > 0);
    let t: Vec<_> =
        w.x.iter()
            .map(|x| gate.map_or(constant, |g| g.trust(x)))
            .collect();
    let p = predict(w, &t);
    let count = |p: &[f64]| {
        top(p)
            .iter()
            .zip(&w.y)
            .filter(|(b, _)| **b)
            .map(|(_, y)| y)
            .sum::<usize>()
    };
    let history = count(&w.h);
    let direct = count(&predict(w, &vec![1.; p.len()]));
    let hits = count(&p);
    let gain = (0..p.len())
        .map(|i| w.y[i] as f64 * (p[i] / w.h[i]).ln())
        .sum::<f64>()
        / w.events as f64;
    Scores {
        events: w.events,
        hits,
        history,
        direct,
        gain,
        score: gain + (hits as f64 - history as f64) / w.events as f64,
    }
}
fn pooled(values: &[Scores]) -> Scores {
    let mut p = Scores::default();
    for s in values {
        p.events += s.events;
        p.hits += s.hits;
        p.history += s.history;
        p.direct += s.direct;
        p.gain += s.events as f64 * s.gain;
        p.score += s.events as f64 * s.score;
    }
    p.gain /= p.events as f64;
    p.score /= p.events as f64;
    p
}

fn learn(data: &[Period], fixed: bool) -> (Gate, Value) {
    assert_eq!(data.last().unwrap().issue, ISSUE - 2);
    let (train, validate) = data.split_at(data.partition_point(|w| w.issue < VALIDATE));
    let mut trace = vec![];
    let mut best = (f64::NEG_INFINITY, 0);
    let mut gate = Gate::default();
    for step in 0..=GATE_STEPS {
        if step > 0 {
            update(train, &mut gate, step - 1);
        }
        let results = parallel::map(validate, |w| evaluate(w, Some(&gate), 0.));
        let s = pooled(&results);
        eprintln!(
            "fixed={fixed} step {step} validation hits {} vs {} log {:+.6} score {:+.6}",
            s.hits, s.history, s.gain, s.score
        );
        if s.score > best.0 {
            best = (s.score, step);
        }
        trace.push(json!({"step":step,"validation":s,"windows":results}));
    }
    let constants: Vec<_> = [0., 0.25, 0.5, 0.75, 1.]
        .into_iter()
        .map(|t| {
            let values = parallel::map(validate, |w| evaluate(w, None, t));
            json!({"trust":t,"validation":pooled(&values)})
        })
        .collect();
    let mut fitted = Gate::default();
    for i in 0..best.1 {
        update(data, &mut fitted, i);
    }
    let counts: Vec<_> = data
        .iter()
        .map(|w| json!({"issue":w.issue,"fittedThrough":w.issue-1,"events":w.events}))
        .collect();
    eprintln!(
        "selected {} updates, refit over {} pairs",
        best.1,
        data.len()
    );
    let info = json!({"steps":best.1,"directSteps":updates(fixed),"trace":trace,"constants":constants,"gate":fitted,"pairs":counts});
    (fitted, info)
}

pub fn run(grid: &Grid, inputs: &[Epicenter], export: bool) -> Result<()> {
    let folder = root().join("public/data");
    let mut reports = vec![];
    let mut maps = vec![];
    let mut factors: Vec<u8> = vec![];
    let mut trust = vec![];
    for fixed in [false, true] {
        let mut data = periods(grid, inputs, fixed, export)?;
        let issued = if export { data.pop() } else { None };
        let (gate, info) = learn(&data, fixed);
        reports.push(info);
        if let Some(w) = issued {
            assert_eq!(w.issue, ISSUE);
            assert_eq!(w.events, 0);
            let weights: Vec<_> = w.x.iter().map(|x| gate.trust(x) as f32 as f64).collect();
            let p = predict(&w, &weights);
            if fixed {
                // Store the control gate in a final separate array for replay checks.
                factors.extend(weights.into_iter().flat_map(|v| (v as f32).to_le_bytes()));
            } else {
                trust = weights;
                for x in &w.x {
                    factors.extend(
                        gate.contributions(x)
                            .into_iter()
                            .flat_map(|v| (v as f32).to_le_bytes()),
                    );
                }
            }
            maps.push(p);
        }
    }
    if export {
        maps.push(trust);
        let bytes: Vec<u8> = maps
            .into_iter()
            .flatten()
            .flat_map(|v| (v as f32).to_le_bytes())
            .collect();
        let model = json!({
            "issue":ISSUE,"through":ISSUE+1,"trainingFrom":FIRST,"trainingThrough":VALIDATE-1,
            "validationThrough":ISSUE-1,"area":AREA,"bands":BANDS,"minimum":4.8,"features":FEATURES,
            "groups":GROUPS,"ends":ENDS,"geometry":reports[0],"constantDepth":reports[1],
        });
        fs::write(
            folder.join("trust-model.json"),
            serde_json::to_vec_pretty(&model)?,
        )?;
        fs::write(folder.join("trust.bin"), bytes)?;
        fs::write(folder.join("trust-factors.bin"), factors)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toy() -> Period {
        let n = 120;
        let mut x = vec![[0.; F]; n];
        let mut d = vec![];
        let mut y = vec![];
        for (i, row) in x.iter_mut().enumerate() {
            let useful = if i % 4 < 2 { 1. } else { -1. };
            let side = if i % 2 == 0 { 1. } else { -1. };
            row[0] = useful;
            row[17] = useful;
            row[11] = side;
            d.push((1.0_f64 + side * 0.4).ln());
            y.push(if useful * side > 0. { 7 } else { 1 });
        }
        Period {
            issue: 2006,
            x,
            h: vec![1. / n as f64; n],
            d,
            events: y.iter().sum(),
            y,
        }
    }

    #[test]
    fn trust_derivative_includes_normalization_and_the_moving_cutoff() {
        let w = toy();
        let mut gate = Gate::default();
        gate.weights[0] = 0.53;
        gate.bias = 0.24;
        let trust = |g: &Gate| w.x.iter().map(|x| g.trust(x)).collect::<Vec<_>>();
        let t = trust(&gate);
        let p = predict(&w, &t);
        let numerical = |eps: f64| {
            let mut g = gate.clone();
            g.weights[0] += eps;
            objective(&predict(&w, &trust(&g)), &w.y).0
        };
        let exact: f64 = gradients(&w, &t, &p)
            .iter()
            .zip(&w.x)
            .map(|(r, x)| r * x[0])
            .sum();
        let dx = 1e-5;
        assert!(exact > 0.);
        assert!((exact - (numerical(dx) - numerical(-dx)) / (2. * dx)).abs() < 1e-5);
        assert!(p.iter().all(|&v| v > 0.));
        assert!((p.iter().sum::<f64>() - 1.).abs() < 1e-12);
    }

    #[test]
    fn makoto_learns_opposite_trust_where_geometry_helps_and_hurts() {
        let mut w = toy();
        for sign in [1., -1.] {
            let mut g = Gate::default();
            update(std::slice::from_ref(&w), &mut g, 0);
            assert!(sign * (g.trust(&w.x[0]) - g.trust(&w.x[2])) > 0.05);
            let t: Vec<_> = w.x.iter().map(|x| g.trust(x)).collect();
            assert!(
                objective(&predict(&w, &t), &w.y).0
                    > objective(&predict(&w, &vec![0.5; t.len()]), &w.y).0
            );
            for pair in w.y.chunks_exact_mut(2) {
                pair.swap(0, 1);
            }
        }
    }

    #[test]
    fn local_skill_counts_empty_cells_and_is_available_only_after_the_pair() {
        let mut w = toy();
        w.y[0] = 0;
        w.events = w.y.iter().sum();
        let mut past = vec![Past::default(); w.x.len()];
        advance(&mut past, &w);
        assert!(past[0].log < 0.);
        let expected: f64 = w.d.iter().zip(&w.y).map(|(d, &c)| d * c as f64).sum();
        assert!((past.iter().map(|p| p.log).sum::<f64>() - expected).abs() < 1e-9);
    }

    #[test]
    fn contemporaneous_counts_cannot_change_inputs_or_which_side_gets_trust() {
        let grid = Grid::new(12);
        let n = grid.len();
        let snapshot = |index: usize| {
            let mut counts = vec![0; n];
            counts[index] = 100;
            let map = vec![1. / n as f32; n];
            Snapshot {
                issue: 2014,
                fitted_through: 2013,
                fixed: false,
                updates: 5,
                history: map.clone(),
                geometry: map.clone(),
                initial: map,
                counts,
                context: vec![[0.; 10]; n],
            }
        };
        let past = vec![Past::default(); n];
        let w = period(&grid, &[], &past, snapshot(0));
        let other = period(&grid, &[], &past, snapshot(n - 1));
        assert_eq!(w.x, other.x);
        assert!(w.x.iter().flatten().all(|v| v.is_finite()));
        assert_eq!(w.d, other.d);
    }

    #[test]
    #[should_panic]
    fn no_learning_from_the_issued_map() {
        let mut w = toy();
        w.issue = ISSUE;
        proposal(&w, &Gate::default());
    }
}
