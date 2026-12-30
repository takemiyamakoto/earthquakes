//! Nested prequential fits. Years used to choose steps are never used to fit
//! slopes or the gate. Predictions always precede the current year's update.
mod inner;
use super::*;
use crate::{
    priors::Annual,
    spatial::{Field, Mode},
};
use std::sync::atomic::{AtomicUsize, Ordering};

pub const STEPS: [f64; 3] = [0., 0.5, 1.];
// This extra fit removes all information beyond its quadrant expectation.
pub const QUADRANT: usize = 1 + 2 * PERMUTATIONS;
pub const ROTATIONS: usize = 19;
pub const TOTAL: usize = QUADRANT + 1 + ROTATIONS;

pub fn tag(i: usize) -> String {
    match i {
        0 => "real".into(),
        1..=999 => format!("shuffle{i:03}"),
        1000..=1998 => format!("tight{:03}", i - 999),
        QUADRANT => "quadrant".into(),
        _ if i < TOTAL => format!("rotation{:02}", i - QUADRANT),
        _ => unreachable!(),
    }
}
pub fn fields(prep: &spatial::Prepared, i: usize) -> Vec<Field> {
    let mode = match i {
        0 | QUADRANT => Mode::Real,
        1..=999 => Mode::Shuffle(FIRST_SEED + i as u64 - 1),
        1000..=1998 => Mode::Tight(FIRST_SEED + i as u64 - 1000),
        _ if i < TOTAL => Mode::Rotate(910000 + (i - QUADRANT) as u64),
        _ => unreachable!(),
    };
    let mut out = prep.evaluate(mode);
    if i == QUADRANT {
        for x in &mut out {
            *x = x.shared();
        }
    }
    out
}

#[derive(Default, Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Score {
    pub hits: i64,
    pub log: f64,
    pub wins: usize,
    pub strata: [f64; 2],
    pub years: usize,
}
impl Score {
    fn add(&mut self, hits: i64, log: f64) {
        self.hits += hits;
        self.log += log;
        self.wins += usize::from(log > 1e-10);
        self.years += 1;
    }
}
pub fn choose(scores: &[Score]) -> usize {
    let mut best = 0;
    for (k, s) in scores.iter().enumerate().skip(1) {
        if s.years < 2
            || s.wins * 2 <= s.years
            || s.log <= 1e-10
            || s.hits < 0
            || s.strata.iter().any(|&x| x <= 1e-10)
        {
            continue;
        }
        let old = scores[best];
        if s.hits > old.hits || (s.hits == old.hits && s.log > old.log + 1e-10) {
            best = k;
        }
    }
    best
}
#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Fit {
    pub map: maps::Roll,
    pub active: active::Roll,
    pub map_cal: [Score; 3],
    pub active_cal: [Score; 13],
    pub calibration: inner::Calibration,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Arm {
    pub name: String,
    pub fit: Fit,
    pub map_step: usize,
    pub active_step: usize,
    pub map_hash: String,
    pub full_hash: String,
    pub eligible: bool,
    pub released: bool,
    pub numerical: stable::Audit,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub walk: Vec<Value>,
}
#[derive(Default, Clone, Copy)]
pub enum Role {
    #[default]
    Slopes,
    Gate,
    Select,
}
impl Role {
    pub(crate) fn at(year: i64) -> Self {
        match year {
            2010 | 2013 | 2016 | 2019 | 2022 => Self::Gate,
            2011 | 2014 | 2017 | 2020 | 2023 => Self::Select,
            _ => Self::Slopes,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Slopes => "slopes",
            Self::Gate => "gate",
            Self::Select => "selection",
        }
    }
}

// Each increment is a convex combination, first of ring masses and
// independently of conditional bearings. Neither changes the other.
pub fn combine(base: &[f64], distance: &[f64], direction: &[f64], step: usize) -> Vec<f64> {
    assert_eq!(base.len(), distance.len());
    assert_eq!(base.len(), direction.len());
    let a = STEPS[step / 3];
    let b = STEPS[step % 3];
    match (a, b) {
        (0., 0.) => base.to_vec(),
        (1., 0.) => distance.to_vec(),
        (0., 1.) => direction.to_vec(),
        _ => base
            .iter()
            .zip(distance)
            .zip(direction)
            .map(|((&p, &d), &w)| {
                if w == p || b == 0. {
                    p + a * (d - p)
                } else if d == p || a == 0. {
                    p + b * (w - p)
                } else {
                    (p + a * (d - p)) * (1. + b * (w / p - 1.))
                }
            })
            .collect(),
    }
}
fn global_score(p: &[f64], events: &[Obs]) -> (i64, f64) {
    let mut ids: Vec<_> = (0..p.len()).collect();
    let k = p.len().div_ceil(20);
    ids.select_nth_unstable_by(k - 1, |&a, &b| {
        (p[b] as f32).total_cmp(&(p[a] as f32)).then(a.cmp(&b))
    });
    let mut top = vec![false; p.len()];
    for &i in &ids[..k] {
        top[i] = true;
    }
    let mut hits = 0;
    let mut log = 0.;
    for e in events {
        hits += i64::from(top[e.cell]);
        log += (p[e.cell] as f32 as f64).ln();
    }
    (hits, log)
}
fn active_score(p: &[f64], starts: &[Start]) -> (i64, f64) {
    assert_eq!(p.len(), 100 * starts.len());
    let mut hits = 0;
    let mut log = 0.;
    for (s, q) in starts.iter().zip(p.chunks_exact(100)) {
        let x = q[s.label];
        log += x.ln();
        let above = q
            .iter()
            .enumerate()
            .filter(|&(j, &v)| v > x || (v == x && j < s.label))
            .take(5)
            .count();
        hits += i64::from(above < 5);
    }
    (hits, log)
}

// Last four choices apply the fifth-tile learner to each nonzero pair.
// 8 without and 12 with the learner are the two full-step combinations.
pub const FULL: usize = 12;
pub fn pair(step: usize) -> usize {
    if step < 9 {
        step
    } else {
        [4, 5, 7, 8][step - 9]
    }
}
impl Fit {
    pub fn joint(
        &self,
        f: &[Field],
        starts: &[Start],
        q: &[f64],
        d: &[f64],
        b: &[f64],
        step: usize,
    ) -> Vec<f64> {
        let mut out = combine(q, d, b, pair(step));
        if step >= 9 {
            let blind = starts.iter().map(Start::blind).collect::<Vec<_>>();
            self.active.refine(&blind, f, q, &mut out);
        }
        out
    }
    // Preserve the common distance forecast when geometry has no support
    // against both training nulls. Direction shrinks to the common prior.
    pub fn calibrated(
        &self,
        f: &[Field],
        starts: &[Start],
        q: &[f64],
        mut d: Vec<f64>,
        mut b: Vec<f64>,
    ) -> (Vec<f64>, Vec<f64>) {
        let blind = starts.iter().map(Start::blind).collect::<Vec<_>>();
        let common = self.active.predict_common(&blind, f, q);
        let [_, wd, wb] = self.calibration.weight;
        for (v, u) in d.iter_mut().zip(common) {
            *v = u + wd * (*v - u);
        }
        for (v, &u) in b.iter_mut().zip(q) {
            *v = u + wb * (*v - u);
        }
        (d, b)
    }
    pub fn map_strength(&self, index: usize) -> f64 {
        STEPS[index] * self.calibration.weight[0]
    }

    // Do not even pass the target ring, tile or lag to a forecast.
    pub fn vectors(&self, f: &[Field], starts: &[Start], q: &[f64]) -> (Vec<f64>, Vec<f64>) {
        let blind: Vec<_> = starts.iter().map(Start::blind).collect();
        (
            self.active.predict(&blind, f, q),
            self.active.direction(&blind, f, q),
        )
    }
    pub fn map_choice(&self) -> usize {
        if self.map.eligible() {
            choose(&self.map_cal)
        } else {
            0
        }
    }
    fn issue(&self, grid: &maps::Prepared, f: &[Field], y: &Annual) -> Value {
        let g = self.map_choice();
        let a = choose(&self.active_cal);
        let map = self
            .map
            .forecasts(grid, f, &y.map, &[self.map_strength(g)])
            .pop()
            .unwrap();
        let (d, b) = self.vectors(f, &y.starts, &y.active);
        let (d, b) = self.calibrated(f, &y.starts, &y.active, d, b);
        let p = self.joint(f, &y.starts, &y.active, &d, &b, a);
        json!({"eligible":self.map.eligible(),"released":self.map.released(),"mapStep":g,"activeStep":a,"static":global_score(&map,&y.events),"active":active_score(&p,&y.starts)})
    }

    fn advance(&mut self, grid: &maps::Prepared, f: &[Field], y: &Annual) {
        let role = Role::at(y.year);
        if matches!(role, Role::Select) {
            let maps = self.map.forecasts(
                grid,
                f,
                &y.map,
                &STEPS.map(|x| x * self.calibration.weight[0]),
            );
            let (h, l) = global_score(&y.map, &y.events);
            for (s, p) in self.map_cal.iter_mut().zip(&maps) {
                let (n, v) = global_score(p, &y.events);
                for e in &y.events {
                    if let Some(h) = grid.reporting(e.cell) {
                        s.strata[h] +=
                            ((p[e.cell] as f32 as f64) / (y.map[e.cell] as f32 as f64)).ln();
                    }
                }
                s.add(n - h, v - l);
            }
            let (d, b) = self.vectors(f, &y.starts, &y.active);
            let (d, b) = self.calibrated(f, &y.starts, &y.active, d, b);
            let (h, l) = active_score(&y.active, &y.starts);
            for k in 0..self.active_cal.len() {
                let q = self.joint(f, &y.starts, &y.active, &d, &b, k);
                let s = &mut self.active_cal[k];
                let (n, v) = active_score(&q, &y.starts);
                for (i, event) in y.starts.iter().enumerate() {
                    if let Some(h) = grid.reporting(event.cell) {
                        let ix = i * 100 + event.label;
                        s.strata[h] += (q[ix] / y.active[ix]).ln();
                    }
                }
                s.add(n - h, v - l);
            }
            return;
        }
        match role {
            Role::Slopes => {
                self.map.fit_year(grid, f, &y.map, &y.events);
                self.active.fit_year(&y.starts, f, &y.active);
            }
            Role::Gate => {
                self.map.gate_year(grid, f, &y.map, &y.events);
                self.active.gate_year(&y.starts, f, &y.active);
            }
            Role::Select => unreachable!(),
        }
    }
}

struct Prep {
    geom: spatial::Prepared,
    plan: maps::Prepared,
}
fn run(
    i: usize,
    years: &[Annual],
    prep: &[Prep],
    bank: &inner::Bank,
    base: &[f64],
) -> (Arm, Option<Vec<u8>>) {
    stable::take();
    let mut fit = Fit::default();
    let mut walk = vec![];
    for (j, y) in years.iter().enumerate() {
        let f = fields(&prep[j].geom, i);
        let plan = &prep[j].plan;
        if i == 0 {
            let annual = fit.issue(plan, &f, y);
            walk.push(json!({"year":y.year,"role":Role::at(y.year).name(),"annual":annual,
                "static":global_score(&y.map,&y.events),"active":active_score(&y.active,&y.starts)}));
        }
        fit.calibrate(plan, &f, y, bank, j);
        fit.advance(plan, &f, y);
    }
    let last = prep.last().unwrap();
    let f = fields(&last.geom, i);
    let (map_step, active_step) = (fit.map_choice(), choose(&fit.active_cal));
    let q = fit
        .map
        .forecasts(&last.plan, &f, base, &[fit.map_strength(map_step), 1.]);
    let map = map_bytes(&q[0]);
    let row = Arm {
        name: tag(i),
        map_step,
        active_step,
        map_hash: sha(&map),
        full_hash: sha(&map_bytes(&q[1])),
        eligible: fit.map.eligible(),
        released: fit.map.released(),
        numerical: stable::take(),
        fit,
        walk,
    };
    (row, (i == 0).then_some(map))
}
pub fn fit(limit: usize) -> Result<()> {
    let grid = Grid::new(BANDS);
    let (maps, old) = priors::issued()?;
    let history = priors::catalog()?;
    let targets = priors::targets()?;
    eprintln!("Rebuilding earlier forecasts");
    let years = priors::earlier(&grid, &history, &targets, &old)?;
    let folds: Vec<_> = years
        .iter()
        .map(|y| {
            json!({"year":y.year,"historyThrough":y.year-1,
        "priorThrough":y.year-y.year.rem_euclid(2)-1,"cases":y.starts.len(),"eligible":y.eligible,"overlapGroups":y.start_weights.iter().sum::<f64>().round() as usize,"events":y.events.len(),
        "mapSha256":sha(&map_bytes(&y.map)),"activeSha256":sha(&map_bytes_active(&y.active)),
        "role":Role::at(y.year).name()})
        })
        .collect();
    let issues = (SECOND..=ISSUE).collect::<Vec<_>>();
    let prep = parallel::map(&issues, |&y| Prep {
        geom: spatial::prepare(&grid, &history, y),
        plan: if y == ISSUE {
            maps::prepare(&grid, &history, y, &maps[0], &maps[1], &maps[2])
        } else {
            let yr = &years[(y - SECOND) as usize];
            maps::prepare(&grid, &history, y, &yr.history_map, &yr.fixed_map, &yr.map)
        },
    });
    eprintln!("Building two independent earlier permutation ensembles");
    let bank = inner::Bank::new(&grid, &years, &prep);
    let nulls = bank
        .years
        .iter()
        .enumerate()
        .filter_map(|(j, r)| {
            r.as_ref().map(|a| {
                json!({
                    "year":years[j].year,"sha256":a.each_ref().map(inner::Reference::digest)
                })
            })
        })
        .collect::<Vec<_>>();
    let competition = priors::competition(&grid, &targets, ISSUE).audit();
    let n = if limit == 0 { TOTAL } else { limit };
    let order = (0..n).collect::<Vec<_>>();
    let done = AtomicUsize::new(0);
    let start = std::time::Instant::now();
    eprintln!("Fitting {n} assignments");
    let arms = parallel::map(&order, |&i| {
        let m = run(i, &years, &prep, &bank, &maps[2]);
        let j = done.fetch_add(1, Ordering::Relaxed) + 1;
        if j <= 3 || j.is_multiple_of(50) || j == n {
            eprintln!("{j}/{n} in {:.1}s", start.elapsed().as_secs_f64());
        }
        m
    });
    if limit > 0 {
        eprintln!(
            "Earlier selection only: {} / {}",
            arms[0].0.map_step, arms[0].0.active_step
        );
        return Ok(());
    }
    let mut bytes = arms[0].1.clone().unwrap();
    for p in &maps {
        bytes.extend(map_bytes(p));
    }
    let arms = arms.into_iter().map(|(a, _)| a).collect::<Vec<_>>();
    let doc = json!({"competition":competition,"inner":{"seed":inner::SEED,"size":inner::SIZE,"references":nulls},"issue":ISSUE,"trainingThrough":ISSUE-1,"folds":folds,"steps":STEPS,
        "firstSeed":FIRST_SEED,"shuffles":PERMUTATIONS,"rotations":ROTATIONS,"cells":grid.len(),"arms":arms});
    let dir = results();
    fs::create_dir_all(&dir)?;
    for (file, content) in [
        ("maps.bin", bytes),
        ("model.json", serde_json::to_vec(&doc)?),
    ] {
        if dir.join("freeze.json").exists() {
            if fs::read(dir.join(file))? != content {
                return Err("Rebuild differs from freeze".into());
            }
        } else {
            fs::write(dir.join(file), content)?;
        }
    }
    Ok(())
}
fn map_bytes_active(p: &[f64]) -> Vec<u8> {
    for q in p.chunks_exact(100) {
        assert!((q.iter().sum::<f64>() - 1.).abs() < 1e-9);
    }
    p.iter().flat_map(|x| x.to_le_bytes()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn majority_and_hits_must_pass_before_selection() {
        let s = Score {
            log: 1.,
            strata: [0.4, 0.6],
            wins: 3,
            hits: 3,
            years: 5,
        };
        let candidates = [
            Score::default(),
            s,
            Score {
                hits: 8,
                wins: 2,
                ..s
            },
            Score {
                log: 2.,
                hits: -1,
                ..s
            },
        ];
        assert_eq!(choose(&candidates), 1);
        assert_eq!(
            choose(&[
                Score::default(),
                Score {
                    strata: [-0.2, 1.2],
                    ..s
                }
            ]),
            0
        );
        assert_eq!(
            choose(&[
                Score::default(),
                Score {
                    years: 1,
                    wins: 1,
                    ..s
                }
            ]),
            0
        );
        assert_eq!(choose(&[Score::default(), s, Score { log: 2., ..s }]), 2);
    }
    #[test]
    fn ring_and_bearing_steps_factorize() {
        let q = [0.25; 4];
        let d = [0.2, 0.2, 0.3, 0.3];
        let b = [0.125, 0.375, 0.375, 0.125];
        for k in 0..9 {
            let p = combine(&q, &d, &b, k);
            let mass = 0.5 - 0.1 * STEPS[k / 3];
            assert!((p[0] + p[1] - mass).abs() < 1e-10);
            assert!((p[0] / mass - (0.5 - 0.25 * STEPS[k % 3])).abs() < 1e-10);
            assert!((p.iter().sum::<f64>() - 1.).abs() < 1e-10);
        }
    }
}
