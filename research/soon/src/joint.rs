//! The last stage, half shared between horizons.
//!
//! A day, a week and a month ahead, the physics errs in similar ways. Forests
//! trained on the rows of every horizon learn that from more rows. Forests
//! trained on one horizon's rows learn what is its own. Their logs are averaged.
//!
//! Each window is forecast by forests trained on every earlier window. The
//! number of trees is the one that would have forecast those earlier windows
//! best, each from the windows before it.
use crate::fold::{likelihood, Row};
use crate::trees::{stages, Grove, Shape, PLAIN};
use curved_patches::parallel;

/// Forests of each kind.
const FORESTS: u64 = 8;
/// Trees between readings.
const STEP: usize = 25;

/// One horizon's rows by window, from the first that trains.
pub struct Horizon {
    pub days: f64,
    pub rows: Vec<Vec<Row>>,
    /// Further places to forecast in each window from the first that is
    /// forecast, or none. Nothing is learned from them.
    pub also: Vec<Vec<Vec<f64>>>,
}

/// Rows of windows before `o` for one horizon, or for all when `one` is none.
/// Shared rows count for less, so that each earthquake counts about once, and
/// carry their horizon as a last feature.
fn before(horizons: &[Horizon], one: Option<usize>, o: usize) -> Vec<Row> {
    let mut out = vec![];
    for (i, h) in horizons.iter().enumerate() {
        if one.is_some_and(|k| k != i) {
            continue;
        }
        let w = one.map_or(1. / horizons.len() as f64, |_| 1.);
        for r in h.rows[..o].iter().flatten() {
            out.push(Row {
                x: features(h, one, &r.x),
                hit: w * r.hit,
                mass: w * r.mass,
            });
        }
    }
    out
}
fn features(h: &Horizon, one: Option<usize>, x: &[f64]) -> Vec<f64> {
    let mut x = x.to_vec();
    if one.is_none() {
        x.push(h.days.ln());
    }
    x
}

/// The log correction of each row after 0, STEP, 2 STEP, ... trees.
type Reading = Vec<Vec<f64>>;

fn seed(o: usize, k: u64) -> u64 {
    100 + o as u64 + 7919 * k
}
/// One forest trained on windows before `o`, read at the places of each
/// horizon that it serves, one after another.
fn forest(
    horizons: &[Horizon],
    shape: &Shape,
    (one, seed): (Option<usize>, u64),
    o: usize,
    places: &[Vec<Row>],
) -> Reading {
    let train = before(horizons, one, o);
    let train: Vec<&Row> = train.iter().collect();
    let columns: Vec<usize> = (0..train[0].x.len()).collect();
    let mine = horizons.iter().zip(places).enumerate();
    let mine = mine.filter(|(i, _)| one.is_none_or(|k| k == *i));
    let ask: Vec<Row> = mine
        .flat_map(|(_, (h, places))| {
            places.iter().map(move |r| Row {
                x: features(h, one, &r.x),
                ..*r
            })
        })
        .collect();
    let ask: Vec<&Row> = ask.iter().collect();
    stages((&train, &[]), &columns, shape, seed, STEP, &ask)
}
/// The mean of some forests for `n` rows from one on.
fn mean(forests: &[Reading], from: usize, n: usize) -> Reading {
    (0..forests[0].len())
        .map(|s| {
            (from..from + n)
                .map(|i| forests.iter().map(|f| f[s][i]).sum::<f64>() / forests.len() as f64)
                .collect()
        })
        .collect()
}

fn same(r: &Row) -> Row {
    Row {
        x: r.x.clone(),
        ..*r
    }
}

/// How forests trained on windows before `o` read window `o`: for each horizon
/// its own forests, then the shared ones.
fn read(
    horizons: &[Horizon],
    shape: &Shape,
    forests: u64,
    (first, o): (usize, usize),
) -> Vec<[Reading; 2]> {
    let also = |h: &Horizon| -> Vec<Row> {
        let more = o.checked_sub(first).and_then(|b| h.also.get(b));
        let blank = |x: &Vec<f64>| Row {
            x: x.clone(),
            hit: 0.,
            mass: 0.,
        };
        more.map_or(vec![], |m| m.iter().map(blank).collect())
    };
    let places: Vec<Vec<Row>> = (horizons.iter())
        .map(|h| h.rows[o].iter().map(same).chain(also(h)).collect())
        .collect();
    let kinds: Vec<Option<usize>> = std::iter::once(None)
        .chain((0..horizons.len()).map(Some))
        .collect();
    let jobs: Vec<(Option<usize>, u64)> = kinds
        .iter()
        .flat_map(|&one| (0..forests).map(move |k| (one, seed(o, k))))
        .collect();
    let found = parallel::map(&jobs, |&job| forest(horizons, shape, job, o, &places));
    let mut groups = found.chunks(forests as usize);
    let shared = groups.next().expect("shared forests");
    let mut from = 0;
    places
        .iter()
        .zip(groups)
        .map(|(places, own)| {
            let n = places.len();
            from += n;
            [mean(own, 0, n), mean(shared, from - n, n)]
        })
        .collect()
}

/// The reading that forecast some windows best, given its likelihood there.
fn best(sum: &[f64]) -> usize {
    (0..sum.len()).fold(0, |a, s| if sum[s] > sum[a] { s } else { a })
}

/// Logs of the correction for each horizon and window from `first` on, which
/// must leave at least one window to train on and one to stop on. The further
/// places of a window follow its rows.
pub fn logs(horizons: &[Horizon], first: usize) -> Vec<Vec<Vec<f64>>> {
    grown(horizons, first, &PLAIN, FORESTS)
}
fn grown(horizons: &[Horizon], first: usize, shape: &Shape, forests: u64) -> Vec<Vec<Vec<f64>>> {
    assert!(first >= 2, "nothing to stop on");
    let windows = horizons[0].rows.len();
    // Likelihood by number of trees, summed over the windows read so far.
    let mut sums = vec![[vec![], vec![]]; horizons.len()];
    let mut out = vec![vec![]; horizons.len()];
    for o in 1..windows {
        let found = read(horizons, shape, forests, (first, o));
        for (((h, kinds), sums), out) in horizons.iter().zip(found).zip(&mut sums).zip(&mut out) {
            let rows: Vec<&Row> = h.rows[o].iter().collect();
            let mut log = vec![0.; kinds[0][0].len()];
            for (reading, sum) in kinds.iter().zip(sums) {
                // Choose before this window's own earthquakes are counted.
                if o >= first {
                    log.iter_mut()
                        .zip(&reading[best(sum)])
                        .for_each(|(a, v)| *a += 0.5 * v);
                }
                sum.resize(reading.len(), 0.);
                for (a, eta) in sum.iter_mut().zip(reading) {
                    *a += likelihood(&rows, &eta[..rows.len()]);
                }
            }
            if o >= first {
                out.push(log);
            }
        }
    }
    out
}

/// Likelihood of window `o` of one horizon by the number of trees, read by its
/// own forests and by the shared ones.
pub type Trial = [Vec<f64>; 2];

/// Try forests trained on windows before `o` on window `o` of horizon `which`.
pub fn attempt(horizons: &[Horizon], which: usize, o: usize) -> Trial {
    let rows: Vec<&Row> = horizons[which].rows[o].iter().collect();
    let mut places: Vec<Vec<Row>> = horizons.iter().map(|_| vec![]).collect();
    places[which] = rows.iter().map(|r| same(r)).collect();
    // The shared forests are the largest, so they start first.
    let jobs: Vec<(Option<usize>, u64)> = [None, Some(which)]
        .into_iter()
        .flat_map(|one| (0..FORESTS).map(move |k| (one, seed(o, k))))
        .collect();
    let found = parallel::map(&jobs, |&job| forest(horizons, &PLAIN, job, o, &places));
    let of = |forests: &[Reading]| -> Vec<f64> {
        let mean = mean(forests, 0, rows.len());
        mean.iter().map(|eta| likelihood(&rows, eta)).collect()
    };
    let (shared, own) = found.split_at(FORESTS as usize);
    [of(own), of(shared)]
}
/// The forests behind `logs` for window `o` of horizon `which`: its own, then
/// the shared ones. `trials` holds those of every window before `o` but the first.
pub fn groves(horizons: &[Horizon], which: usize, o: usize, trials: &[Trial]) -> [Grove; 2] {
    assert_eq!(trials.len() + 1, o, "a trial for each window but the first");
    [Some(which), None].map(|one| {
        let mut sum = vec![0.; trials[0][0].len()];
        for t in trials {
            let t = &t[usize::from(one.is_none())];
            sum.iter_mut().zip(t).for_each(|(a, v)| *a += v);
        }
        let shape = Shape {
            most: STEP * best(&sum),
            ..PLAIN
        };
        let train = before(horizons, one, o);
        let train: Vec<&Row> = train.iter().collect();
        let columns: Vec<usize> = (0..train[0].x.len()).collect();
        Grove::grow(&train, &[], &columns, &shape, seed(o, 0), FORESTS)
    })
}
#[cfg(test)]
pub mod tests {
    use super::*;
    use curved_patches::rng::Rng;

    /// Two horizons and five windows with the same bend in both. From window
    /// `late` on, nothing happens where it did before.
    pub fn world(late: usize) -> Vec<Horizon> {
        let mut rng = Rng::new(9);
        [1., 7.]
            .map(|days| Horizon {
                days,
                also: vec![],
                rows: (0..5)
                    .map(|b| {
                        (0..4000)
                            .map(|_| {
                                let x = vec![rng.normal(), rng.normal()];
                                let rate = if x[0] > 0.5 { 2. } else { 0.6 };
                                let hit = f64::from(u8::from(rng.unit() < 0.1 * rate));
                                Row {
                                    x,
                                    hit: if b < late { hit } else { 1. - hit },
                                    mass: 0.1,
                                }
                            })
                            .collect()
                    })
                    .collect(),
            })
            .into()
    }

    #[test]
    fn nothing_from_a_window_or_after_it_enters_its_forecast() {
        let shape = Shape { most: 50, ..PLAIN };
        let all = grown(&world(5), 2, &shape, 2);
        // Outcomes change from window 3 on, for both horizons.
        let part = grown(&world(3), 2, &shape, 2);
        for (a, b) in all.iter().zip(&part) {
            assert_eq!(a.len(), 3);
            assert_eq!(a[0], b[0]);
            assert_eq!(a[1], b[1]);
            assert_ne!(a[2], b[2]);
        }
    }

    #[test]
    fn further_places_change_nothing_and_are_forecast_alike() {
        let shape = Shape { most: 50, ..PLAIN };
        let (plain, mut more) = (world(5), world(5));
        for h in &mut more {
            let same = h.rows[2..].iter();
            h.also = same
                .map(|w| w[..100].iter().map(|r| r.x.clone()).collect())
                .collect();
        }
        let (a, b) = (grown(&plain, 2, &shape, 2), grown(&more, 2, &shape, 2));
        for (a, b) in a.iter().flatten().zip(b.iter().flatten()) {
            assert_eq!(a[..], b[..a.len()]);
            assert_eq!(a[..100], b[a.len()..]);
        }
    }

    #[test]
    fn both_horizons_learn_the_bend_they_share() {
        let h = world(5);
        let found = grown(&h, 2, &Shape { most: 100, ..PLAIN }, 2);
        for (h, logs) in h.iter().zip(&found) {
            let rows = h.rows[4].iter().zip(&logs[2]);
            let mean = |side: bool| {
                let part = rows.clone().filter(|v| (v.0.x[0] > 0.5) == side);
                part.clone().map(|v| v.1).sum::<f64>() / part.count() as f64
            };
            assert!((mean(true) - 2_f64.ln()).abs() < 0.15, "{}", mean(true));
            assert!((mean(false) - 0.6_f64.ln()).abs() < 0.15, "{}", mean(false));
        }
    }
}
