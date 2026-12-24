//! Do missing generations bend the fits? Simulate catalogs in which every
//! earthquake follows one set of parameters, then fit windows of a day, a week
//! and a month to them, with and without the cascade. Nothing here is a
//! forecast.
use crate::cascade::Sizes;
use crate::data::{Quake, Result};
use crate::engine::{deep, fit, Block, Book, Theta, Trait, Vector};
use crate::geo::{ecef, offset, unit};
use crate::reference::{cutoff, Span, M0};
use crate::trial::{Setup, ALL};
use curved_patches::rng::Rng;

/// Windows of 2002-2011, which teach the last window that chooses a design.
const TAUGHT: std::ops::Range<usize> = 5..10;

fn poisson(rng: &mut Rng, mean: f64) -> usize {
    let (mut n, mut sum) = (0, -(1. - rng.unit()).ln());
    while sum < mean {
        n += 1;
        sum -= (1. - rng.unit()).ln();
    }
    n
}

/// Real earthquakes before the first window, then simulated ones.
fn simulate(set: &Setup, x: &Vector, seed: u64) -> Vec<Quake> {
    let (from, to) = (set.starts[TAUGHT.start], set.ends[TAUGHT.end - 1]);
    let (t, maps) = (Theta::new(x), &set.maps[TAUGHT.start]);
    let grid = &set.w.grid;
    let mut rng = Rng::new(seed);
    // Sizes come from the record up to the end of the simulated years.
    let record = &set.book.events[..set.book.before(to)];
    let sizes: Vec<f64> = record.iter().map(|e| e.mag).filter(|m| *m >= ALL).collect();
    let ratio = sizes.len() as f64 / sizes.iter().filter(|m| **m >= M0).count() as f64;
    let quake = |rng: &mut Rng, time: f64, [lat, lon]: [f64; 2]| Quake {
        id: String::new(),
        time,
        lat,
        lon,
        depth: 20.,
        mag: sizes[rng.below(sizes.len())],
        unit: unit(lat, lon),
        at: ecef(lat, lon, 20.),
    };
    let mut out: Vec<Quake> = set.book.events[..set.book.before(from)].to_vec();
    let mut sums = vec![0.];
    for v in &maps.quiet[0] {
        sums.push(sums[sums.len() - 1] + v);
    }
    let half = 0.5 * grid.km();
    for _ in 0..poisson(&mut rng, t.mu * ratio * (to - from)) {
        let u = rng.unit() * sums[sums.len() - 1];
        let cell = (sums.partition_point(|s| *s <= u) - 1).min(grid.len() - 1);
        let [lat, lon] = grid.latlon[cell];
        let mut side = || half * (2. * rng.unit() - 1.);
        let place = offset(lat, lon, side(), side());
        let time = from + rng.unit() * (to - from);
        out.push(quake(&mut rng, time, place));
    }
    let mut next = 0;
    while next < out.len() {
        let e = out[next].clone();
        next += 1;
        if e.mag < ALL {
            continue;
        }
        let lift = [deep(maps.depth[grid.index(e.lat, e.lon)]), 0.];
        let ([c, p], size, inside) = (t.decay(e.mag), t.size(e.mag), t.inside(e.mag)[0]);
        for _ in 0..poisson(&mut rng, t.own(e.mag, lift) * inside * ratio) {
            let time = e.time + c * ((-(1. - rng.unit()).ln() / p).exp() - 1.);
            if !(from..to).contains(&time) {
                continue;
            }
            let r2 = size * ((1. - rng.unit() * inside).powf(-1. / x[7].exp()) - 1.);
            let (r, turn) = (
                r2.sqrt().min(cutoff(e.mag)),
                std::f64::consts::TAU * rng.unit(),
            );
            let place = offset(e.lat, e.lon, r * turn.cos(), r * turn.sin());
            out.push(quake(&mut rng, time, place));
        }
    }
    out.sort_by(|a, b| a.time.total_cmp(&b.time));
    out
}

pub fn run(set: &Setup, x: &Vector, free: &[usize]) -> Result<()> {
    let show = |name: &str, x: &Vector| println!("  {name:22} {:.2?}", &x[..11]);
    show("true", x);
    for seed in 1..=2 {
        let events = simulate(set, x, seed);
        let start = set.starts[TAUGHT.start];
        let new: Vec<&Quake> = events.iter().filter(|e| e.time >= start).collect();
        let large = new.iter().filter(|e| e.mag >= M0).count();
        let old = set.book.events[..set.book.before(set.ends[TAUGHT.end - 1])]
            .iter()
            .filter(|e| e.time >= start && e.mag >= M0)
            .count();
        println!("catalog {seed}: {large} M5+ simulated, {old} recorded");
        let book = Book::new(&set.w.grid, events);
        for days in [1., 7., 30.] {
            let blocks: Vec<Block> = TAUGHT
                .map(|b| {
                    let span = Span::new(set.starts[b], set.ends[b], days);
                    let maps = set.maps[TAUGHT.start].clone();
                    Block::new(&book, maps, span, ALL, Trait::Place)
                })
                .collect();
            let blocks: Vec<&Block> = blocks.iter().collect();
            let sizes = Sizes::new(&book, set.ends[TAUGHT.end - 1], ALL, true);
            for (name, sizes) in [("direct", None), ("whole", Some(&sizes))] {
                let mut from = set.early;
                (from[12], from[13]) = (-40., -40.);
                let y = fit(&book, &blocks, from, free, sizes);
                show(&format!("{name}, {days} days"), &y);
            }
        }
    }
    Ok(())
}
