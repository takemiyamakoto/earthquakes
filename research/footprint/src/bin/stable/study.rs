//! Scores are calculated from one reconciled map per period. The four
//! development windows never enter the initial stable training set.
use super::*;
use calibration::{calibrate, Evidence, Proposal};
use features::Packet;
use fit::{train, Change, Fit};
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
}

struct Learner {
    fits: Vec<Fit>,
    evidence: Vec<Evidence>,
    full: bool,
}
impl Learner {
    fn new(ws: &[Packet], full: bool) -> Self {
        // These regressions are independent across pairs. Even when computed
        // in parallel, predictions take only the prefix available at issue.
        let fits = train(&ws[..10], full);
        let evidence = parallel::map(&(3..10).collect::<Vec<_>>(), |&i| {
            let prop = Proposal::new(&ws[i], &fits[..i], full);
            Evidence::new(&ws[i].w, &prop)
        });
        Self {
            fits,
            evidence,
            full,
        }
    }
    fn apply(&self, x: &Packet) -> (Change, Change, [f64; 4]) {
        let issue = x.w.issue;
        let n = self.fits.partition_point(|f| f.issue + 2 <= issue);
        let e = self.evidence.partition_point(|f| f.issue + 2 <= issue);
        let beta = calibrate(&self.evidence[..e], issue);
        let p = Proposal::new(x, &self.fits[..n], self.full);
        (p.apply(&x.w, beta, false), p.apply(&x.w, beta, true), beta)
    }
    fn export(&self) -> Value {
        json!({"fits":self.fits,"evidence":self.evidence,"calibration":calibrate(&self.evidence,ISSUE)})
    }
}
fn validate(ws: &[Packet], m: &Learner, plain: &Learner) -> Value {
    let mut pairs = vec![];
    let mut totals = [Score::default(); 3];
    for x in &ws[TRAIN..10] {
        let (a, u, beta) = m.apply(x);
        let (p, _, _) = plain.apply(x);
        let values = [a, u, p].map(|d| Score::observed(&x.w, &d.map(&x.w)));
        for (s, v) in totals.iter_mut().zip(values) {
            s.merge(v);
        }
        pairs.push(json!({"issue":x.w.issue,"calibration":beta,"full":values[0],"muted":values[1],"plain":values[2]}));
        eprintln!("{} weights {beta:.3?}", x.w.issue);
        for s in values {
            eprintln!(
                "{} swaps, {:+} hits, {:+} months, {:+.6} log",
                s.changed,
                s.hits as i64 - s.combined_hits as i64,
                s.active_hits as i64 - s.combined_active as i64,
                s.gain()
            );
        }
    }
    for s in totals {
        eprintln!(
            "pooled {} swaps, {:+} hits, {:+} months, {:+.6} log",
            s.changed,
            s.hits as i64 - s.combined_hits as i64,
            s.active_hits as i64 - s.combined_active as i64,
            s.gain()
        );
    }
    let s = totals[0];
    json!({"pairs":pairs,"events":s.events,"hits":s.hits,"combinedHits":s.combined_hits,"gain":s.gain(),"full":s,"muted":totals[1],"plain":totals[2]})
}
fn append(out: &mut Vec<u8>, p: &[f64]) {
    for &v in p {
        out.extend_from_slice(&(v as f32).to_le_bytes());
    }
}
fn store(name: &str, bytes: &[u8]) -> Result<()> {
    let dir = root().join("public/data");
    let file = dir.join(name);
    if dir.join("stable-lock.json").exists() {
        if fs::read(file)? != bytes {
            return Err(format!("different frozen {name}").into());
        }
    } else {
        fs::write(file, bytes)?;
    }
    Ok(())
}
pub(super) fn run(g: &Grid, final_fit: bool) -> Result<()> {
    let marked = marks::build(g, if final_fit { ISSUE } else { ISSUE - 2 })?;
    let ws = features::windows(g, false, &marked)?;
    let count = |t: &[Packet]| t.iter().flat_map(|w| &w.w.y).sum::<usize>();
    let training = count(&ws[..TRAIN]);
    let validation_events = count(&ws[TRAIN..10]);
    assert_eq!((training, validation_events), (40586, 24665));
    let measured = Learner::new(&ws, true);
    let plain = Learner::new(&ws, false);
    let validation = validate(&ws, &measured, &plain);
    if !final_fit {
        fs::write(
            root().join(".cache/footprint/stable-dev.json"),
            serde_json::to_vec_pretty(&validation)?,
        )?;
        return Ok(());
    }
    let times=ws.iter().map(|x|&x.w).map(|w|json!({"issue":w.issue,"through":w.issue-1,"events":w.y.iter().sum::<usize>(),"months":w.months.iter().sum::<usize>()})).collect::<Vec<_>>();
    let flat = features::windows(g, true, &marked)?;
    assert!(ws
        .iter()
        .zip(&flat)
        .all(|(w, f)| w.w.y == f.w.y && w.w.months == f.w.months));
    let fixed = Learner::new(&flat, true);
    let target = &ws[10];
    assert_eq!((target.w.issue, count(&ws[10..])), (ISSUE, 0));
    let (candidate, muted, beta) = measured.apply(target);
    let mut maps = vec![];
    for p in [
        candidate.map(&target.w),
        fixed.apply(&flat[10]).0.map(&flat[10].w),
        plain.apply(target).0.map(&target.w),
        muted.map(&target.w),
    ] {
        append(&mut maps, &p);
    }
    let model = json!({"order":ORDER,"effects":fit::EFFECTS,"area":AREA,"minimum":4.8,"bands":240,"issue":ISSUE,"through":ISSUE+1,
          "trainingThrough":2015,"validationThrough":2023,"trainingTargetsAtIssue":0,
          "trainingEvents":training,"validationEvents":validation_events,"refitEvents":training+validation_events,
          "features":features::LABELS,"calibration":beta,"validation":validation,
          "models":[measured.export(),fixed.export(),plain.export()],"windows":times});
    store("stable-model.json", &serde_json::to_vec_pretty(&model)?)?;
    store("stable.bin", &maps)?;
    store("stable-effects.bin", &candidate.export(&muted))?;
    Ok(())
}
