//! Earthquakes of 1973-1989 behind the background maps, and nowhere else.
//!
//! Their record holds M4.8+ only. They never trigger, are never explained and
//! enter no fit of productivity or decay. They sharpen the maps inside each
//! region, and M4.8+ since 1990 alone set how much background a region gets.
//! This is the variant `m40 old quiet`. Other ways were tried and not kept.
use crate::data::{threshold, Quake};
use crate::engine::{Maps, LESS};
use crate::features::{smooth, spacing};
use crate::grid::Grid;
use crate::sharp::{dues, share, Sharp};
use crate::trial::even;

/// M4.8 and above, 1973-1989, from scripts/small.py.
pub const FILE: &str = ".cache/soon/old.csv";

/// Earthquakes in time order with log proximity to the likeliest parent among
/// earlier ones.
pub struct Record {
    pub all: Vec<Quake>,
    pub near: Vec<f64>,
    /// When the old record ends. Without one, before everything.
    pub since: f64,
}
impl Record {
    /// The threshold of log proximity for everything before a time.
    fn cut(&self, start: f64) -> f64 {
        let n = self.all.partition_point(|e| e.time < start);
        threshold(&self.near[1..n])
    }
    /// Earthquakes before a time, and which of them are lone. `cut` judges
    /// those of the old record. The others have a threshold of their own.
    fn lone(&self, start: f64, cut: Option<f64>) -> (&[Quake], Vec<bool>) {
        let n = self.all.partition_point(|e| e.time < start);
        let first = match cut {
            Some(_) => self.all[..n].partition_point(|e| e.time < self.since),
            None => 0,
        };
        let later = threshold(&self.near[first.max(1)..n]);
        let of = |e: &Quake| cut.filter(|_| e.time < self.since).unwrap_or(later);
        let past = &self.all[..n];
        let lone = past.iter().zip(&self.near).map(|(e, v)| *v > of(e));
        (past, lone.collect())
    }
}

/// The fourth map of a window that starts at `start`, from every earthquake
/// down to the floor of the map. `cut` is as in `lone`.
pub fn fourth(grid: &Grid, every: &Record, how: Sharp, start: f64, cut: Option<f64>) -> Vec<f64> {
    let (past, lone) = every.lone(start, cut);
    share(grid, past, &lone, how, every.since)
}

/// All four background maps with the old record. `large` holds M4.8+ and `every`
/// everything down to the floor of the fourth map. Depth, clustering and the
/// regional map stay as they are in `base`, from the record since 1990.
pub fn maps(
    grid: &Grid,
    base: &Maps,
    [large, every]: [&Record; 2],
    how: Sharp,
    start: f64,
) -> Maps {
    let (past, lone) = large.lone(start, None);
    let quiet: Vec<Quake> = (past.iter().zip(&lone))
        .filter(|p| *p.1)
        .map(|p| p.0.clone())
        .collect();
    let first = Sharp {
        broad: how.broad,
        ..Sharp::new(LESS)
    };
    let widths = spacing(past, 3, 18., 120.);
    let wide = |events: &[Quake], width: &(dyn Fn(usize) -> f64 + Sync)| {
        let due = dues(grid, events, how.broad, large.since);
        let of = |e: &Quake| due[grid.index(e.lat, e.lon)];
        even(smooth(grid, events, width, of))
    };
    Maps {
        quiet: [
            share(grid, past, &lone, first, large.since),
            wide(past, &|i| widths[i]),
            wide(&quiet, &|_| 180.),
            fourth(grid, every, how, start, Some(large.cut(start))),
        ],
        ..base.clone()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::data::year;
    use crate::reference::tests::quake;
    use crate::sharp::isolation;
    use curved_patches::rng::Rng;

    const HOW: Sharp = Sharp {
        broad: 150.,
        kth: 2,
        ..Sharp::new(3.95)
    };

    fn record(events: &[Quake], floor: f64, since: f64) -> Record {
        let all: Vec<Quake> = events.iter().filter(|e| e.mag >= floor).cloned().collect();
        let mut near = isolation(&all);
        near[0] = f64::MAX;
        Record { all, near, since }
    }
    /// What the maps of a window that starts at `start` look like when only these
    /// earthquakes are on record.
    pub fn from(grid: &Grid, events: &[Quake], base: &Maps, since: f64, start: f64) -> Maps {
        let [large, every] = [LESS, HOW.floor].map(|floor| record(events, floor, since));
        maps(grid, base, [&large, &every], HOW, start)
    }
    pub fn flat(grid: &Grid) -> Maps {
        let even = vec![1. / grid.len() as f64; grid.len()];
        Maps {
            quiet: [0; 4].map(|_| even.clone()),
            depth: vec![3.7; grid.len()],
            cluster: vec![0.2; grid.len()],
            region: vec![0.; grid.len()],
        }
    }
    /// Two active places with M4.8+ from 1973 and small ones from 1990, some of
    /// them in pairs, so that the proximities have two modes.
    fn random(seed: u64, end: f64) -> Vec<Quake> {
        let mut rng = Rng::new(seed);
        let (from, since) = (year(1973), year(1990));
        let mut out = vec![];
        while out.len() < 900 {
            let time = from + rng.unit() * (end - from);
            let mag = if time < since || rng.unit() < 0.3 {
                4.8 + rng.unit()
            } else {
                4. + 0.7 * rng.unit()
            };
            let (lat, lon) = (30. * rng.unit(), 60. * (rng.unit() * 2.).floor());
            let lon = lon + 8. * rng.unit();
            out.push(quake(time, lat, lon, mag));
            if rng.unit() < 0.3 && time + 0.2 < end {
                out.push(quake(time + 0.2 * rng.unit(), lat + 0.05, lon, mag));
            }
        }
        out.sort_by(|a, b| a.time.total_cmp(&b.time));
        out
    }

    #[test]
    fn maps_do_not_change_when_later_earthquakes_are_deleted() {
        let grid = Grid::new(90);
        let (since, start) = (year(1990), year(2000));
        let all = random(1, year(2006));
        let mut past: Vec<Quake> = all.iter().filter(|e| e.time < start).cloned().collect();
        assert!(past.len() + 50 < all.len());
        let base = flat(&grid);
        let of = |events: &[Quake]| from(&grid, events, &base, since, start);
        let (found, cut) = (of(&all), of(&past));
        assert_eq!(found.quiet, cut.quiet);
        // Nor when a great one strikes as the window opens.
        past.push(quake(start, 15., 4., 9.));
        past.extend((0..99).map(|i| quake(start + f64::from(i), 15., 64., 5.)));
        assert_eq!(found.quiet, of(&past).quiet);
        // One that comes before it does count.
        past[0].lat += 5.;
        let moved = of(&past).quiet;
        for (a, b) in found.quiet.iter().zip(&moved) {
            assert_ne!(a, b);
            assert!((a.iter().sum::<f64>() - 1.).abs() < 1e-9);
        }
    }

    #[test]
    fn lone_follows_time_order_across_1990() {
        let since = year(1990);
        let mut events = random(2, year(2000));
        // A large earthquake in the last days of 1989, a small one just after
        // New Year beside it, and one of M4.8 there long before.
        events.push(quake(since - 2., 60., 0., 7.5));
        events.push(quake(since + 3., 60.1, 0., 4.2));
        events.push(quake(since - 3000., 60.1, 0., 4.8));
        events.sort_by(|a, b| a.time.total_cmp(&b.time));
        let at = |events: &[Quake], lat: f64, mag: f64| {
            let r = record(events, 3.95, since);
            let (past, lone) = r.lone(year(2000), Some(r.cut(year(2000))));
            let i = past.iter().position(|e| e.lat == lat && e.mag == mag);
            lone[i.unwrap()]
        };
        assert!(at(&events, 60., 7.5) && at(&events, 60.1, 4.8));
        assert!(!at(&events, 60.1, 4.2), "an aftershock of 1989");
        // Without the old record it looks lone.
        events.retain(|e| e.time >= since);
        assert!(at(&events, 60.1, 4.2));
    }

    #[test]
    fn old_earthquakes_move_background_within_a_region_only() {
        // Two places with ten M5s each since 1990. One of them also has old
        // ones, all in its south.
        let since = year(1990);
        let mut events = vec![];
        for i in 0..100 {
            let x = f64::from(i);
            let (a, b) = ((x * 0.7).sin(), (x * 1.3).cos());
            if i % 10 == 0 {
                events.push(quake(since + 30. * x, a, b, 5.));
                events.push(quake(since + 30. * x, 40. + a, 90. + b, 5.));
            }
            events.push(quake(since - 1. - 30. * x, a.abs() - 1.5, b, 5.));
        }
        let grid = Grid::new(180);
        let lone = vec![true; events.len()];
        let of = |events: &[Quake]| {
            let how = Sharp::new(LESS);
            let map = share(&grid, events, &lone[..events.len()], how, since);
            let near = |lat: f64, lon: f64, km: f64| {
                let mut sum = 0.;
                grid.near(lat, lon, km, |c, _| sum += map[c]);
                sum
            };
            let [here, there] = [near(0., 0., 800.), near(40., 90., 800.)];
            (here / there, near(-1.5, 0., 60.) / here)
        };
        let (level, south) = of(&events);
        events.retain(|e| e.time >= since);
        let (before, less) = of(&events);
        assert!((level / before - 1.).abs() < 0.1, "{level} {before}");
        assert!(south > 1.5 * less, "{south} {less}");
    }

    #[test]
    fn without_an_old_record_the_maps_are_as_before() {
        let grid = Grid::new(90);
        let start = year(2004);
        let mut events = random(3, start);
        events.retain(|e| e.time >= year(1990));
        let large = record(&events, LESS, year(1990));
        let (past, lone) = large.lone(start, None);
        let first = crate::sequences::share(&grid, past, &lone);
        let widths = spacing(past, 3, 18., 120.);
        let all = even(smooth(&grid, past, |i| widths[i], |_| 1.));
        let every = record(&events, 3.95, f64::NEG_INFINITY);
        let base = flat(&grid);
        let found = maps(&grid, &base, [&large, &every], HOW, start);
        let same = |a: &[f64], b: &[f64]| {
            let off = a.iter().zip(b).map(|(a, b)| (a / b - 1.).abs());
            off.fold(0., f64::max) < 1e-9
        };
        assert!(same(&found.quiet[0], &first) && same(&found.quiet[1], &all));
        assert_eq!(found.depth, base.depth);
    }
}
