//! The held-back score of one design at each horizon.
//!
//! `soon final <days>` scores `FINAL` once on every window through 2026 and
//! writes results/<days>.json. It refuses to run twice. `soon dry <days>
//! [design]` takes the same steps and stops before 2014, with 2008-2013 standing in
//! for the years held back, and writes results/dry-<days>.json. Its numbers for
//! 2000-2013 must be those of `mix`. `soon ready <days>` checks that what `final` reads
//! is in place. No number is printed before all of them are known.
use crate::data::{year, Result};
use crate::dense;
use crate::mix::{mean, variant, Bench, Counts, SETS};
use crate::study::last;
use crate::trial::{first_year, gain, old, Setup, Spot, TESTED, TRAINED};
use serde_json::{json, Map, Value};

/// The design scored at each horizon, in the words of mix.rs.
pub const FINAL: [(f64, &str); 3] = [(1., PLAIN), (7., PLAIN), (30., SHARED)];
/// Forests trained on the rows of the horizon alone.
const PLAIN: &str = "m40 old quiet recent weigh + m40 old quiet";
/// Half of them trained on the rows of all three horizons.
const SHARED: &str = "joint m40 old quiet recent weigh + joint m40 old quiet";

pub fn design(days: f64) -> Result<&'static str> {
    let found = FINAL.iter().find(|f| f.0 == days);
    Ok(found.ok_or("no design for this horizon")?.1)
}

/// The years that a sheet reports apart from the others.
#[derive(Clone, Copy)]
pub struct Years {
    /// First year held back.
    late: i64,
    /// The last year, reported alone.
    last: i64,
}
pub const REAL: Years = Years {
    late: 2014,
    last: 2026,
};
pub const DRY: Years = Years {
    late: 2008,
    last: 2013,
};

fn path(name: &str) -> std::path::PathBuf {
    crate::data::root().join(format!("research/soon/results/{name}.json"))
}
/// Where the numbers of a run go, unless it has been run.
pub fn file(days: f64, dry: bool) -> Result<std::path::PathBuf> {
    let path = path(&format!("{}{days}", if dry { "dry-" } else { "" }));
    if !dry && path.exists() {
        return Err(format!("{} exists. The final score is run once", path.display()).into());
    }
    Ok(path)
}

/// Forecasts under their names, at the same cells.
struct View<'a> {
    bench: &'a Bench,
    spots: Vec<Vec<Spot>>,
    counts: Vec<(&'static str, Counts)>,
}
type Keep<'a> = &'a dyn Fn(&Spot) -> bool;

impl View<'_> {
    fn of(&self, name: &str) -> &Counts {
        let found = self.counts.iter().find(|c| c.0 == name);
        &found.unwrap_or_else(|| panic!("no forecast {name}")).1
    }
    fn hits(&self, keep: Keep) -> usize {
        let all = self.spots.iter().flatten();
        all.filter(|s| s.event.is_some() && keep(s)).count()
    }
    /// Gain of one forecast over another in part of the cells, whose masses are
    /// scaled where only some of the earthquakes are kept.
    fn gain(&self, keep: Keep, scale: f64, pair: [&str; 2]) -> (usize, f64, [f64; 2]) {
        let (mut spots, mut x, mut y) = (vec![], vec![], vec![]);
        let [a, b] = pair.map(|name| self.of(name));
        for ((s, a), b) in self.spots.iter().zip(a).zip(b) {
            for ((s, a), b) in s.iter().zip(a).zip(b).filter(|v| keep(v.0 .0)) {
                spots.push(Spot {
                    mass: s.mass * scale,
                    ..s.clone()
                });
                x.push(*a);
                y.push(*b);
            }
        }
        gain(&self.bench.set.w.grid, &[&spots], &[&x], &[&y])
    }
    /// Every comparison and the totals for part of the cells.
    fn sheet(&self, keep: Keep, scale: f64) -> Value {
        let mut out = Map::new();
        for pair in PAIRS {
            let g = self.gain(keep, scale, pair);
            let of = json!({"n": g.0, "gain": g.1, "interval": g.2});
            out.insert(pair.join(" over "), of);
        }
        out.insert("recorded".into(), self.hits(keep).into());
        let total = |c: &Counts| -> f64 {
            let all = self.spots.iter().flatten().zip(c.iter().flatten());
            let some = all.filter(|v| keep(v.0));
            some.map(|(s, c)| scale * s.mass * c).sum()
        };
        let sums = self.counts.iter();
        let sums: Map<String, Value> = sums
            .map(|(name, c)| (name.to_string(), total(c).into()))
            .collect();
        out.insert("expected".into(), sums.into());
        out.into()
    }
}
const PAIRS: [[&str; 2]; 9] = [
    ["design", "next.md"],
    ["design", "live folded"],
    ["design", "live etas"],
    ["design", "its physics"],
    ["its physics", "lean"],
    ["its physics", "live etas"],
    ["next.md", "live folded"],
    ["next.md", "live etas"],
    ["live folded", "live etas"],
];
/// Comparisons made for each year alone.
const YEARLY: usize = 3;

fn within(a: i64, b: i64) -> impl Fn(&Spot) -> bool {
    move |s| (year(a)..year(b)).contains(&s.issue)
}

/// Score a design and write the sheet to `to`.
pub fn run(bench: &Bench, name: &str, years: Years, to: &std::path::Path) -> Result<()> {
    let days = bench.days;
    let (new, parts) = bench.design(name)?;
    let names: Vec<&str> = name.split(" + ").collect();
    let bare = |p: &str| -> String {
        let p = p.strip_prefix("joint ").unwrap_or(p);
        p.strip_suffix(", 20").unwrap_or(p).into()
    };
    let physics: Vec<Counts> = names.iter().map(|p| bench.physics(&bare(p))).collect();
    let mut live = [|s: &Spot| s.live, |s: &Spot| s.folded].map(|f| -> Counts {
        let tested = bench.spots[TESTED..].iter();
        tested.map(|w| w.iter().map(f).collect()).collect()
    });
    let far = dense::live(&bench.set, (&bench.spots, &bench.cells), days)?;
    live.iter_mut().zip(far).for_each(|(a, b)| a.extend(b));
    let [etas, folded] = live;
    let all = [
        ("live etas", etas),
        ("live folded", folded),
        ("next.md", bench.published()),
        ("lean", bench.physics("lean")),
        ("its physics", mean(&physics)),
        ("design", new),
    ];
    let near = |c: &Counts| c[..bench.cells.len()].to_vec();
    let views = [
        View {
            bench,
            spots: bench.spots[TESTED..].to_vec(),
            counts: all.iter().map(|(n, c)| (*n, near(c))).collect(),
        },
        View {
            bench,
            spots: bench.fresh(),
            counts: all.iter().map(|(n, c)| (*n, bench.moved(c))).collect(),
        },
    ];
    let mut report = Map::new();
    report.insert("days".into(), days.into());
    report.insert("design".into(), name.into());
    report.insert("forests".into(), (4 * SETS * parts).into());
    let Years { late, last } = years;
    let label = |a: i64, b: i64| match b - a {
        1 => format!("{a}"),
        _ => format!("{a}-{}", b - 1),
    };
    let ranges = [
        (2000, late),
        (late, last),
        (last, last + 1),
        (2000, last + 1),
    ];
    let size = |s: &Spot| s.event.map(|i| bench.set.w.all[i].mag);
    let large = |s: &Spot| size(s).is_none_or(|m| m >= 6.);
    let held = within(late, last);
    let some = |s: &Spot| held(s) && large(s);
    for (view, of) in views.iter().zip(["scored cells", "new cells"]) {
        let mut sheets = Map::new();
        for (a, b) in ranges {
            sheets.insert(label(a, b), view.sheet(&within(a, b), 1.));
        }
        let share = view.hits(&some) as f64 / view.hits(&held) as f64;
        let name = format!("{}, M6 and above", label(late, last));
        sheets.insert(name, view.sheet(&some, share));
        for pair in &PAIRS[..YEARLY] {
            let each: Vec<Value> = (2000..=last)
                .map(|y| {
                    let g = view.gain(&within(y, y + 1), 1., *pair);
                    json!({"year": y, "n": g.0, "gain": g.1, "interval": g.2})
                })
                .collect();
            sheets.insert(format!("years, {}", pair.join(" over ")), each.into());
        }
        report.insert(of.into(), sheets.into());
    }
    let fits = names.iter().map(|p| {
        let v = variant(&bare(p));
        let seen = bench.seen(&v);
        let each = (TRAINED..)
            .zip(&seen)
            .map(|(b, s)| json!({"start": first_year(b), "parameters": s.x, "pace": s.pace}));
        (v.name.to_string(), each.collect::<Vec<_>>().into())
    });
    report.insert("fits".into(), fits.collect::<Map<_, _>>().into());
    let report = Value::Object(report);
    if let Some(folder) = to.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(to, serde_json::to_string_pretty(&report)? + "\n")?;
    print(&report, years);
    if last == REAL.last {
        repeat(&report, days);
    }
    Ok(())
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn print(report: &Value, years: Years) {
    println!(
        "{} days: {}, {} forests",
        report["days"], report["design"], report["forests"]
    );
    for cells in ["scored cells", "new cells"] {
        let empty = Map::new();
        let sheets = report[cells].as_object().unwrap_or(&empty);
        for (name, sheet) in sheets.iter().filter(|s| s.1.is_object()) {
            println!("\n{name}, {cells}, {} recorded", sheet["recorded"]);
            for pair in PAIRS {
                let name = pair.join(" over ");
                let g = &sheet[&name];
                let [low, high] = [0, 1].map(|k| number(&g["interval"][k]));
                println!(
                    "  {name:34} {:+.4} [{low:+.4}, {high:+.4}]",
                    number(&g["gain"])
                );
            }
            let sums = sheet["expected"].as_object().unwrap_or(&empty);
            let text = |(k, v): (&String, &Value)| format!("{k} {:.0}", number(v));
            let sums: Vec<String> = sums.iter().map(text).collect();
            println!("  expected: {}", sums.join(", "));
        }
        for (name, list) in sheets.iter().filter(|s| s.1.is_array()) {
            let list = list.as_array().map_or(&[][..], Vec::as_slice);
            println!("\n{name}, {cells}");
            for five in list.chunks(5) {
                let text = |v: &Value| format!("{} {:+.4}", v["year"], number(&v["gain"]));
                println!("  {}", five.iter().map(text).collect::<Vec<_>>().join("  "));
            }
            let ahead = |from: i64, of: &dyn Fn(&Value) -> f64| {
                let some = list.iter().filter(|v| v["year"].as_i64() >= Some(from));
                format!(
                    "{} of {}",
                    some.clone().filter(|v| of(v) > 0.).count(),
                    some.count()
                )
            };
            let clear = |v: &Value| number(&v["interval"][0]);
            for (from, word) in [(2000, "all years"), (years.late, "held back")] {
                println!(
                    "  {word}: ahead in {}, clearly in {}",
                    ahead(from, &|v| number(&v["gain"])),
                    ahead(from, &clear)
                );
            }
        }
    }
}
/// What the dry run of a design found, if there was one.
fn rehearsal(days: f64, design: &str) -> Option<Value> {
    let text = std::fs::read(path(&format!("dry-{days}"))).ok()?;
    let dry: Value = serde_json::from_slice(&text).ok()?;
    (dry["design"] == design).then_some(dry)
}
/// A final run scores 2000-2013 again. Say whether it finds what the dry run did.
fn repeat(report: &Value, days: f64) {
    let Some(dry) = rehearsal(days, report["design"].as_str().unwrap_or("")) else {
        return println!("\nno dry run of this design to compare 2000-2013 with");
    };
    let mut most: f64 = 0.;
    for cells in ["scored cells", "new cells"] {
        for pair in PAIRS {
            let of = |v: &Value| number(&v[cells]["2000-2013"][&pair.join(" over ")]["gain"]);
            most = most.max((of(&dry) - of(report)).abs());
        }
    }
    println!("\n2000-2013 differs from the dry run by at most {most:.1e}");
}

/// Check that what `final` reads is in place, without a look at anything it
/// scores: only the windows before 2014 are compared.
pub fn ready(days: f64) -> Result<()> {
    let say = |what: &str, ok: bool| println!("  {}  {what}", if ok { "yes" } else { "NO " });
    println!("{days} days: {}", design(days)?);
    say("not run yet", file(days, false).is_ok());
    say("a dry run of it", rehearsal(days, design(days)?).is_some());
    let root = crate::data::root();
    let names: Vec<String> = std::fs::read_dir(root.join(".cache/next"))?
        .filter_map(|f| f.ok()?.file_name().into_string().ok())
        .collect();
    let has = |start: &str| names.iter().any(|n| n.starts_with(start));
    let years = |from: i64| (from..=2026).step_by(2);
    for (what, from) in [("lean", 1996), ("four forests, 20 features-lean", 2000)] {
        let all = years(from).all(|y| has(&format!("{what}-{days}-{y}-")));
        say(&format!("{what} for every window through 2026"), all);
    }
    let live = |y: i64| root.join(format!(".cache/outlook/windows/{y}/outlook-model.json"));
    say(
        "the live model of every window",
        years(2000).all(|y| live(y).exists()),
    );
    // The same cells through the window of 2012.
    let set = Setup::new(2012, false)?;
    let least = set.little.last().map_or(0., |e| e.time);
    say(
        "small earthquakes to the end of the record",
        least > last() - 2.,
    );
    let [few, many] = [2012, 2026].map(|y| old::<Vec<Vec<Spot>>>(&format!("spots-{days}-{y}")));
    let same = few.zip(many).is_some_and(|(few, many)| {
        let key = |s: &Spot| (s.cell, s.issue.to_bits(), s.event);
        let off = |a: f64, b: f64| (a - b).abs() > 1e-9 * b.abs();
        many.len() == 18
            && few.iter().zip(&many).all(|(a, b)| {
                let far = |(a, b): (&Spot, &Spot)| {
                    key(a) != key(b) || off(a.mass, b.mass) || off(a.folded, b.folded)
                };
                a.len() == b.len() && !a.iter().zip(b).any(far)
            })
    });
    say("the same scored cells before 2014", same);
    // `final` works out the regional maps through 2026 itself. More windows must
    // leave those of earlier ones alone.
    let few = Setup::new(2008, false)?;
    let far = |a: &[f64], b: &[f64]| a.iter().zip(b).any(|(a, b)| (a - b).abs() > 1e-9);
    let mut maps = few.maps.iter().zip(&set.maps);
    let same = !far(&few.early, &set.early) && !maps.any(|(a, b)| far(&a.region, &b.region));
    say("regional maps that later windows do not change", same);
    Ok(())
}
