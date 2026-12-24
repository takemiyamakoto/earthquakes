//! Many more control cells to score with.
//!
//! The scored draw has six control cells for each earthquake. At 1 day a few
//! of them stand for a large part of the world, and forests differ most in just
//! such places, so a small step between designs can come from the draw alone.
//! The printed ranges miss that, because resampling cannot show a heavy cell
//! that was not drawn. Here `DRAWN`, before any learning, draws `MANY` new cells
//! for each earthquake, a fifth of them spread along all known seismicity.
//! Every design is read at the same new cells.
use crate::data::Result;
use crate::engine::{count, left, offspring, Kernels, Theta};
use crate::learn::STEADY;
use crate::trial::{
    first_year, kept, merged, places, Seen, Setup, Sight, Spot, Variant, TESTED, TRAINED,
};
use curved_patches::{parallel, rng::Rng};

/// New cells for each earthquake.
pub const MANY: usize = 60;
/// The variant whose physics draws them.
pub const DRAWN: &str = "m40 old quiet";
/// Names whatever is read there. The first draw came from `m40 early`.
pub const DRAW: &str = "60 from old";
/// Names what a model or its forests say there, kept in full. Forests cut on the
/// values they learned from, so a feature rounded to 32 bits can fall on the
/// other side of a cut. The first files, under `DRAW` alone, were rounded so.
pub const READ: &str = "60 from old, exact";
/// Share drawn from the model. The rest is wide.
const NARROW: f64 = 0.8;

/// New cells and issues with their masses for each window from 2000. `seen` is
/// the physics of `DRAWN`, whose fits are used without what they learned.
pub fn cells(set: &Setup, v: &Variant, seen: &[Seen], days: f64) -> Vec<Vec<Spot>> {
    assert_eq!(v.name, DRAWN);
    let other = merged(set, v);
    let book = other.as_ref().unwrap_or(&set.book);
    let all = std::cell::OnceCell::new();
    let blocks = || set.blocks(book, &set.maps_for(v), days, v.smallest, v.read);
    let ids: Vec<usize> = (TESTED..set.starts.len()).collect();
    let found = ids.iter().map(|&b| {
        kept(&format!("{DRAW}, cells-{days}-{}", first_year(b)), || {
            let blocks = all.get_or_init(blocks);
            let (block, span) = (&blocks[b], &blocks[b].span);
            let t = Theta::new(&seen[b - TRAINED].vector());
            let k = Kernels::new(book, &t, block.parents());
            let n = MANY * block.targets.len();
            let ids: Vec<usize> = block.parents().collect();
            let all = 0..set.w.grid.len();
            let due = running(ids.iter().map(|&i| offspring(book, &t, block, i)));
            let quiet = running(all.clone().map(|c| t.quiet(&block.maps, c)));
            let wide = running(all.map(|c| set.wide(b, c)));
            let length = span.end - span.start;
            let total = t.mu * length + due[due.len() - 1];
            let issues = (length / days).round();
            let mut rng = Rng::new(9001 + b as u64);
            let drawn: Vec<(usize, f64)> = (0..n)
                .map(|_| {
                    let broad = rng.unit() >= NARROW;
                    if broad || rng.unit() * total < t.mu * length {
                        let cell = pick(if broad { &wide } else { &quiet }, rng.unit());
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
                let c = count(book, &t, &k, block, cell, issue);
                let w = set.wide(b, cell) / issues;
                let m = 1. / (n as f64 * (NARROW * c / total + (1. - NARROW) * w));
                (cell, issue, m)
            };
            parallel::map(&parts, |p| p.iter().map(mass).collect::<Vec<_>>()).concat()
        })
    });
    let spot = |&(cell, issue, mass): &(usize, f64, f64)| Spot {
        cell,
        issue,
        mass,
        event: None,
        live: 0.,
        folded: 0.,
    };
    let one = |w: Vec<(usize, f64, f64)>| w.iter().map(spot).collect();
    found.map(one).collect()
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

/// The physics of a variant at a window's new cells.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Far {
    pub count: Vec<f64>,
    pub features: Vec<Vec<f64>>,
}
impl Far {
    pub fn row(&self, i: usize) -> Vec<f64> {
        self.features[i].clone()
    }
}
/// Read a variant at the new cells of every scored window, with the fits and
/// the pace it was scored with.
pub fn read(
    set: &Setup,
    v: &Variant,
    seen: &[Seen],
    (spots, cells): (&[Vec<Spot>], &[Vec<Spot>]),
    days: f64,
) -> Vec<Far> {
    let name = |b: usize| format!("{READ}-{}-{days}-{}", v.name, first_year(b));
    let all = std::cell::OnceCell::new();
    (TESTED..spots.len())
        .map(|b| {
            kept(&name(b), || {
                let (book, blocks) = all.get_or_init(|| {
                    let other = merged(set, v);
                    let book = other.as_ref().unwrap_or(&set.book);
                    let maps = set.maps_for(v);
                    let blocks = set.blocks(book, &maps, days, v.smallest, v.read);
                    (other, blocks)
                });
                let book = book.as_ref().unwrap_or(&set.book);
                let s = &seen[b - TRAINED];
                let sight = Sight::new(set, book, &blocks[..=b], v, &s.vector());
                let pace = v.learn.then(|| s.pace.unwrap_or(STEADY));
                // The scored cells again, to be sure that this is the same model.
                // `m40 early` was scored before a record kept small offspring
                // apart (`Links::owed`), which moves a few cells minutes after
                // a mainshock.
                let some = &spots[b][..1000.min(spots[b].len())];
                let again = sight.read(b, &places(some), pace.as_ref());
                let off = again
                    .iter()
                    .zip(&s.count)
                    .map(|(a, c)| (a.0 / c).ln().abs());
                let (sum, most) = off.fold((0., 0.), |(s, m), v| (s + v, f64::max(m, v)));
                let mean = sum / some.len() as f64;
                eprintln!(
                    "{}: off by {mean:.1e} in the log, at most {most:.1e}",
                    name(b)
                );
                assert!(mean < 1e-3 && most < 0.1, "not the model that was scored");
                let found = sight.read(b, &places(&cells[b - TESTED]), pace.as_ref());
                Far {
                    count: found.iter().map(|f| f.0).collect(),
                    features: found.iter().map(|f| f.1.to_vec()).collect(),
                }
            })
        })
        .collect()
}

/// Counts of the live ETAS and of the live folded surface at the new cells of
/// every scored window.
pub fn live(
    set: &Setup,
    (spots, cells): (&[Vec<Spot>], &[Vec<Spot>]),
    days: f64,
) -> Result<[Vec<Vec<f64>>; 2]> {
    let mut out = [vec![], vec![]];
    for (b, cells) in (TESTED..).zip(cells) {
        let name = format!("{DRAW}, live-{days}-{}", first_year(b));
        let found: Vec<[f64; 2]> = kept(&name, || {
            let some = &spots[b][..1000.min(spots[b].len())];
            let again = set.live(days, b, &places(some)).expect("the live model");
            for (s, [etas, folded]) in some.iter().zip(again) {
                let off = (etas / s.live).ln().abs() + (folded / s.folded).ln().abs();
                assert!(off < 1e-6, "not the live model that was scored");
            }
            set.live(days, b, &places(cells)).expect("the live model")
        });
        for (k, out) in out.iter_mut().enumerate() {
            out.push(found.iter().map(|v| v[k]).collect());
        }
    }
    Ok(out)
}
