//! Scores are calculated from one reconciled map per period. The four
//! development windows never enter the initial residual training set.
use super::*;
use fit::{predict, train, Scale};
use inputs::Window;

#[derive(Default, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
struct Score {
    events: usize,
    hits: usize,
    combined_hits: usize,
    months: usize,
    active_hits: usize,
    combined_active: usize,
    net_log: f64,
    changed: usize,
}
impl Score {
    fn observed(w: &Window, p: &[f64]) -> Self {
        assert!(w.issue < ISSUE);
        let mut score = Score::default();
        for (i, (a, b)) in top(p).into_iter().zip(top(&w.base)).enumerate() {
            let y = w.y[i];
            let m = w.months[i];
            score.events += y;
            score.months += m;
            score.net_log += y as f64 * ((p[i] as f32 as f64) / (w.base[i] as f32 as f64)).ln();
            score.hits += usize::from(a) * y;
            score.combined_hits += usize::from(b) * y;
            score.active_hits += usize::from(a) * m;
            score.combined_active += usize::from(b) * m;
            score.changed += usize::from(a && !b);
        }
        score
    }
    fn merge(&mut self, q: Self) {
        self.events += q.events;
        self.hits += q.hits;
        self.combined_hits += q.combined_hits;
        self.months += q.months;
        self.active_hits += q.active_hits;
        self.combined_active += q.combined_active;
        self.net_log += q.net_log;
        self.changed += q.changed;
    }
    fn gain(self) -> f64 {
        self.net_log / self.events as f64
    }
    fn merit(self) -> f64 {
        self.gain()
            + (self.hits as f64 - self.combined_hits as f64) / self.events as f64
            + (self.active_hits as f64 - self.combined_active as f64) / self.months as f64
    }
}
const SCALES: [f64; 5] = [0., 0.25, 0.5, 1., 1.5];
fn validate(ws: &[Window]) -> (Scale, Value) {
    let valid = &ws[TRAIN..10];
    let fits = train(&ws[..TRAIN], true);
    let deltas = parallel::map(valid, |w| predict(&fits, w, false));
    let mut best = f64::NEG_INFINITY;
    let mut chosen = (
        Scale {
            intensity: 0.,
            rank: 0.,
        },
        Value::Null,
    );
    let mut trials = vec![];
    for intensity in SCALES {
        for rank in SCALES {
            let scale = Scale { intensity, rank };
            let pairs = parallel::map(&[0, 1, 2, 3], |&i| {
                let w = &valid[i];
                Score::observed(w, &deltas[i].map(w, scale))
            });
            let mut s = Score::default();
            for &v in &pairs {
                s.merge(v);
            }
            let worst = (0..pairs.len())
                .map(|omit| {
                    let mut rest = Score::default();
                    for (i, &v) in pairs.iter().enumerate() {
                        if omit != i {
                            rest.merge(v);
                        }
                    }
                    rest.merit()
                })
                .fold(f64::INFINITY, f64::min);
            let merit = 0.5 * (s.merit() + worst);
            eprintln!("intensity {intensity:>4} rank {rank:>4} · {} hits {} months {} swaps · log {:+.6} merit {:+.6}",s.hits,s.active_hits,s.changed,s.gain(),merit);
            if merit > best {
                best = merit;
                chosen = (
                    scale,
                    json!({"selected":trials.len(),"events":s.events,"hits":s.hits,"combinedHits":s.combined_hits,"gain":s.gain(),
                "activeHits":s.active_hits,"combinedActive":s.combined_active,"merit":merit}),
                );
            }
            trials.push(json!({"scale":scale,"merit":merit,"total":s,"pairs":pairs}));
        }
    }
    chosen.1["trials"] = json!(trials);
    chosen
}
fn append(out: &mut Vec<u8>, p: &[f64]) {
    for &v in p {
        out.extend_from_slice(&(v as f32).to_le_bytes());
    }
}
fn store(name: &str, bytes: &[u8]) -> Result<()> {
    let dir = root().join("public/data");
    let file = dir.join(name);
    if dir.join("residual-lock.json").exists() {
        if fs::read(file)? != bytes {
            return Err(format!("different frozen {name}").into());
        }
    } else {
        fs::write(file, bytes)?;
    }
    Ok(())
}
pub(super) fn run(g: &Grid, final_fit: bool) -> Result<()> {
    let ws = features::windows(g, false, final_fit)?;
    let count = |t: &[Window]| t.iter().flat_map(|w| &w.y).sum::<usize>();
    let training = count(&ws[..TRAIN]);
    let validation_events = count(&ws[TRAIN..10]);
    assert_eq!((training, validation_events), (40586, 24665));
    let (scale, validation) = validate(&ws);
    eprintln!(
        "Chosen on 2016–2023 · intensity {} · ranking {}",
        scale.intensity, scale.rank
    );
    if !final_fit {
        fs::write(
            root().join(".cache/footprint/residual-dev.json"),
            serde_json::to_vec_pretty(&validation)?,
        )?;
        return Ok(());
    }
    let times=ws.iter().map(|w|json!({"issue":w.issue,"through":w.issue-1,"events":w.y.iter().sum::<usize>(),"months":w.months.iter().sum::<usize>()})).collect::<Vec<_>>();
    let flat = features::windows(g, true, true)?;
    assert!(ws
        .iter()
        .zip(&flat)
        .all(|(w, f)| w.y == f.y && w.months == f.months));
    let measured = train(&ws[..10], true);
    let fixed = train(&flat[..10], true);
    let plain = train(&ws[..10], false);
    let target = &ws[10];
    assert_eq!((target.issue, count(&ws[10..])), (ISSUE, 0));
    let candidate = predict(&measured, target, false);
    let muted = predict(&measured, target, true);
    let mut maps = vec![];
    for p in [
        candidate.map(target, scale),
        predict(&fixed, &flat[10], false).map(&flat[10], scale),
        predict(&plain, target, false).map(target, scale),
        muted.map(target, scale),
    ] {
        append(&mut maps, &p);
    }
    let model = json!({"order":ORDER,"effects":fit::EFFECTS,"area":AREA,"minimum":4.8,"bands":240,"issue":ISSUE,"through":ISSUE+1,
          "trainingThrough":2015,"validationThrough":2023,"trainingTargetsAtIssue":0,
          "trainingEvents":training,"validationEvents":validation_events,"refitEvents":training+validation_events,
          "features":features::LABELS,"scale":scale,"validation":validation,
          "models":[measured,fixed,plain],"windows":times});
    store("residual-model.json", &serde_json::to_vec_pretty(&model)?)?;
    store("residual.bin", &maps)?;
    store("residual-effects.bin", &candidate.export(&muted, scale))?;
    Ok(())
}
