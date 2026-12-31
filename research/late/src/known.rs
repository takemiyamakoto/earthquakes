//! When USGS first listed each report, and how many should be listed by an age.
//!
//! A listing holds one time for each report. The shares say what part of the
//! reports of a size class and region was listed by each age. They come from
//! other years than those scored, and never look at what was recorded.
//!
//! An event of age s has offspring of every age v up to s. Of those that struck
//! at its age u = s - v, only the share A(v) should be listed. So of offspring
//! that strike with density g and are recorded at all with chance phi(u), the
//! ones still due are
//!
//!   integral over v from 0 to min(s, d) of g(s - v) phi(s - v) [1 - A(v)] dv
//!
//! among those of the past d days. Each step of the sum takes the exact mass of
//! g phi between two ages and the value of A near the middle of that mass.
use crate::data::{timestamp, Quake, Result};
use crate::engine::{age, left, place, LATE, LESS};
use crate::gap::{Loud, Missing};
use serde_json::Value;
use std::collections::HashMap;
use std::hash::Hasher;
use std::path::Path;

/// A short name for the contents of a file, for the names of cached results.
fn digest(bytes: &[u8]) -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    h.write(bytes);
    format!("{:08x}", h.finish() as u32)
}

/// When each report was listed. Without a table, when it struck.
#[derive(Default)]
pub struct Listing {
    told: HashMap<String, f64>,
    /// Days by which every listing is moved ahead, to plant a leak.
    ahead: f64,
    pub tag: String,
}
impl Listing {
    /// As without a table, under a name of its own.
    pub fn prompt() -> Self {
        Self {
            tag: "prompt".into(),
            ..Self::default()
        }
    }
    pub fn read(path: &Path, ahead: f64) -> Result<Self> {
        let text = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut told = HashMap::new();
        for row in csv::Reader::from_reader(&text[..]).records() {
            let row = row?;
            let time = timestamp(&row[1]).ok_or("bad time")?;
            if told.insert(row[0].to_string(), time).is_some() {
                return Err(format!("{} is listed twice", &row[0]).into());
            }
        }
        let tag = digest(&text)
            + &if ahead > 0. {
                format!("+{ahead}")
            } else {
                String::new()
            };
        Ok(Self { told, ahead, tag })
    }
    /// No report is listed before it strikes.
    pub fn of(&self, e: &Quake) -> f64 {
        let at = self.told.get(&e.id);
        at.map_or(e.time, |t| (t - self.ahead).max(e.time))
    }
    pub fn all(&self, events: &[Quake]) -> Vec<f64> {
        events.iter().map(|e| self.of(e)).collect()
    }
    /// Reports that the table does not hold.
    pub fn lacks(&self, events: &[Quake]) -> usize {
        let some = |e: &&Quake| !self.told.contains_key(&e.id);
        if self.told.is_empty() {
            return 0;
        }
        events.iter().filter(some).count()
    }
}

/// Lower ends of the size classes. The first two make up the small ones.
const CLASSES: [f64; 4] = [3.95, 4.45, LESS, 4.95];
/// Of M4.8 and above, those of M4.8 and M4.9 when sizes thin out by a factor of
/// ten per unit.
const FEW: f64 = 0.369;
/// Days over which recent records are counted. The last means all of them.
pub const PAST: [f64; 4] = [1., 7., 30., f64::INFINITY];
/// Steps of the sum over ages, as a factor and from the first.
const STEP: f64 = 1.12;
const SOONEST: f64 = 2e-3;

/// Shares of one region and class still to be listed.
struct Late {
    /// At each of `Shares::steps`, and the mean between it and the next.
    at: Vec<f64>,
    middle: Vec<f64>,
    /// Integral from zero to each of the steps.
    sum: Vec<f64>,
}

pub struct Shares {
    /// Regions as boxes of latitudes and longitudes. The first that holds a place
    /// counts, and the last region takes the rest.
    boxes: Vec<Vec<[f64; 4]>>,
    ages: Vec<f64>,
    /// By region and class: share still to be listed at each age.
    late: Vec<[Vec<f64>; 4]>,
    tables: Vec<[Late; 4]>,
    /// The same for reports that struck soon after a large earthquake nearby, by
    /// the days since it up to which each stage counts, in order.
    after: Vec<(f64, Vec<[Late; 4]>)>,
    /// How near in km that is.
    near: f64,
    /// Ages from zero to the longest wait. Every span in `PAST` is among them.
    steps: Vec<f64>,
    /// How much each region counts in worldwide totals.
    weight: Vec<f64>,
    pub tag: String,
}

/// Reports of a class and span still to be listed, as a share of all offspring of
/// an event, by its age: tables to read at `place(age)`, or, for a span shorter
/// than the age, at `place(age - span)`.
pub struct Owing {
    of: Vec<[[Vec<f32>; 4]; 4]>,
}

impl Shares {
    /// Everything listed at once.
    pub fn prompt() -> Self {
        let all = vec![vec![[-90., 90., -180., 180.]]];
        let mut out = Self::new(
            all,
            vec![1e-6, 60.],
            vec![[0; 4].map(|_| vec![0.; 2])],
            vec![1.],
            "prompt".into(),
        );
        // Not even in the first instant is anything still to come.
        let tables = out.tables.iter_mut().flatten();
        for t in tables {
            t.at.fill(0.);
            t.middle.fill(0.);
            t.sum.fill(0.);
        }
        out
    }
    pub fn read(path: &Path) -> Result<Self> {
        let text = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&serde_json::from_slice(&text)?, digest(&text))
    }
    fn parse(v: &Value, tag: String) -> Result<Self> {
        let list = |v: &Value| -> Vec<f64> {
            let all = v.as_array().map_or(&[][..], Vec::as_slice);
            all.iter().filter_map(Value::as_f64).collect()
        };
        let classes: Vec<f64> = v["classes"]
            .as_array()
            .ok_or("classes")?
            .iter()
            .map(|c| list(c)[0])
            .collect();
        // Sizes are rounded to a tenth, so 4 and 3.95 mean the same.
        let near = |(a, b): (&f64, &f64)| (a - b).abs() < 0.051;
        if classes.len() != 4 || !classes.iter().zip(&CLASSES).all(near) {
            return Err(format!("classes {classes:?}, not {CLASSES:?}").into());
        }
        let regions = v["regions"].as_object().ok_or("regions")?;
        let ages = list(&v["ages_days"]);
        let (mut boxes, mut late, mut weight) = (vec![], vec![], vec![]);
        let four = |of: &Value| -> Result<[Vec<f64>; 4]> {
            let one = |k: usize| -> Vec<f64> { list(&of[k]).iter().map(|a| 1. - a).collect() };
            let all: [Vec<f64>; 4] = std::array::from_fn(one);
            if all.iter().any(|c| c.len() != ages.len()) {
                return Err("a share for each age".into());
            }
            Ok(all)
        };
        let mut after = vec![("after_large", vec![]), ("after_large_later", vec![])];
        after.retain(|a| v[a.0].is_object());
        for (name, rule) in regions {
            let all = rule["boxes"].as_array().ok_or("boxes")?;
            boxes.push(
                all.iter()
                    .map(|b| std::array::from_fn(|k| list(b)[k]))
                    .collect(),
            );
            weight.push(rule["weight"].as_f64().unwrap_or(1.));
            late.push(four(&v["share"][name])?);
            for (stage, late) in &mut after {
                late.push(four(&v[*stage][name])?);
            }
        }
        let mut out = Self::new(boxes, ages, late, weight, tag);
        for (name, late) in after {
            let rule = &v[format!("{name}_rule")];
            let one = |k: &str| rule[k].as_f64().ok_or("a rule for each table");
            if one("from_days")? != out.after.last().map_or(0., |a| a.0) {
                return Err("stages that follow each other".into());
            }
            out = out.with(&late, one("km")?, one("to_days")?);
        }
        Ok(out)
    }
    /// With other shares for reports that struck within some days of a large
    /// earthquake, and later than those of the stage before.
    pub fn with(mut self, late: &[[Vec<f64>; 4]], km: f64, days: f64) -> Self {
        let of = |l: &[Vec<f64>; 4]| std::array::from_fn(|c| self.table(l, c));
        self.after.push((days, late.iter().map(of).collect()));
        self.near = km;
        self
    }
    pub fn new(
        boxes: Vec<Vec<[f64; 4]>>,
        ages: Vec<f64>,
        late: Vec<[Vec<f64>; 4]>,
        weight: Vec<f64>,
        tag: String,
    ) -> Self {
        let longest = ages[ages.len() - 1];
        let mut steps = vec![0.];
        let mut at = SOONEST;
        while at < longest {
            steps.push(at);
            at *= STEP;
        }
        steps.push(longest);
        steps.extend(PAST.iter().filter(|d| **d < longest));
        steps.sort_by(f64::total_cmp);
        steps.dedup();
        let mut out = Self {
            boxes,
            ages,
            late,
            tables: vec![],
            after: vec![],
            near: 0.,
            steps,
            weight,
            tag,
        };
        out.tables = (0..out.late.len())
            .map(|r| std::array::from_fn(|c| out.table(&out.late[r], c)))
            .collect();
        out
    }
    fn table(&self, late: &[Vec<f64>; 4], class: usize) -> Late {
        let (mut middle, mut sum) = (vec![], vec![0.]);
        for w in self.steps.windows(2) {
            // Four parts to a step, because the share bends within the first.
            let part = |k: i32| w[0] + (w[1] - w[0]) * (f64::from(k) + 0.5) / 4.;
            let mean = (0..4)
                .map(|k| self.unlisted(late, class, part(k)))
                .sum::<f64>()
                / 4.;
            middle.push(mean);
            sum.push(sum[sum.len() - 1] + mean * (w[1] - w[0]));
        }
        let at = |s: &f64| self.unlisted(late, class, *s);
        Late {
            at: self.steps.iter().map(at).collect(),
            middle,
            sum,
        }
    }
    /// Share of a class still to be listed at an age. In the logarithm of age it
    /// moves in straight lines, and before the first age in time itself.
    fn unlisted(&self, late: &[Vec<f64>; 4], class: usize, age: f64) -> f64 {
        let v = &late[class];
        let n = self.ages.partition_point(|a| *a <= age);
        match n {
            _ if age <= 0. => 1.,
            0 => 1. - (1. - v[0]) * age / self.ages[0],
            n if n == self.ages.len() => 0.,
            n => {
                let (a, b) = (self.ages[n - 1].ln(), self.ages[n].ln());
                let w = (age.ln() - a) / (b - a);
                v[n - 1] * (1. - w) + v[n] * w
            }
        }
    }
    pub fn region(&self, lat: f64, lon: f64) -> u8 {
        let lon = (lon + 180.).rem_euclid(360.) - 180.;
        let holds = |b: &[f64; 4]| {
            let across = if b[2] <= b[3] {
                (b[2]..=b[3]).contains(&lon)
            } else {
                lon >= b[2] || lon <= b[3]
            };
            (b[0]..=b[1]).contains(&lat) && across
        };
        let found = self.boxes.iter().position(|all| all.iter().any(holds));
        found.unwrap_or(self.boxes.len() - 1) as u8
    }
    /// Days since a large earthquake nearby when an event struck, as known at a time.
    pub fn since(&self, loud: &Loud, e: &Quake, until: f64) -> f64 {
        let last = self.after.last();
        last.map_or(f64::INFINITY, |a| loud.since(e, until, (self.near, a.0)))
    }
    /// Share of M5+ still to be listed some days after they struck.
    pub fn waiting(&self, region: u8, age: f64) -> f64 {
        self.unlisted(&self.late[usize::from(region)], 3, age)
    }
    /// The longest wait for a listing.
    pub fn longest(&self) -> f64 {
        self.ages[self.ages.len() - 1]
    }
    /// What each class counts for among small or among larger earthquakes. How many
    /// small ones are M4.5 and above follows from the log ratio of small ones to
    /// larger ones on record, because M4.5 to M4.7 is nearly complete and one is
    /// recorded for each of M4.8 and above.
    pub fn mix(small: Option<f64>) -> [f64; 4] {
        match small {
            Some(ratio) => {
                let upper = (-ratio).exp().clamp(0.1, 0.9);
                [1. - upper, upper, 0., 0.]
            }
            None => [0., 0., FEW, 1. - FEW],
        }
    }
    /// Mean share listed of the reports between two ages, in a region or
    /// worldwide, for small ones with a log ratio or for larger ones.
    pub fn listed(&self, region: Option<u8>, small: Option<f64>, from: f64, to: f64) -> f64 {
        if from >= self.longest() {
            return 1.;
        }
        let mix = Self::mix(small);
        let of = |r: usize| -> f64 {
            let each = self.tables[r].iter().zip(mix).filter(|c| c.1 > 0.);
            each.map(|(t, w)| w * (self.up_to(t, to) - self.up_to(t, from)))
                .sum()
        };
        let late = match region {
            Some(r) => of(usize::from(r)),
            None => {
                let all = (0..self.late.len()).map(|r| self.weight[r] * of(r));
                all.sum::<f64>() / self.weight.iter().sum::<f64>()
            }
        };
        1. - late / (to - from)
    }
    /// Integral of the share still to be listed, from zero to an age.
    fn up_to(&self, t: &Late, age: f64) -> f64 {
        let n = self.steps.partition_point(|a| *a <= age);
        if n == self.steps.len() {
            return t.sum[n - 1];
        }
        t.sum[n - 1] + t.middle[n - 1] * (age - self.steps[n - 1])
    }
    /// Offspring of each span still to be listed, by class, as a share of all that
    /// an event of some age will have. `gone` holds those that a gap hid.
    /// The last large earthquake nearby had struck `since` days before it.
    pub fn due(
        &self,
        region: u8,
        decay: [f64; 2],
        (gone, since): (Option<&Missing>, f64),
        s: f64,
    ) -> [[f64; 4]; 4] {
        let mut out = [[0.; 4]; 4];
        // Offspring recorded by an age, listed or not.
        let by = |u: f64| 1. - left(decay, u) - gone.map_or(0., |g| g.by(u));
        let tables = &self.tables[usize::from(region)];
        let (mut sum, mut last, mut span) = ([0.; 4], by(s), 0);
        for (k, w) in self.steps.windows(2).enumerate() {
            while w[0] >= PAST[span] {
                (0..4).for_each(|c| out[c][span] = sum[c]);
                span += 1;
            }
            if w[0] >= s {
                break;
            }
            let (from, to) = ((s - w[1]).max(0.), s - w[0]);
            let next = by(from);
            let mut add = |tables: &[Late; 4], from: f64, to: f64, mass: f64| {
                // Most of the mass lies toward the youngest age of the parent.
                let middle = (from * to).sqrt().max(0.3 * to);
                let z = (s - middle - w[0]) / (w[1] - w[0]);
                for (sum, t) in sum.iter_mut().zip(tables) {
                    *sum += mass * (t.at[k] + z * (t.at[k + 1] - t.at[k]));
                }
            };
            // Those that struck in each stage after a large earthquake, then the rest.
            let (mut from, mut mass) = (from, next);
            for (days, after) in &self.after {
                let cut = (days - since).min(to);
                if cut > from {
                    let more = by(cut);
                    add(&after[usize::from(region)], from, cut, more - mass);
                    (from, mass) = (cut, more);
                }
            }
            if from < to {
                add(tables, from, to, last - mass);
            }
            last = next;
        }
        for (c, out) in out.iter_mut().enumerate() {
            out[span..].fill(sum[c]);
        }
        out
    }
    /// The same without gaps, tabulated by age.
    pub fn owing(&self, decay: [f64; 2]) -> Owing {
        let ages: Vec<f64> = (0..LATE + 2).map(age).collect();
        let of = |region: usize| -> [[Vec<f32>; 4]; 4] {
            let mut out: [[Vec<f32>; 4]; 4] = Default::default();
            for (n, days) in PAST.into_iter().enumerate() {
                let from = if days.is_finite() { days } else { 0. };
                for a in &ages {
                    let v = self.due(region as u8, decay, (None, f64::INFINITY), from + a);
                    (0..4).for_each(|c| out[c][n].push(v[c][n] as f32));
                }
            }
            out
        };
        let ids: Vec<usize> = (0..self.late.len()).collect();
        Owing {
            of: curved_patches::parallel::map(&ids, |r| of(*r)),
        }
    }
}
impl Owing {
    /// As `Shares::due`.
    pub fn at(&self, region: u8, s: f64) -> [[f64; 4]; 4] {
        let tables = &self.of[usize::from(region)];
        let mut out = [[0.; 4]; 4];
        let whole = place(s.max(0.));
        for (n, days) in PAST.into_iter().enumerate() {
            let (table, at) = if s > days {
                (n, place(s - days))
            } else {
                (3, whole)
            };
            let (i, w) = (at as usize, f64::from(at.fract()));
            for c in 0..4 {
                let v = &tables[c][table];
                out[c][n] = f64::from(v[i]) * (1. - w) + f64::from(v[i + 1]) * w;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gap::WHOLE;
    use crate::reference::tests::quake;

    /// Shares still to be listed much like the real ones, for two regions.
    fn some() -> Shares {
        let ages = vec![0.01, 0.05, 0.3, 1., 5., 20., 60., 120.];
        let late = [
            vec![0.99, 0.9, 0.75, 0.67, 0.6, 0.3, 0.05, 0.],
            vec![0.95, 0.75, 0.55, 0.44, 0.38, 0.2, 0.02, 0.],
            vec![0.8, 0.4, 0.2, 0.14, 0.1, 0.05, 0.01, 0.],
            vec![0.7, 0.2, 0.08, 0.05, 0.03, 0.01, 0., 0.],
        ];
        let less = late
            .clone()
            .map(|c| c.iter().map(|v| v * v).collect::<Vec<f64>>());
        let most =
            [&late, &less].map(|r| r.clone().map(|c| c.iter().map(|v| v.powf(0.2)).collect()));
        let more = [&late, &less].map(|r| r.clone().map(|c| c.iter().map(|v| v.sqrt()).collect()));
        let boxes = vec![
            vec![[-20., 20., 170., -170.]],
            vec![[-90., 90., -180., 180.]],
        ];
        let out = Shares::new(boxes, ages, vec![late, less], vec![1., 3.], String::new());
        out.with(&most, 300., 1. / 24.).with(&more, 300., 0.25)
    }

    #[test]
    fn offspring_still_to_be_listed_match_the_integral() {
        let shares = some();
        let events = vec![
            quake(10., 0., 0., 7.5),
            quake(10.1, 0.1, 0., 5.),
            quake(9., 0., 90., 5.),
        ];
        let loud = Loud::new(&events, &[10., 10.1, 9.], 3.95, WHOLE);
        for decay in [[0.005, 0.1], [0.05, 0.3]] {
            let owing = shares.owing(decay);
            for (n, e) in events.iter().enumerate().map(|(i, e)| ([1, 2, 0][i], e)) {
                let gone = Missing::new(&loud, e, decay, f64::INFINITY);
                assert_eq!(gone.is_none(), e.time == 9.);
                let since = shares.since(&loud, e, f64::INFINITY);
                assert_eq!(since.is_finite(), n > 0);
                assert!(n == 0 || (since - [0., 0., 0.1][n]).abs() < 1e-9);
                let hiding = loud.hiding(&e.unit, e.time, Some(e.mag), f64::INFINITY);
                for age in [0.02, 0.4, 3., 25., 100., 700.] {
                    // Fine steps where either the density or the share moves fast.
                    let n = 6000;
                    let part = |k: i32| 1e-7 * (age / 1e-7_f64).powf(f64::from(k) / f64::from(n));
                    let mut cuts: Vec<f64> =
                        (0..=n).flat_map(|k| [part(k), age - part(k)]).collect();
                    cuts.extend(PAST.iter().filter(|d| **d < age));
                    cuts.extend([0., age + since - 1. / 24., age + since - 0.25]);
                    cuts.retain(|v| (0. ..=age).contains(v));
                    cuts.sort_by(f64::total_cmp);
                    let mut sum = [[0.; 4]; 4];
                    let mut born = 0.;
                    for w in cuts.windows(2) {
                        // v is the age of the offspring, u that of the parent then.
                        let (v, u) = (0.5 * (w[0] + w[1]), age - 0.5 * (w[0] + w[1]));
                        let mass = left(decay, age - w[1]) - left(decay, age - w[0]);
                        let mass = mass * loud.recorded(&hiding, e.time + u);
                        born += mass;
                        for (c, sum) in sum.iter_mut().enumerate() {
                            let late = mass * shares.unlisted(&shares.late[1], c, v);
                            let power = match u + since {
                                s if s < 1. / 24. => 0.2,
                                s if s < 0.25 => 0.5,
                                _ => 1.,
                            };
                            let late = mass * (late / mass.max(1e-300)).powf(power);
                            for (sum, days) in sum.iter_mut().zip(PAST) {
                                *sum += if v < days { late } else { 0. };
                            }
                        }
                    }
                    let mut found = vec![shares.due(1, decay, (gone.as_ref(), since), age)];
                    if gone.is_none() {
                        found.push(owing.at(1, age));
                    }
                    for (c, n) in (0..4).flat_map(|c| (0..4).map(move |n| (c, n))) {
                        for f in &found {
                            // As a share of everything due on record by then. After a
                            // large earthquake the table of what its gap hid, which is
                            // that of ../soon, is coarse, and in the first hour little
                            // is due.
                            let off = (f[c][n] - sum[c][n]).abs() / born;
                            let limit = match &gone {
                                Some(_) if age < 0.1 => 0.04,
                                Some(_) => 0.02,
                                None => 0.005,
                            };
                            assert!(off < limit, "{decay:?} {} {age} {c} {n} {off}", e.mag);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn nothing_waits_when_everything_is_prompt() {
        let shares = Shares::prompt();
        let decay = [0.005, 0.1];
        let owing = shares.owing(decay);
        for age in [0., 1e-6, 1e-3, 0.5, 7., 59., 61., 3600.] {
            assert_eq!(
                shares.due(0, decay, (None, f64::INFINITY), age),
                [[0.; 4]; 4]
            );
            assert_eq!(owing.at(0, age), [[0.; 4]; 4]);
            assert_eq!(shares.listed(None, Some(0.8), age, age + 30.), 1.);
        }
    }

    #[test]
    fn shares_are_read_by_region_class_and_age() {
        let shares = some();
        assert_eq!(shares.region(0., 179.), 0);
        assert_eq!(shares.region(0., -175.), 0);
        assert_eq!(shares.region(0., 160.), 1);
        assert_eq!(shares.region(40., 179.), 1);
        for (region, power) in [(0, 1), (1, 2)] {
            assert_eq!(
                shares.unlisted(&shares.late[region], 0, 1.),
                0.67_f64.powi(power)
            );
            assert_eq!(shares.unlisted(&shares.late[region], 0, 0.), 1.);
            assert_eq!(shares.unlisted(&shares.late[region], 3, 500.), 0.);
        }
        // Means over a stretch of ages, against a fine sum.
        for (from, to) in [(0., 1.), (0., 30.), (3., 40.), (0., 1000.)] {
            let n = 100_000;
            let mean = |c: usize| {
                let at = |k: i32| from + (to - from) * (f64::from(k) + 0.5) / f64::from(n);
                (0..n)
                    .map(|k| shares.unlisted(&shares.late[0], c, at(k)))
                    .sum::<f64>()
                    / f64::from(n)
            };
            let ratio = 1.1;
            let want = 1.
                - (0..4)
                    .map(|c| Shares::mix(Some(ratio))[c] * mean(c))
                    .sum::<f64>();
            let got = shares.listed(Some(0), Some(ratio), from, to);
            assert!((got - want).abs() < 2e-3, "{from} {to} {got} {want}");
            let large = shares.listed(Some(0), None, from, to);
            assert!((large - 1. + FEW * mean(2) + (1. - FEW) * mean(3)).abs() < 2e-3);
        }
        let text = r#"{"classes": [[4, 4.45], [4.45, 4.75], [4.75, 4.95], [4.95, 99]],
            "ages_days": [0.5, 2], "regions": {"world": {"boxes": [[-90, 90, -180, 180]]}},
            "share": {"world": [[0.1, 1], [0.2, 1], [0.3, 1], [0.4, 1]]}, "after_large": null}"#;
        let read = Shares::parse(&serde_json::from_str(text).unwrap(), "x".into()).unwrap();
        assert!((read.unlisted(&read.late[0], 1, 0.5) - 0.8).abs() < 1e-12);
        assert_eq!(read.unlisted(&read.late[0], 1, 2.), 0.);
    }

    #[test]
    fn no_report_is_listed_before_it_strikes() {
        let mut e = quake(10., 0., 0., 5.);
        e.id = "a".into();
        let listing = |ahead: f64| Listing {
            told: HashMap::from([("a".to_string(), 10.5)]),
            ahead,
            tag: String::new(),
        };
        assert_eq!(listing(0.).of(&e), 10.5);
        assert_eq!(listing(0.2).of(&e), 10.3);
        assert_eq!(listing(1.).of(&e), 10.);
        assert_eq!(Listing::default().of(&e), 10.);
        e.id = "b".into();
        assert_eq!((listing(0.).of(&e), listing(0.).lacks(&[e])), (10., 1));
    }
}
