//! Many more control cells to score with.
//!
//! The scored draw has six control cells for each earthquake. At 1 day a few
//! of them stand for a large part of the world, and forests differ most in just
//! such places, so a small step between designs can come from the draw alone.
//! The printed ranges miss that, because resampling cannot show a heavy cell
//! that was not drawn. Here `m40 early`, before any learning, draws `MANY` new
//! cells for each earthquake, a fifth of them spread along all known seismicity.
//! Every design is read at the same new cells. After audit.rs in
//! research/soon-audit.
use crate::engine::{count, left, offspring, Block, Book, Kernels, Theta};
use crate::trial::{kept, merged, Seen, Setup, Spot, Variant, TESTED, TRAINED};
use curved_patches::{parallel, rng::Rng};

/// New cells for each earthquake.
pub const MANY: usize = 60;
/// Share drawn from the model. The rest is wide.
const NARROW: f64 = 0.8;

/// A cell and an issue that stand for `mass` of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    pub cell: usize,
    pub issue: f64,
    pub mass: f64,
}
impl Drawn {
    pub fn spot(&self) -> Spot {
        Spot {
            cell: self.cell,
            issue: self.issue,
            mass: self.mass,
            event: None,
            live: 0.,
            folded: 0.,
        }
    }
}
/// Draw `n` cells and issues of a block from a model before any learning, and
/// a share of them from `wide`, which must sum to one over all cells. The mass
/// is one over the expected number of times a cell and issue is drawn, so the
/// sum of mass times anything is right on average.
pub fn draw(
    book: &Book,
    block: &Block,
    t: &Theta,
    wide: &dyn Fn(usize) -> f64,
    n: usize,
    seed: u64,
) -> Vec<Drawn> {
    let span = &block.span;
    let k = Kernels::new(book, t, block.parents());
    let ids: Vec<usize> = block.parents().collect();
    let all = 0..block.maps.quiet[0].len();
    let wide: Vec<f64> = all.clone().map(wide).collect();
    let due = running(ids.iter().map(|&i| offspring(book, t, block, i)));
    let quiet = running(all.map(|c| t.quiet(&block.maps, c)));
    let spread = running(wide.iter().copied());
    let length = span.end - span.start;
    let total = t.mu * length + due.last().copied().unwrap_or(0.);
    let issues = (length / span.days).round();
    let mut rng = Rng::new(seed);
    let drawn: Vec<(usize, f64)> = (0..n)
        .map(|_| {
            let broad = rng.unit() >= NARROW;
            if broad || rng.unit() * total < t.mu * length {
                let cell = pick(if broad { &spread } else { &quiet }, rng.unit());
                let time = span.start + rng.unit() * (length - 1e-6);
                return (cell, span.issue(time));
            }
            let i = ids[pick(&due, rng.unit())];
            let e = &book.events[i];
            let slots = book.slots(i);
            let parts = running(slots.clone().map(|s| k.part(s)));
            let cell = book.cell(slots.start + pick(&parts, rng.unit()) as u32);
            let d = t.decay(e.mag);
            let [from, to] = block.ages(book, i);
            let (a, z) = (left(d, from), left(d, to));
            let u = z + rng.unit() * (a - z);
            let age = d[0] * ((-u.ln() / d[1]).exp() - 1.);
            let time = (e.time + age).clamp(e.time + from, e.time + to - 1e-6);
            (cell, span.issue(time))
        })
        .collect();
    let parts: Vec<&[(usize, f64)]> = drawn.chunks(500).collect();
    let mass = |&(cell, issue): &(usize, f64)| {
        let c = count(book, t, &k, block, cell, issue);
        let w = wide[cell] / issues;
        let mass = 1. / (n as f64 * (NARROW * c / total + (1. - NARROW) * w));
        Drawn { cell, issue, mass }
    };
    parallel::map(&parts, |p| p.iter().map(mass).collect::<Vec<_>>()).concat()
}

/// A window's new cells and issues with their masses. `seen` is the physics of
/// `v`, whose fits are used without what they learned.
pub fn cells(set: &Setup, v: &Variant, seen: &[Seen], days: f64, until: i64) -> Vec<Vec<Spot>> {
    let found = kept(&format!("dense cells, {MANY}-{days}-{until}"), || {
        fresh(set, v, seen, days)
    });
    let spot = |&(cell, issue, mass): &(usize, f64, f64)| Drawn { cell, issue, mass }.spot();
    found.iter().map(|w| w.iter().map(spot).collect()).collect()
}
fn fresh(set: &Setup, v: &Variant, seen: &[Seen], days: f64) -> Vec<Vec<(usize, f64, f64)>> {
    let other = merged(set, v);
    let book = other.as_ref().unwrap_or(&set.book);
    let blocks = set.blocks(book, &set.maps_for(v.sharp), days, v.smallest, v.read);
    let ids: Vec<usize> = (TESTED..blocks.len()).collect();
    parallel::map(&ids, |&b| {
        let t = Theta::new(&seen[b - TRAINED].vector());
        let n = MANY * blocks[b].targets.len();
        let wide = |c| set.wide(b, c);
        let found = draw(book, &blocks[b], &t, &wide, n, seed(b));
        found.iter().map(|c| (c.cell, c.issue, c.mass)).collect()
    })
}
/// Draw the scoring cells again and print the largest difference from those that
/// ../soon-mix kept.
pub fn again(set: &Setup, v: &Variant, seen: &[Seen], days: f64, until: i64) {
    let old = cells(set, v, seen, days, until);
    let new = fresh(set, v, seen, days);
    let mut most: f64 = 0.;
    for (a, b) in old.iter().zip(&new) {
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(b) {
            assert!(a.cell == b.0 && a.issue == b.1, "another draw");
            most = most.max((a.mass / b.2 - 1.).abs());
        }
    }
    println!("the same cells, masses to {most:.1e}");
}
/// The seed of a window's scoring cells.
pub fn seed(b: usize) -> u64 {
    9001 + b as u64
}
fn running(v: impl Iterator<Item = f64>) -> Vec<f64> {
    v.scan(0., |s, x| {
        *s += x;
        Some(*s)
    })
    .collect()
}
fn pick(sums: &[f64], u: f64) -> usize {
    sums.partition_point(|&s| s <= u * sums[sums.len() - 1])
        .min(sums.len() - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::tests::{plain, tiny, X};

    /// Shares that differ between cells and leave none out.
    fn wide(c: usize, n: usize) -> f64 {
        (0.5 + c as f64 / n as f64) / (0.5 * n as f64 + 0.5 * (n - 1) as f64)
    }

    #[test]
    fn masses_add_up_to_the_right_totals() {
        let t = Theta::new(&X);
        for (grid, book, block) in [plain(), tiny()] {
            let (n, many) = (grid.len(), 300_000);
            let broad = |c| wide(c, n);
            assert!(((0..n).map(broad).sum::<f64>() - 1.).abs() < 1e-9);
            let found = draw(&book, &block, &t, &broad, many, 1);
            assert_eq!(found.len(), many);
            let k = Kernels::new(&book, &t, block.parents());
            // The expected count, the same but for some cells and issues that
            // another model might raise, and the number of cells and issues.
            let some = |cell: usize, issue: f64| {
                let day = (issue - block.span.start) as usize;
                let north = grid.latlon[cell][0] > 20.;
                f64::from(u8::from(north)) + 3. * f64::from(u8::from(day % 7 == 5))
            };
            let read = |cell: usize, issue: f64| {
                let c = count(&book, &t, &k, &block, cell, issue);
                [c, c * some(cell, issue), 1.]
            };
            let mut exact = [0.; 3];
            for day in 0..30 {
                for cell in 0..n {
                    let v = read(cell, block.span.start + f64::from(day));
                    (0..3).for_each(|k| exact[k] += v[k]);
                }
            }
            let (mut sum, mut square) = ([0.; 3], [0.; 3]);
            for d in &found {
                let v = read(d.cell, d.issue).map(|v| v * d.mass);
                (0..3).for_each(|k| sum[k] += v[k]);
                (0..3).for_each(|k| square[k] += v[k] * v[k]);
            }
            for k in 0..3 {
                let error = (square[k] - sum[k] * sum[k] / many as f64).sqrt();
                assert!(error < 0.01 * exact[k], "{k}: {error} of {}", exact[k]);
                let off = (sum[k] - exact[k]) / error;
                assert!(off.abs() < 4., "{k}: {} {} {off}", sum[k], exact[k]);
            }
            // No cell stands for more than its even part of either share.
            let total = t.mu * 30.
                + (block.parents())
                    .map(|i| offspring(&book, &t, &block, i))
                    .sum::<f64>();
            for d in &found {
                let c = d.mass * count(&book, &t, &k, &block, d.cell, d.issue);
                assert!(c <= total / (NARROW * many as f64) * (1. + 1e-9));
            }
        }
    }

    #[test]
    fn a_seed_gives_one_draw() {
        let t = Theta::new(&X);
        let (grid, book, block) = tiny();
        let broad = |c| wide(c, grid.len());
        let of = |n, seed| draw(&book, &block, &t, &broad, n, seed);
        assert_eq!(of(2000, 5), of(2000, 5));
        let other = of(2000, 6);
        let same = of(2000, 5)
            .iter()
            .zip(&other)
            .filter(|(a, b)| a.cell == b.cell)
            .count();
        assert!(same < 200, "{same}");
        // A shorter draw is the start of a longer one, with more mass each.
        for (a, b) in of(500, 5).iter().zip(&of(2000, 5)) {
            assert_eq!((a.cell, a.issue), (b.cell, b.issue));
            assert!((a.mass / (4. * b.mass) - 1.).abs() < 1e-12);
        }
    }
}
