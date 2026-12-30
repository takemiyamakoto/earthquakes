//! Nested prequential fits. Years used to choose steps are never used to fit
//! slopes or the gate. Predictions always precede the current year's update.
use super::*;
use crate::{
    priors::Annual,
    relief::{Field, Mode, Prepared},
};
use std::sync::atomic::{AtomicUsize, Ordering};

pub const STEPS: [f64; 3] = [0., 0.5, 1.];
const ROTATIONS: usize = 19;
pub const EXTRAS: [&str; 5] = ["depth", "dip", "oriented", "curvature", "crossing"];
const END: usize = 1 + 2 * PERMUTATIONS;
const TOTAL: usize = END + EXTRAS.len() + ROTATIONS;

pub fn tag(i: usize) -> String {
    match i {
        0 => "real".into(),
        1..=999 => format!("shuffle{i:03}"),
        1000..=1998 => format!("tight{:03}", i - 999),
        _ if i < END + EXTRAS.len() => EXTRAS[i - END].into(),
        _ => format!("rotation{:02}", i - END - EXTRAS.len() + 1),
    }
}
pub fn fields(prep: &Prepared, i: usize) -> Vec<Field> {
    let mode = match i {
        1..=999 => Mode::Shuffle(FIRST_SEED + i as u64 - 1),
        1000..=1998 => Mode::Tight(FIRST_SEED + i as u64 - 1000),
        _ if i >= END + EXTRAS.len() => Mode::Rotate(910001 + (i - END - EXTRAS.len()) as u64),
        _ => Mode::Real,
    };
    let mut out = prep.evaluate(mode);
    if (END..END + EXTRAS.len()).contains(&i) {
        let stage = i - END;
        for f in &mut out {
            f.neighbor = 0.;
            if stage < 4 {
                f.crossing = 0.;
            }
            if stage < 3 {
                f.bend = 0.;
            }
            if stage < 2 {
                f.east = if stage == 1 {
                    f.east.hypot(f.north)
                } else {
                    0.
                };
                f.north = 0.;
                f.mask_azimuth = true;
            }
            // Avoid sending an omitted surface through a quality proxy.
            if stage == 0 {
                f.reliability = f.support;
            }
        }
    }
    out
}

#[derive(Default, Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Score {
    pub hits: i64,
    pub log: f64,
    pub wins: usize,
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
        if s.years < 2 || s.wins * 2 <= s.years || s.log <= 1e-10 || s.hits < 0 {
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
    pub map: swaps::Roll,
    pub mix: mixtures::Roll,
    pub direction: bearing::Roll,
    pub map_cal: [Score; 3],
    pub active_cal: [Score; 9],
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
    fn at(year: i64) -> Self {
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

impl Fit {
    // Do not even pass the target ring, tile or lag to a forecast.
    pub fn vectors(&self, f: &[Field], starts: &[Start], q: &[f64]) -> (Vec<f64>, Vec<f64>) {
        let blind: Vec<_> = starts.iter().map(Start::blind).collect();
        (
            self.mix.predict(&blind, f, q),
            self.direction.predict(&blind, f, q),
        )
    }
    fn issue(&self, grid: &Grid, f: &[Field], y: &Annual) -> Value {
        let g = choose(&self.map_cal);
        let a = choose(&self.active_cal);
        let map = self
            .map
            .forecasts(grid, f, &y.map, &[STEPS[g]])
            .pop()
            .unwrap();
        let (d, b) = self.vectors(f, &y.starts, &y.active);
        let p = combine(&y.active, &d, &b, a);
        json!({"mapStep":g,"activeStep":a,"static":global_score(&map,&y.events),"active":active_score(&p,&y.starts)})
    }

    fn update(&mut self, grid: &Grid, f: &[Field], y: &Annual, arm: usize) {
        let role = Role::at(y.year);
        if matches!(role, Role::Select) {
            let maps = self.map.forecasts(grid, f, &y.map, &STEPS);
            let (h, l) = global_score(&y.map, &y.events);
            for (s, p) in self.map_cal.iter_mut().zip(&maps) {
                let (n, v) = global_score(p, &y.events);
                s.add(n - h, v - l);
            }
            let (d, b) = self.vectors(f, &y.starts, &y.active);
            let (h, l) = active_score(&y.active, &y.starts);
            for (k, s) in self.active_cal.iter_mut().enumerate() {
                let q = combine(&y.active, &d, &b, k);
                let (n, v) = active_score(&q, &y.starts);
                s.add(n - h, v - l);
            }
            return;
        }
        self.map.fit_year(grid, f, &y.map, &y.events);
        match role {
            Role::Slopes => {
                self.mix.fit_year(&y.starts, f, &y.active);
                if !(END..END + 2).contains(&arm) {
                    self.direction.fit_year(&y.starts, f, &y.active);
                }
            }
            Role::Gate => self.mix.gate_year(&y.starts, f, &y.active),
            Role::Select => unreachable!(),
        }
    }
}

fn run(
    i: usize,
    grid: &Grid,
    years: &[Annual],
    prep: &[Prepared],
    base: &[f64],
) -> (Arm, Option<Vec<u8>>) {
    let mut fit = Fit::default();
    let mut walk = vec![];
    let mut frozen = None;
    for (j, y) in years.iter().enumerate() {
        let f = fields(&prep[j], i);
        if i == 0 {
            let annual = fit.issue(grid, &f, y);
            let held = if j % 2 == 0 {
                frozen = Some((fit.clone(), f.clone()));
                annual.clone()
            } else {
                let (old, old_f) = frozen.as_ref().unwrap();
                old.issue(grid, old_f, y)
            };
            walk.push(json!({"year":y.year,"role":Role::at(y.year).name(),"annual":annual,"twoYear":held,
                "static":global_score(&y.map,&y.events),"active":active_score(&y.active,&y.starts)}));
        }
        fit.update(grid, &f, y, i);
    }
    let f = fields(prep.last().unwrap(), i);
    let (map_step, active_step) = (choose(&fit.map_cal), choose(&fit.active_cal));
    let q = fit.map.forecasts(grid, &f, base, &[STEPS[map_step], 1.]);
    let map = map_bytes(&q[0]);
    let row = Arm {
        name: tag(i),
        map_step,
        active_step,
        map_hash: sha(&map),
        full_hash: sha(&map_bytes(&q[1])),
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
        "priorThrough":y.year-y.year.rem_euclid(2)-1,"cases":y.starts.len(),"events":y.events.len(),
        "mapSha256":sha(&map_bytes(&y.map)),"activeSha256":sha(&map_bytes_active(&y.active)),
        "role":Role::at(y.year).name()})
        })
        .collect();
    let issues = (SECOND..=ISSUE).collect::<Vec<_>>();
    let prep = parallel::map(&issues, |&y| relief::prepare(&grid, &history, y));
    let n = if limit == 0 { TOTAL } else { limit };
    let order = (0..n).collect::<Vec<_>>();
    let done = AtomicUsize::new(0);
    let start = std::time::Instant::now();
    eprintln!("Fitting {n} assignments");
    let arms = parallel::map(&order, |&i| {
        let m = run(i, &grid, &years, &prep, &maps[2]);
        let j = done.fetch_add(1, Ordering::Relaxed) + 1;
        if j <= 3 || j.is_multiple_of(50) || j == n {
            eprintln!("{j}/{n} in {:.1}s", start.elapsed().as_secs_f64());
        }
        m
    });
    if limit > 0 {
        return Ok(());
    }
    let mut bytes = arms[0].1.clone().unwrap();
    for p in &maps {
        bytes.extend(map_bytes(p));
    }
    let arms = arms.into_iter().map(|(a, _)| a).collect::<Vec<_>>();
    let doc = json!({"issue":ISSUE,"trainingThrough":ISSUE-1,"folds":folds,"steps":STEPS,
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
