//! Select a shared schedule for the learned mixtures using earlier years.
//! Each forecast stays fixed over both years in its window.
use super::*;
use context::Window;
use gate::{update, Gate};
use serde_json::{json, Value};

const TRAIN: usize = 6;
const STEPS: [usize; 4] = [1, 4, 10, 20];
const NAMES: [&str; 5] = ["mixture", "fixed", "noGeometry", "uniform", "global"];

fn top(p: &[f64]) -> Vec<bool> {
    let k = (AREA * p.len() as f64).ceil() as usize;
    let mut ids: Vec<_> = (0..p.len()).collect();
    ids.select_nth_unstable_by(k - 1, |&i, &j| {
        (p[j] as f32).total_cmp(&(p[i] as f32)).then(i.cmp(&j))
    });
    let mut mask = vec![false; p.len()];
    for &i in &ids[..k] {
        mask[i] = true;
    }
    mask
}

#[derive(Clone, Copy, Serialize, Default, Debug)]
struct Score {
    events: usize,
    hits: usize,
    active: usize,
    log: f64,
}
impl Score {
    fn add(&mut self, s: Score) {
        self.events += s.events;
        self.hits += s.hits;
        self.active += s.active;
        self.log += s.log;
    }
    fn vs(self, r: Score) -> Value {
        assert_eq!(self.events, r.events);
        json!({"hits":r.hits,"gain":(self.log-r.log)/self.events as f64, "activeHits":r.active})
    }
    fn utility(self, r: Score) -> f64 {
        (self.log - r.log + 2. * (self.hits as f64 - r.hits as f64)) / self.events as f64
    }
}
fn score(w: &Window, p: &[f64]) -> Score {
    assert!(w.issue < ISSUE && w.events > 0);
    let selected = top(p);
    let mut s = Score {
        events: w.events,
        ..Score::default()
    };
    for (i, &count) in w.y.iter().enumerate() {
        if count > 0 {
            if selected[i] {
                s.hits += count;
                s.active += 1;
            }
            s.log += count as f64 * (p[i] as f32 as f64).ln();
        }
    }
    s
}

// The 2-map gate must be blind to all surface summaries and their history.
fn without_shape(real: &[Window]) -> Vec<Window> {
    real.iter()
        .map(|w| {
            let mut x = w.x.clone();
            for row in &mut x {
                for i in [8, 9, 11, 13] {
                    row[i] = 0.;
                }
            }
            let p = w.p.iter().map(|&[_, a, d]| [a, a, d]).collect();
            Window {
                issue: w.issue,
                events: w.events,
                y: w.y.clone(),
                x,
                p,
            }
        })
        .collect()
}
fn configurations(focus: f64) -> [Gate; 5] {
    let start = Gate {
        focus,
        ..Default::default()
    };
    [
        start,
        start,
        Gate {
            without: true,
            ..start
        },
        start,
        Gate {
            global: true,
            ..start
        },
    ]
}
fn advance(windows: [&[Window]; 5], rules: &mut [Gate; 5], steps: usize, n: usize) {
    for (j, g) in rules.iter_mut().enumerate() {
        if j != 3 {
            while g.steps < steps {
                update(&windows[j][..n], g);
            }
        }
    }
}

#[derive(Serialize)]
struct Trial {
    steps: usize,
    merit: f64,
    totals: [Score; 8],
    pairs: Vec<[Score; 8]>,
}

fn evaluate(windows: [&[Window]; 5], rules: &[Gate; 5]) -> Trial {
    let mut totals = [Score::default(); 8];
    let mut pairs = vec![];
    for k in TRAIN..10 {
        let w = &windows[0][k];
        let scores: [Score; 8] = std::array::from_fn(|i| {
            let p = if i < 5 {
                rules[i].predict(&windows[i][k]).p
            } else {
                w.p.iter().map(|q| q[i - 5]).collect()
            };
            score(w, &p)
        });
        for (total, s) in totals.iter_mut().zip(scores) {
            total.add(s);
        }
        pairs.push(scores);
    }
    // Use half the pooled utility and half the weakest leave-one-pair-out
    // utility. Prevent one exceptionally favorable sequence choosing the fit.
    let utility = |drop: usize| {
        let mut s = [Score::default(); 8];
        for (i, row) in pairs.iter().enumerate() {
            if i != drop {
                for (out, &r) in s.iter_mut().zip(row) {
                    out.add(r);
                }
            }
        }
        (s[0].utility(s[6]) + s[1].utility(s[6]) + s[2].utility(s[6])) / 3.
    };
    let merit = 0.5 * (utility(4) + (0..4).map(utility).fold(f64::INFINITY, f64::min));
    Trial {
        steps: rules[0].steps,
        merit,
        totals,
        pairs,
    }
}

fn train(windows: [&[Window]; 5]) -> (usize, Value) {
    let mut trials = vec![];
    let mut rules = configurations(1.);
    for steps in STEPS {
        advance(windows, &mut rules, steps, TRAIN);
        let trial = evaluate(windows, &rules);
        eprintln!(
            "step {steps} · hits {:?} · vs Activity {:.6} nats/event · merit {:.6}",
            trial.totals.map(|s| s.hits),
            (trial.totals[0].log - trial.totals[6].log) / trial.totals[0].events as f64,
            trial.merit
        );
        trials.push(trial);
    }
    let (index, best) = trials
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.merit.total_cmp(&b.1.merit))
        .unwrap();
    let t = best.totals;
    let m = t[0];
    (
        best.steps,
        json!({
            "hits":m.hits,"events":m.events,"activeHits":m.active,
            "againstFixed":m.vs(t[1]),"againstNoGeometry":m.vs(t[2]),"againstEqual":m.vs(t[3]),"againstGlobal":m.vs(t[4]),
            "againstGeometry":m.vs(t[5]),"againstActivity":m.vs(t[6]),"againstDepth":m.vs(t[7]),
            "order":["mixture","fixed","noGeometry","uniform","global","density","activity","depthOnly"],
            "selected":index,"trials":trials
        }),
    )
}
pub(super) fn run(grid: &Grid, final_fit: bool) -> Result<()> {
    let end = if final_fit { ISSUE } else { ISSUE - 2 };
    let issues: Vec<_> = (2004..=end).step_by(2).collect();
    let packets = parallel::map(&issues, |&i| Packet::load(i, grid.len()).unwrap());
    let real = context::windows(grid, &packets, false);
    let flat = context::windows(grid, &packets, true);
    let without = without_shape(&real);
    let windows = [real.as_slice(), &flat, &without, &real, &real];
    let training = real[..TRAIN].iter().map(|w| w.events).sum::<usize>();
    let validation = real[TRAIN..10].iter().map(|w| w.events).sum::<usize>();
    assert_eq!((training, validation), (40586, 24665));
    let (steps, checks) = train(windows);
    eprintln!("Selected {steps} updates");
    if !final_fit {
        fs::write(
            root().join(".cache/footprint/mixture-dev.json"),
            serde_json::to_vec_pretty(&checks)?,
        )?;
        return Ok(());
    }
    let n = grid.len();
    let last = packets.last().unwrap();
    assert_eq!(last.issue, ISSUE);
    let density = fs::read(root().join("public/data/density.bin"))?;
    for (j, k) in [0, 2, 4, 1].into_iter().enumerate() {
        assert!(last.maps[j]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .eq(density[4 * k * n..4 * (k + 1) * n].iter().copied()));
    }
    let mut refit = configurations(1.);
    advance(windows, &mut refit, steps, 10);
    let mut maps = vec![];
    let mut weights = vec![];
    for (j, g) in refit.iter().enumerate() {
        let w = &windows[j][10];
        assert_eq!((w.issue, w.events), (ISSUE, 0));
        let f = g.predict(w);
        maps.extend(f.p.iter().flat_map(|&p| (p as f32).to_le_bytes()));
        if j == 0 {
            weights.extend(
                f.weights
                    .iter()
                    .flatten()
                    .flat_map(|&v| (v as f32).to_le_bytes()),
            );
        }
    }
    let model = json!({
        "bands":240,"area":AREA,"issue":ISSUE,"through":2025,"minimum":4.8,"order":NAMES,
        "trainingThrough":2015,"validationThrough":2023,"trainingTargetsAtIssue":0,
        "trainingEvents":training,"validationEvents":validation,"refitEvents":training+validation,
        "validation":checks,"gates":refit,"features":context::INPUTS,
        "experts":["density","activity","depthOnly"],"schedule":steps,
        "windows":packets.iter().map(|s|json!({"issue":s.issue,"through":s.through,"expertPairs":s.pairs,"targets":s.counts.iter().sum::<usize>()})).collect::<Vec<_>>()
    });
    let out = root().join("public/data");
    for (name, bytes) in [
        ("mixture.bin", maps),
        ("mixture-weights.bin", weights),
        ("mixture-model.json", serde_json::to_vec_pretty(&model)?),
    ] {
        let path = out.join(name);
        if out.join("mixture-lock.json").exists() {
            if fs::read(path)? != bytes {
                return Err(format!("{name} differs from frozen forecast").into());
            }
        } else {
            fs::write(path, bytes)?;
        }
    }
    Ok(())
}
