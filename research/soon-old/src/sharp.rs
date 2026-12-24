//! A background map sharpened by small earthquakes.
//!
//! Small earthquakes are recorded far better in some regions than in others,
//! so each lone epicenter is weighted by M4.8+ per recorded earthquake within
//! some 300 km. Small ones then shape the map finely and M4.8+ set its level.
use crate::data::Quake;
use crate::engine::LESS;
use crate::features::{smooth, spacing};
use crate::geo::{arc, R};
use crate::grid::Grid;
use curved_patches::parallel;

/// Log proximity of every event to its likeliest parent, as in `study.rs`,
/// whose copy is private. Most pairs are ruled out before any trigonometry.
pub fn isolation(events: &[Quake]) -> Vec<f64> {
    let ids: Vec<usize> = (0..events.len()).collect();
    let size: Vec<f64> = events.iter().map(|e| 10_f64.powf(-e.mag)).collect();
    parallel::map(&ids, |&j| {
        let e = &events[j];
        let (mut best, mut bar) = (f64::INFINITY, f64::INFINITY);
        for i in (0..j).rev() {
            let p = &events[i];
            let years = ((e.time - p.time) / 365.25).max(1e-7);
            let load = years * size[i];
            if load > bar {
                continue;
            }
            let d = [0, 1, 2].map(|k| e.unit[k] - p.unit[k]);
            let chord2 = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) * R * R;
            if load * load * chord2 > bar * bar {
                continue;
            }
            let r = arc(e.unit, p.unit).max(1.);
            let eta = years.log10() + 1.6 * r.log10() - p.mag;
            if eta < best {
                best = eta;
                bar = 10_f64.powf(best + 1e-9);
            }
        }
        best
    })
}

/// A background map from small earthquakes too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sharp {
    /// Smallest magnitude.
    pub floor: f64,
    pub pool: Pool,
    /// Width in km of the regions compared for how well they record.
    pub broad: f64,
    /// Each epicenter is spread as far as this neighbor, within 18 to 120 km.
    pub kth: usize,
}
impl Sharp {
    pub const fn new(floor: f64) -> Self {
        Self {
            floor,
            pool: Pool::Level,
            broad: 300.,
            kth: 3,
        }
    }
}

/// How small earthquakes enter the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pool {
    /// With the others, each weighted by how well the region records them.
    Level,
    /// With the others, all alike.
    Plain,
    /// Alone. The weight of the map then sets what each counts for.
    Apart,
}

/// What an epicenter counts for: in the shape of the map, and toward how much
/// of the background its region gets, which only M4.8+ earthquakes set.
pub type Worth<'a> = &'a (dyn Fn(&Quake) -> [f64; 2] + Sync);

/// Factor for the epicenters in each cell that gives every region its due.
pub fn dues(grid: &Grid, events: &[Quake], broad: f64, worth: Worth) -> Vec<f64> {
    let of = |e: &Quake| f64::from(u8::from(e.mag >= LESS)) * worth(e)[1];
    let (all, large) = (
        smooth(grid, events, |_| broad, |e| worth(e)[0]),
        smooth(grid, events, |_| broad, of),
    );
    let [a, b]: [f64; 2] = [&all, &large].map(|v| v.iter().sum());
    // A little of the worldwide ratio, where few are recorded.
    let some = 0.1 / grid.len() as f64;
    (large.iter().zip(&all))
        .map(|(l, n)| (l / b + some) / (n / a + some))
        .collect()
}

/// Share of the background in each cell, from earthquakes `lone` marks.
pub fn share(grid: &Grid, past: &[Quake], lone: &[bool], how: Sharp, worth: Worth) -> Vec<f64> {
    let quiet: Vec<Quake> = past
        .iter()
        .zip(lone)
        .filter(|(e, l)| **l && (how.pool != Pool::Apart || e.mag < LESS))
        .map(|(e, _)| e.clone())
        .collect();
    let level = (how.pool == Pool::Level).then(|| dues(grid, &quiet, how.broad, worth));
    let weight = |e: &Quake| {
        let due = level.as_ref().map_or(1., |v| v[grid.index(e.lat, e.lon)]);
        worth(e)[0] * due
    };
    let widths = spacing(&quiet, how.kth, 18., 120.);
    let f = smooth(grid, &quiet, |i| widths[i], weight);
    let total: f64 = f.iter().sum();
    f.iter()
        .map(|v| 0.95 * v / total + 0.05 / grid.len() as f64)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::tests::quake;

    #[test]
    fn well_recorded_places_gain_no_background() {
        // Two places with ten M5s each. One also has ninety small ones.
        let mut events = vec![];
        for i in 0..100 {
            let (a, b) = ((f64::from(i) * 0.7).sin(), (f64::from(i) * 1.3).cos());
            events.push(quake(
                f64::from(i),
                a,
                b,
                if i % 10 == 0 { 5. } else { 4.5 },
            ));
            if i % 10 == 0 {
                events.push(quake(f64::from(i), 40. + a, 90. + b, 5.));
            }
        }
        let grid = Grid::new(180);
        let map = share(
            &grid,
            &events,
            &vec![true; events.len()],
            Sharp::new(4.45),
            &|_| [1.; 2],
        );
        assert!((map.iter().sum::<f64>() - 1.).abs() < 1e-9);
        let near = |lat: f64, lon: f64| {
            let mut sum = 0.;
            grid.near(lat, lon, 800., |c, _| sum += map[c]);
            sum
        };
        let (rich, poor) = (near(0., 0.), near(40., 90.));
        assert!((rich / poor - 1.).abs() < 0.15, "{rich} {poor}");
    }

    #[test]
    fn isolation_matches_the_plain_search() {
        let events: Vec<Quake> = (0..300)
            .map(|i| {
                let x = f64::from(i);
                let m = 4.5 + (x * 2.1).sin().abs() * 2.;
                quake(x * 3., 20. * (x * 0.9).sin(), 30. * (x * 0.37).cos(), m)
            })
            .collect();
        let plain = crate::data::proximity(&events);
        let all = isolation(&events);
        for (a, b) in all.iter().zip(plain).skip(1) {
            assert!((a - b.1).abs() < 1e-9);
        }
        // Later earthquakes change nothing about earlier ones.
        assert_eq!(isolation(&events[..200]), all[..200]);
    }
}
