//! Could the study have seen a real effect?
//!
//! Earthquakes are made to follow the finished design's own expected counts times
//! `exp(e z)` for one signal of the sky. Then the same steps run as in the real
//! study: forests on the known features are fitted again to give a design to beat,
//! and tilts and forests with the signal's family try to beat it. There are two
//! ways to make them.
//!
//! * **Drawn** from those counts, each on its own. With e = 0 there is nothing to
//!   find. Real earthquakes cluster more than any model says, so these worlds are
//!   kinder than ours.
//! * **Thinned** from the real ones: each stays with a chance in step with
//!   `exp(e z)`. Their clusters stay, and so does all that the design gets wrong.
//!   With e = 0 this is the real study.
use crate::data::Result;
use crate::gain::Gain;
use crate::rule::{judge, Case, Verdict, DAYS, PLACEBOS};
use crate::signals::{Family, Sky, Table};
use crate::tilt::Scale;
use crate::trial::{
    forecast, warm, write, Counts, Design, Part, Sheets, Spot, Stage, Window, World, EARLY,
};
use curved_patches::{parallel, rng::Rng};
use serde::Serialize;

/// Signals that carry an effect, one that changes by the hour and one that takes
/// eleven years.
const PLANTED: [(Family, &str); 2] = [
    (Family::Tides, "range_excess"),
    (Family::Sun, "sunspots_365"),
];
/// How much one spread of the signal changes the rate.
const EFFECTS: [f64; 4] = [0., 0.02, 0.05, 0.10];
/// Worlds drawn for each effect. The first runs every step. The others run the
/// tilt against the finished design's own forests, which made them.
const WORLDS: u64 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Drawn,
    Thinned,
}

/// Rows of one window to use, those of its earthquakes first.
struct Chosen {
    hits: usize,
    rows: Vec<usize>,
}

/// One signal for every row of every window, on one scale for all years, and the
/// largest value it can take.
fn standard(world: &World, tables: &[Table], k: usize) -> (Counts, f64) {
    let all = world
        .windows
        .iter()
        .zip(tables)
        .flat_map(|(w, t)| (0..w.spots.len()).map(move |i| (t.row(i)[k], w.mass(i))));
    let scale = Scale::new(all);
    let z = tables
        .iter()
        .map(|t| t.rows().map(|r| scale.of(r[k])).collect())
        .collect();
    (z, scale.of(scale.high))
}

fn drawn(w: &Window) -> impl Iterator<Item = usize> + '_ {
    (0..w.spots.len()).filter(|&i| w.spots[i].event.is_none())
}

/// Some drawn cells of each window as its earthquakes. Their number is random
/// too, so a busy sky makes busy years.
fn draw(world: &World, truth: &Counts, rng: &mut Rng) -> Vec<Chosen> {
    let one = |(w, truth): (&Window, &Vec<f64>)| {
        let cells: Vec<usize> = drawn(w).collect();
        let mut total = 0.;
        let sums: Vec<f64> = cells
            .iter()
            .map(|&i| {
                total += w.spots[i].mass * truth[i];
                total
            })
            .collect();
        // A Poisson process on a line of that length.
        let mut rows = vec![];
        let mut at = 0.;
        loop {
            at -= (1. - rng.unit()).ln();
            if at >= total {
                break;
            }
            rows.push(cells[sums.partition_point(|s| *s <= at).min(cells.len() - 1)]);
        }
        let hits = rows.len();
        rows.extend(cells);
        Chosen { hits, rows }
    };
    world.windows.iter().zip(truth).map(one).collect()
}

/// Real earthquakes, each kept with a chance of `exp(e (z - top))`.
fn thin(world: &World, z: &Counts, e: f64, top: f64, rng: &mut Rng) -> Vec<Chosen> {
    let one = |(w, z): (&Window, &Vec<f64>)| {
        let mut rows: Vec<usize> = (0..w.spots.len())
            .filter(|&i| w.spots[i].event.is_some())
            .filter(|&i| rng.unit() < (e * (z[i] - top)).exp())
            .collect();
        let hits = rows.len();
        rows.extend(drawn(w));
        Chosen { hits, rows }
    };
    world.windows.iter().zip(z).map(one).collect()
}

/// The world with those rows, where every drawn cell stands for `share` of the
/// events that it did.
fn pick(world: &World, chosen: &[Chosen], share: f64) -> World {
    let windows = world
        .windows
        .iter()
        .zip(chosen)
        .map(|(w, Chosen { hits, rows: ids })| Window {
            start: w.start,
            spots: ids
                .iter()
                .enumerate()
                .map(|(n, &i)| {
                    let s = &w.spots[i];
                    Spot {
                        event: (n < *hits).then_some(0),
                        mass: if n < *hits { 0. } else { s.mass * share },
                        ..s.clone()
                    }
                })
                .collect(),
            physics: ids.iter().map(|&i| w.physics[i]).collect(),
            known: ids.iter().map(|&i| w.known[i]).collect(),
            forest: if w.forest.is_empty() {
                vec![]
            } else {
                ids.iter().map(|&i| w.forest[i]).collect()
            },
        });
    World {
        days: world.days,
        grid: world.grid.clone(),
        windows: windows.collect(),
    }
}
fn tables(old: &[Table], chosen: &[Chosen]) -> Vec<Table> {
    let one = |(t, c): (&Table, &Chosen)| Table {
        width: t.width,
        values: c.rows.iter().flat_map(|&i| t.row(i)).copied().collect(),
    };
    old.iter().zip(chosen).map(one).collect()
}

/// What one world gave, over the design to beat in that world.
#[derive(Clone, Serialize)]
struct Found {
    events: usize,
    /// With the planted factor itself, which nobody knows.
    truth: Gain,
    tilt: Gain,
    tilt_placebos: Vec<f64>,
    /// The planted signal as a tilt of its own, which no idea in the study is.
    alone: Gain,
    /// The planted signal's coefficient in the last fit.
    beta: f64,
    forests: Option<Gain>,
}

struct Plan<'a> {
    world: &'a World,
    sheets: &'a Sheets,
    family: Family,
    k: usize,
    z: Counts,
    /// The largest value in `z`.
    top: f64,
}

impl Plan<'_> {
    fn run(&self, kind: Kind, effect: f64, seed: u64, whole: bool) -> Found {
        let e = (1. + effect).ln();
        let finished = self.world.finished();
        // Before 2000 only the physics has a count.
        let truth = |e: f64| -> Counts {
            let one = |b: usize| {
                let base = match b.checked_sub(EARLY) {
                    Some(i) => &finished[i],
                    None => &self.world.windows[b].physics,
                };
                let z = &self.z[b];
                base.iter().zip(z).map(|(c, z)| c * (e * z).exp()).collect()
            };
            (0..self.world.windows.len()).map(one).collect()
        };
        let mut rng = Rng::new(1000 * seed + self.world.days as u64);
        let (rows, share) = match kind {
            Kind::Drawn => (draw(self.world, &truth(e), &mut rng), 1.),
            Kind::Thinned => {
                // Fewer earthquakes are due, by one factor for all years.
                let due = |e: f64| -> f64 {
                    let all = self.world.windows.iter().zip(truth(e));
                    all.map(|(w, c)| drawn(w).map(|i| w.spots[i].mass * c[i]).sum::<f64>())
                        .sum()
                };
                let share = due(e) / due(0.) * (-e * self.top).exp();
                (thin(self.world, &self.z, e, self.top, &mut rng), share)
            }
        };
        let mut world = pick(self.world, &rows, share);
        let mut sheets = Sheets::default();
        for sky in Sky::ALL {
            let t = tables(self.sheets.of(self.family, sky), &rows);
            sheets.add(self.family, sky, t);
        }
        let real = Part::whole(self.family, Sky::Real);
        let with = Design::forests(vec![real], 0);
        if whole {
            // The design to beat learns from this world as well.
            let known = Design::forests(vec![], 0);
            warm(&world, &sheets, &[known.clone(), with.clone()]);
            let raw = crate::trial::raw(&world, &sheets, &known);
            for (w, c) in world.windows[EARLY..].iter_mut().zip(raw) {
                w.forest = c;
            }
        }
        let rival = world.finished();
        let score = |d: &Design| {
            let f = forecast(&world, &sheets, d);
            (world.gain(&f.counts, &rival), f)
        };
        let known: Counts = world.windows[EARLY..]
            .iter()
            .zip(&rows[EARLY..])
            .zip(&self.z[EARLY..])
            .map(|((w, c), z)| {
                let factor = c.rows.iter().map(|&i| (e * z[i]).exp());
                w.forest.iter().zip(factor).map(|(c, f)| c * f).collect()
            })
            .collect();
        let (tilt, fits) = score(&Design::tilt(real));
        let placebos: Vec<usize> = (0..PLACEBOS).collect();
        Found {
            events: world
                .tested()
                .iter()
                .flat_map(|s| s.iter())
                .filter(|s| s.event.is_some())
                .count(),
            truth: world.gain(&world.level(&known), &rival),
            tilt,
            tilt_placebos: parallel::map(&placebos, |&p| {
                let part = Part::whole(self.family, Sky::Placebo(p));
                score(&Design::tilt(part)).0.gain
            }),
            alone: score(&Design::tilt(Part {
                only: Some(self.k),
                ..real
            }))
            .0,
            beta: fits.tilts[0].last().map_or(f64::NAN, |t| t.beta[self.k]),
            forests: whole.then(|| score(&with).0),
        }
    }
}

#[derive(Serialize)]
struct Row {
    kind: Kind,
    family: &'static str,
    signal: &'static str,
    /// Change of the rate for one spread of the signal.
    effect: f64,
    days: f64,
    worlds: Vec<Found>,
}

/// The rule on three time windows, for the tilt of one world.
fn tilts(rows: [&Row; 3], world: usize) -> Verdict {
    judge(&Case {
        real: rows.map(|r| r.worlds[world].tilt),
        placebos: rows.map(|r| r.worlds[world].tilt_placebos.clone()),
    })
}

pub fn run() -> Result<()> {
    let clock = std::time::Instant::now();
    let mut found: Vec<Row> = vec![];
    for days in DAYS {
        let world = World::open(Stage::Dev, days)?;
        for (family, signal) in PLANTED {
            let sheets = Sheets::new(&world, &Sky::ALL.map(|s| (family, s)))?;
            let k = family
                .features()
                .iter()
                .position(|f| f.name == signal)
                .ok_or("no such signal")?;
            let (z, top) = standard(&world, sheets.of(family, Sky::Real), k);
            let plan = Plan {
                world: &world,
                sheets: &sheets,
                family,
                k,
                z,
                top,
            };
            let kinds = [Kind::Drawn, Kind::Thinned];
            for (kind, effect) in kinds.iter().flat_map(|k| EFFECTS.map(|e| (*k, e))) {
                let mut worlds = vec![plan.run(kind, effect, 0, true)];
                let seeds: Vec<u64> = (1..WORLDS).collect();
                worlds.extend(parallel::map(&seeds, |&s| plan.run(kind, effect, s, false)));
                let first = &worlds[0];
                println!(
                    "{days} days, {kind:?}, {signal} {:.0}%: {} events, truth {}",
                    100. * effect,
                    first.events,
                    first.truth.show()
                );
                println!(
                    "    tilt    {}  beta {:+.4} for {:+.4}",
                    first.tilt.show(),
                    first.beta,
                    (1. + effect).ln()
                );
                println!("    alone   {}", first.alone.show());
                if let Some(g) = first.forests {
                    println!("    forests {}", g.show());
                }
                eprintln!("{:6.0} s", clock.elapsed().as_secs_f64());
                found.push(Row {
                    kind,
                    family: family.name(),
                    signal,
                    effect,
                    days,
                    worlds,
                });
            }
        }
    }
    println!("\nMean gains in {WORLDS} worlds at 1, 7 and 30 days");
    let mut sums = vec![];
    for (kind, signal) in [Kind::Drawn, Kind::Thinned]
        .map(|k| PLANTED.map(|p| (k, p.1)))
        .concat()
    {
        for effect in EFFECTS {
            let at = |days: f64| {
                found
                    .iter()
                    .filter(|r| r.kind == kind && r.signal == signal)
                    .find(|r| r.effect == effect && r.days == days)
                    .expect("every world ran")
            };
            let rows = DAYS.map(at);
            let mean = |f: &dyn Fn(&Found) -> f64| {
                rows.map(|r| r.worlds.iter().map(f).sum::<f64>() / WORLDS as f64)
            };
            let (truth, tilt) = (mean(&|f| f.truth.gain), mean(&|f| f.tilt.gain));
            let alone = mean(&|f| f.alone.gain);
            // Worlds where the wider range of the signal's own tilt is above zero.
            let seen = rows.map(|r| r.worlds.iter().filter(|w| w.alone.range()[0] > 0.).count());
            let verdicts: Vec<Verdict> = (0..WORLDS as usize).map(|w| tilts(rows, w)).collect();
            let first = verdicts.iter().filter(|v| v.first).count();
            let both = verdicts.iter().filter(|v| v.pass == Some(true)).count();
            // No placebo forests are planted, so only the first test applies.
            let forests = judge(&Case {
                real: rows.map(|r| r.worlds[0].forests.expect("the first world runs all")),
                placebos: Default::default(),
            });
            let three = |v: [f64; 3]| v.map(|v| format!("{v:+.5}")).join(" ");
            println!(
                "{kind:?} {signal} {:.0}%: truth {}, tilt {}, passes the first test in \
                 {first} and both in {both} of {WORLDS}",
                100. * effect,
                three(truth),
                three(tilt)
            );
            println!(
                "    alone {}, clear in {seen:?}. Forests, first test: {}",
                three(alone),
                forests.first
            );
            sums.push(serde_json::json!({
                "kind": kind, "signal": signal, "effect": effect, "days": DAYS,
                "mean_truth": truth, "mean_tilt": tilt,
                "mean_alone": alone, "alone_with_range_above_zero": seen,
                "tilts_that_pass_first": first, "tilts_that_pass_both": both, "of": WORLDS,
                "first_world_tilt": verdicts[0], "first_world_forests_first_test": forests.first,
                "first_world_forests_why": forests.why,
            }));
        }
    }
    write(
        "planted.json",
        &serde_json::json!({
            "about": "Drawn: earthquakes drawn from the finished design's counts times \
                exp(ln(1 + effect) z). Thinned: real earthquakes, each kept with a chance in \
                step with that factor. World 0 fits the design to beat again on its own \
                earthquakes. Worlds 1 and up use the finished design's forests as they are.",
            "summary": sums,
            "rows": found,
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_planted_effect_is_drawn_and_found() {
        let (world, mut sheets) = crate::trial::tests::small(5, 0., 3);
        let real = sheets.of(Family::Orbit, Sky::Real).to_vec();
        for p in 0..PLACEBOS {
            // Another order of the same rows is a sky with nothing to say.
            let mixed = real.iter().map(|t| {
                let n = t.rows().len();
                let at = |i: usize| (i * 7 + 501 * (p + 1)) % n;
                Table {
                    width: t.width,
                    values: (0..n).flat_map(|i| t.row(at(i))).copied().collect(),
                }
            });
            sheets.add(Family::Orbit, Sky::Placebo(p), mixed.collect());
        }
        let (z, top) = standard(&world, sheets.of(Family::Orbit, Sky::Real), 2);
        let plan = Plan {
            world: &world,
            sheets: &sheets,
            family: Family::Orbit,
            k: 2,
            z,
            top,
        };
        let none = plan.run(Kind::Drawn, 0., 1, false);
        assert_eq!(none.truth.gain, 0.);
        assert!(none.tilt.gain < 0.003, "{}", none.tilt.show());
        let some = plan.run(Kind::Drawn, 0.3, 1, false);
        println!("{} {} {}", some.truth.show(), some.tilt.show(), some.beta);
        assert!(some.truth.gain > 0.02 && some.tilt.gain > 0.6 * some.truth.gain);
        assert!((some.beta - 1.3_f64.ln()).abs() < 0.08);
        assert!(some.tilt_placebos.iter().all(|p| *p < 0.2 * some.tilt.gain));
        assert_eq!(some.tilt, plan.run(Kind::Drawn, 0.3, 1, false).tilt);
        // Real earthquakes, all of them or thinned to follow the signal.
        let whole = plan.run(Kind::Thinned, 0., 1, false);
        let real = Part::whole(Family::Orbit, Sky::Real);
        let f = forecast(&world, &sheets, &Design::tilt(real));
        let same = world.gain(&f.counts, &world.finished());
        assert_eq!(whole.events, same.n);
        assert!((whole.tilt.gain - same.gain).abs() < 1e-12);
        let less = plan.run(Kind::Thinned, 0.3, 1, false);
        assert!(less.events < whole.events && less.events > whole.events / 3);
        assert!(less.truth.gain > 0.02 && less.tilt.gain > 0.6 * less.truth.gain);
        assert!((less.beta - 1.3_f64.ln()).abs() < 0.08);
        // About as many earthquakes as expected, each from a drawn cell.
        let truth: Counts = world.windows.iter().map(|w| w.physics.clone()).collect();
        let rows = draw(&world, &truth, &mut Rng::new(5));
        let new = pick(&world, &rows, 1.);
        for ((w, old), Chosen { hits, rows: ids }) in
            new.windows.iter().zip(&world.windows).zip(&rows)
        {
            let due: f64 = (0..old.spots.len()).map(|i| old.mass(i)).sum();
            assert!((*hits as f64 - due).abs() < 5. * due.sqrt(), "{hits} {due}");
            assert!(ids.iter().all(|&i| old.spots[i].event.is_none()));
            let found = w.spots.iter().filter(|s| s.event.is_some()).count();
            assert_eq!(found, *hits);
            let kept: f64 = (0..w.spots.len()).map(|i| w.mass(i)).sum();
            assert!((kept - due).abs() < 1e-6);
        }
        assert!(std::sync::Arc::ptr_eq(&new.grid, &world.grid));
    }
}
