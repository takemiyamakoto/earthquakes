//! Correct the overall level from how earlier forecasts turned out.
//!
//! Earthquake rates and catalogs drift, and a model trained on busy years
//! expects too much from quiet ones. Every finished forecast gives a count
//! expected and a count recorded. Their ratio over the past `days`, shrunk
//! toward one by `prior` events, multiplies the next forecast. An earthquake
//! counts once its forecast has ended and it is listed.
//! What a forecast expected can be cut to the share that should be listed by then.
use crate::trial::Spot;
use curved_patches::parallel;

#[derive(Clone, Copy, Debug)]
pub struct Level {
    pub days: f64,
    pub prior: f64,
}

/// Running sums of recorded and expected counts by the time each forecast
/// ended.
pub struct Ledger {
    ends: Vec<f64>,
    sums: Vec<[f64; 2]>,
}
impl Ledger {
    pub fn new(mut items: Vec<(f64, [f64; 2])>) -> Self {
        items.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut sum = [0.; 2];
        let mut sums = vec![sum];
        for (_, v) in &items {
            sum = [sum[0] + v[0], sum[1] + v[1]];
            sums.push(sum);
        }
        Self {
            ends: items.into_iter().map(|v| v.0).collect(),
            sums,
        }
    }
    /// Recorded and expected over forecasts that ended in (from, to].
    pub fn between(&self, from: f64, to: f64) -> [f64; 2] {
        let at = |t: f64| self.sums[self.ends.partition_point(|e| *e <= t + 1e-9)];
        let (a, b) = (at(from), at(to));
        [b[0] - a[0], (b[1] - a[1]).max(0.)]
    }
}

/// Share of the earthquakes of a cell still to be listed some days after they struck.
pub type Waiting<'a> = &'a (dyn Fn(usize, f64) -> f64 + Sync);

/// The correction at any issue, learned from forecasts that had ended by then.
pub struct Factors<'a> {
    /// As if every earthquake were listed at once.
    book: Ledger,
    /// When the forecast of each earthquake ended and when it was listed.
    hits: Vec<(f64, f64)>,
    /// When each forecast ended, its cell and what it expected.
    due: Vec<(f64, usize, f64)>,
    waiting: Option<Waiting<'a>>,
    span: f64,
    level: Level,
}
/// Days after which every earthquake counts as listed.
const LISTED: f64 = 150.;

impl<'a> Factors<'a> {
    /// With `waiting`, a finished forecast is asked only for what should be listed.
    pub fn new(
        spots: &[&[Spot]],
        counts: &[Vec<f64>],
        span: f64,
        level: Level,
        waiting: Option<Waiting<'a>>,
    ) -> Self {
        let (mut items, mut hits, mut due) = (vec![], vec![], vec![]);
        for (s, c) in spots.iter().zip(counts) {
            for (s, c) in s.iter().zip(c) {
                let end = s.issue + span;
                if s.event.is_some() {
                    items.push((end, [1., 0.]));
                    hits.push((end, s.told));
                } else {
                    items.push((end, [0., s.mass * c]));
                    if s.mass > 0. && waiting.is_some() {
                        due.push((end, s.cell, s.mass * c));
                    }
                }
            }
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        due.sort_by(|a, b| a.0.total_cmp(&b.0));
        Self {
            book: Ledger::new(items),
            hits,
            due,
            waiting,
            span,
            level,
        }
    }
    /// Earthquakes in forecasts that ended by an issue, but were not listed yet.
    fn hidden(&self, issue: f64) -> f64 {
        let at = |t: f64| self.hits.partition_point(|h| h.0 <= t + 1e-9);
        let recent = &self.hits[at(issue - self.level.days)..at(issue)];
        recent.iter().filter(|h| h.1 >= issue).count() as f64
    }
    /// Expected in forecasts that ended by an issue, but not to be listed yet. Taken
    /// away from the whole, so that it changes nothing when all is listed at once.
    fn owed(&self, issue: f64) -> f64 {
        let Some(waiting) = self.waiting else {
            return 0.;
        };
        let at = |t: f64| self.due.partition_point(|d| d.0 <= t + 1e-9);
        let recent = &self.due[at(issue - LISTED.min(self.level.days))..at(issue)];
        // They struck half a forecast before its end, on average.
        let of =
            |&(end, cell, n): &(f64, usize, f64)| n * waiting(cell, issue - end + self.span / 2.);
        recent.iter().map(of).sum()
    }
    pub fn at(&self, issue: f64) -> f64 {
        let Level { days, prior } = self.level;
        let [got, due] = self.book.between(issue - days, issue);
        (prior + got - self.hidden(issue)) / (prior + due - self.owed(issue))
    }
}

/// Counts times the correction at each issue.
pub fn correct(
    spots: &[&[Spot]],
    counts: &[Vec<f64>],
    span: f64,
    level: Level,
    waiting: Option<Waiting>,
) -> Vec<Vec<f64>> {
    let all = Factors::new(spots, counts, span, level, waiting);
    let mut issues: Vec<f64> = spots
        .iter()
        .flat_map(|s| s.iter().map(|s| s.issue))
        .collect();
    issues.sort_by(f64::total_cmp);
    issues.dedup();
    let factors = parallel::map(&issues, |t| all.at(*t));
    let of = |s: &Spot| factors[issues.partition_point(|t| *t < s.issue)];
    let each = spots.iter().zip(counts);
    each.map(|(s, c)| s.iter().zip(c).map(|(s, c)| c * of(s)).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_level_learns_only_from_finished_forecasts() {
        // Every day two events strike where one was expected.
        let spot = |day: usize, event: Option<usize>| Spot {
            cell: 3,
            issue: day as f64,
            event,
            mass: 1.,
            told: 0.,
        };
        let spots: Vec<Spot> = (0..400)
            .flat_map(|d| [spot(d, Some(0)), spot(d, Some(1)), spot(d, None)])
            .collect();
        let counts = vec![vec![1.; spots.len()]];
        let l = Level {
            days: 100.,
            prior: 50.,
        };
        let out = correct(&[&spots], &counts, 1., l, None);
        // Nothing is known on the first day, and one finished day on the second.
        assert_eq!(out[0][0], 1.);
        assert!((out[0][3] - 52. / 51.).abs() < 1e-12);
        assert!((out[0][3 * 399] - 250. / 150.).abs() < 1e-12);
        // Seven-day forecasts wait until their window closes.
        let out = correct(&[&spots], &counts, 7., l, None);
        assert_eq!(out[0][3 * 6], 1.);
        assert!(out[0][3 * 7] > 1.);
        // An earthquake listed ten days late counts from the next issue on.
        let mut late = spots.clone();
        for s in late.iter_mut().filter(|s| s.event.is_some()) {
            s.told = s.issue + 10.;
        }
        let out = correct(&[&late], &counts, 1., l, None);
        assert!((out[0][3 * 10] - 50. / 60.).abs() < 1e-12);
        assert!((out[0][3 * 11] - 52. / 61.).abs() < 1e-12);
        // It counts for as long as its forecast does.
        assert!((out[0][3 * 200] - 230. / 150.).abs() < 1e-12);
    }

    #[test]
    fn cells_without_mass_take_a_level_and_give_none() {
        let level = Level {
            days: 30.,
            prior: 5.,
        };
        let spot = |day: usize, hit: bool, mass: f64| Spot {
            cell: 0,
            issue: day as f64,
            event: hit.then_some(0),
            mass,
            told: 0.,
        };
        let scored: Vec<Spot> = (0..60)
            .flat_map(|d| [spot(d, true, 0.), spot(d, false, 1.)])
            .collect();
        let new: Vec<Spot> = (0..60).map(|d| spot(d, false, 0.)).collect();
        let counts = vec![vec![0.5; 120], vec![0.5; 60]];
        let alone = correct(&[&scored], &counts[..1], 1., level, None);
        let both = correct(&[&scored, &new], &counts, 1., level, None);
        assert_eq!(alone[0], both[0]);
        for d in 0..60 {
            assert_eq!(both[1][d], both[0][2 * d]);
        }
        assert!(both[1][59] > 0.8);
    }

    #[test]
    fn a_level_ignores_what_is_not_listed_yet() {
        // One earthquake a day, as expected, is listed after up to 20 days.
        let mut rng = curved_patches::rng::Rng::new(5);
        let mut spots = vec![];
        for d in 0..600_usize {
            let issue = d as f64;
            for event in [Some(d), None] {
                let told = issue + 0.5 + 20. * rng.unit();
                spots.push(Spot {
                    cell: d % 7,
                    issue,
                    event,
                    mass: 1.,
                    told,
                });
            }
        }
        let l = Level {
            days: 100.,
            prior: 10.,
        };
        let counts = vec![vec![1.; spots.len()]];
        let late = |_: usize, age: f64| (1. - age / 20.).max(0.);
        let none = |_: usize, _: f64| 0.;
        let at = |spots: &[Spot], waiting: Option<Waiting>, t: f64| {
            let counts = vec![vec![1.; spots.len()]];
            Factors::new(&[spots], &counts, 1., l, waiting).at(t)
        };
        let (mut plain, mut fair) = (0., 0.);
        for t in 100..600 {
            let t = f64::from(t);
            // Deleting what is listed later, and every later forecast, changes nothing.
            let known = |s: &&Spot| s.issue < t && (s.event.is_none() || s.told < t);
            let left: Vec<Spot> = spots.iter().filter(known).cloned().collect();
            for w in [None, Some(&late as Waiting)] {
                assert_eq!(at(&spots, w, t), at(&left, w, t));
            }
            assert_eq!(at(&spots, Some(&none), t), at(&spots, None, t));
            plain += at(&spots, None, t) / 500.;
            fair += at(&spots, Some(&late), t) / 500.;
        }
        assert!((0.87..0.93).contains(&plain), "{plain}");
        assert!((fair - 1.).abs() < 0.01, "{fair}");
        let out = correct(&[&spots], &counts, 1., l, Some(&late));
        assert_eq!(out[0][2 * 300], at(&spots, Some(&late), 300.));
    }
}
