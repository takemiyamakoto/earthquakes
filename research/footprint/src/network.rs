//! Two-year location forecasts with activity on connected curved components.
//! The learner sees rolling forecast errors only after each pair has ended.
//! The 2024 packet contains geometry and priors but no evaluation events.
use super::*;

#[path = "connections.rs"]
mod connections;

const BLOCK: usize = 16;
const WIDTH: usize = 2 * BLOCK;
const TRUST_STEPS: usize = 12;
const CHECKPOINTS: [usize; 5] = [3, 8, 16, 32, 64];
const LABELS: [&str; 24] = [
    "M4.8+ sharp vs history",
    "M4–4.79 sharp vs history",
    "M4+ sharp vs history",
    "M4.8+ exact vs sharp",
    "M4+ exact vs sharp",
    "persistent M4.8+ vs history",
    "persistent M4+ vs history",
    "M5.5+ vs history",
    "recent two vs all M4+",
    "recent eight vs all M4+",
    "recent six vs all M4.8+",
    "activity in last year",
    "large event share",
    "peak year fraction",
    "log history density",
    "history density squared",
    "direct geometry correction",
    "change from moving the shape",
    "earlier local skill",
    "eligible depth coverage",
    "component depth share",
    "component dip",
    "component bend",
    "component dominance",
];
type Features = [f64; WIDTH];

// A narrow kernel shares counts across cell edges. Keep the unsmoothed
// counts too, and distinguish persistent activity from repeated sequences.
fn activity_fields(grid: &Grid, inputs: &[Epicenter], issue: i64, w: &Period) -> Vec<Features> {
    assert_eq!(w.issue, issue);
    let n = grid.len();
    let mut kernel = vec![[0.; 7]; n];
    let mut exact = vec![[0.; 4]; n];
    let mut last = vec![[0; 2]; n];
    let mut totals = [0.; 11];
    for e in inputs
        .iter()
        .take_while(|e| e.year() < issue)
        .filter(|e| e.year() >= 1973)
    {
        let year = e.year();
        let age = issue - year;
        let large = e.mag >= 4.8;
        let i = grid.index(e.latitude, e.longitude);
        let raw = [large, true, large && last[i][0] != year, last[i][1] != year];
        for (j, contribution) in raw.into_iter().enumerate() {
            if contribution {
                exact[i][j] += 1.;
                totals[j + 7] += 1.;
            }
        }
        if large {
            last[i][0] = year;
        }
        last[i][1] = year;
        let used = [
            large,
            !large,
            e.mag >= 5.5,
            age <= 2,
            age <= 8,
            large && age <= 6,
            age == 1,
        ];
        for (j, yes) in used.iter().enumerate() {
            if *yes {
                totals[j] += 1.;
            }
        }
        let mut sites = Vec::with_capacity(16);
        let mut sum = 0.;
        grid.near(e.latitude, e.longitude, 135., |cell, d| {
            let p = (-0.5 * (d / 26.).powi(2)).exp();
            sites.push((cell, p));
            sum += p;
        });
        assert!(sum > 0.);
        for (cell, p) in sites {
            for (j, yes) in used.iter().enumerate() {
                if *yes {
                    kernel[cell][j] += p / sum;
                }
            }
        }
    }
    (0..n)
        .map(|i| {
            let a = kernel[i];
            let b = exact[i];
            let scaled = |m: f64, count: f64| (m * n as f64 / count.max(1.)).ln_1p();
            let hist = (w.h[i] * n as f64).ln_1p();
            let all = scaled(a[0] + a[1], totals[8]);
            let large = scaled(a[0], totals[0]);
            let mut x = [0.; WIDTH];
            let c = w.x[i];
            x[..BLOCK].copy_from_slice(&[
                large - hist,
                scaled(a[1], totals[1]) - hist,
                all - hist,
                scaled(b[0], totals[7]) - large,
                scaled(b[1], totals[8]) - all,
                scaled(b[2], totals[9]) - hist,
                scaled(b[3], totals[10]) - hist,
                scaled(a[2], totals[2]) - hist,
                scaled(a[3], totals[3]) - all,
                scaled(a[4], totals[4]) - all,
                scaled(a[5], totals[5]) - large,
                scaled(a[6], totals[6]) - all,
                c[3],
                c[6],
                c[0],
                c[0] * c[0],
            ]);
            x[BLOCK..24].copy_from_slice(&[c[8], c[10], c[12], c[4], c[19], c[20], c[21], c[25]]);
            x
        })
        .collect()
}

struct Pair {
    issue: i64,
    h: Vec<f64>,
    y: Vec<usize>,
    x: Vec<Features>,
    // Trust is learned on the same training dates as the residual. Refit
    // both stages from scratch after validation, with the same schedule.
    offset: Vec<f64>,
}

fn build(grid: &Grid, inputs: &[Epicenter], w: &Period, fixed: bool) -> Result<Pair> {
    let mut x = activity_fields(grid, inputs, w.issue, w);
    let links = connections::features(grid, inputs, w.issue, fixed)?;
    assert_eq!(links.len(), x.len());
    for (row, link) in x.iter_mut().zip(links) {
        row[24..].copy_from_slice(&link);
        for v in row {
            assert!(v.is_finite());
            *v = v.clamp(-3., 3.);
        }
    }
    Ok(Pair {
        issue: w.issue,
        h: w.h.clone(),
        y: w.y.clone(),
        x,
        offset: vec![],
    })
}

fn calibrate(periods: &[Period], data: &mut [Pair], stop: usize) -> Gate {
    assert!(periods[..stop]
        .iter()
        .all(|w| w.issue < ISSUE && w.events > 0));
    let mut gate = Gate::default();
    for step in 0..TRUST_STEPS {
        update(&periods[..stop], &mut gate, step);
    }
    for (p, w) in data.iter_mut().zip(periods) {
        assert_eq!(p.issue, w.issue);
        p.offset =
            w.x.iter()
                .zip(&w.d)
                .map(|(x, d)| gate.trust(x) * d)
                .collect();
    }
    gate
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Linked,
    Local,
    Activity,
    Depth,
}
impl Mode {
    fn width(self) -> usize {
        match self {
            Self::Linked => WIDTH,
            Self::Local => 27,
            Self::Activity | Self::Depth => BLOCK,
        }
    }
}

fn correction(x: &Features, beta: &Features, offset: f64, mode: Mode) -> f64 {
    let prior = if mode == Mode::Activity { 0. } else { offset };
    prior
        + x[..mode.width()]
            .iter()
            .zip(beta)
            .map(|(v, b)| v * b)
            .sum::<f64>()
}

fn forecast_pair(w: &Pair, beta: &Features, mode: Mode, strength: f64) -> Vec<f64> {
    if strength == 0. {
        return w.h.clone();
    }
    let mut p: Vec<_> =
        w.x.iter()
            .enumerate()
            .map(|(i, x)| {
                let d = correction(x, beta, w.offset[i], mode);
                w.h[i] * (strength * d.clamp(-1.6, 1.6)).exp()
            })
            .collect();
    let z = p.iter().sum::<f64>();
    assert!(z.is_finite() && z > 0.);
    for v in &mut p {
        *v /= z;
    }
    p
}

// Retain the full log likelihood. Limit the influence of repeated hits in
// one cell on the smooth top-area objective only. The Direct derivative
// contains a log term, so replace its clipped counts with the actual counts.
fn residuals(p: &[f64], y: &[usize]) -> Vec<f64> {
    let capped: Vec<_> = y.iter().map(|&c| c.min(3)).collect();
    let extra = (y.iter().sum::<usize>() - capped.iter().sum::<usize>()) as f64;
    let (_, mut g) = objective(p, &capped);
    for i in 0..p.len() {
        g[i] += (y[i] - capped[i]) as f64 - extra * p[i];
    }
    g
}

fn projection(w: &Pair, beta: &Features, mode: Mode) -> Features {
    let n = w.y.iter().sum::<usize>() as f64;
    assert!(n > 0. && w.issue < ISSUE);
    let p = forecast_pair(w, beta, mode, 1.);
    let weight: Vec<_> = p
        .iter()
        .zip(&w.y)
        .map(|(p, &c)| 0.5 * (p * n + c as f64))
        .collect();
    let mut response = residuals(&p, &w.y);
    for (i, v) in response.iter_mut().enumerate() {
        let r = correction(&w.x[i], beta, w.offset[i], mode);
        *v = if r.abs() < 1.6 {
            100. * *v / weight[i]
        } else {
            0.
        };
    }
    // Each Makoto search sees at most sixteen coordinates. The intercept
    // cancels in the normalization of an unclipped log-density correction.
    let mut step = [0.; WIDTH];
    for start in (0..mode.width()).step_by(BLOCK) {
        let inputs: Vec<[f64; BLOCK]> =
            w.x.iter()
                .map(|row| {
                    std::array::from_fn(|j| {
                        if start + j < mode.width() {
                            row[start + j]
                        } else {
                            0.
                        }
                    })
                })
                .collect();
        let (coef, _) = regress::fit(&inputs, &response, &weight, [0.02 * n; BLOCK], 4000)
            .expect("Makoto network gradient");
        for i in start..(start + BLOCK).min(mode.width()) {
            step[i] = coef[i - start] / 100.;
        }
    }
    step
}

// Give each two-year period one vote. Cap the RMS step under history so
// that a noisy projection cannot move the whole map in one update.
fn learn_step(train: &[Pair], beta: &mut Features, mode: Mode, iter: usize) {
    let steps = parallel::map(train, |w| projection(w, beta, mode));
    let mut delta = [0.; WIDTH];
    for s in steps {
        for j in 0..mode.width() {
            delta[j] += s[j] / train.len() as f64;
        }
    }
    let rms = (train
        .iter()
        .map(|w| {
            w.x.iter()
                .zip(&w.h)
                .map(|(x, h)| h * correction(x, &delta, 0., mode).powi(2))
                .sum::<f64>()
        })
        .sum::<f64>()
        / train.len() as f64)
        .sqrt();
    let rate = (0.08 / rms.max(1e-8)).min(0.3) / (1. + 0.1 * iter as f64).sqrt();
    for j in 0..mode.width() {
        beta[j] += rate * delta[j];
    }
}

#[derive(Clone, Copy, Default, Serialize)]
struct Contrast {
    events: usize,
    hits: usize,
    history: usize,
    // Total log probability relative to the published history baseline.
    log: f64,
}
impl Contrast {
    fn add(&mut self, b: Self) {
        self.events += b.events;
        self.hits += b.hits;
        self.history += b.history;
        self.log += b.log;
    }
    fn net(self) -> i64 {
        self.hits as i64 - self.history as i64
    }
    fn wins(self) -> bool {
        self.net() > 0 && self.log > 0.
    }
    fn survives(self, blocks: &[Self]) -> bool {
        blocks
            .iter()
            .all(|b| self.net() > b.net() && self.log > b.log)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Trial {
    boundary: f64,
    updates: usize,
    strength: f64,
    periods: Vec<Contrast>,
    sectors: [Contrast; 6],
    total: Contrast,
    wins: usize,
    stable: bool,
    criterion: f64,
}

// Shrink a geometry adjustment toward the richer activity-only map near
// its top-area threshold. The width is in natural log probability units.
// The decision uses forecasts alone, including for the final pair.
fn shrink(p: &mut [f64], activity: &[f64], boundary: f64) {
    if boundary == 1. {
        return;
    }
    assert_eq!(activity.len(), p.len());
    let k = (p.len() as f64 * AREA).ceil() as usize;
    let mut sorted = activity.to_vec();
    let cut = *sorted
        .select_nth_unstable_by(k - 1, |a, b| b.total_cmp(a))
        .1;
    let mut sum = 0.;
    for (v, &q) in p.iter_mut().zip(activity) {
        let z = (q / cut).ln() / 0.75;
        let t = 1. - (1. - boundary) * (-0.5 * z * z).exp();
        *v = q * ((*v / q).ln() * t).exp();
        sum += *v;
    }
    for v in p {
        *v /= sum;
    }
}

fn validate(
    grid: &Grid,
    data: &[Pair],
    beta: &Features,
    mode: Mode,
    updates: usize,
    settings: (f64, f64),
    anchor: &[Vec<f64>],
) -> Trial {
    let (strength, boundary) = settings;
    let mut sectors = [Contrast::default(); 6];
    let mut periods = vec![];
    let mut total = Contrast::default();
    for (j, w) in data.iter().enumerate() {
        assert!((VALIDATE..ISSUE).contains(&w.issue));
        let mut p = forecast_pair(w, beta, mode, strength);
        if mode != Mode::Activity {
            shrink(&mut p, &anchor[j], boundary);
        }
        let selected = top(&p);
        let history = top(&w.h);
        let mut block = Contrast::default();
        for (i, &c) in w.y.iter().enumerate().filter(|(_, c)| **c > 0) {
            let value = Contrast {
                events: c,
                hits: c * usize::from(selected[i]),
                history: c * usize::from(history[i]),
                log: c as f64 * (p[i] / w.h[i]).ln(),
            };
            let j = ((grid.latlon[i][1] + 180.).rem_euclid(360.) / 60.) as usize;
            sectors[j].add(value);
            block.add(value);
        }
        periods.push(block);
        total.add(block);
    }
    assert_eq!(periods.len(), 4);
    let wins = periods.iter().filter(|b| b.wins()).count();
    let stable = wins >= 3 && total.wins() && total.survives(&periods) && total.survives(&sectors);
    let criterion = (total.log + 4. * total.net() as f64) / total.events as f64;
    Trial {
        boundary,
        updates,
        strength,
        periods,
        sectors,
        total,
        wins,
        stable,
        criterion,
    }
}

fn choose(
    grid: &Grid,
    train: &[Pair],
    val: &[Pair],
    mode: Mode,
    anchor: &[Vec<f64>],
) -> (Vec<Trial>, usize, Features) {
    assert!(train.iter().all(|w| w.issue < VALIDATE));
    let mut beta = [0.; WIDTH];
    let mut trials = vec![];
    let mut candidates = vec![];
    for iter in 0..*CHECKPOINTS.last().unwrap() {
        learn_step(train, &mut beta, mode, iter);
        if CHECKPOINTS.contains(&(iter + 1)) {
            for strength in [0.5, 1., 1.25] {
                for boundary in [1., 0.25] {
                    if mode == Mode::Activity && boundary != 1. {
                        continue;
                    }
                    trials.push(validate(
                        grid,
                        val,
                        &beta,
                        mode,
                        iter + 1,
                        (strength, boundary),
                        anchor,
                    ));
                    candidates.push(beta);
                }
            }
        }
    }
    // Keep an experimental map for comparison even when only the reference is
    // eligible. A nonpositive validation log gain fails the first guard.
    let best = (0..trials.len())
        .max_by(|&a, &b| {
            let l = &trials[a];
            let r = &trials[b];
            l.stable
                .cmp(&r.stable)
                .then((l.total.log > 0.).cmp(&(r.total.log > 0.)))
                .then(l.criterion.total_cmp(&r.criterion))
                .then(b.cmp(&a))
        })
        .unwrap();
    (trials, best, candidates[best])
}

// The incremental model begins with the independently selected 30 km map.
// Learn from how replacing 30 km with reported depths changes *each*
// geometry descriptor. Depth eligibility is identical in both arms, so its
// column instead tests a stronger direct adjustment in deep components.
fn differences(real: &Features, flat: &Features) -> Features {
    let mut out = [0.; WIDTH];
    for j in 0..BLOCK {
        assert_eq!(real[j], flat[j]);
        out[j] = (real[BLOCK + j] - flat[BLOCK + j]).clamp(-3., 3.);
    }
    assert_eq!(real[19], flat[19]);
    out[3] = (out[0] * real[20]).clamp(-3., 3.);
    out
}

struct Fit {
    beta: Features,
    mode: Mode,
    updates: usize,
    strength: f64,
    boundary: f64,
}

impl Fit {
    fn refit(&mut self, train: &[Pair]) {
        self.beta = [0.; WIDTH];
        for iter in 0..self.updates {
            learn_step(train, &mut self.beta, self.mode, iter);
        }
    }

    fn apply(&self, w: &Pair, anchor: &[f64]) -> Vec<f64> {
        let mut p = forecast_pair(w, &self.beta, self.mode, self.strength);
        shrink(&mut p, anchor, self.boundary);
        p
    }
}

fn select_fit(
    grid: &Grid,
    data: &[Pair],
    name: &str,
    mode: Mode,
    anchor: &[Vec<f64>],
) -> (Fit, Value) {
    let train = data.partition_point(|w| w.issue < VALIDATE);
    let end = data.partition_point(|w| w.issue < ISSUE);
    let (trials, best, beta) = choose(grid, &data[..train], &data[train..end], mode, anchor);
    let b = &trials[best];
    let reference = if name == "incremental" {
        "fixed"
    } else {
        "history"
    };
    eprintln!(
        "{name}: {} steps at {}, boundary {}, validation vs {reference} {:+} hits, {:+.6} nats, {} wins, stable={}",
        b.updates,b.strength,b.boundary,b.total.net(),b.total.log/b.total.events as f64,b.wins,b.stable
    );
    let fit = Fit {
        beta,
        mode,
        updates: b.updates,
        strength: b.strength,
        boundary: b.boundary,
    };
    let spec = json!({"features":mode.width(),"updates":b.updates,"strength":b.strength,
        "boundary":b.boundary,"eligible":b.stable,"validation":trials,"selected":best,
        "reference":reference});
    (fit, spec)
}

fn pairs(
    grid: &Grid,
    inputs: &[Epicenter],
    fixed: bool,
    export: bool,
) -> Result<(Vec<Period>, Vec<Pair>)> {
    eprintln!("Reading rolling forecasts (fixed depth: {fixed})");
    let windows = periods(grid, inputs, fixed, export)?;
    let data = parallel::map(&windows, |w| {
        build(grid, inputs, w, fixed).map_err(|e| e.to_string())
    })
    .into_iter()
    .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok((windows, data))
}

fn incremental_data(real: &[Pair], flat: &[Pair], fixed: &Fit, activity: &Fit) -> Vec<Pair> {
    real.iter()
        .zip(flat)
        .map(|(a, b)| {
            let anchor = activity.apply(b, &[]);
            Pair {
                issue: a.issue,
                h: fixed.apply(b, &anchor),
                y: a.y.clone(),
                offset: vec![0.; a.h.len()],
                x: a.x
                    .iter()
                    .zip(&b.x)
                    .map(|(x, q)| differences(x, q))
                    .collect(),
            }
        })
        .collect()
}

fn compute(grid: &Grid, inputs: &[Epicenter], export: bool) -> Result<(Value, Vec<u8>)> {
    let (real_windows, mut real) = pairs(grid, inputs, false, export)?;
    let (flat_windows, mut flat) = pairs(grid, inputs, true, export)?;
    let train = real.partition_point(|w| w.issue < VALIDATE);
    let end = real.partition_point(|w| w.issue < ISSUE);
    assert_eq!((train, end, real.len()), (7, 11, 11 + usize::from(export)));
    assert_eq!(real.len(), flat.len());
    for (a, b) in real.iter().zip(&flat) {
        assert_eq!(a.issue, b.issue);
        assert_eq!(a.h, b.h);
        assert_eq!(a.y, b.y);
        assert_eq!(a.y.iter().sum::<usize>() == 0, a.issue == ISSUE);
    }
    let targets: Vec<_> = real.iter().map(|w| w.y.iter().sum::<usize>()).collect();

    eprintln!("Fitting through 2015");
    calibrate(&real_windows, &mut real, train);
    calibrate(&flat_windows, &mut flat, train);
    let (mut activity, activity_spec) = select_fit(grid, &real, "activity", Mode::Activity, &[]);
    let anchor: Vec<_> = real[train..end]
        .iter()
        .map(|w| activity.apply(w, &[]))
        .collect();
    let (mut trained, trained_spec) = select_fit(grid, &real, "trained", Mode::Linked, &anchor);
    let (mut local, local_spec) = select_fit(grid, &real, "local", Mode::Local, &anchor);
    let (mut fixed, fixed_spec) = select_fit(grid, &flat, "fixed", Mode::Linked, &anchor);
    let extra = incremental_data(&real[..end], &flat[..end], &fixed, &activity);
    let fixed_anchor: Vec<_> = extra[train..].iter().map(|w| w.h.clone()).collect();
    let (mut incremental, extra_spec) =
        select_fit(grid, &extra, "incremental", Mode::Depth, &fixed_anchor);
    drop(extra);
    let mut models = json!({"activity":activity_spec,"trained":trained_spec,"local":local_spec,
        "fixed":fixed_spec,"incremental":extra_spec});
    let order = [
        "trained",
        "fixed",
        "local",
        "activity",
        "incremental",
        "history",
    ];
    let mut bytes = vec![];
    if export {
        eprintln!("Refitting through 2023");
        let gate = calibrate(&real_windows, &mut real, end);
        let flat_gate = calibrate(&flat_windows, &mut flat, end);
        activity.refit(&real[..end]);
        trained.refit(&real[..end]);
        local.refit(&real[..end]);
        fixed.refit(&flat[..end]);
        let extra = incremental_data(&real, &flat, &fixed, &activity);
        incremental.refit(&extra[..end]);
        let active = activity.apply(&real[end], &[]);
        let p = trained.apply(&real[end], &active);
        let q = fixed.apply(&flat[end], &active);
        assert_eq!(q, extra[end].h);
        let no_links = local.apply(&real[end], &active);
        let added = incremental.apply(&extra[end], &q);
        for (name, fit) in order
            .iter()
            .zip([&trained, &fixed, &local, &activity, &incremental])
        {
            models[*name]["coefficients"] = json!(fit.beta);
        }
        models["trained"]["gate"] = json!(gate);
        models["local"]["gate"] = json!(gate);
        models["fixed"]["gate"] = json!(flat_gate);
        for map in [&p, &q, &no_links, &active, &added, &real[end].h] {
            assert_eq!(map.len(), grid.len());
            for &v in map {
                let f = v as f32;
                assert!(f.is_finite() && f > 0.);
                bytes.extend_from_slice(&f.to_le_bytes());
            }
        }
    }
    let names: Vec<_> = LABELS.iter().chain(connections::NAMES.iter()).collect();
    let mut delta: Vec<_> = names[BLOCK..]
        .iter()
        .map(|s| format!("3D minus fixed: {s}"))
        .collect();
    delta[3] = "direct correction difference times 3D deep share".to_string();
    let spec = json!({
        "order":order,"bands":BANDS,"area":AREA,"minimum":4.8,"issue":ISSUE,
        "through":ISSUE+1,"trainingThrough":VALIDATE-1,"validationThrough":ISSUE-1,
        "trainingTargetsAtIssue":targets.get(end).copied().unwrap_or(0),"trustSteps":TRUST_STEPS,
        "trainingTargets":targets[..train].iter().sum::<usize>(),
        "validationTargets":targets[train..end].iter().sum::<usize>(),
        "trainingIssues":(FIRST..VALIDATE).step_by(2).collect::<Vec<_>>(),
        "validationIssues":(VALIDATE..ISSUE).step_by(2).collect::<Vec<_>>(),
        "sectorStarts":[-180,-120,-60,0,60,120],
        "features":names,"incrementalFeatures":delta,"maps":models
    });
    Ok((spec, bytes))
}

pub fn run(grid: &Grid, inputs: &[Epicenter], export: bool) -> Result<()> {
    let (spec, bytes) = compute(grid, inputs, export)?;
    let mut model = serde_json::to_vec_pretty(&spec)?;
    model.push(b'\n');
    if !export {
        fs::write(root().join(".cache/footprint/network-dev.json"), model)?;
        return Ok(());
    }
    let dir = root().join("research/footprint/network");
    fs::create_dir_all(&dir)?;
    let locked = dir.join("network-lock.json").exists();
    for (name, content) in [("network-model.json", model), ("network.bin", bytes)] {
        let dest = dir.join(name);
        if locked {
            if fs::read(dest)? != content {
                return Err(format!("rebuild differs from frozen {name}").into());
            }
        } else {
            fs::write(dest, content)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sharp_activity_ignores_outcomes_and_wraps_at_the_antimeridian() {
        let grid = Grid::new(BANDS);
        let n = grid.len();
        let mut w = Period {
            issue: 2018,
            x: vec![[0.; F]; n],
            h: vec![1. / n as f64; n],
            y: vec![0; n],
            events: 0,
            d: vec![0.; n],
        };
        let quake = |time: &str| {
            serde_json::from_value::<Epicenter>(
                json!({"time":time,"longitude":179.99,"latitude":0.,"mag":5.,"depth":30.}),
            )
            .unwrap()
        };
        let inputs = [quake("2017-12-31"), quake("2018-01-01")];
        let x = activity_fields(&grid, &inputs[..1], 2018, &w);
        w.y[0] = 64;
        w.events = 64;
        assert_eq!(x, activity_fields(&grid, &inputs, 2018, &w));
        for lon in [-179.9, 179.9] {
            assert!(x[grid.index(0., lon)][0] > 0.);
        }
    }

    #[test]
    fn rank_cap_keeps_every_log_score_derivative() {
        let mut y = vec![0; 80];
        y[2] = 33;
        y[7] = 2;
        let mut p: Vec<_> = (1..=80).map(|i| i as f64 / 3240.).collect();
        let mut capped = y.clone();
        capped[2] = 3;
        let score = |q: &[f64]| {
            let z = q.iter().sum::<f64>();
            let normalized: Vec<_> = q.iter().map(|v| v / z).collect();
            objective(&normalized, &capped).0 + 30. * normalized[2].ln()
        };
        let g = residuals(&p, &y);
        assert!(g.iter().sum::<f64>().abs() < 1e-10);
        let eps = 1e-5_f64;
        for i in [2, 7, 76, 79] {
            let a = p[i];
            p[i] = a * eps.exp();
            let plus = score(&p);
            p[i] = a * (-eps).exp();
            let minus = score(&p);
            p[i] = a;
            assert!(((plus - minus) / (2. * eps) - g[i]).abs() < 1e-6);
        }
    }

    #[test]
    fn ablations_drop_the_right_columns_and_history_is_exact() {
        let mut w = Pair {
            issue: 2008,
            h: vec![0.6, 0.4],
            y: vec![0, 2],
            x: vec![[0.; WIDTH]; 2],
            offset: vec![0., 0.],
        };
        let beta = [1.; WIDTH];
        w.x[0][27] = 1.;
        assert_eq!(forecast_pair(&w, &beta, Mode::Local, 1.), w.h);
        assert!(forecast_pair(&w, &beta, Mode::Linked, 1.)[0] > 0.6);
        w.offset[0] = 1.;
        w.x[0][26] = 1.;
        assert_eq!(forecast_pair(&w, &beta, Mode::Activity, 1.), w.h);
        assert!(forecast_pair(&w, &beta, Mode::Local, 1.)[0] > 0.6);
        assert_eq!(forecast_pair(&w, &beta, Mode::Linked, 0.), w.h);
    }

    #[test]
    fn depth_contrast_is_zero_if_the_geometries_are_identical() {
        let fixed = [0.5; WIDTH];
        assert_eq!(differences(&fixed, &fixed), [0.; WIDTH]);
        let mut real = fixed;
        real[16] += 2.;
        real[20] = 0.75;
        real[31] -= 0.25;
        let delta = differences(&real, &fixed);
        assert_eq!(delta[0], 2.);
        assert_eq!(delta[3], 1.5);
        assert_eq!(delta[4], 0.25);
        assert_eq!(delta[15], -0.25);
        assert_eq!(delta[16..], [0.; BLOCK]);
    }

    #[test]
    fn discounted_boundary_moves_toward_activity() {
        let q = [0.25; 4];
        let mut p = [0.1, 0.2, 0.3, 0.4];
        let original = p;
        shrink(&mut p, &q, 1.);
        assert_eq!(original, p);
        shrink(&mut p, &q, 0.25);
        assert!((p.iter().sum::<f64>() - 1.).abs() < 1e-12);
        assert!((p[3] / p[0] - 4_f64.powf(0.25)).abs() < 1e-12);
    }

    #[test]
    fn gains_concentrated_in_one_block_fail_the_guard() {
        let a = Contrast {
            events: 100,
            hits: 51,
            history: 50,
            log: 1.,
        };
        let mut total = a;
        total.add(a);
        assert!(total.survives(&[a, a]));
        assert!(!total.survives(&[Contrast { hits: 52, ..a }]));
        assert!(!total.survives(&[Contrast { log: 3., ..a }]));
    }

    #[test]
    #[should_panic]
    fn new_learner_cannot_train_on_the_issued_map() {
        projection(
            &Pair {
                issue: ISSUE,
                h: vec![],
                y: vec![1],
                x: vec![],
                offset: vec![],
            },
            &[0.; WIDTH],
            Mode::Linked,
        );
    }
}
