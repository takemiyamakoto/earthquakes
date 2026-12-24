//! Earthquakes of 1973-1989 behind the background maps, and nowhere else.
//!
//! Their record holds M4.8+ only. They never trigger, are never explained and
//! enter no fit of productivity or decay. A map for a window reads epicenters
//! before its start, and each one is called lone from earlier ones only.
use crate::data::{threshold, Quake};
use crate::grid::Grid;
use crate::sharp::{share, Sharp};

/// M4.8 and above, 1973-1989, from scripts/small.py.
pub const FILE: &str = ".cache/soon/old.csv";
/// First year of the record in data/, and years of the old record before it.
pub const LATER: i64 = 1990;
pub const YEARS: i64 = 17;

/// Which M4.8+ earthquakes set how much of a map each region gets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Level {
    /// Those of both records alike.
    Both,
    /// Those since 1990.
    Later,
    /// Both, but each counts for less with age: by a factor e in so many years.
    Fading(f64),
}

/// What the old record may change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Past {
    /// Leave the old record out of everything, to see what the level does alone.
    pub without: bool,
    /// Old epicenters join the fourth map.
    pub sharp: bool,
    /// What sets how much of the lengthened maps each region gets.
    pub level: Level,
    /// Judge which old ones are lone by the threshold of the M4.8+ record.
    /// Otherwise by one threshold for all, as if small ones were on record.
    pub apart: bool,
    /// They join the lone, all and broad maps, levelled alike, the mean depth,
    /// and the share of clustered earthquakes.
    pub quiet: bool,
    pub depth: bool,
    pub cluster: bool,
    /// Years over which what an epicenter adds to a map's shape falls by e.
    pub fade: f64,
}
impl Past {
    pub const NONE: Self = Self {
        without: false,
        sharp: false,
        level: Level::Both,
        apart: true,
        quiet: false,
        depth: false,
        cluster: false,
        fade: f64::INFINITY,
    };
    /// The fourth map alone.
    pub const SHARP: Self = Self {
        sharp: true,
        ..Self::NONE
    };
    /// What an earthquake counts for in the shape and the level of the maps of
    /// a window that starts at `start`, when the later record starts at `split`.
    pub fn worth(&self, start: f64, split: f64) -> impl Fn(&Quake) -> [f64; 2] + Sync + '_ {
        move |e| {
            let years = (start - e.time) / 365.25;
            let level = match self.level {
                Level::Both => 1.,
                Level::Later => f64::from(u8::from(e.time >= split)),
                Level::Fading(t) => (-years / t).exp(),
            };
            [(-years / self.fade).exp(), level]
        }
    }
    /// Names the cached fits.
    pub fn tag(&self) -> String {
        // Only forests read the share of clustered ones, so fits are the same.
        let flags: String = [self.sharp, self.apart, self.quiet, self.depth, false]
            .map(|b| if b { '1' } else { '0' })
            .iter()
            .collect();
        let word = if self.without { "later" } else { "old" };
        format!("{word} {flags} {:?} {}", self.level, self.fade)
    }
}

/// Earthquakes in time order with log proximity to the likeliest parent.
pub struct Record {
    pub all: Vec<Quake>,
    pub near: Vec<f64>,
    /// When the later record starts.
    pub split: f64,
}
impl Record {
    /// Earthquakes before a time, and which of them are lone. `cut` replaces
    /// the threshold for those of the old record.
    pub fn lone(&self, start: f64, cut: Option<f64>) -> (&[Quake], Vec<bool>) {
        let n = self.all.partition_point(|e| e.time < start);
        let split = self.split;
        let first = match cut {
            Some(_) => self.all[..n].partition_point(|e| e.time < split),
            None => 0,
        };
        let later = threshold(&self.near[first.max(1)..n]);
        let lone = |(e, v): (&Quake, &f64)| *v > cut.filter(|_| e.time < split).unwrap_or(later);
        let past = &self.all[..n];
        (past, past.iter().zip(&self.near).map(lone).collect())
    }
    /// The threshold for everything before a time.
    pub fn cut(&self, start: f64) -> f64 {
        let n = self.all.partition_point(|e| e.time < start);
        threshold(&self.near[1..n])
    }
}

/// The fourth map for a window that starts at `start`.
pub fn fourth(
    grid: &Grid,
    record: &Record,
    start: f64,
    cut: Option<f64>,
    how: Sharp,
    old: Past,
) -> Vec<f64> {
    let (past, lone) = record.lone(start, cut);
    share(grid, past, &lone, how, &old.worth(start, record.split))
}

#[cfg(test)]
mod tests {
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

    fn record(mut events: Vec<Quake>) -> Record {
        events.sort_by(|a, b| a.time.total_cmp(&b.time));
        let mut near = isolation(&events);
        near[0] = f64::MAX;
        let split = year(LATER);
        Record {
            all: events,
            near,
            split,
        }
    }
    /// Two active places, each with M5s from 1973 and small ones from 1990,
    /// and sequences so that the proximities have two modes.
    fn random(seed: u64, end: f64) -> Vec<Quake> {
        let mut rng = Rng::new(seed);
        let (from, split) = (year(1973), year(LATER));
        let mut out = vec![];
        while out.len() < 900 {
            let time = from + rng.unit() * (end - from);
            let mag = if time < split || rng.unit() < 0.3 {
                4.8 + rng.unit()
            } else {
                4. + 0.7 * rng.unit()
            };
            let (lat, lon) = (30. * rng.unit(), 60. * (rng.unit() * 2.).floor());
            let near = lon + 8. * rng.unit();
            out.push(quake(time, lat, near, mag));
            if rng.unit() < 0.3 {
                out.push(quake(time + 0.2 * rng.unit(), lat + 0.05, near, mag - 0.05));
            }
        }
        out
    }

    #[test]
    fn a_map_reads_nothing_from_its_window_or_later() {
        let grid = Grid::new(90);
        let start = year(2000);
        let events = random(1, year(2006));
        let mut other: Vec<Quake> = events.iter().filter(|e| e.time < start).cloned().collect();
        let kept = other.len();
        assert!(kept < events.len() - 50);
        let (a, b) = (record(events), record(other.clone()));
        // A great earthquake right at the start, and others after it.
        other.push(quake(start, 15., 4., 9.));
        other.extend((0..99).map(|i| quake(start + f64::from(i), 15., 64., 5.)));
        let c = record(other);
        for (level, fade) in [
            (Level::Both, f64::INFINITY),
            (Level::Later, f64::INFINITY),
            (Level::Fading(20.), 20.),
        ] {
            let old = Past {
                level,
                fade,
                ..Past::SHARP
            };
            for apart in [true, false] {
                let map = |r: &Record| {
                    let cut = apart.then(|| r.cut(start));
                    fourth(&grid, r, start, cut, HOW, old)
                };
                assert_eq!(map(&a), map(&b));
                assert_eq!(map(&a), map(&c));
            }
        }
        let (past, lone) = a.lone(start, None);
        assert_eq!((past.len(), lone.len()), (kept, kept));
        assert!(past.iter().all(|e| e.time < start));
    }

    #[test]
    fn lone_follows_time_order_across_1990() {
        let split = year(LATER);
        let mut events = random(2, year(2000));
        // A large earthquake in the last days of 1989, a small one just after
        // New Year beside it, and one of the same size there long before.
        events.push(quake(split - 2., 60., 0., 7.5));
        events.push(quake(split + 3., 60.1, 0., 4.2));
        events.push(quake(split - 3000., 60.1, 0., 4.8));
        let all = record(events.clone());
        let (past, lone) = all.lone(year(2000), Some(all.cut(year(2000))));
        assert!(past.windows(2).all(|w| w[0].time <= w[1].time));
        let at = |lat: f64, mag: f64| {
            let i = past.iter().position(|e| e.lat == lat && e.mag == mag);
            lone[i.unwrap()]
        };
        assert!(at(60., 7.5) && at(60.1, 4.8), "nothing came before these");
        assert!(!at(60.1, 4.2), "an aftershock of 1989 is not background");
        // Without the old record the same earthquake looks lone.
        events.retain(|e| e.time >= split);
        let new = record(events);
        let i = new.all.iter().position(|e| e.mag == 4.2 && e.lat == 60.1);
        assert!(new.lone(year(2000), None).1[i.unwrap()]);
    }

    #[test]
    fn without_old_epicenters_the_map_is_as_before() {
        let grid = Grid::new(90);
        let start = year(2004);
        let mut events = random(3, start);
        events.retain(|e| e.time >= year(LATER));
        let r = record(events);
        let (past, lone) = r.lone(start, None);
        let before = share(&grid, past, &lone, HOW, &|_| [1.; 2]);
        let later = Past {
            level: Level::Later,
            ..Past::SHARP
        };
        for (cut, old) in [(None, Past::NONE), (Some(0.), Past::SHARP), (None, later)] {
            assert_eq!(before, fourth(&grid, &r, start, cut, HOW, old));
        }
    }

    #[test]
    fn regions_share_by_the_large_earthquakes_that_count() {
        // Two places. Both had ten M5s since 1990, one of them ten more
        // before, and the other ninety small earthquakes since.
        let split = year(LATER);
        let start = split + 3652.5;
        let mut events = vec![];
        for i in 0..100 {
            let x = f64::from(i);
            let (a, b) = ((x * 0.7).sin(), (x * 1.3).cos());
            if i % 10 == 0 {
                events.push(quake(split + 30. * x, a, b, 5.));
                events.push(quake(split + 30. * x, 40. + a, 90. + b, 5.));
                events.push(quake(split - 1. - 30. * x, a, b, 5.));
            } else {
                events.push(quake(split + 30. * x, 40. + a, 90. + b, 4.2));
            }
        }
        events.sort_by(|a, b| a.time.total_cmp(&b.time));
        let near = vec![0.; events.len()];
        let r = Record {
            all: events,
            near,
            split,
        };
        let grid = Grid::new(180);
        let ratio = |old: Past| {
            let lone = vec![true; r.all.len()];
            let map = share(
                &grid,
                &r.all,
                &lone,
                Sharp::new(3.95),
                &old.worth(start, split),
            );
            assert!((map.iter().sum::<f64>() - 1.).abs() < 1e-9);
            let near = |lat: f64, lon: f64| {
                let mut sum = 0.;
                grid.near(lat, lon, 800., |c, _| sum += map[c]);
                sum
            };
            near(0., 0.) / near(40., 90.)
        };
        let of = |level: Level, fade: f64| {
            ratio(Past {
                level,
                fade,
                ..Past::SHARP
            })
        };
        let none = f64::INFINITY;
        let (both, one) = (of(Level::Both, none), of(Level::Later, none));
        let faded = of(Level::Fading(2.), none);
        assert!((both / 2. - 1.).abs() < 0.15, "{both}");
        assert!((one - 1.).abs() < 0.15, "{one}");
        assert!(faded > 0.95 && faded < 1.2, "{faded}");
    }
}
