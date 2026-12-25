//! The commands that score sky signals. See docs/sky.md.
use crate::data::{root, year, Result};
use crate::gain::Gain;
use crate::rule::{judge, Case, Verdict, DAYS, PLACEBOS};
use crate::signals::{Family, Sky};
use crate::trial::{
    combine, forecast, outcome, raw, wanted, warm, write, Counts, Design, Idea, Outcome, Part,
    Sheets, Spot, Stage, World, EARLY,
};
use curved_patches::parallel;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// Seeds of the forests that carry no signal, counted from the finished design's.
const SEEDS: [u64; 3] = [1000, 2000, 3000];

/// Gains over the live ETAS on 2000-2013 that docs/next.md reports for the
/// finished design, and for its forests before the level correction.
fn reported(days: f64) -> [f64; 2] {
    match days as i64 {
        1 => [0.130, 0.122],
        7 => [0.096, 0.085],
        _ => [0.062, 0.046],
    }
}

/// The finished design from the cache alone, against the live ETAS.
fn faithful(world: &World) -> Result<serde_json::Value> {
    let (live, forests) = (world.live(), world.forests());
    let mut out = vec![];
    println!("{} days, against the live ETAS on 2000-2013", world.days);
    for ((name, counts), want) in [
        ("finished design", world.finished()),
        ("its forests, no level correction", forests),
    ]
    .into_iter()
    .zip(reported(world.days))
    {
        let g = world.gain(&counts, &live);
        let same = (g.gain - want).abs() < 0.0005 + 1e-9;
        println!(
            "  {name:34} n {} {}  docs/next.md {want:+.3}: {}",
            g.n,
            g.show(),
            if same { "agrees" } else { "DIFFERS" }
        );
        out.push(json!({"name": name, "score": g, "reported": want, "agrees": same}));
        if !same {
            return Err("the finished design is not reproduced, so nothing else means much".into());
        }
    }
    Ok(out.into())
}

/// Fit the finished design's forests again and compare with the cache.
///
/// One count of 28,749 in the 2006 window at 30 days moves, by 0.8%. The cached forests
/// grew from spots that were still in memory, and serde_json's quick parser reads some
/// numbers back one unit in the last place away. A value that sits on the edge of a bin
/// then falls on its other side. With spots read exactly, and the lean counts read as they
/// were then, all 21 windows match to the last bit.
fn check(days: f64) -> Result<()> {
    let world = World::open(Stage::Dev, days)?;
    let cached = faithful(&world)?;
    let clock = std::time::Instant::now();
    let known = Design::forests(vec![], 0);
    let sheets = Sheets::default();
    warm(&world, &sheets, std::slice::from_ref(&known));
    let again = raw(&world, &sheets, &known);
    let mut rows = vec![];
    for (w, new) in world.windows[EARLY..].iter().zip(&again) {
        let off = w.forest.iter().zip(new).map(|(a, b)| (b / a - 1.).abs());
        let moved = off.clone().filter(|v| *v > 1e-12).count();
        let off = off.fold(0., f64::max);
        println!(
            "  forests from {} fitted again: {} counts, {moved} moved, largest relative difference {off:.2e}",
            w.start,
            new.len()
        );
        rows.push(json!({
            "start": w.start, "counts": new.len(), "moved": moved, "largest_difference": off,
        }));
    }
    let new = world.gain(&world.level(&again), &world.finished());
    println!("  fitted again, over the finished design: {}", new.show());
    eprintln!("{:.0} s", clock.elapsed().as_secs_f64());
    write(
        &format!("check-{days}.json"),
        &json!({
            "days": days, "against_live": cached, "refitted": rows,
            "refitted_over_finished": new,
        }),
    )
}

#[derive(Serialize, Deserialize)]
struct Missing {
    family: String,
    sky: String,
    /// Share of values without a record, over rows and signals.
    training: f64,
    scored: f64,
    /// The signal with the largest share among scored rows.
    worst: String,
    worst_scored: f64,
}

fn missing(world: &World, sheets: &Sheets, family: Family, sky: Sky) -> Missing {
    let tables = sheets.of(family, sky);
    let last = tables.len() - 1;
    let share = |ids: std::ops::Range<usize>, k: Option<usize>| {
        let (mut gone, mut all) = (0_usize, 0_usize);
        for t in &tables[ids] {
            for (i, v) in t.values.iter().enumerate() {
                if k.is_none_or(|k| i % t.width == k) {
                    all += 1;
                    gone += usize::from(v.is_nan());
                }
            }
        }
        gone as f64 / all as f64
    };
    assert_eq!(tables.len(), world.windows.len());
    let scored = EARLY..tables.len();
    let (worst, name) = family
        .features()
        .iter()
        .enumerate()
        .map(|(k, f)| (share(scored.clone(), Some(k)), f.name))
        .fold((-1., ""), |a, b| if b.0 > a.0 { b } else { a });
    Missing {
        family: family.name().into(),
        sky: sky.label(family),
        training: share(0..last, None),
        scored: share(scored, None),
        worst: name.into(),
        worst_scored: worst,
    }
}

#[derive(Serialize, Deserialize)]
struct Report {
    days: f64,
    years: String,
    rival: String,
    against_live: serde_json::Value,
    missing: Vec<Missing>,
    outcomes: Vec<Outcome>,
}

/// The real gain first, then its rank among the placebos and their gains.
fn line(name: &str, group: &[&Outcome]) -> String {
    let real = group.iter().find(|o| o.sky == "real" || o.sky == "none");
    let Some(real) = real else {
        return format!("  {name:22} no real sky");
    };
    let others: Vec<f64> = group
        .iter()
        .filter(|o| o.sky != real.sky)
        .map(|o| o.score.gain)
        .collect();
    let rank = if others.len() == PLACEBOS {
        let above = others.iter().filter(|v| **v >= real.score.gain).count();
        format!("rank {} of 7", 1 + above)
    } else {
        String::new()
    };
    let list: Vec<String> = others.iter().map(|v| format!("{v:+.5}")).collect();
    format!(
        "  {name:22} {} {rank}  {}",
        real.score.show(),
        list.join(" ")
    )
}

fn betas(o: &Outcome) {
    let Some(first) = o.tilts.first() else { return };
    let starts: Vec<String> = o.tilts.iter().map(|f| format!("{:>8}", f.start)).collect();
    println!("      beta before {:21}{}", "", starts.join(""));
    for (k, name) in first.signals.iter().enumerate() {
        let list: Vec<String> = o
            .tilts
            .iter()
            .map(|f| format!("{:+8.4}", f.beta[k]))
            .collect();
        let error = o.tilts.last().map_or(0., |f| f.error[k]);
        println!("        {name:29}{}  +- {error:.4}", list.join(""));
    }
}

/// Words that choose steps of `sky dev`. Anything else must be a family.
const STEPS: [&str; 5] = ["singles", "tilts", "forests", "real", "seeds"];

fn dev(days: f64, words: &[&str]) -> Result<()> {
    let clock = std::time::Instant::now();
    let note = |s: &str| eprintln!("{:7.1} s  {s}", clock.elapsed().as_secs_f64());
    for w in words {
        if !STEPS.contains(w) && Family::named(w).is_none() {
            return Err(format!("{w} is neither a family nor one of {STEPS:?}").into());
        }
    }
    let named: Vec<Family> = words.iter().filter_map(|w| Family::named(w)).collect();
    let families: Vec<Family> = Family::ALL
        .into_iter()
        .filter(|f| named.is_empty() || named.contains(f))
        .collect();
    let all = !words.iter().any(|w| STEPS.contains(w));
    let want = |s: &str| all || words.contains(&s);
    let world = World::open(Stage::Dev, days)?;
    let against_live = faithful(&world)?;
    let pairs: Vec<(Family, Sky)> = families
        .iter()
        .flat_map(|f| Sky::ALL.map(|s| (*f, s)))
        .collect();
    let sheets = Sheets::new(&world, &pairs)?;
    note("signals");
    let gone: Vec<Missing> = parallel::map(&pairs, |&(f, s)| missing(&world, &sheets, f, s));
    println!("\nShare of values that are missing: training rows of 1996-2011, scored rows of 2000-2013, worst signal there");
    for m in &gone {
        println!(
            "  {:9} {:11} {:.4} {:.4}  {} {:.4}",
            m.family, m.sky, m.training, m.scored, m.worst, m.worst_scored
        );
    }
    let rival = world.finished();
    let score = |jobs: &[(String, String, Design)]| -> Vec<Outcome> {
        parallel::map(jobs, |(idea, sky, d)| {
            outcome(&world, &sheets, (idea, sky), d, &rival)
        })
    };
    let mut outcomes: Vec<Outcome> = vec![];
    let show = |title: &str, found: &[Outcome], beta: bool, sorted: bool| {
        println!("\n{title}");
        let mut names: Vec<&str> = vec![];
        for o in found {
            if !names.contains(&o.idea.as_str()) {
                names.push(&o.idea);
            }
        }
        let group = |n: &str| -> Vec<&Outcome> { found.iter().filter(|o| o.idea == n).collect() };
        if sorted {
            let real = |n: &str| group(n).first().map_or(0., |o| o.score.gain);
            names.sort_by(|a, b| real(b).total_cmp(&real(a)));
        }
        for n in names {
            let g = group(n);
            println!("{}", line(n, &g));
            if beta {
                betas(g[0]);
            }
        }
    };
    if want("singles") {
        let mut jobs = vec![];
        for &(family, sky) in &pairs {
            for (k, f) in family.features().iter().enumerate() {
                let part = Part {
                    family,
                    sky,
                    only: Some(k),
                };
                let name = format!("{}/{}", family.name(), f.name);
                jobs.push((name, sky.label(family), Design::tilt(part)));
            }
        }
        let found = score(&jobs);
        show(
            "One signal alone as a tilt, over the finished design, best first. Then its placebos.",
            &found,
            false,
            true,
        );
        outcomes.extend(found);
        note("single tilts");
    }
    if want("tilts") {
        let jobs: Vec<_> = pairs
            .iter()
            .map(|&(f, sky)| {
                let d = Design::tilt(Part::whole(f, sky));
                (f.name().to_string(), sky.label(f), d)
            })
            .collect();
        let found = score(&jobs);
        show(
            "A family's signals as one tilt, over the finished design. Then its placebos.",
            &found,
            true,
            false,
        );
        outcomes.extend(found);
        note("family tilts");
    }
    if want("forests") || words.contains(&"real") {
        let skies = if words.contains(&"real") {
            1
        } else {
            Sky::ALL.len()
        };
        let jobs: Vec<_> = Sky::ALL[..skies]
            .iter()
            .flat_map(|&sky| families.iter().map(move |&f| (f, sky)))
            .map(|(f, sky)| {
                let d = Design::forests(vec![Part::whole(f, sky)], 0);
                (f.name().to_string(), sky.label(f), d)
            })
            .collect();
        let designs: Vec<Design> = jobs.iter().map(|j| j.2.clone()).collect();
        warm(&world, &sheets, &designs);
        let found = score(&jobs);
        show(
            "Forests with a family's signals, over the finished design. Then its placebos.",
            &found,
            false,
            false,
        );
        outcomes.extend(found);
        note("forests");
    }
    if want("seeds") {
        let jobs: Vec<_> = SEEDS
            .iter()
            .map(|&s| {
                let d = Design::forests(vec![], s);
                (format!("seed +{s}"), "none".to_string(), d)
            })
            .collect();
        let designs: Vec<Design> = jobs.iter().map(|j| j.2.clone()).collect();
        warm(&world, &sheets, &designs);
        let found = score(&jobs);
        show(
            "Forests on the 20 known features with other seeds, over the finished design",
            &found,
            false,
            false,
        );
        outcomes.extend(found);
        note("seeds");
    }
    if !words.is_empty() {
        println!("\nOnly part of the study, so nothing was written");
        return Ok(());
    }
    write(
        &format!("dev-{days}.json"),
        &Report {
            days,
            years: "2000-2013".into(),
            rival: "the finished design of docs/next.md".into(),
            against_live,
            missing: gone,
            outcomes,
        },
    )
}

/// The two tests for every idea, from the files that `sky dev` wrote.
fn rule() -> Result<Vec<(Idea, Case, Verdict)>> {
    let reports: Vec<Report> = DAYS
        .iter()
        .map(|d| {
            let path = root().join(format!("research/sky/results/dev-{d}.json"));
            let text = std::fs::read(&path)
                .map_err(|e| format!("{}: {e}. Run `sky dev {d}` first", path.display()))?;
            Ok(serde_json::from_slice(&text)?)
        })
        .collect::<Result<_>>()?;
    let mut out = vec![];
    for idea in Idea::all() {
        let group = |r: &Report| -> Vec<Outcome> {
            let mine = |o: &&Outcome| o.idea == idea.family.name() && o.way == idea.way();
            r.outcomes.iter().filter(mine).cloned().collect()
        };
        let sets: Vec<Vec<Outcome>> = reports.iter().map(group).collect();
        let of = |k: usize| -> Result<Gain> {
            let real = sets[k].iter().find(|o| o.sky == "real");
            Ok(real.ok_or("an idea was not scored")?.score)
        };
        let case = Case {
            real: [of(0)?, of(1)?, of(2)?],
            placebos: [0, 1, 2].map(|k| {
                let others = sets[k].iter().filter(|o| o.sky != "real");
                others.map(|o| o.score.gain).collect()
            }),
        };
        let v = judge(&case);
        out.push((idea, case, v));
    }
    Ok(out)
}

fn verdicts() -> Result<()> {
    let found = rule()?;
    println!("Gain over the finished design on 2000-2013, nats per event. Both 95% ranges.");
    let mut rows = vec![];
    for (idea, case, v) in &found {
        let word = |b: Option<bool>| b.map_or("open", |b| if b { "pass" } else { "FAIL" });
        println!(
            "\n{:9} {:8} first test {}, second {}, verdict {}: {}",
            idea.family.name(),
            idea.way(),
            word(Some(v.first)),
            v.second
                .map_or("not reached", |b| if b { "pass" } else { "FAIL" }),
            word(v.pass),
            v.why
        );
        for k in 0..3 {
            let list: Vec<String> = case.placebos[k]
                .iter()
                .map(|g| format!("{g:+.5}"))
                .collect();
            let rank = v.rank[k].map_or("-".into(), |r| r.to_string());
            println!(
                "  {:2} days {}  rank {rank} of 7 | {}",
                DAYS[k],
                case.real[k].show(),
                list.join(" ")
            );
        }
        rows.push(json!({
            "family": idea.family.name(), "way": idea.way(), "days": DAYS,
            "scores": case.real, "placebos": case.placebos, "verdict": v,
        }));
    }
    let mean = |c: &Case| 0.5 * (c.real[0].gain + c.real[1].gain);
    let passed: Vec<String> = found
        .iter()
        .filter(|f| f.2.pass == Some(true))
        .map(|f| format!("{}:{}", f.0.family.name(), f.0.way()))
        .collect();
    let best = found
        .iter()
        .max_by(|a, b| mean(&a.1).total_cmp(&mean(&b.1)))
        .ok_or("no ideas")?;
    let name = format!("{}:{}", best.0.family.name(), best.0.way());
    println!(
        "\n{} of {} ideas pass {passed:?}",
        passed.len(),
        found.len()
    );
    println!(
        "best mean gain over 24 hours and 7 days: {name}, {:+.5}",
        mean(&best.1)
    );
    write(
        "verdict.json",
        &json!({"ideas": rows, "passed": passed, "best": name, "best_mean": mean(&best.1)}),
    )
}

/// Ideas that passed, together, against the first of them. Its own signals stay
/// real under a placebo, and those of the others do not, so that only what the
/// others add is tested.
fn together(words: &[&str]) -> Result<()> {
    let ideas: Vec<Idea> = words
        .iter()
        .map(|w| Idea::named(w))
        .collect::<Result<_>>()?;
    if ideas.len() < 2 {
        return Err("name the best idea, then the others".into());
    }
    let mut cases = vec![];
    for days in DAYS {
        let world = World::open(Stage::Dev, days)?;
        let under = |sky: Sky| -> Design {
            let skies = |i: usize| if i == 0 { Sky::Real } else { sky };
            let parts: Vec<_> = ideas
                .iter()
                .enumerate()
                .map(|(i, v)| (*v, skies(i)))
                .collect();
            combine(&parts)
        };
        let one = combine(&[(ideas[0], Sky::Real)]);
        let all: Vec<Design> = Sky::ALL.map(under).to_vec();
        let every: Vec<Design> = all.iter().cloned().chain([one.clone()]).collect();
        let sheets = Sheets::new(&world, &wanted(&every))?;
        warm(&world, &sheets, &every);
        let rival = forecast(&world, &sheets, &one).counts;
        let found: Vec<Gain> = parallel::map(&all, |d| {
            world.gain(&forecast(&world, &sheets, d).counts, &rival)
        });
        println!(
            "{days} days, {} over {}: {}",
            words.join(" + "),
            words[0],
            found[0].show()
        );
        cases.push(found);
    }
    let case = Case {
        real: [0, 1, 2].map(|k| cases[k][0]),
        placebos: [0, 1, 2].map(|k| cases[k][1..].iter().map(|g| g.gain).collect()),
    };
    let v = judge(&case);
    println!("{v:?}");
    write(
        "together.json",
        &json!({"ideas": words, "over": words[0], "days": DAYS,
            "scores": case.real, "placebos": case.placebos, "verdict": v}),
    )
}

/// One forecast against another over the issues of some years, as in ../next.
fn part(world: &World, a: &Counts, b: &Counts, from: i64, to: i64) -> Gain {
    let (mut s, mut x, mut y) = (vec![], vec![], vec![]);
    let keep = year(from)..year(to);
    for ((t, a), b) in world.tested().iter().zip(a).zip(b) {
        for ((t, a), b) in t.iter().zip(a).zip(b) {
            if keep.contains(&t.issue) {
                s.push(Spot::clone(t));
                x.push(*a);
                y.push(*b);
            }
        }
    }
    Gain::new(&world.grid, &[&s], &[&x], &[&y])
}

/// Score one design, once, on years that chose nothing. A rehearsal runs the same
/// lines on 2000-2013 with later years of that time in their place.
fn finish(stage: Stage, days: f64, words: &[&str]) -> Result<()> {
    let ideas: Vec<(Idea, Sky)> = words
        .iter()
        .map(|w| Ok((Idea::named(w)?, Sky::Real)))
        .collect::<Result<_>>()?;
    if ideas.is_empty() {
        return Err("name the design, such as tides:tilt".into());
    }
    let (periods, held): (&[(&str, i64, i64)], usize) = match stage {
        Stage::Dev => (
            &[
                ("2000-2013", 2000, 2014),
                ("2008-2011", 2008, 2012),
                ("2012-2013", 2012, 2014),
            ],
            1,
        ),
        _ => (
            &[
                ("2000-2013, used to choose", 2000, 2014),
                ("2014-2025, held back", 2014, 2026),
                ("2026", 2026, 2027),
            ],
            1,
        ),
    };
    let world = World::open(stage, days)?;
    let rival = world.finished();
    let design = combine(&ideas);
    let pairs: Vec<(Family, Sky)> = Family::ALL.map(|f| (f, Sky::Real)).to_vec();
    let sheets = Sheets::new(&world, &pairs)?;
    warm(&world, &sheets, std::slice::from_ref(&design));
    let f = forecast(&world, &sheets, &design);
    println!("{days} days, {}: {}", words.join(" + "), design.about());
    let mut scores = vec![];
    for (name, from, to) in periods {
        let g = part(&world, &f.counts, &rival, *from, *to);
        println!("  {name:26} n {} {}", g.n, g.show());
        scores.push(json!({"years": name, "score": g}));
    }
    let of = outcome(&world, &sheets, (&words.join("+"), "real"), &design, &rival);
    betas(&of);
    let (label, from, to) = periods[held];
    println!("\nEach signal's own tilt on {label}. Nothing is chosen from this table.");
    let singles: Vec<(Family, usize)> = Family::ALL
        .into_iter()
        .flat_map(|f| (0..f.features().len()).map(move |k| (f, k)))
        .collect();
    let mut found = parallel::map(&singles, |&(family, k)| {
        let part_of = Part {
            family,
            sky: Sky::Real,
            only: Some(k),
        };
        let f = forecast(&world, &sheets, &Design::tilt(part_of));
        let g = part(&world, &f.counts, &rival, from, to);
        let beta: Vec<f64> = f.tilts[0].iter().map(|t| t.beta[0]).collect();
        (
            format!("{}/{}", family.name(), family.features()[k].name),
            g,
            beta,
        )
    });
    found.sort_by(|a, b| b.1.gain.total_cmp(&a.1.gain));
    for (name, g, beta) in &found {
        println!(
            "  {name:24} {}  last beta {:+.4}",
            g.show(),
            beta[beta.len() - 1]
        );
    }
    let singles: Vec<_> = found
        .iter()
        .map(|(name, g, beta)| json!({"signal": name, "years": label, "score": g, "beta": beta}))
        .collect();
    let kind = if stage == Stage::Dev {
        "rehearsal"
    } else {
        "final"
    };
    write(
        &format!("{kind}-{days}.json"),
        &json!({"days": days, "design": words, "about": design.about(), "scores": scores,
            "by_window": of.by_window, "tilts": of.tilts, "singles": singles}),
    )
}

pub fn run(args: &[&str]) -> Result<()> {
    let clock = std::time::Instant::now();
    let days = |s: &str| -> Result<f64> {
        let d: f64 = s.parse()?;
        if DAYS.contains(&d) {
            Ok(d)
        } else {
            Err("days are 1, 7 or 30".into())
        }
    };
    match args {
        ["check", d] => check(days(d)?)?,
        ["dev", d, words @ ..] => dev(days(d)?, words)?,
        ["rule"] => verdicts()?,
        ["together", words @ ..] => together(words)?,
        ["phase"] => crate::phase::run()?,
        ["planted"] => crate::planted::run()?,
        ["lags", words @ ..] => crate::lag::run(words)?,
        ["rehearse", d, words @ ..] => finish(Stage::Dev, days(d)?, words)?,
        ["final", d, words @ ..] => finish(Stage::Final, days(d)?, words)?,
        _ => return Err("no such command".into()),
    }
    eprintln!("{:.1} s", clock.elapsed().as_secs_f64());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_of_the_years_adds_up_to_the_whole() {
        let (world, sheets) = crate::trial::tests::small(5, 0.2, 7);
        let real = Part::whole(Family::Orbit, Sky::Real);
        let f = forecast(&world, &sheets, &Design::tilt(real));
        let rival = world.finished();
        let whole = world.gain(&f.counts, &rival);
        // Windows start in 2000, 2002 and 2004.
        assert_eq!(part(&world, &f.counts, &rival, 2000, 2006), whole);
        let [a, b] =
            [(2000, 2003), (2003, 2006)].map(|(x, y)| part(&world, &f.counts, &rival, x, y));
        assert_eq!(a.n + b.n, whole.n);
        let sum = (a.gain * a.n as f64 + b.gain * b.n as f64) / whole.n as f64;
        assert!((sum - whole.gain).abs() < 1e-12);
    }
}
