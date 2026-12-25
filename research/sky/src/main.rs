//! Signals from the Sun, the Moon and the Earth's motion. See docs/sky.md.
//!
//! `dates`, `ephem`, `series`, `signals` and `tide` compute signals for a place
//! and a time, and read no earthquake. The commands in this file print them for
//! people to check. `study` and the rest score them on past earthquakes.
//!
//! The 2027 tests froze ../atlas and the live model in ../outlook, and the
//! design in ../next is finished. Their modules are read from there and must
//! not be edited for this crate's sake.
#[allow(dead_code)]
#[path = "../../atlas/src/choice.rs"]
mod choice;
#[allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
#[allow(dead_code)]
mod dates;
#[allow(dead_code)]
mod ephem;
#[allow(dead_code)]
#[path = "../../atlas/src/features.rs"]
mod features;
mod field;
#[allow(dead_code)]
#[path = "../../outlook/src/fold.rs"]
mod fold;
mod gain;
#[allow(dead_code)]
#[path = "../../atlas/src/geo.rs"]
mod geo;
#[allow(dead_code)]
#[path = "../../../model/src/geometry.rs"]
mod geometry;
#[allow(dead_code)]
#[path = "../../atlas/src/grid.rs"]
mod grid;
mod lag;
#[allow(dead_code)]
#[path = "../../next/src/level.rs"]
mod level;
mod phase;
#[allow(dead_code)]
#[path = "../../atlas/src/places.rs"]
mod places;
mod planted;
mod rule;
#[allow(dead_code)]
#[path = "../../atlas/src/score.rs"]
mod score;
#[allow(dead_code)]
mod series;
#[allow(dead_code)]
mod signals;
mod study;
#[allow(dead_code)]
mod tide;
mod tilt;
#[allow(dead_code)]
#[path = "../../next/src/trees.rs"]
mod trees;
mod trial;
#[allow(dead_code)]
#[path = "../../atlas/src/world.rs"]
mod world;

use ephem::{crossing, half_turn, lowest, of_date, Instant, Planet, AU};
use series::Result;
use signals::{Family, Query, Signals, Sky, WINDOWS};

/// The row type expected by the original hierarchy code in model/src.
#[derive(Clone)]
pub struct Event {
    pub point: [f64; 3],
    #[allow(dead_code)]
    pub depth: f64,
}

const USAGE: &str = "\
sky ephem <time>                      positions of the Sun, the Moon and the planets
sky tide <lat> <lon> <time> [hours]   the solid-Earth tide, hour by hour
sky signals <lat> <lon> <date> <days> every signal, under the real sky and its placebos
sky moons <year>                      new and full moons, and perigees

sky check <days>                      the finished design again, from its cache and refitted
sky dev <days> [families] [steps]     score every signal on 2000-2013. Steps are singles,
                                      tilts, forests, real (no placebo forests) and seeds
sky rule                              the two tests for every idea, from the results of dev
sky together <best idea> <ideas...>   ideas that passed, such as tides:tilt sun:forests
sky phase                             the tide at the moment of each earthquake
sky planted                           what the study would find if there were an effect
sky lags <days> [storms or field]     every signal after each delay, on 2000-2013, or
                                      magnetic storms where they are felt, or the
                                      field of the Earth itself
sky lags check <days>                 the fast way to score against the results of dev
sky lags least <days>                 the least gain that a real effect would leave
sky lags planted <days> [groups]      what lags would find if there were a delayed effect
sky rehearse <days> <ideas...>        the steps of final, on 2000-2013
sky final <days> <ideas...>           OPENS 2014-2026, once, for one finished design

Times are UTC, such as 2017-08-21 or 2017-08-21T18:26. Days are 1, 7 or 30.";

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["ephem", t] => positions(time(t)?),
        ["tide", lat, lon, t] => tides(place(lat, lon)?, time(t)?, 25),
        ["tide", lat, lon, t, hours] => tides(place(lat, lon)?, time(t)?, hours.parse()?),
        ["signals", lat, lon, t, days] => every_signal(place(lat, lon)?, time(t)?, days.parse()?)?,
        ["moons", year] => moons(year.parse()?),
        ["check" | "dev" | "rule" | "together" | "phase" | "planted" | "lags" | "rehearse"
        | "final", ..] => study::run(&args)?,
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    }
    Ok(())
}

fn time(s: &str) -> Result<f64> {
    dates::parse(s).ok_or_else(|| format!("{s} is not a time such as 2017-08-21T18:26").into())
}
fn place(lat: &str, lon: &str) -> Result<[f64; 2]> {
    let at: [f64; 2] = [lat.parse()?, lon.parse()?];
    if at[0].abs() <= 90. && at[1].is_finite() {
        Ok(at)
    } else {
        Err(format!("{lat} {lon} is not a place").into())
    }
}

fn positions(t: f64) {
    let i = Instant::at(t);
    println!("{}, TT - UTC {:.1} s", dates::show(t), ephem::delta_t(t));
    println!("Apparent, from the Earth, for the equator and equinox of date. Degrees.");
    println!("body       longitude   latitude    ascension  declination   distance");
    for (name, b) in [("Sun", i.sun), ("Moon", i.moon)] {
        println!(
            "{name:8} {:11.4} {:10.4} {:12.4} {:12.4}   {:.1} km, {:.7} AU",
            b.lon,
            b.lat,
            b.ra,
            b.dec,
            b.km,
            b.km / AU
        );
    }
    let a = ephem::arguments(t);
    println!(
        "Moon ahead of the Sun {:.4}, mean anomaly {:.4}, argument of latitude {:.4}, node {:.4}",
        i.elongation(),
        a.anomaly,
        a.latitude,
        a.node
    );
    println!(
        "Greenwich apparent sidereal time {:.5}, obliquity {:.5}",
        i.sidereal, i.obliquity
    );
    println!("\nPlanets, for the equinox of date, without light time");
    println!("planet     from the Sun                      from the Earth");
    println!("           longitude   latitude         AU   longitude   latitude         AU");
    for p in Planet::ALL {
        let [l, b, r] = of_date(p.heliocentric(t), t);
        print!("{:8} {l:11.3} {b:10.3} {r:10.5}", format!("{p:?}"));
        if p != Planet::Earth {
            let [l, b, r] = of_date(p.geocentric(t), t);
            print!(" {l:11.3} {b:10.3} {r:10.5}");
        }
        println!();
    }
    let [l, _, r] = of_date(ephem::sun_offset(t), t);
    println!("Sun from the centre of mass of the Solar System: {r:.6} AU toward {l:.1}");
}

fn tides([lat, lon]: [f64; 2], start: f64, hours: usize) {
    let site = tide::Site::new(lat, lon);
    println!("W2 in m^2/s^2. Strains of the body tide in 1e-9, without ocean tides.");
    println!("time                 Moon W2   Sun W2      e_tt     e_ll     e_tl    areal    shear");
    for h in 0..hours {
        let t = start + h as f64 / 24.;
        let pulls = tide::pulls(&Instant::at(t));
        let w = pulls.map(|p| tide::potential(&site, &[p]));
        let e = tide::strain(&site, &pulls);
        println!(
            "{} {:9.4} {:8.4}  {:8.3} {:8.3} {:8.3} {:8.3} {:8.3}",
            dates::show(t),
            w[0],
            w[1],
            e.tt * 1e9,
            e.ll * 1e9,
            e.tl * 1e9,
            e.areal() * 1e9,
            e.shear() * 1e9
        );
    }
}

fn every_signal([lat, lon]: [f64; 2], issue: f64, days: f64) -> Result<()> {
    if !WINDOWS.contains(&days) {
        return Err("days are 1, 7 or 30".into());
    }
    let s = Signals::load()?;
    if let Some(p) = s.record().source() {
        println!("Measurements from {}", p.display());
    }
    println!(
        "Issued {}, {days} days from there, at {lat} {lon}. Measurements end with {}.",
        dates::show(issue),
        &dates::show(signals::readable(issue) as f64)[..10]
    );
    for f in Family::ALL {
        print!("\n{:20}", f.name());
        for sky in Sky::ALL {
            print!("{:>12}", sky.label(f));
        }
        println!();
        let rows = Sky::ALL.map(|sky| s.vector(f, sky, days, Query { lat, lon, issue }));
        for (k, x) in f.features().iter().enumerate() {
            print!("{:20}", x.name);
            for r in &rows {
                print!("{:12.4}", r[k]);
            }
            let unit = if x.unit.is_empty() { "" } else { ", " };
            println!("  {}{unit}{}", x.about, x.unit);
        }
    }
    Ok(())
}

fn moons(year: i64) {
    let (a, b) = (dates::civil(year, 1, 1), dates::civil(year + 1, 1, 1));
    let mut found = vec![];
    let past = |t: f64, goal: f64| half_turn(Instant::at(t).elongation() - goal);
    let km = |t: f64| Instant::at(t).moon.km;
    for day in a..b {
        let (u, v) = (day as f64, (day + 1) as f64);
        for (goal, name) in [(0., "new"), (180., "full")] {
            // Moving through the goal, not through the jump opposite it.
            if past(u, goal) <= 0. && past(v, goal) > 0. && past(v, goal) < 90. {
                let t = crossing(|t| past(t, goal), u, v);
                found.push((t, format!("{name:8} {:9.0} km", km(t))));
            }
        }
        if km(u) < km(u - 1.) && km(u) <= km(v) {
            let t = lowest(km, u - 1., v);
            if (a as f64..b as f64).contains(&t) {
                found.push((t, format!("perigee  {:9.0} km", km(t))));
            }
        }
    }
    found.sort_by(|x, y| x.0.total_cmp(&y.0));
    for (t, what) in found {
        println!("{}  {what}", dates::show(t));
    }
}
