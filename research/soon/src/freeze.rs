//! Save the design as a forecast fixed in advance, for the 2027 test.
//!
//! `soon freeze <days>` fits it as it stood before 2024, before 2026 and today.
//! Each starts its level correction from the forecasts of the one before. The
//! second is kept in .cache/soon/2026 for a rehearsal and the last in
//! research/soon/2027. The first two are compared with the study's own forecasts
//! at the cells that it drew. frozen.rs issues what is saved here.
use crate::data::Result;
use crate::dense::READ;
use crate::fold::Row;
use crate::frozen::{self, Forests, Frozen, Issued, Part};
use crate::held;
use crate::joint::{self, Horizon, Trial};
use crate::learn::F;
use crate::mix::{physics, variant, SETS};
use crate::study::HORIZONS;
use crate::trial::{
    first_year, kept, look, merged, old, rows, Fitted, Seen, Setup, Spot, Variant, Way, LEVEL,
    SMALL, TESTED, TRAINED,
};
use curved_patches::parallel;
use std::path::Path;
use std::sync::Arc;

/// First year of the study's last window.
const UNTIL: i64 = 2026;
const FOLDER: &str = "research/soon/2027";
const REHEARSAL: &str = ".cache/soon/2026";
const LOCK: &str = "research/protocol-soon-2027.lock.json";

/// Once its protocol is frozen, the forecast under test must stay as it is.
fn unlocked(lock: &Path) -> Result<()> {
    if lock.exists() {
        let name = lock.display();
        return Err(format!(
            "{name} exists, so the 2027 test is frozen. `soon freeze` would write over the forecast that it tests"
        )
        .into());
    }
    Ok(())
}

/// The scored cells of the study.
fn drawn(days: f64) -> Result<Vec<Vec<Spot>>> {
    let found = old(&format!("spots-{days}-{UNTIL}"));
    Ok(found.ok_or("run `next final` first")?)
}

/// One part of the design with what its forests learn from.
struct Source {
    v: Variant,
    days: f64,
    /// Physics and rows of each window from `TRAINED` on. The last is empty.
    seen: Vec<Seen>,
    rows: Vec<Vec<Row>>,
    /// The same for every time window where forests share rows, or none, and how
    /// well forests of each size did in every window but the first.
    all: Vec<Horizon>,
    trials: Vec<Trial>,
}
impl Source {
    fn new(set: &Setup, spots: &[Vec<Spot>], v: Variant, days: f64, joint: bool) -> Result<Self> {
        let learned = |spots: &[Vec<Spot>], seen: &[Seen]| -> Vec<Vec<Row>> {
            let each = seen.iter().zip(&spots[TRAINED..]);
            each.map(|(v, s)| rows(s, &v.count, &v.features)).collect()
        };
        // The study never fitted the last window. Alone it gets every thread.
        for v in v.like.map(variant).iter().chain([&v]) {
            look(set, spots, v, days, spots.len() - 1);
        }
        let seen = physics(set, spots, &v, days);
        let mut out = Self {
            rows: learned(spots, &seen),
            days,
            seen,
            all: vec![],
            trials: vec![],
            v,
        };
        if joint {
            for h in HORIZONS {
                let spots = drawn(h)?;
                let seen = physics(set, &spots, &out.v, h);
                out.all.push(Horizon {
                    days: h,
                    rows: learned(&spots, &seen),
                    also: vec![],
                });
            }
            let which = out.which();
            let one = |o: usize| {
                let year = first_year(o + TRAINED);
                let name = format!("joint trials-{}-{days}-{year}-{UNTIL}", out.v.name);
                kept(&name, || joint::attempt(&out.all, which, o))
            };
            out.trials = (1..out.all[which].rows.len()).map(one).collect();
        }
        Ok(out)
    }
    fn which(&self) -> usize {
        let found = self.all.iter().position(|h| h.days == self.days);
        found.expect("1, 7 or 30 days")
    }
    /// What the study's own forests made of the physics at its drawn cells.
    fn study(&self, b: usize) -> Result<Vec<f64>> {
        let (name, days, year) = (self.v.name, self.days, first_year(b));
        let physics = &self.seen[b - TRAINED].count;
        if self.all.is_empty() {
            let mut mean = vec![0.; physics.len()];
            for s in 0..SETS {
                let other = match 1000 * s {
                    0 => String::new(),
                    seed => format!(", trees {seed}"),
                };
                let size = physics.len();
                let of = format!("four forests, {F} features-{name}{other}-{days}-{year}-{size}");
                let c: Vec<f64> = old(&of).ok_or("run final first")?;
                let all = mean.iter_mut().zip(c);
                all.for_each(|(a, c)| *a += c / SETS as f64);
            }
            return Ok(mean);
        }
        let of = format!("{READ} at {days}, joint, 16 forests-{name}-{UNTIL}");
        let logs: Vec<Vec<Vec<f64>>> = old(&of).ok_or("run final first")?;
        // Readings at new cells follow those at the drawn ones.
        let logs = logs[self.which()][b - TESTED].iter();
        Ok(physics.iter().zip(logs).map(|(c, l)| c * l.exp()).collect())
    }
}

/// The forests of every part, trained on the windows before `b`.
fn forests(parts: &[Source], b: usize) -> Vec<Forests> {
    let o = b - TRAINED;
    let one = |p: &Source| Forests::Joint(joint::groves(&p.all, p.which(), o, &p.trials[..o - 1]));
    if !parts[0].all.is_empty() {
        return parts.iter().map(one).collect();
    }
    let jobs: Vec<(usize, u64)> = (0..parts.len())
        .flat_map(|p| (0..SETS as u64).map(move |s| (p, 1000 * s)))
        .collect();
    let found = parallel::map(&jobs, |&(p, seed)| {
        match Fitted::new(Way::Trees(F, 4), &parts[p].rows, o, seed) {
            Fitted::Trees(grove) => grove,
            Fitted::Folds(_) => unreachable!("trees were asked for"),
        }
    });
    let mut found = found.into_iter();
    let mut sets = || Forests::Own(found.by_ref().take(SETS).collect());
    parts.iter().map(|_| sets()).collect()
}

pub fn run(days: f64, note: &dyn Fn(&str)) -> Result<()> {
    let root = crate::data::root();
    let lock = root.join(LOCK);
    unlocked(&lock)?;
    let names: Vec<&str> = held::design(days)?.split(" + ").collect();
    let bare: Vec<&str> = names
        .iter()
        .map(|n| n.trim_start_matches("joint "))
        .collect();
    let shared = names.iter().filter(|n| n.starts_with("joint ")).count();
    if ![0, names.len()].contains(&shared) {
        return Err("either every part shares forests between time windows or none does".into());
    }
    let mut spots = drawn(days)?;
    spots.push(vec![]);
    let set = Setup::new(UNTIL, true)?;
    note("setup");
    let mut parts = vec![];
    for v in frozen::variants(&bare)? {
        parts.push(Source::new(&set, &spots, v, days, shared > 0)?);
        note("physics of a part");
    }
    let v = &parts[0].v;
    let other = merged(&set, v);
    let book = other.as_ref().unwrap_or(&set.book);
    let maps = set.maps_for(v);
    note("maps");
    let now = spots.len() - 1;
    let mut ledger = vec![];
    for b in [now - 2, now - 1, now] {
        let grown = forests(&parts, b);
        let part = |(p, forests): (&Source, Forests)| -> Result<Part> {
            let seen = &p.seen[b - TRAINED];
            Ok(Part {
                variant: p.v.name.into(),
                x: seen.vector(),
                pace: seen.pace.ok_or("the chosen design learns")?,
                forests,
            })
        };
        let f = Frozen {
            days,
            through: set.starts[b],
            windows: set.starts[..b].to_vec(),
            early: set.early,
            parts: parts.iter().zip(grown).map(part).collect::<Result<_>>()?,
            ledger: std::mem::take(&mut ledger),
        };
        // What a file gives back is what will be tested.
        let f: Frozen = serde_json::from_slice(&serde_json::to_vec(&f)?)?;
        let grid = &set.w.grid;
        let m = Arc::new(frozen::unpack(&frozen::pack(&maps[b]), grid.len())?);
        note("forests");
        if b < now {
            println!("{days} days, the window from {}", first_year(b));
            let (start, end) = (set.starts[b], set.ends[b]);
            let when = (start, end, end - LEVEL.days);
            let out = frozen::issue(book, grid, &maps, &m, &f, when)?;
            note("issued");
            compare(&spots[b], &parts, &f, b, &out)?;
            ledger = out.ledger;
        }
        let from = [SMALL, crate::old::FILE].map(|p| root.join(p));
        let from = [from[0].as_path(), from[1].as_path()];
        if b == now - 1 {
            frozen::save(&root.join(REHEARSAL), &f, &m, from)?;
        } else if b == now {
            unlocked(&lock)?;
            frozen::save(&root.join(FOLDER), &f, &m, from)?;
        }
    }
    Ok(())
}

/// Compare a saved forecast with the study's own at the cells that it drew.
fn compare(spots: &[Spot], parts: &[Source], f: &Frozen, b: usize, out: &Issued) -> Result<()> {
    let mut all = vec![];
    for ((p, part), issued) in parts.iter().zip(&f.parts).zip(&out.counts[1..]) {
        let seen = &p.seen[b - TRAINED];
        let study = p.study(b)?;
        // The forests alone, where the study read them, in every issue.
        let up = part.forests.factors(&seen.features, f.days);
        let again = seen.count.iter().zip(&up).map(|(c, up)| c * up);
        println!("  {}", p.v.name);
        say("forests at the study's features", again.zip(&study));
        agree("physics", spots, &seen.count, out, &issued[0]);
        agree("with forests", spots, &study, out, &issued[1]);
        all.push([seen.count.clone(), study]);
    }
    let mean = |stage: usize| -> Vec<f64> {
        let one = |i: usize| all.iter().map(|p| p[stage][i]).sum::<f64>() / all.len() as f64;
        (0..spots.len()).map(one).collect()
    };
    println!("  the average, before its level");
    agree("physics", spots, &mean(0), out, &out.counts[0][0]);
    agree("with forests", spots, &mean(1), out, &out.counts[0][1]);
    let sum = |a: [f64; 2], v: &[f64; 3]| [a[0] + v[1], a[1] + v[2]];
    let [got, due] = out.ledger.iter().fold([0.; 2], sum);
    println!(
        "  {} issues, {got} recorded, {due:.1} expected",
        out.starts.len()
    );
    Ok(())
}
/// The same for one set of counts, at the issues that were made again.
fn agree(name: &str, spots: &[Spot], study: &[f64], out: &Issued, counts: &[Vec<f32>]) {
    let at = |s: &Spot| out.starts.iter().position(|v| *v == s.issue);
    let each = spots.iter().zip(study);
    let each = each.filter_map(|(s, c)| Some((f64::from(counts[at(s)?][s.cell]), c)));
    say(name, each);
}
fn say<'a>(name: &str, pairs: impl Iterator<Item = (f64, &'a f64)>) {
    let mut off: Vec<f64> = pairs.map(|(a, b)| (a / b).ln().abs()).collect();
    off.sort_by(f64::total_cmp);
    println!(
        "    {name}: {} of {} drawn cells agree within 0.01%, largest gap {:.1e} in the log",
        off.partition_point(|v| *v < 1e-4),
        off.len(),
        off.last().copied().unwrap_or(0.)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_written_over_once_the_protocol_is_frozen() {
        let path = std::env::temp_dir().join(format!("soon-lock-{}.json", std::process::id()));
        assert!(unlocked(&path).is_ok());
        std::fs::write(&path, "{}").unwrap();
        let said = unlocked(&path).unwrap_err().to_string();
        assert!(said.contains("the 2027 test is frozen"), "{said}");
        std::fs::remove_file(path).unwrap();
    }
}
