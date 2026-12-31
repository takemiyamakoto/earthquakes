//! A first-week forecast that knows which reports are still on their way. See
//! PLAN.md and notes.md.
//!
//! The design is that of docs/soon.md. Here every report is hidden until it was
//! listed (known.rs), sequences are judged by what should be listed by then
//! (learn.rs), and the pace and forests are trained on such records (arms.rs).
//! `dev`, `dry` and `final` score the arms (sheet.rs), and check.rs holds the
//! checks on the real catalog.
//!
//! ../soon and the 2027 tests are frozen. Their modules are read or were copied
//! from there and are not edited for this crate's sake.
mod arms;
mod check;
#[allow(dead_code)]
#[path = "../../atlas/src/choice.rs"]
mod choice;
#[allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
mod engine;
#[allow(dead_code)]
#[path = "../../atlas/src/etas.rs"]
mod etas;
#[allow(dead_code)]
#[path = "../../atlas/src/features.rs"]
mod features;
#[allow(dead_code)]
#[path = "../../outlook/src/fold.rs"]
mod fold;
mod gap;
#[allow(dead_code)]
#[path = "../../atlas/src/geo.rs"]
mod geo;
#[allow(dead_code)]
#[path = "../../../model/src/geometry.rs"]
mod geometry;
#[allow(dead_code)]
#[path = "../../atlas/src/grid.rs"]
mod grid;
mod known;
mod learn;
mod level;
mod old;
#[allow(dead_code)]
#[path = "../../atlas/src/places.rs"]
mod places;
#[allow(dead_code)]
#[path = "../../outlook/src/publish.rs"]
mod publish;
#[allow(dead_code)]
#[path = "../../outlook/src/reference.rs"]
mod reference;
#[allow(dead_code)]
#[path = "../../atlas/src/score.rs"]
mod score;
#[allow(dead_code)]
#[path = "../../atlas/src/sequences.rs"]
mod sequences;
mod sharp;
mod sheet;
#[allow(dead_code)]
#[path = "../../outlook/src/space.rs"]
mod space;
#[allow(dead_code)]
#[path = "../../outlook/src/study.rs"]
mod study;
mod trees;
mod trial;
#[allow(dead_code)]
#[path = "../../atlas/src/world.rs"]
mod world;

use arms::{Arm, Bench, ARMS};
use data::Result;
use known::{Listing, Shares};
use std::sync::Arc;
use trial::{Given, Setup};

/// The row type expected by the original hierarchy code in model/src.
#[derive(Clone)]
pub struct Event {
    pub point: [f64; 3],
    #[allow(dead_code)]
    pub depth: f64,
}

const DELAYS: &str = ".cache/late/delays";
const USAGE: &str = "usage: late dev|dry|final|same|cut|cutall|level|rebuilt <days> [name=<name>] \
    [listed=<file>] [shares=<file>] [ahead=<days>] [finished] [from=<folder>] [arms or dates]";
/// The real run reads these and no others. The years after its first table of
/// shares get their own, which knows no delay of 2026.
const DRAW: &str = "listed-1.csv";
const SHARES: [&str; 2] = ["shares-2000.json", "shares-2026.json"];
/// The first with its size classes in reverse, as a control. See AMENDMENT-2.md.
const WRONG: &str = "shares-wrong.json";

fn main() -> Result<()> {
    let clock = std::time::Instant::now();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [task, days, more @ ..] = &args[..] else {
        return Err(USAGE.into());
    };
    let (task, last) = (task.as_str(), task == "final");
    let days: f64 = days.parse().map_err(|_| USAGE)?;
    let known = "dev|dry|final|same|cut|cutall|level|rebuilt";
    if !known.split('|').any(|t| t == task) {
        return Err(USAGE.into());
    }
    let whole = last || task == "dry";
    if whole && !more.is_empty() {
        return Err("dry and final take no options".into());
    }
    let option = |name: &str| {
        let name = format!("{name}=");
        more.iter().find_map(|a| a.strip_prefix(&name))
    };
    let rest: Vec<&str> = more
        .iter()
        .map(String::as_str)
        .filter(|a| !a.contains('=') && *a != "finished")
        .collect();
    let file = |name: &str| data::root().join(DELAYS).join(name);
    let shares = |name: &str| Shares::read(&file(name)).map(Arc::new);
    let given = if task == "same" {
        check::prompt()
    } else {
        let ahead = option("ahead").map_or(Ok(0.), str::parse);
        let listing = option("listed").or(whole.then_some(DRAW));
        let first = option("shares").or(whole.then_some(SHARES[0]));
        Given {
            listing: Arc::new(match listing {
                Some(name) => Listing::read(&file(name), ahead.map_err(|_| USAGE)?)?,
                None => Listing::default(),
            }),
            shares: first.map(shares).transpose()?,
            finished: more.iter().any(|a| a == "finished"),
            replay: false,
        }
    };
    let name = option("name").map_or(String::new(), |n| format!("-{n}"));
    let to = data::root().join(format!("research/late/results/{task}-{days}{name}.json"));
    if last && to.exists() {
        return Err(format!("{} exists. This is scored once", to.display()).into());
    }
    let until = if last { 2026 } else { 2012 };
    let set = Setup::new(until, given)?;
    eprintln!("{:6.1} s  tables and maps", clock.elapsed().as_secs_f64());
    let mut bench = Bench::new(set, days, until);
    sheet::allowed(&bench.spots, last)?;
    match task {
        "same" => check::same(&bench)?,
        "cut" | "cutall" => check::cut(&bench, &rest, task == "cutall")?,
        "level" => check::level(&bench, &rest)?,
        "rebuilt" => check::rebuilt(&bench, option("from").ok_or(USAGE)?.as_ref(), &rest)?,
        _ => {
            let some = |a: &Arm| rest.is_empty() || rest.contains(&a.name().as_str());
            let arms: Vec<Arm> = ARMS.into_iter().filter(some).collect();
            let two: Vec<(i64, i64)> = (2000..2014).step_by(2).map(|y| (y, y + 2)).collect();
            let (parts, later) = match task {
                "dev" => {
                    let parts = vec![(2000, 2014), (2000, 2008), (2008, 2014)];
                    ([parts, two].concat(), None)
                }
                // 2012 and 2013 stand in for 2026.
                "dry" => (vec![(2000, 2012), (2012, 2014)], Some(2012)),
                _ => (vec![(2014, 2026), (2026, 2027)], Some(2026)),
            };
            let later = later.map(|y| shares(SHARES[1]).map(|s| (y, s)));
            let wrong = whole.then(|| shares(WRONG)).transpose()?;
            let found = sheet::run(&mut bench, &arms, &parts, later.transpose()?, wrong, last)?;
            if let Some(folder) = to.parent() {
                std::fs::create_dir_all(folder)?;
            }
            std::fs::write(&to, serde_json::to_string_pretty(&found)? + "\n")?;
            sheet::print(&found);
            if task == "dev" {
                for cells in ["new cells", "scored cells"] {
                    let arm = sheet::choose(&found, "2000-2013", cells);
                    let name = arm.map_or("none".into(), Arm::name);
                    println!("the plan's rule on the {cells} chooses {name}");
                }
            }
        }
    }
    println!("{:.1} s", clock.elapsed().as_secs_f64());
    Ok(())
}
