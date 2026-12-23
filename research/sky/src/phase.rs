//! Do earthquakes favour a phase of the tide at the moment they strike?
//!
//! This describes the past and forecasts nothing. The usual test of Schuster
//! takes every earthquake as independent, and aftershocks are not, so the real
//! sky is ranked among many that run at the wrong speed.
use crate::data::{root, timestamp, year, Result};
use crate::ephem::{arguments, half_turn, Instant};
use crate::signals::false_start;
use crate::tide::{self, Site, STEP};
use crate::trial::{write, Stage, World, EARLY, TESTED};
use curved_patches::{parallel, rng::Rng};
use serde_json::{json, Value};

const SKIES: usize = 1000;
const SEED: u64 = 41;

/// When and where an earthquake struck, and its size. Never its depth.
struct Quake {
    time: f64,
    lat: f64,
    lon: f64,
    mag: f64,
}

/// The catalog that events index, up to `end`. Later rows are not read.
fn catalog(end: f64) -> Result<Vec<Quake>> {
    let mut reader = csv::Reader::from_path(root().join("data/history.csv"))?;
    let names = reader.headers()?.clone();
    let column = |n: &str| names.iter().position(|v| v == n).ok_or("a missing column");
    let [time, lat, lon, mag] = [
        column("time")?,
        column("latitude")?,
        column("longitude")?,
        column("mag")?,
    ];
    let mut out: Vec<Quake> = vec![];
    for row in reader.records() {
        let row = row?;
        let time = timestamp(&row[time]).ok_or("a bad time")?;
        if time >= end {
            break;
        }
        out.push(Quake {
            time,
            lat: row[lat].parse()?,
            lon: row[lon].parse()?,
            mag: row[mag].parse()?,
        });
    }
    Ok(out)
}

/// The tide of the whole Earth, every half hour for many years.
struct Tide {
    start: f64,
    tensors: Vec<[f64; 6]>,
}

impl Tide {
    fn new(start: f64, end: f64) -> Self {
        let steps: Vec<usize> = (0..=((end - start) / STEP).ceil() as usize).collect();
        let parts: Vec<&[usize]> = steps.chunks(4096).collect();
        let found = parallel::map(&parts, |ids| {
            let one = |k: &usize| tide::tensor(&Instant::at(start + *k as f64 * STEP));
            ids.iter().map(one).collect::<Vec<_>>()
        });
        Self {
            start,
            tensors: found.concat(),
        }
    }

    /// Phase of the areal strain at a place in degrees: 0 at a local maximum,
    /// 180 or -180 at a minimum, and even in time between one and the next. A
    /// parabola through three samples puts each extreme between them.
    fn phase(&self, up: &[f64; 6], t: f64) -> f64 {
        let x = (t - self.start) / STEP;
        // Strain grows with the potential, and `AREAL` is positive.
        let at = |j: usize| tide::form(&self.tensors[j], up);
        let extreme = |j: usize| -> Option<(f64, bool)> {
            let [a, b, c] = [at(j - 1), at(j), at(j + 1)];
            let high = b > a && b >= c;
            let low = b < a && b <= c;
            (high || low).then(|| (j as f64 + 0.5 * (a - c) / (a - 2. * b + c), high))
        };
        let here = x as usize;
        let before = (1..=here + 1)
            .rev()
            .find_map(|j| extreme(j).filter(|e| e.0 <= x));
        let after = (here..self.tensors.len() - 1).find_map(|j| extreme(j).filter(|e| e.0 > x));
        let ((a, high), (b, other)) = before.zip(after).expect("a tide on both sides");
        assert!(high != other, "a high tide follows a low one");
        let part = 180. * (x - a) / (b - a);
        if high {
            part
        } else {
            part - 180.
        }
    }
}

/// The rhythms, each in degrees. The true angle between the Moon and the Sun grows
/// unevenly, so earthquakes spread evenly in time already have a mean of about
/// 0.009 toward 180 degrees in `fortnight`. False skies share that and ranks are
/// fair, but Schuster's own p is not. `mean fortnight` is even in time. It was
/// added after the first run showed this.
const RHYTHMS: usize = 4;
const NAMES: [(&str, &str); RHYTHMS] = [
    (
        "tide",
        "areal strain of the body tide at the epicentre, 0 at its local maximum",
    ),
    (
        "fortnight",
        "twice the Moon's angle ahead of the Sun, 0 at new and full moon",
    ),
    (
        "mean fortnight",
        "the same for the mean Moon and the mean Sun, which move evenly",
    ),
    ("perigee", "the Moon's mean anomaly, 0 at perigee"),
];

/// Length of the mean of unit vectors, and its direction in degrees.
#[derive(Clone, Copy, Debug)]
struct Resultant {
    n: usize,
    length: f64,
    direction: f64,
}
impl Resultant {
    fn new(phases: impl Iterator<Item = f64>) -> Self {
        let (mut n, mut c, mut s) = (0, 0., 0.);
        for p in phases {
            let (sin, cos) = p.to_radians().sin_cos();
            n += 1;
            c += cos;
            s += sin;
        }
        Self {
            n,
            length: f64::hypot(c, s) / n as f64,
            direction: s.atan2(c).to_degrees(),
        }
    }
    /// Schuster's statistic, the squared length of the sum over the count.
    fn schuster(&self) -> f64 {
        self.n as f64 * self.length * self.length
    }
}

/// Speeds spread evenly over 0.70-0.95 and 1.05-1.30.
fn speeds() -> Vec<f64> {
    let mut rng = Rng::new(SEED);
    let one = |u: f64| if u < 0.25 { 0.7 + u } else { 0.8 + u };
    (0..SKIES).map(|_| one(0.5 * rng.unit())).collect()
}

pub fn run() -> Result<()> {
    let world = World::open(Stage::Dev, 1.)?;
    let quakes = catalog(year(2014))?;
    let mut found: Vec<(&Quake, f64, [f64; 6])> = vec![];
    for w in &world.windows[EARLY..] {
        for s in &w.spots {
            let Some(i) = s.event else { continue };
            let q = quakes.get(i).ok_or("an event beyond the catalog")?;
            // The row and the catalog must speak of one earthquake.
            if world.grid.index(q.lat, q.lon) != s.cell || q.time.floor() != s.issue {
                return Err(format!("event {i} is out of step with the catalog").into());
            }
            let up = Site::new(q.lat, q.lon).up;
            found.push((q, s.issue, tide::weights(up, up)));
        }
    }
    let speeds = speeds();
    // As for the daily placebos, a day begins at the wrong time and then runs at
    // its true rate, so that a burst within a day keeps its spacing.
    let when = |k: f64, issue: f64, t: f64| false_start(issue, k) + (t - issue);
    let ends = [TESTED, 2014].map(year);
    let tide = Tide::new(
        when(0.7, ends[0], ends[0]).min(ends[0]) - 4.,
        when(1.3, ends[1], ends[1]).max(ends[1]) + 4.,
    );
    let sizes: [(&str, f64); 2] = [("all", 0.), ("M6 and above", 6.)];
    let all: Vec<f64> = [1.].into_iter().chain(speeds.iter().copied()).collect();
    let skies = parallel::map(&all, |&k| -> [[Resultant; RHYTHMS]; 2] {
        let phases: Vec<[f64; RHYTHMS]> = found
            .iter()
            .map(|(q, issue, up)| {
                let t = when(k, *issue, q.time);
                [
                    tide.phase(up, t),
                    2. * Instant::at(t).elongation(),
                    2. * arguments(t).elongation,
                    arguments(t).anomaly,
                ]
            })
            .collect();
        sizes.map(|(_, least)| {
            [0, 1, 2, 3].map(|j| {
                let some = found.iter().zip(&phases).filter(|v| v.0 .0.mag >= least);
                Resultant::new(some.map(|v| v.1[j]))
            })
        })
    });
    println!(
        "{} earthquakes of 2000-2013, ranked among {SKIES} skies at the wrong speed",
        found.len()
    );
    println!("set            rhythm              n  length  direction  Schuster  p if independent  skies as strong  p     median and 95% of false lengths");
    let mut rows: Vec<Value> = vec![];
    for (i, (name, least)) in sizes.iter().enumerate() {
        for (j, (rhythm, about)) in NAMES.iter().enumerate() {
            let real = skies[0][i][j];
            let mut false_ones: Vec<f64> = skies[1..].iter().map(|s| s[i][j].length).collect();
            false_ones.sort_by(f64::total_cmp);
            let above = false_ones.iter().filter(|v| **v >= real.length).count();
            let p = (1 + above) as f64 / (1 + SKIES) as f64;
            let alone = (-real.schuster()).exp();
            let [mid, high] = [SKIES / 2, SKIES * 95 / 100].map(|k| false_ones[k]);
            println!(
                "{name:14} {rhythm:14} {:6} {:7.4} {:+10.1} {:9.3} {alone:17.5} {above:16} {p:6.3}   {mid:.4} {high:.4}",
                real.n,
                real.length,
                half_turn(real.direction),
                real.schuster(),
            );
            rows.push(json!({
                "set": name, "least_magnitude": least, "rhythm": rhythm, "about": about,
                "n": real.n, "resultant": real.length, "direction": half_turn(real.direction),
                "schuster": real.schuster(), "p_if_independent": alone,
                "skies_as_strong": above, "p_among_skies": p,
                "false_median": mid, "false_95": high,
            }));
        }
    }
    let (low, high) = speeds
        .iter()
        .fold((9_f64, 0_f64), |a, v| (a.0.min(*v), a.1.max(*v)));
    write(
        "phase.json",
        &json!({
            "years": "2000-2013", "events": found.len(), "skies": SKIES, "seed": SEED,
            "slowest": low, "fastest": high, "rows": rows,
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pure_wave_has_the_phase_it_should() {
        // The potential under one axis is a cosine with the Moon's period.
        let period = 0.517_525;
        let turn = |k: usize| std::f64::consts::TAU * k as f64 * STEP / period;
        let tide = Tide {
            start: 100.,
            tensors: (0..500)
                .map(|k| [turn(k).cos(), 0., 0., 0., 0., 0.])
                .collect(),
        };
        let up = tide::weights([1., 0., 0.], [1., 0., 0.]);
        for k in 0..400 {
            let t = 101. + 0.0137 * f64::from(k);
            let want = half_turn(360. * (t - 100.) / period);
            let off = half_turn(tide.phase(&up, t) - want);
            assert!(off.abs() < 0.2, "{t} {want} {off}");
        }
    }

    #[test]
    fn real_tides_agree_with_a_search_minute_by_minute() {
        let start = year(2004);
        let tide = Tide::new(start, start + 60.);
        let minute = 1. / 1440.;
        let mut rng = Rng::new(9);
        for _ in 0..60 {
            let (lat, lon) = (150. * rng.unit() - 75., 360. * rng.unit() - 180.);
            let t = start + 3. + 54. * rng.unit();
            let site = Site::new(lat, lon);
            let strain = |k: i64| {
                let i = Instant::at(t + k as f64 * minute);
                tide::strain(&site, &tide::pulls(&i)).areal()
            };
            // Walk away from the moment on both sides until the curve turns.
            let turn = |way: i64| {
                let mut k = way;
                let up = strain(way) > strain(0);
                while (strain(k + way) > strain(k)) == up {
                    k += way;
                }
                (k, up)
            };
            let ((a, high), (b, _)) = (turn(-1), turn(1));
            let part = 180. * -a as f64 / (b - a) as f64;
            let want = if high { part } else { part - 180. };
            let up = tide::weights(site.up, site.up);
            let off = half_turn(tide.phase(&up, t) - want);
            assert!(
                off.abs() < 1.5,
                "{lat:.1} {lon:.1}: {want:.2} off by {off:.2}"
            );
        }
    }

    #[test]
    fn resultants_find_a_preferred_phase() {
        let mut rng = Rng::new(3);
        let even: Vec<f64> = (0..20_000).map(|_| 360. * rng.unit()).collect();
        let r = Resultant::new(even.iter().copied());
        assert!(r.schuster() < 6., "{r:?}");
        // Ten percent more at 90 degrees doubles as a length of 0.05.
        let some = even
            .iter()
            .filter(|p| rng.unit() < (1. + 0.1 * p.to_radians().sin()) / 1.1);
        let r = Resultant::new(some.copied());
        assert!((r.length - 0.05).abs() < 0.02 && half_turn(r.direction - 90.).abs() < 20.);
        let v = speeds();
        assert_eq!(v.len(), SKIES);
        let inside = |k: &f64| (0.7..=0.95).contains(k) || (1.05..=1.3).contains(k);
        assert!(v.iter().all(inside));
        assert!((v.iter().filter(|k| **k < 1.).count() as f64 / SKIES as f64 - 0.5).abs() < 0.06);
    }

    #[test]
    fn even_times_prefer_a_phase_of_the_true_moon_only() {
        let times = || (0..5114 * 4).map(|k| year(2000) + 0.25 * f64::from(k));
        let of = |f: &dyn Fn(f64) -> f64| Resultant::new(times().map(f));
        let real = of(&|t| 2. * Instant::at(t).elongation());
        assert!((real.length - 0.009).abs() < 0.001);
        assert!(half_turn(real.direction - 180.).abs() < 10.);
        assert!(of(&|t| 2. * arguments(t).elongation).length < 0.002);
        assert!(of(&|t| arguments(t).anomaly).length < 0.002);
    }

    #[test]
    fn the_catalog_stops_where_it_is_told() {
        let q = catalog(year(1991)).unwrap();
        assert!(q.len() > 1000 && q.iter().all(|q| q.time < year(1991)));
        assert!((q[0].time - 7305.326).abs() < 0.001 && q[0].mag == 5.4);
    }
}
