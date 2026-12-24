//! The rolling test of folded surfaces against ETAS.
use crate::data::{full, read, threshold, year, Quake, Result};
use crate::fold::{self, Row, Surface};
use crate::geo::R;
use crate::grid::Grid;
use crate::places::BANDS;
use crate::publish::publish;
use crate::reference::{fit, simulate, Etas, Params, Span, M0};
use crate::score::{bootstrap, mean};
use crate::space::{self, state, Catalog, Footprints, Maps, D, SHAPE};
use curved_patches::parallel;
use serde_json::{json, Value};

pub const HORIZONS: [f64; 3] = [1., 7., 30.];
/// First day after the last event in data/confirm-2026.csv.
const LAST: (i64, i64, i64) = (2026, 12, 22);
const CONTROLS: usize = 4;
/// Magnitudes are rounded to 0.1, so M5.0 covers 4.95 and up.
const FLOOR: f64 = M0 - 0.05;

pub struct World {
    pub grid: Grid,
    pub area: f64,
    pub all: Vec<Quake>,
    pub near: Vec<f64>,
    pub book: Catalog,
}

impl World {
    pub fn new() -> Result<Self> {
        let mut all = full()?;
        all.extend(read("data/confirm-2026.csv")?);
        let grid = Grid::new(BANDS);
        let stamp: Vec<f64> = all
            .iter()
            .flat_map(|e| [e.time, e.lat, e.lon, e.mag])
            .collect();
        let near = cached("proximity", &stamp, || isolation(&all));
        let large = all.iter().filter(|e| e.mag >= M0).cloned().collect();
        Ok(Self {
            area: 4. * std::f64::consts::PI * R * R / grid.len() as f64,
            book: Catalog::new(&grid, large),
            all,
            near,
            grid,
        })
    }
    /// Events before a time, and which of them count as background.
    fn past(&self, time: f64) -> (&[Quake], Vec<bool>) {
        let n = self.all.partition_point(|e| e.time < time);
        let cut = threshold(&self.near[..n]);
        (
            &self.all[..n],
            self.near[..n].iter().map(|v| *v > cut).collect(),
        )
    }
    pub fn maps(&self, start: f64) -> Maps {
        let (past, lone) = self.past(start);
        space::maps(&self.grid, past, &lone)
    }
    /// ETAS fitted to the four years before `start`, from maps older still.
    pub fn etas(&self, start: f64, days: f64) -> Params {
        let early = start - (year(2004) - year(2000));
        let (past, lone) = self.past(early);
        let share = crate::sequences::share(&self.grid, past, &lone);
        let span = Span::new(early, start, days);
        let events = &self.book.events[..self.book.events.partition_point(|e| e.time < start)];
        let mut stamp: Vec<f64> = events
            .iter()
            .flat_map(|e| [e.time, e.lat, e.lon, e.mag])
            .collect();
        stamp.extend(&share);
        stamp.extend([early, start, days]);
        let found = cached("etas", &stamp, || {
            let v = fit(events, &self.book.cells, &share, self.area, span);
            v.to_vec()
        });
        std::array::from_fn(|i| found[i])
    }
}

/// Keep slow, exactly repeatable steps under .cache/outlook, keyed by their
/// inputs. Delete the folder after changing how a step works.
fn cached(name: &str, stamp: &[f64], make: impl FnOnce() -> Vec<f64>) -> Vec<f64> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    stamp.iter().for_each(|v| v.to_bits().hash(&mut h));
    let folder = crate::data::root().join(".cache/soon-audit/outlook");
    let path = folder.join(format!("{name}-{:016x}.json", h.finish()));
    let kept = std::fs::read(&path).ok();
    if let Some(v) = kept.and_then(|b| serde_json::from_slice(&b).ok()) {
        return v;
    }
    let out = make();
    let aside = path.with_extension(std::process::id().to_string());
    let text = serde_json::to_vec(&out).expect("finite values");
    if std::fs::create_dir_all(&folder)
        .and_then(|()| std::fs::write(&aside, text))
        .and_then(|()| std::fs::rename(&aside, &path))
        .is_err()
    {
        eprintln!("could not cache {}", path.display());
    }
    out
}

/// The log proximities of `data::proximity`, with most pairs ruled out before
/// any trigonometry. A chord never exceeds its arc, so the screen is safe.
fn isolation(events: &[Quake]) -> Vec<f64> {
    let ids: Vec<usize> = (0..events.len()).collect();
    // Powers of ten turn sums of logarithms into products.
    let size: Vec<f64> = events.iter().map(|e| 10_f64.powf(-e.mag)).collect();
    parallel::map(&ids, |&j| {
        let e = &events[j];
        let (mut best, mut bar) = (f64::INFINITY, f64::INFINITY);
        for i in (0..j).rev() {
            let p = &events[i];
            let years = ((e.time - p.time) / 365.25).max(1e-7);
            let load = years * size[i];
            if load > bar {
                continue;
            }
            let d = [0, 1, 2].map(|k| e.unit[k] - p.unit[k]);
            let chord2 = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) * R * R;
            // r^1.6 >= r once r passes the 1 km floor.
            if load * load * chord2 > bar * bar {
                continue;
            }
            let r = crate::geo::arc(e.unit, p.unit).max(1.);
            let eta = years.log10() + 1.6 * r.log10() - p.mag;
            if eta < best {
                best = eta;
                bar = 10_f64.powf(best + 1e-9);
            }
        }
        best
    })
}

pub fn last() -> f64 {
    crate::data::civil(LAST.0, LAST.1, LAST.2) as f64
}

/// One window seen by one horizon: real events, then simulated ones.
pub struct Block {
    start: f64,
    params: Params,
    pub rows: Vec<Row>,
    /// The real events again, each carrying its size. A surface over these
    /// raises or lowers the rate at which larger magnitudes thin out.
    sizes: Vec<Row>,
    /// Index in the catalog of each real event. They come first in `rows`.
    events: Vec<usize>,
    expected: f64,
    /// Log rate per day in the event's cell, under ETAS and under a steady map.
    logs: Vec<[f64; 2]>,
    steady: f64,
}

pub fn block(w: &World, maps: &Maps, start: f64, end: f64, days: f64) -> Block {
    let span = Span::new(start, end, days);
    let params = w.etas(start, days);
    let q = Etas::new(&params);
    let events: Vec<usize> = (0..w.book.events.len())
        .filter(|&i| (span.start..span.end).contains(&w.book.events[i].time))
        .collect();
    let (expected, fake) = simulate(
        &q,
        &w.grid,
        &w.book.events,
        &maps.share,
        span,
        CONTROLS * events.len(),
        start as u64 + days as u64,
    );
    let mass = expected / fake.len() as f64;
    let prints = Footprints::new(&w.book, &w.grid, &q, span.start, span.end);
    let seen = |at: (usize, f64)| state(&w.book, &prints, &w.grid, maps, &q, days, at);
    let before = &w.book.events[..w.book.events.partition_point(|e| e.time < start)];
    let decay = before.len() as f64 / before.iter().map(|e| e.mag - FLOOR).sum::<f64>();
    let (mut rows, mut logs, mut sizes) = (vec![], vec![], vec![]);
    for &i in &events {
        let e = &w.book.events[i];
        let cell = w.book.cells[i];
        let (count, x) = seen((cell, span.issue(e.time)));
        logs.push([(count / days).ln(), maps.share[cell].ln()]);
        sizes.push(Row {
            x: x.to_vec(),
            hit: 1.,
            mass: (e.mag - FLOOR) * decay,
        });
        rows.push(Row {
            x: x.to_vec(),
            hit: 1.,
            mass: 0.,
        });
    }
    rows.extend(fake.iter().map(|s| Row {
        x: seen((s.cell, s.issue)).1.to_vec(),
        hit: 0.,
        mass,
    }));
    Block {
        start,
        params,
        rows,
        sizes,
        events,
        expected,
        logs,
        steady: span.end - span.start,
    }
}

/// The entry of `MODELS` that the website uses.
const DEPLOYED: &str = "folded";
const MODELS: [&str; 4] = ["flat", "folded", "flat with shape", "folded with shape"];
fn columns(k: usize) -> Vec<usize> {
    (0..D).filter(|c| k >= 2 || !SHAPE.contains(c)).collect()
}

struct Tested {
    window: usize,
    event: usize,
    /// Gain over ETAS for each entry of `MODELS`, then of ETAS over a steady rate.
    gains: [f64; 5],
}

pub fn train(blocks: &[Block], k: usize, make: &(dyn Fn(&Block) -> Vec<&Row> + Sync)) -> Surface {
    let (check, early) = blocks.split_last().expect("two or more windows");
    let first: Vec<&Row> = early.iter().flat_map(make).collect();
    let second = make(check);
    let seed = check.start as u64;
    if k % 2 == 1 {
        fold::fit(&first, Some(&second), &columns(k), seed)
    } else {
        let all: Vec<&Row> = first.into_iter().chain(second).collect();
        fold::fit(&all, None, &columns(k), seed)
    }
}

/// Every model for every scored window, in window order. The largest fits
/// start first so that none is left running alone.
fn surfaces(blocks: &[Block], make: &(dyn Fn(&Block) -> Vec<&Row> + Sync)) -> Vec<Surface> {
    let mut jobs: Vec<(usize, usize)> = (2..blocks.len())
        .flat_map(|b| (0..MODELS.len()).map(move |k| (b, k)))
        .collect();
    jobs.reverse();
    let mut fits = parallel::map(&jobs, |&(b, k)| train(&blocks[..b], k, make));
    fits.reverse();
    fits
}

fn gain(w: &World, rows: &[&Tested], f: impl Fn(&Tested) -> f64) -> Value {
    let g: Vec<f64> = rows.iter().map(|r| f(r)).collect();
    let blocks: Vec<usize> = rows
        .iter()
        .map(|r| {
            w.book.cells[r.event] / 40 * 1000
                + (w.book.events[r.event].time / 91.3125) as usize % 1000
        })
        .collect();
    json!({"n": g.len(), "gain": mean(&g), "interval": bootstrap(&g, &blocks, 2000, 3)})
}

/// Does any place or moment favor larger earthquakes? Scored against one
/// size distribution for the whole Earth.
fn sizes(w: &World, blocks: &[Block], starts: &[f64]) -> Value {
    let fits = surfaces(blocks, &|b: &Block| b.sizes.iter().collect());
    let mut rows = vec![];
    for (j, f) in fits.chunks(MODELS.len()).enumerate() {
        let b = &blocks[j + 2];
        for (row, &event) in b.sizes.iter().zip(&b.events) {
            let mut gains = [0.; 5];
            for (g, s) in gains.iter_mut().zip(f) {
                let r = s.log(&row.x);
                *g = r - row.mass * (r.exp() - 1.);
            }
            rows.push(Tested {
                window: j + 2,
                event,
                gains,
            });
        }
    }
    let table = |from: f64, to: f64| -> Value {
        let r: Vec<&Tested> = rows
            .iter()
            .filter(|r| (from..to).contains(&starts[r.window]))
            .collect();
        let named = MODELS.iter().enumerate();
        json!(named
            .map(|(k, n)| (n.to_string(), gain(w, &r, |t| t.gains[k])))
            .collect::<serde_json::Map<_, _>>())
    };
    let out = json!({"pooled": table(0., f64::INFINITY), "retrospective": table(0., year(2014)),
        "inspected": table(year(2014), year(2026)), "rehearsal": table(year(2026), f64::INFINITY)});
    for (k, v) in out["pooled"].as_object().unwrap() {
        eprintln!(
            "  size: {k:20} {:+.4} {}",
            v["gain"].as_f64().unwrap(),
            v["interval"]
        );
    }
    out
}

/// Pass horizons in days to run only those.
pub fn study(only: &[f64]) -> Result<()> {
    let clock = std::time::Instant::now();
    let note = |s: &str| eprintln!("{:6.1} s  {s}", clock.elapsed().as_secs_f64());
    let w = World::new()?;
    let starts: Vec<f64> = (1996..=2026).step_by(2).map(year).collect();
    let maps: Vec<Maps> = parallel::map(&starts, |&s| w.maps(s));
    note("maps");
    let mut report = serde_json::Map::new();
    // Two models as they stood before 2024 and 2026, to replay those years
    // through the website's own code, and one fitted on everything for live use.
    let (mut early, mut before, mut now) = (vec![], vec![], vec![]);
    for days in HORIZONS
        .into_iter()
        .filter(|h| only.is_empty() || only.contains(h))
    {
        // Fit every reference together. Later calls read the cache.
        let when: Vec<f64> = starts.iter().copied().chain([last()]).collect();
        parallel::map(&when, |&s| w.etas(s, days));
        let ids: Vec<usize> = (0..starts.len()).collect();
        let blocks: Vec<Block> = parallel::map(&ids, |&i| {
            let end = starts.get(i + 1).copied().unwrap_or(last());
            block(&w, &maps[i], starts[i], end, days)
        });
        note(&format!("{days} day states"));
        let fits = surfaces(&blocks, &|b: &Block| b.rows.iter().collect());
        note(&format!("{days} day surfaces"));
        let deploy = MODELS.iter().position(|m| *m == DEPLOYED);
        let held = |back: usize| {
            let at = |k: usize| fits[fits.len() - back * MODELS.len() + k].clone();
            (blocks[blocks.len() - back].params, deploy.map(at))
        };
        early.push(held(2));
        before.push(held(1));
        now.push((
            w.etas(last(), days),
            deploy.map(|k| train(&blocks, k, &|b: &Block| b.rows.iter().collect())),
        ));
        note(&format!("{days} day live model"));
        let mut rows = vec![];
        for (j, f) in fits.chunks(MODELS.len()).enumerate() {
            let b = &blocks[j + 2];
            let n = b.events.len();
            let shift: Vec<f64> = f
                .iter()
                .map(|s| {
                    b.rows[n..]
                        .iter()
                        .map(|r| r.mass * (s.log(&r.x).exp() - 1.))
                        .sum::<f64>()
                        / n as f64
                })
                .collect();
            // A steady rate at the average pace of the four years before.
            let steady = {
                let span = Span::new(b.start - 1461., b.start, days);
                let e = &w.book.events;
                let k = e.partition_point(|e| e.time < span.end)
                    - e.partition_point(|e| e.time < span.start);
                k as f64 / (span.end - span.start)
            };
            for (i, &event) in b.events.iter().enumerate() {
                let mut gains = [0.; 5];
                for (k, s) in f.iter().enumerate() {
                    gains[k] = s.log(&b.rows[i].x) - shift[k];
                }
                gains[4] = b.logs[i][0]
                    - b.logs[i][1]
                    - steady.ln()
                    - (b.expected - steady * b.steady) / n as f64;
                rows.push(Tested {
                    window: j + 2,
                    event,
                    gains,
                });
            }
        }
        let table = |rows: Vec<&Tested>| {
            json!({
                "etas over steady": gain(&w, &rows, |r| r.gains[4]),
                "flat over etas": gain(&w, &rows, |r| r.gains[0]),
                "folded over etas": gain(&w, &rows, |r| r.gains[1]),
                "folded over flat": gain(&w, &rows, |r| r.gains[1] - r.gains[0]),
                "shape, flat": gain(&w, &rows, |r| r.gains[2] - r.gains[0]),
                "shape, folded": gain(&w, &rows, |r| r.gains[3] - r.gains[1]),
                "all over etas": gain(&w, &rows, |r| r.gains[3]),
            })
        };
        let of = |a: f64, b: f64| -> Vec<&Tested> {
            rows.iter()
                .filter(|r| (a..b).contains(&starts[r.window]))
                .collect()
        };
        let windows: Vec<Value> = (2..blocks.len())
            .map(|b| {
                let r: Vec<&Tested> = rows.iter().filter(|r| r.window == b).collect();
                let m = |k: usize| mean(&r.iter().map(|r| r.gains[k]).collect::<Vec<_>>());
                json!({"start": 1996 + 2 * b, "n": r.len(), "expected": blocks[b].expected,
                    "etas": m(4), "gains": (0..4).map(m).collect::<Vec<_>>(),
                    "parameters": blocks[b].params,
                    "creases": fits[(b - 2) * MODELS.len() + 1].creases.len()})
            })
            .collect();
        report.insert(
            format!("{days}"),
            json!({"pooled": table(rows.iter().collect()),
                "retrospective": table(of(0., year(2014))),
                "inspected": table(of(year(2014), year(2026))),
                "rehearsal": table(of(year(2026), f64::INFINITY)),
                "windows": windows}),
        );
        // Sizes hardly depend on the horizon, so one is enough.
        if days == HORIZONS[0] {
            report.insert("size".into(), sizes(&w, &blocks, &starts));
        }
        note(&format!("{days} day scores"));
        for (name, v) in report[&format!("{days}")]["pooled"].as_object().unwrap() {
            eprintln!(
                "  {name:20} {:+.4} {}",
                v["gain"].as_f64().unwrap(),
                v["interval"]
            );
        }
        for v in report[&format!("{days}")]["windows"].as_array().unwrap() {
            eprintln!(
                "  {} n {} expected {:.0} etas {:+.3} gains {} creases {}",
                v["start"],
                v["n"],
                v["expected"].as_f64().unwrap(),
                v["etas"].as_f64().unwrap(),
                v["gains"],
                v["creases"]
            );
        }
    }
    let root = crate::data::root();
    if now.len() < HORIZONS.len() {
        println!("partial run, so nothing was written");
        return Ok(());
    }
    let events = &w.book.events;
    let seen = |t: f64| &events[..events.partition_point(|e| e.time < t)];
    publish(
        &root.join(".cache/outlook/tuning"),
        "2024-01-01T00:00:00.000Z",
        seen(year(2024)),
        &maps[maps.len() - 2],
        &early,
    )?;
    publish(
        &root.join(".cache/outlook/replay"),
        "2026-01-01T00:00:00.000Z",
        seen(year(2026)),
        &maps[maps.len() - 1],
        &before,
    )?;
    publish(
        &root.join("public/data"),
        "2026-12-22T00:00:00.000Z",
        events,
        &w.maps(last()),
        &now,
    )?;
    let text = serde_json::to_string(&Value::Object(report))? + "\n";
    std::fs::write(root.join("public/data/outlook.json"), text)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screened_proximity_equals_the_full_scan() {
        let all = full().unwrap();
        let some: Vec<Quake> = all.into_iter().step_by(25).collect();
        let slow: Vec<f64> = crate::data::proximity(&some)
            .into_iter()
            .map(|p| p.1)
            .collect();
        assert_eq!(isolation(&some), slow);
    }
}
