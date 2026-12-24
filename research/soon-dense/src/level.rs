//! Correct the overall level from how earlier forecasts turned out.
//!
//! Earthquake rates and catalogs drift, and a model trained on busy years
//! expects too much from quiet ones. Every finished forecast gives a count
//! expected and a count recorded. Their ratio over the past `days`, shrunk
//! toward one by `prior` events, multiplies the next forecast: first for the
//! whole Earth, then for each region.
use crate::grid::Grid;
use crate::trial::Spot;

#[derive(Clone, Copy, Debug)]
pub struct Level {
    pub days: f64,
    pub prior: f64,
    /// Bands of the regional grid, and its prior.
    pub region: Option<(usize, f64)>,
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

/// One correction, over cells grouped by `home`.
fn pass(
    spots: &[&[Spot]],
    counts: &[Vec<f64>],
    span: f64,
    (days, prior): (f64, f64),
    (home, groups): (&dyn Fn(usize) -> usize, usize),
) -> Vec<Vec<f64>> {
    let mut items = vec![vec![]; groups];
    for (s, c) in spots.iter().zip(counts) {
        for (s, c) in s.iter().zip(c) {
            let v = if s.event.is_some() {
                [1., 0.]
            } else {
                [0., s.mass * c]
            };
            items[home(s.cell)].push((s.issue + span, v));
        }
    }
    let books: Vec<Ledger> = items.into_iter().map(Ledger::new).collect();
    spots
        .iter()
        .zip(counts)
        .map(|(s, c)| {
            s.iter()
                .zip(c)
                .map(|(s, c)| {
                    let [got, due] = books[home(s.cell)].between(s.issue - days, s.issue);
                    c * (prior + got) / (prior + due)
                })
                .collect()
        })
        .collect()
}

pub fn correct(
    grid: &Grid,
    spots: &[&[Spot]],
    counts: &[Vec<f64>],
    span: f64,
    l: Level,
) -> Vec<Vec<f64>> {
    let out = pass(spots, counts, span, (l.days, l.prior), (&|_| 0, 1));
    let Some((bands, prior)) = l.region else {
        return out;
    };
    let wide = Grid::new(bands);
    let home: Vec<usize> = grid.latlon.iter().map(|p| wide.index(p[0], p[1])).collect();
    pass(
        spots,
        &out,
        span,
        (l.days, prior),
        (&|c| home[c], wide.len()),
    )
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
            live: 1.,
            folded: 1.,
        };
        let spots: Vec<Spot> = (0..400)
            .flat_map(|d| [spot(d, Some(0)), spot(d, Some(1)), spot(d, None)])
            .collect();
        let counts = vec![vec![1.; spots.len()]];
        let grid = Grid::new(20);
        let l = Level {
            days: 100.,
            prior: 50.,
            region: None,
        };
        let out = correct(&grid, &[&spots], &counts, 1., l);
        // Nothing is known on the first day, and one finished day on the second.
        assert_eq!(out[0][0], 1.);
        assert!((out[0][3] - 52. / 51.).abs() < 1e-12);
        assert!((out[0][3 * 399] - 250. / 150.).abs() < 1e-12);
        // Seven-day forecasts wait until their window closes.
        let out = correct(&grid, &[&spots], &counts, 7., l);
        assert_eq!(out[0][3 * 6], 1.);
        assert!(out[0][3 * 7] > 1.);
    }

    #[test]
    fn cells_without_mass_take_a_level_and_give_none() {
        let grid = Grid::new(4);
        let level = Level {
            days: 30.,
            prior: 5.,
            region: None,
        };
        let spot = |day: usize, hit: bool, mass: f64| Spot {
            cell: 0,
            issue: day as f64,
            event: hit.then_some(0),
            mass,
            live: 0.,
            folded: 0.,
        };
        let scored: Vec<Spot> = (0..60)
            .flat_map(|d| [spot(d, true, 0.), spot(d, false, 1.)])
            .collect();
        let new: Vec<Spot> = (0..60).map(|d| spot(d, false, 0.)).collect();
        let counts = vec![vec![0.5; 120], vec![0.5; 60]];
        let alone = correct(&grid, &[&scored], &counts[..1], 1., level);
        let both = correct(&grid, &[&scored, &new], &counts, 1., level);
        assert_eq!(alone[0], both[0]);
        for d in 0..60 {
            assert_eq!(both[1][d], both[0][2 * d]);
        }
        assert!(both[1][59] > 0.8);
    }
}
