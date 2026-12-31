//! Scores of the arms: against each other, by window and by year, and expected
//! against recorded.
//!
//! `late dev <days>` scores 2000-2013, on which the arm is chosen. `late dry
//! <days>` runs the steps of the real run there, with 2012 and 2013 standing in for
//! 2026. `late final <days>` scores 2014-2026 and refuses to run twice. Nothing
//! else may see an issue of 2014 or later.
use crate::arms::{Arm, Bench, Counts, ARMS};
use crate::data::{year, Result};
use crate::known::Shares;
use crate::trial::{first_year, gain, Spot, TESTED};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

/// First year that only the final run may score.
pub const HELD: i64 = 2014;

/// Whether some issues may be scored at all.
pub fn allowed(spots: &[Vec<Spot>], last: bool) -> Result<()> {
    let late = |s: &Spot| s.issue >= year(HELD);
    if !last && spots.iter().flatten().any(late) {
        return Err(format!("only the final run may score {HELD} or later").into());
    }
    Ok(())
}

/// The arm that the plan's rule picks on the years used to choose: the simplest
/// that no other beats by 0.002 nats or more.
const ENOUGH: f64 = 0.002;
const CHOICE: [Arm; 3] = [Arm::Aware, Arm::Retrained, Arm::Informed];

struct View<'a> {
    bench: &'a Bench,
    spots: Vec<Vec<Spot>>,
    counts: BTreeMap<String, Counts>,
}
type Keep<'a> = &'a dyn Fn(&Spot) -> bool;

impl View<'_> {
    fn gain(&self, keep: Keep, scale: f64, a: &str, b: &str) -> (usize, f64, [f64; 2]) {
        let (mut spots, mut x, mut y) = (vec![], vec![], vec![]);
        for ((s, a), b) in self.spots.iter().zip(&self.counts[a]).zip(&self.counts[b]) {
            for ((s, a), b) in s.iter().zip(a).zip(b).filter(|v| keep(v.0 .0)) {
                spots.push(Spot {
                    mass: s.mass * scale,
                    ..s.clone()
                });
                x.push(*a);
                y.push(*b);
            }
        }
        gain(&self.bench.set.grid, &[&spots], &[&x], &[&y])
    }
    fn hits(&self, keep: Keep) -> usize {
        let all = self.spots.iter().flatten();
        all.filter(|s| s.event.is_some() && keep(s)).count()
    }
    fn expected(&self, keep: Keep, scale: f64, name: &str) -> f64 {
        let all = self
            .spots
            .iter()
            .flatten()
            .zip(self.counts[name].iter().flatten());
        let some = all.filter(|v| keep(v.0));
        some.map(|(s, c)| scale * s.mass * c).sum()
    }
    /// Every comparison and the totals for part of the cells.
    fn sheet(&self, keep: Keep, scale: f64, pairs: &[(String, String)]) -> Value {
        let mut gains = Map::new();
        for (a, b) in pairs {
            let g = self.gain(keep, scale, a, b);
            let of = json!({"n": g.0, "gain": g.1, "interval": g.2});
            gains.insert(format!("{a} over {b}"), of);
        }
        let names = self.counts.keys();
        let sums: Map<String, Value> = names
            .map(|n| (n.clone(), self.expected(keep, scale, n).into()))
            .collect();
        json!({"gains": gains, "recorded": self.hits(keep), "expected": sums})
    }
}

fn within(a: i64, b: i64) -> impl Fn(&Spot) -> bool {
    move |s| (year(a)..year(b)).contains(&s.issue)
}

/// Score some arms. `parts` are spans of years, the last year of each excluded.
/// With `later`, windows from that year on are forecast with another table of
/// shares, through training as well, as if nothing else were known. With `wrong`,
/// the simplest arm is scored once more with a table that is wrong on purpose. It
/// keeps that table throughout.
pub fn run(
    bench: &mut Bench,
    arms: &[Arm],
    parts: &[(i64, i64)],
    later: Option<(i64, Arc<Shares>)>,
    wrong: Option<Arc<Shares>>,
    last: bool,
) -> Result<Value> {
    allowed(&bench.spots, last)?;
    allowed(&bench.cells, last)?;
    let mut found = bench.arms(arms)?;
    let mut out = Map::new();
    let tag = |b: &Bench| b.set.given.shares.as_ref().map(|s| s.tag.clone());
    out.insert("days".into(), bench.days.into());
    out.insert("listing".into(), bench.set.given.tag().into());
    out.insert("shares".into(), tag(bench).into());
    if let Some((from, shares)) = later {
        let first = bench.set.given.shares.replace(shares);
        out.insert(format!("shares from {from} on"), tag(bench).into());
        let some: Vec<Arm> = arms.iter().copied().filter(|a| a.aware()).collect();
        let n = bench.cells.len();
        for (arm, other) in bench.arms(&some)? {
            let Some(whole) = found.get_mut(&arm) else {
                continue;
            };
            let swap = |a: &mut Counts, b: Counts| {
                for (i, b) in b.into_iter().enumerate() {
                    if first_year(TESTED + i % n) >= from {
                        a[i] = b;
                    }
                }
            };
            swap(&mut whole.0, other.0);
            if let (Some(a), Some(b)) = (&mut whole.1, other.1) {
                swap(a, b);
            }
        }
        bench.set.given.shares = first;
    }
    let mut all: BTreeMap<String, Counts> = BTreeMap::new();
    let mut pairs = vec![];
    if let Some(shares) = wrong {
        let first = bench.set.given.shares.replace(shares);
        out.insert("wrong shares".into(), tag(bench).into());
        for (arm, (counts, _)) in bench.arms(&[Arm::Aware])? {
            let name = format!("{} with wrong shares", arm.name());
            pairs.push((arm.name(), name.clone()));
            pairs.push((name.clone(), Arm::Unchanged.name()));
            all.insert(name, counts);
        }
        bench.set.given.shares = first;
    }
    let bench = &*bench;
    for (arm, (counts, physics)) in found {
        all.insert(arm.name(), counts);
        if let Some(p) = physics {
            all.insert(format!("physics of {}", arm.name()), p);
        }
    }
    for (i, a) in ARMS.iter().enumerate().rev() {
        for b in &ARMS[..i] {
            for of in [
                |a: &Arm| a.name(),
                |a: &Arm| format!("physics of {}", a.name()),
            ] {
                let (a, b) = (of(a), of(b));
                if all.contains_key(&a) && all.contains_key(&b) {
                    pairs.push((a, b));
                }
            }
        }
    }
    // Informed and retrained share their physics.
    pairs.retain(|p| p.0 != "physics of informed" && p.1 != "physics of informed");
    let n = bench.cells.len();
    let views = [
        (
            "new cells",
            View {
                bench,
                spots: bench.fresh(),
                counts: all
                    .iter()
                    .map(|(k, c)| (k.clone(), bench.moved(c)))
                    .collect(),
            },
        ),
        (
            "scored cells",
            View {
                bench,
                spots: bench.tested().into_iter().map(<[Spot]>::to_vec).collect(),
                counts: all.into_iter().map(|(k, c)| (k, c[..n].to_vec())).collect(),
            },
        ),
    ];
    let label = |a: i64, b: i64| match b - a {
        1 => format!("{a}"),
        _ => format!("{a}-{}", b - 1),
    };
    let size = |s: &Spot| s.event.map(|i| bench.set.all.all[i].mag);
    let large = |s: &Spot| size(s).is_none_or(|m| m >= 6.);
    for (name, view) in &views {
        let mut sheets = Map::new();
        for &(a, b) in parts {
            sheets.insert(label(a, b), view.sheet(&within(a, b), 1., &pairs));
        }
        let (a, b) = parts[0];
        let held = within(a, b);
        let some = |s: &Spot| held(s) && large(s);
        let share = view.hits(&some) as f64 / view.hits(&held) as f64;
        let of = format!("{}, M6 and above", label(a, b));
        sheets.insert(of, view.sheet(&some, share, &pairs));
        let (from, to) = (parts[0].0, parts.iter().map(|p| p.1).max().unwrap_or(0));
        let yearly = pairs.iter().filter(|p| !p.0.starts_with("physics"));
        let each: Map<String, Value> = yearly
            .map(|(a, b)| {
                let one = |y| view.gain(&within(y, y + 1), 1., a, b).1;
                let of: Vec<f64> = (from..to).map(one).collect();
                (format!("{a} over {b}"), of.into())
            })
            .collect();
        sheets.insert("by year".into(), json!({"first": from, "gains": each}));
        out.insert((*name).into(), sheets.into());
    }
    Ok(out.into())
}

/// The plan's choice, from the first span of a sheet.
pub fn choose(sheet: &Value, span: &str, cells: &str) -> Option<Arm> {
    let gains = &sheet[cells][span]["gains"];
    let over = |a: Arm, b: Arm| -> Option<f64> {
        let get =
            |a: Arm, b: Arm| gains[&format!("{} over {}", a.name(), b.name())]["gain"].as_f64();
        get(a, b).or_else(|| get(b, a).map(|v| -v))
    };
    CHOICE.into_iter().find(|&a| {
        let others = CHOICE.into_iter().filter(|b| *b != a);
        others
            .map(|b| over(b, a))
            .all(|g| g.is_some_and(|g| g < ENOUGH))
    })
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
pub fn print(sheet: &Value) {
    println!(
        "{} days, listing {}, shares {}",
        sheet["days"], sheet["listing"], sheet["shares"]
    );
    let empty = Map::new();
    for cells in ["new cells", "scored cells"] {
        let sheets = sheet[cells].as_object().unwrap_or(&empty);
        for (span, of) in sheets.iter().filter(|s| s.1.get("recorded").is_some()) {
            println!("\n{span}, {cells}, {} recorded", of["recorded"]);
            for (pair, g) in of["gains"].as_object().unwrap_or(&empty) {
                let [low, high] = [0, 1].map(|k| number(&g["interval"][k]));
                println!(
                    "  {pair:46} {:+.4} [{low:+.4}, {high:+.4}]",
                    number(&g["gain"])
                );
            }
            let sums = of["expected"].as_object().unwrap_or(&empty);
            let text = |(k, v): (&String, &Value)| format!("{k} {:.0}", number(v));
            println!(
                "  expected: {}",
                sums.iter().map(text).collect::<Vec<_>>().join(", ")
            );
        }
    }
}
