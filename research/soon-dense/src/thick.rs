//! Many control cells to learn from.
//!
//! The pace and the forests learn from every earthquake of a window and from
//! control cells that stand for the rest of the world. The scored draw has six
//! for each earthquake, most of them from the old live ETAS. Where a better
//! model puts rate that the old one did not, a few cells carry a large part of
//! the world, and a forest that finds one alone in a leaf learns noise.
//!
//! Here training cells are drawn anew, up to `MOST` for each earthquake, from
//! the design's own physics before any learning, a fifth of them spread wide.
//! A cell's mass is one over the expected number of times it is drawn, so
//! every total stays right without a cap. The draws share no seed with the
//! cells that score a design (dense.rs).
use crate::dense::{draw, Drawn};
use crate::engine::{self, Theta, Trait, Vector};
use crate::fold::Row;
use crate::learn::{F, STEADY};
use crate::trial::{
    first_year, flat, look, merged, places, rows, variants, Seen, Setup, Sight, Spot, Variant,
    TRAINED,
};
use curved_patches::parallel;

/// Cells drawn for each earthquake. A smaller draw is a part of these.
const MOST: usize = 60;
/// The physics that cells are drawn from. Every variant built on it shares its
/// fits, so before learning they are all the same model.
pub const SOURCE: &str = "m40 early";

/// Which cells to learn from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Draw {
    /// From the design's own physics. Otherwise from the live ETAS, as the
    /// scored cells are.
    pub own: bool,
    /// Cells for each earthquake.
    pub many: usize,
    /// Which of the separate parts of that size.
    pub part: usize,
}
impl Draw {
    /// "own60", "own20", "own20b", "live6c", ...
    pub fn parse(text: &str) -> Option<Self> {
        let (own, rest) = match text.strip_prefix("own") {
            Some(rest) => (true, rest),
            None => (false, text.strip_prefix("live")?),
        };
        let digits = rest.trim_end_matches(|c: char| c.is_ascii_lowercase());
        let part = match &rest.as_bytes()[digits.len()..] {
            [] => 0,
            [c] => usize::from(c - b'a'),
            _ => return None,
        };
        let many: usize = digits.parse().ok()?;
        let fits = many > 0 && (part + 1) * many <= MOST;
        fits.then_some(Self { own, many, part })
    }
    fn range(&self, all: usize) -> std::ops::Range<usize> {
        let n = all / MOST * self.many;
        self.part * n..(self.part + 1) * n
    }
    /// Its share of a full draw, with masses to match.
    fn take(&self, all: &[Spot]) -> Vec<Spot> {
        let up = MOST as f64 / self.many as f64;
        let of = |s: &Spot| Spot {
            mass: up * s.mass,
            ..s.clone()
        };
        all[self.range(all.len())].iter().map(of).collect()
    }
}
fn word(own: bool) -> &'static str {
    if own {
        "own"
    } else {
        "live"
    }
}
/// No two windows, horizons or sources share one, and none is a seed of the
/// scored cells or of dense.rs.
fn seed(own: bool, days: f64, b: usize) -> u64 {
    let source = if own { 5_000_000 } else { 6_000_000 };
    source + 1000 * days as u64 + b as u64
}

pub fn source() -> Variant {
    let all = variants();
    let found = all.into_iter().find(|v| v.name == SOURCE);
    found.expect("the physics to draw from")
}

/// A full draw for every window, with masses for `MOST` cells per earthquake.
/// The first windows are drawn from the first fit there is, which only decides
/// where to look, because no forecast is made for them.
fn full(set: &Setup, spots: &[Vec<Spot>], days: f64, own: bool) -> Vec<Vec<Spot>> {
    let name = |b: usize| format!("cells {}{MOST}-{days}-{}", word(own), first_year(b));
    let all = std::cell::OnceCell::new();
    (0..spots.len())
        .map(|b| {
            let flat = flat(&name(b), || {
                let (book, blocks, fits) = all.get_or_init(|| {
                    let v = source();
                    if own {
                        let seen = look(set, spots, &v, days, TRAINED);
                        let other = merged(set, &v);
                        let book = other.as_ref().unwrap_or(&set.book);
                        let maps = set.maps_for(v.sharp);
                        let blocks = set.blocks(book, &maps, days, v.smallest, v.read);
                        let fits: Vec<Vector> = seen.iter().map(Seen::vector).collect();
                        return (other, blocks, fits);
                    }
                    let live = |b: usize| -> Vector {
                        let p = set.w.etas(set.starts[b], days);
                        let mut x = [0.; engine::P];
                        x[..8].copy_from_slice(&p);
                        (x[12], x[13], x[18]) = (-40., -40., -40.);
                        x
                    };
                    let blocks =
                        set.blocks(&set.book, &set.maps, days, crate::trial::FIVE, Trait::Place);
                    (None, blocks, (TRAINED..spots.len()).map(live).collect())
                });
                let book = book.as_ref().unwrap_or(&set.book);
                let t = Theta::new(&fits[b.max(TRAINED) - TRAINED]);
                let n = MOST * blocks[b].targets.len();
                let wide = |c| set.wide(b, c);
                let found = draw(book, &blocks[b], &t, &wide, n, seed(own, days, b));
                found
                    .iter()
                    .flat_map(|c| [c.cell as f64, c.issue, c.mass])
                    .collect()
            });
            let spot = |v: &[f64]| Drawn {
                cell: v[0] as usize,
                issue: v[1],
                mass: v[2],
            };
            flat.chunks(3).map(|v: &[f64]| spot(v).spot()).collect()
        })
        .collect()
}
/// The control cells of a draw in every window.
pub fn cells(set: &Setup, spots: &[Vec<Spot>], days: f64, d: Draw) -> Vec<Vec<Spot>> {
    let all = full(set, spots, days, d.own);
    all.iter().map(|w| d.take(w)).collect()
}

/// Numbers in each row of a table of features, the count first.
const WIDTH: usize = F + 1;
/// Two features depend on how a variant learns: "learned growth" and "expected
/// count". The rest come from the fits, which variants of one source share.
const GROWTH: usize = 14;
const COUNT: usize = 19;

/// What a variant sees at some cells of one window.
pub struct Far {
    pub count: Vec<f64>,
    pub features: Vec<Vec<f64>>,
}
/// A row rounded as tables keep it. Every row that a forest learns from or
/// reads must be rounded alike. Maps give one value to every row of a busy cell,
/// and such values are where bins begin. If earthquakes kept more digits than
/// control cells, a forest could tell them apart by that alone.
pub fn alike(x: &[f64]) -> Vec<f64> {
    x.iter().map(|v| f64::from(*v as f32)).collect()
}
impl Far {
    /// The features of the source, with what `light` read in its place.
    pub fn new(ground: impl Iterator<Item = Vec<f64>>, light: &[f32]) -> Self {
        let (mut count, mut features) = (vec![], vec![]);
        for (mut x, l) in ground.zip(light.chunks(2)) {
            let n = f64::from(l[0]);
            x[GROWTH] = f64::from(l[1]);
            x[COUNT] = n.max(1e-12).ln();
            count.push(n);
            features.push(x);
        }
        Self { count, features }
    }
}
/// Reads a variant at cells of one window after another.
pub struct Reader<'a> {
    set: &'a Setup,
    v: &'a Variant,
    days: f64,
    all: std::cell::OnceCell<(Option<crate::engine::Book>, Vec<engine::Block>)>,
}
impl<'a> Reader<'a> {
    pub fn new(set: &'a Setup, v: &'a Variant, days: f64) -> Self {
        let all = std::cell::OnceCell::new();
        Self { set, v, days, all }
    }
    /// Everything known of a window's own cells, for `then` to read.
    fn sight<R>(&self, b: usize, seen: &Seen, spots: &[Spot], then: impl FnOnce(&Sight) -> R) -> R {
        let (set, v) = (self.set, self.v);
        let (other, blocks) = self.all.get_or_init(|| {
            let other = merged(set, v);
            let book = other.as_ref().unwrap_or(&set.book);
            let blocks = set.blocks(book, &set.maps_for(v.sharp), self.days, v.smallest, v.read);
            (other, blocks)
        });
        let book = other.as_ref().unwrap_or(&set.book);
        let sight = Sight::new(set, book, &blocks[..=b], v, &seen.vector());
        // Some of the scored cells again, to be sure that this is the model
        // that was scored. `m40 early` was scored by older code, which differs
        // in a few cells minutes after a mainshock.
        let some = &spots[..1000.min(spots.len())];
        let again = sight.light(b, &places(some), &seen.pace.unwrap_or(STEADY));
        let off = again.iter().zip(&seen.count);
        let off: f64 = off.map(|(a, c)| (a[0] / c).ln().abs()).sum();
        let off = off / some.len() as f64;
        assert!(
            off < 1e-3,
            "{} is not the model that was scored: {off}",
            v.name
        );
        then(&sight)
    }
    /// Count and learned growth at some cells.
    pub fn light(&self, b: usize, seen: &Seen, spots: &[Spot], at: &[Spot]) -> Vec<f32> {
        let x = seen.pace.unwrap_or(STEADY);
        let found = self.sight(b, seen, spots, |s| s.light(b, &places(at), &x));
        found.iter().flatten().map(|v| *v as f32).collect()
    }
    /// Count and every feature, with all digits, as text would keep them. The
    /// forests of ../soon-mix learned from rows read back from text, which can
    /// lose the last digit.
    pub fn exact(&self, b: usize, seen: &Seen, spots: &[Spot], at: &[Spot]) -> Far {
        let found = self.sight(b, seen, spots, |s| {
            s.read(b, &places(at), seen.pace.as_ref())
        });
        let text = |v: &f64| -> f64 {
            let text = serde_json::to_string(v).expect("a finite value");
            serde_json::from_str(&text).expect("a number")
        };
        let features = parallel::map(&found, |f| f.1.iter().map(text).collect());
        let count = found.iter().map(|f| text(&f.0)).collect();
        Far { count, features }
    }
    /// Count and every feature.
    pub fn whole(&self, b: usize, seen: &Seen, spots: &[Spot], at: &[Spot]) -> Vec<f32> {
        let found = self.sight(b, seen, spots, |s| {
            s.read(b, &places(at), seen.pace.as_ref())
        });
        let row = |(n, x): &(f64, [f64; F])| std::iter::once(*n).chain(*x).collect::<Vec<_>>();
        found.iter().flat_map(row).map(|v| v as f32).collect()
    }
}

/// One finished window to learn from.
pub struct Lesson {
    /// When its last forecast ended.
    pub end: f64,
    pub rows: Vec<Row>,
}
/// Windows that had ended when a forecast is first issued: all but the last to
/// learn from, and the last one, which says when to stop.
pub fn before(lessons: &[Lesson], start: f64) -> (&[Lesson], &Lesson) {
    let n = lessons.iter().take_while(|l| l.end <= start + 1e-9).count();
    let (last, rest) = lessons[..n].split_last().expect("a finished window");
    (rest, last)
}

/// What a variant sees at one kind of cells of window `b`. `word` names them.
/// Every feature is kept once for the source, and what learning changes once
/// for each variant.
pub fn tell(
    (one, two): (&Reader, &Reader),
    (base, seen): (&[Seen], &[Seen]),
    (b, scored): (usize, &[Spot]),
    word: &str,
    (all, range): (&[Spot], std::ops::Range<usize>),
) -> Far {
    let (s, year, days) = (&seen[b - TRAINED], first_year(b), two.days);
    let whole = &base[b - TRAINED];
    assert!(s.x == whole.x, "{} has fits of its own", two.v.name);
    let ground: Vec<f32> = flat(&format!("ground {word}-{days}-{year}"), || {
        one.whole(b, whole, scored, all)
    });
    assert_eq!(ground.len(), WIDTH * all.len());
    let ground = &ground[WIDTH * range.start..WIDTH * range.end];
    let light: Vec<f32> = if two.v.name == one.v.name {
        let of = |x: &[f32]| [x[0], x[1 + GROWTH]];
        ground.chunks(WIDTH).flat_map(of).collect()
    } else {
        let part = match range.len() == all.len() {
            true => String::new(),
            false => format!(" {} to {}", range.start, range.end),
        };
        let name = format!("light {word}{part}-{}-{days}-{year}", two.v.name);
        flat(&name, || two.light(b, s, scored, &all[range]))
    };
    let ground = ground.chunks(WIDTH);
    Far::new(
        ground.map(|x| x[1..].iter().map(|v| f64::from(*v)).collect()),
        &light,
    )
}

/// Rows of every window that trains a forecast from 2000 on: its earthquakes
/// and the cells of a draw, each as `v` saw it with what it had learned from
/// earlier windows. Both are read by the same steps, so that nothing but where
/// and when they are tells them apart.
pub fn lessons(
    set: &Setup,
    spots: &[Vec<Spot>],
    (v, seen): (&Variant, &[Seen]),
    days: f64,
    d: Draw,
) -> Vec<Lesson> {
    let whole = source();
    let base = look(set, spots, &whole, days, TRAINED);
    let all = full(set, spots, days, d.own);
    let read = (&Reader::new(set, &whole, days), &Reader::new(set, v, days));
    let of = (&base[..], seen);
    (TRAINED..spots.len() - 1)
        .map(|b| {
            let hits = spots[b].iter().take_while(|s| s.event.is_some()).count();
            let hits = &spots[b][..hits];
            let window = (b, &spots[b][..]);
            let word = format!("{}{MOST}", word(d.own));
            let struck = tell(read, of, window, "hits", (hits, 0..hits.len()));
            let far = tell(read, of, window, &word, (&all[b], d.range(all[b].len())));
            let mine = d.take(&all[b]);
            let mut out = rows(hits, &struck.count, &struck.features);
            out.extend(rows(&mine, &far.count, &far.features));
            let last = mine.iter().chain(hits).map(|s| s.issue);
            Lesson {
                end: last.fold(0., f64::max) + days,
                rows: out,
            }
        })
        .collect()
}

/// How heavy the rows of each window are: expected against recorded, the
/// largest expected count of one row, and the share of the total in the
/// heaviest hundredth.
pub fn weigh(name: &str, windows: &[(i64, &[Row])]) {
    println!("  rows of {name}: recorded, expected, heaviest row, share in the heaviest 1%");
    for (year, rows) in windows {
        let mut m: Vec<f64> = rows
            .iter()
            .filter(|r| r.hit == 0.)
            .map(|r| r.mass)
            .collect();
        m.sort_by(|a, b| b.total_cmp(a));
        let all: f64 = m.iter().sum();
        let top: f64 = m[..m.len().div_ceil(100)].iter().sum();
        let hits: f64 = rows.iter().map(|r| r.hit).sum();
        println!("    {year} {hits:.0} {all:.1} {:.3} {:.3}", m[0], top / all);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trees::{Grove, Shape, PLAIN};
    use curved_patches::rng::Rng;

    #[test]
    fn parts_of_a_draw_are_apart_and_stand_for_as_much() {
        let all: Vec<Spot> = (0..60 * 7)
            .map(|i| {
                let c = Drawn {
                    cell: i,
                    issue: 0.,
                    mass: 1. + (i % 5) as f64,
                };
                c.spot()
            })
            .collect();
        let of = |name: &str| Draw::parse(name).unwrap().take(&all);
        let full = of("own60");
        assert!(full
            .iter()
            .zip(&all)
            .all(|(a, b)| a.cell == b.cell && a.mass == b.mass));
        let parts = ["own20", "own20b", "own20c"].map(of);
        let mut cells = vec![];
        for p in &parts {
            assert_eq!(p.len(), 20 * 7);
            assert!(p.iter().all(|s| s.mass == 3. * all[s.cell].mass));
            cells.extend(p.iter().map(|s| s.cell));
        }
        assert_eq!(cells, (0..420).collect::<Vec<_>>());
        assert_eq!(of("live6c")[0].cell, 12 * 7);
        assert_eq!(of("live6c")[0].mass, 10. * all[12 * 7].mass);
        for wrong in ["own", "own0", "own61", "own20d", "far20", "own20bb"] {
            assert_eq!(Draw::parse(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn no_two_draws_share_a_seed() {
        let mut all: Vec<u64> = (0..20).map(crate::dense::seed).collect();
        for days in [1., 7., 30.] {
            for b in 0..20 {
                // The scored cells, as `Setup::spots` draws them.
                all.push(17 + b as u64 * 101 + days as u64);
                all.extend([true, false].map(|own| seed(own, days, b)));
            }
        }
        let n = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), n);
    }

    /// Four windows of a hundred days. From window `late` on, earthquakes
    /// strike where they did not before.
    fn world(late: usize) -> Vec<Lesson> {
        let mut rng = Rng::new(2);
        (0..4)
            .map(|w| Lesson {
                end: 100. * (w + 1) as f64,
                rows: (0..3000)
                    .map(|_| {
                        let x = vec![rng.normal(), rng.normal()];
                        let up = (x[0] > 0.5) == (w < late);
                        let hit = rng.unit() < if up { 0.2 } else { 0.05 };
                        Row {
                            x,
                            hit: f64::from(u8::from(hit)),
                            mass: 0.1,
                        }
                    })
                    .collect(),
            })
            .collect()
    }
    #[test]
    fn only_windows_that_have_ended_teach_a_forecast() {
        let all = world(4);
        let (train, check) = before(&all, 300.);
        assert_eq!((train.len(), check.end), (2, 300.));
        // One day before a window ends, it teaches nothing yet.
        let (train, check) = before(&all, 299.);
        assert_eq!((train.len(), check.end), (1, 200.));
        // So whatever happens later changes no forecast.
        let shape = Shape { most: 40, ..PLAIN };
        let grow = |lessons: &[Lesson], start: f64| -> Vec<f64> {
            let (train, check) = before(lessons, start);
            let train: Vec<&Row> = train.iter().flat_map(|l| &l.rows).collect();
            let check: Vec<&Row> = check.rows.iter().collect();
            let g = Grove::fit(&train, &check, &[0, 1], &shape, 1, 2);
            all[3].rows.iter().map(|r| g.log(&r.x)).collect()
        };
        let other = world(2);
        assert_eq!(grow(&all, 200.), grow(&other, 200.));
        assert_ne!(grow(&all, 300.), grow(&other, 300.));
    }

    #[test]
    fn a_table_rounds_as_rows_do() {
        // The same place read as an earthquake and as a control cell gives the
        // same row, even where a value keeps no exact short form.
        let mut rng = Rng::new(3);
        let mut x: Vec<f64> = (0..F).map(|_| rng.normal()).collect();
        x[8] = crate::reference::MEMORY.ln_1p();
        x[COUNT] = 0.3_f64.ln();
        assert_ne!(x[8], f64::from(x[8] as f32));
        let ground = x.iter().map(|v| f64::from(*v as f32)).collect();
        let light = [0.3_f32, x[GROWTH] as f32];
        let far = Far::new(std::iter::once(ground), &light);
        assert_eq!(alike(&far.features[0]), alike(&x));
        assert_eq!(alike(&alike(&x)), alike(&x));
    }

    #[test]
    fn learned_features_replace_those_of_the_source() {
        let ground = vec![vec![7.; F], vec![8.; F]];
        let far = Far::new(ground.into_iter(), &[0.5, 0.25, 2., -1.]);
        assert_eq!(far.count, [0.5, 2.]);
        assert_eq!(crate::learn::FEATURES[GROWTH], "learned growth");
        assert_eq!(crate::learn::FEATURES[COUNT], "expected count");
        for (i, x) in far.features.iter().enumerate() {
            assert_eq!(x[COUNT], far.count[i].ln());
            assert_eq!(x[GROWTH], [0.25, -1.][i]);
            let rest = x
                .iter()
                .enumerate()
                .filter(|v| v.0 != COUNT && v.0 != GROWTH);
            assert!(rest.into_iter().all(|v| *v.1 == 7. + i as f64));
        }
    }
}
