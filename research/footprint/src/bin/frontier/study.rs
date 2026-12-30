//! Choose a single schedule on 2016–23, then refit all arms through 2023.
//! The base learners update between completed pairs. The correction weights
//! remain frozen across the four validation pairs.
use super::*;
use inputs::Window;
use learn::{reconcile, Fit};

#[derive(Default, Serialize, Clone, Copy)]
struct Score {
    events: usize,
    hits: usize,
    months: usize,
    month_hits: usize,
    log: f64,
}
impl Score {
    fn add(&mut self, s: Score) {
        self.hits += s.hits;
        self.events += s.events;
        self.months += s.months;
        self.month_hits += s.month_hits;
        self.log += s.log;
    }
    fn gain(&self, s: Self) -> f64 {
        assert_eq!(self.events, s.events);
        (self.log - s.log) / self.events as f64
    }
    fn coverage(&self) -> f64 {
        0.5 * (self.hits as f64 / self.events as f64 + self.month_hits as f64 / self.months as f64)
    }
}
fn score(w: &Window, p: &[f64]) -> Score {
    assert!(w.issue < ISSUE);
    let mut s = Score::default();
    for (i, yes) in top(p).into_iter().enumerate() {
        let n = w.y[i];
        let m = w.months[i];
        s.events += n;
        s.months += m;
        s.log += n as f64 * (p[i] as f32 as f64).ln();
        if yes {
            s.hits += n;
            s.month_hits += m;
        }
    }
    s
}
const STEPS: [usize; 4] = [3, 6, 12, 24];
const STRENGTH: [f64; 5] = [0., 0.125, 0.25, 0.5, 1.];

fn validate(windows: &[Window]) -> (usize, usize, f64, Value) {
    let (train, val) = windows.split_at(TRAIN);
    let val = &val[..4];
    assert_eq!(
        (train.last().unwrap().issue, val[0].issue, val[3].issue),
        (2014, 2016, 2022)
    );
    let mut fit = Fit::start(train);
    let mut trials = vec![];
    let mut best = f64::NEG_INFINITY;
    let mut selected = (0, 0., Value::Null);
    let mut inc = Score::default();
    let mut stats = Score::default();
    let mut initial = Score::default();
    for w in val {
        inc.add(score(w, &w.network));
        stats.add(score(w, &w.stats));
        initial.add(score(w, &reconcile(&w.stats, &w.network)));
    }
    eprintln!(
        "Earlier maps · incremental {} · stats {} · stats vs incremental {:+.6}",
        inc.hits,
        stats.hits,
        stats.gain(inc)
    );
    // The intensity score peaks earlier than area coverage in development.
    // Pick its stopping point by log score alone, before imposing any mask.
    let mut earlier = Vec::new();
    let mut checkpoints = Vec::new();
    let mut probabilities = vec![];
    let mut stop = 0;
    let mut peak = f64::NEG_INFINITY;
    for steps in STEPS {
        fit.advance(train, steps, steps);
        let raw = val.iter().map(|w| fit.intensity(w).1).collect::<Vec<_>>();
        let mut total = Score::default();
        for (w, p) in val.iter().zip(&raw) {
            total.add(score(w, p));
        }
        earlier.push(json!({"steps":steps,"total":total,"gain":total.gain(stats)}));
        if total.log > peak {
            stop = steps;
            peak = total.log;
            probabilities = raw;
        }
        checkpoints.push(fit.clone());
    }
    for (steps, fit) in STEPS.into_iter().zip(checkpoints) {
        for strength in STRENGTH {
            let mut total = Score::default();
            let mut rows = vec![];
            let mut per_pair = vec![];
            for (w, p) in val.iter().zip(&probabilities) {
                let out = reconcile(p, &fit.rank(w, strength));
                let got = score(w, &out);
                let reference = score(w, &reconcile(&w.stats, &w.network));
                total.add(got);
                let gain = got.gain(reference);
                per_pair.push(gain + 2. * (got.coverage() - reference.coverage()));
                rows.push(json!({"issue":w.issue,"forecast":got,"initial":reference,"incremental":score(w,&w.network),"depthOnly":score(w,&w.stats)}));
            }
            // Penalize dependence on a single validation pair. Keep both
            // ordinary hits and one vote per occupied month in selection.
            let pooled = total.gain(initial) + 2. * (total.coverage() - initial.coverage());
            let weakest = (per_pair.iter().sum::<f64>()
                - per_pair.iter().copied().fold(f64::NEG_INFINITY, f64::max))
                / 3.;
            let merit = 0.5 * (pooled + weakest);
            eprintln!("steps {steps} rank {strength} · hits {} months {} log vs stats {:+.6} utility {:+.6}",total.hits,total.month_hits,total.gain(stats),merit);
            let row =
                json!({"steps":steps,"strength":strength,"merit":merit,"score":total,"pairs":rows});
            if merit > best {
                best = merit;
                selected = (
                    steps,
                    strength,
                    json!({"selected":trials.len(),"hits":total.hits,"incrementalHits":inc.hits,"depthHits":stats.hits,
                "vsIncremental":total.gain(inc),"vsDepth":total.gain(stats),"initial":initial,"vsInitial":total.gain(initial)}),
                );
            }
            trials.push(row);
        }
    }
    selected.2["trials"] = json!(trials);
    selected.2["intensityTrials"] = json!(earlier);
    (stop, selected.0, selected.1, selected.2)
}
fn append(out: &mut Vec<u8>, p: &[f64]) {
    for &v in p {
        out.extend_from_slice(&(v as f32).to_le_bytes());
    }
}
fn save(name: &str, bytes: &[u8]) -> Result<()> {
    let dir = root().join("public/data");
    let path = dir.join(name);
    if dir.join("frontier-lock.json").exists() {
        if fs::read(&path)? != bytes {
            return Err(format!("different frozen {name}").into());
        }
    } else {
        fs::write(path, bytes)?;
    }
    Ok(())
}
pub(super) fn run(g: &Grid, final_fit: bool) -> Result<()> {
    let archive = inputs::archive(g, "history.csv")?;
    let catalog = inputs::archive(g, "geometry.csv")?;
    let issues = (2004..=if final_fit { ISSUE } else { ISSUE - 2 })
        .step_by(2)
        .collect::<Vec<_>>();
    let load = |arm| {
        parallel::map(&issues, |&year| {
            inputs::load(g, &archive, &catalog, year, arm).unwrap()
        })
    };
    let real = load(Arm::Measured);
    let count = |rows: &[Window]| rows.iter().flat_map(|w| &w.y).sum::<usize>();
    let (train, valid) = (count(&real[..TRAIN]), count(&real[TRAIN..10]));
    assert_eq!((train, valid), (40586, 24665));
    let (probability_steps, steps, strength, validation) = validate(&real);
    eprintln!("Chosen on 2016–23 · {probability_steps} intensity updates · {steps} ranking updates · strength {strength}");
    if !final_fit {
        fs::write(
            root().join(".cache/footprint/frontier-dev.json"),
            serde_json::to_vec_pretty(&validation)?,
        )?;
        return Ok(());
    }
    let windows=real.iter().map(|w|json!({"issue":w.issue,"through":w.issue-1,"events":w.y.iter().sum::<usize>(),"months":w.months.iter().sum::<usize>()})).collect::<Vec<_>>();
    let mut models = vec![];
    let mut maps = vec![];
    let mut details = vec![];
    for arm in [Arm::Measured, Arm::Fixed, Arm::Summary] {
        let other;
        let data = if arm == Arm::Measured {
            &real
        } else {
            other = load(arm);
            &other
        };
        let target = &data[10];
        assert_eq!(target.issue, ISSUE);
        assert_eq!(
            (
                target.y.iter().sum::<usize>(),
                target.months.iter().sum::<usize>()
            ),
            (0, 0)
        );
        let mut fit = Fit::start(&data[..10]);
        fit.advance(&data[..10], probability_steps, steps);
        let (active, raw) = fit.intensity(target);
        let ranking = fit.rank(target, strength);
        let p = reconcile(&raw, &ranking);
        if arm == Arm::Measured {
            for m in [&target.network, &active, &raw, &ranking] {
                append(&mut details, m);
            }
        }
        append(&mut maps, &p);
        models.push(fit);
    }
    let target = &real[10];
    append(&mut maps, &reconcile(&target.stats, &target.network));
    let model = json!({"order":ORDER,"area":AREA,"minimum":4.8,"bands":240,"issue":ISSUE,"through":ISSUE+1,
          "trainingThrough":2015,"validationThrough":2023,"trainingTargetsAtIssue":0,
          "trainingEvents":train,"validationEvents":valid,"refitEvents":train+valid,
          "features":inputs::LABELS,"probabilitySteps":probability_steps,"steps":steps,"strength":strength,"validation":validation,
          "models":models,"windows":windows,"details":["incremental","occupancy","intensity","rank"]});
    save("frontier-model.json", &serde_json::to_vec_pretty(&model)?)?;
    save("frontier.bin", &maps)?;
    save("frontier-details.bin", &details)?;
    Ok(())
}
