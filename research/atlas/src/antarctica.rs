//! Antarctic seismicity, seen through a changing station network.
//!
//! The source catalog does not label event types, so nothing here does either.
//! "Subsurface" only means that a depth error bar excludes the top 5 km.
use crate::choice::{fit as calibrate, Period};
use crate::data::{read, root, timestamp, year, Quake, Result};
use crate::geo::{arc, attitude, enu, geodetic, unit, R};
use crate::grid::Grid;
use crate::score::{bootstrap, mean};
use crate::world;
use curved_patches::{
    linalg::M3,
    mixture, parallel,
    patch::{Limits, Shape},
    rng::Rng,
    Mixture, V3,
};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

const EREBUS: [f64; 2] = [-77.53, 167.17];
/// Published places used only to read the results, never to fit them.
const SITES: [(&str, f64, f64); 9] = [
    ("Mount Erebus", -77.53, 167.17),
    ("David Glacier", -75.3, 161.0),
    ("Mount Melbourne and Mount Rittmann", -74.0, 165.0),
    ("Byrd Glacier", -80.3, 160.0),
    ("Executive Committee Range", -77.4, -126.0),
    ("Thwaites and Pine Island", -75.2, -102.0),
    ("Whillans Ice Stream", -84.3, -160.0),
    ("Gamburtsev Mountains", -80.5, 76.0),
    ("Lambert Graben", -72.0, 68.0),
];
/// Shallowest and deepest travel time grid nodes used by the source catalog.
const TOP: f64 = 1.;
const FLOOR: f64 = 100.;

struct Shock {
    at: Quake,
    horizontal: f64,
    vertical: f64,
}
impl Shock {
    fn subsurface(&self) -> bool {
        self.at.depth - self.vertical > 5. && self.at.depth < FLOOR
    }
    fn deep(&self) -> bool {
        self.at.depth - self.vertical > 30. && self.at.depth < FLOOR
    }
    fn precise(&self) -> bool {
        self.horizontal <= 15. && self.vertical <= 15.
    }
    fn noise(&self) -> M3 {
        let [e, n, u] = enu(self.at.lat, self.at.lon);
        let (h, v) = (
            self.horizontal.max(1.).powi(2),
            self.vertical.max(1.).powi(2),
        );
        std::array::from_fn(|i| {
            std::array::from_fn(|j| h * (e[i] * e[j] + n[i] * n[j]) + v * u[i] * u[j])
        })
    }
}

fn load() -> Result<Vec<Shock>> {
    let events = read("data/antarctica/catalog.csv")?;
    let mut rows = csv::Reader::from_path(root().join("data/antarctica/catalog.csv"))?;
    let errors: Vec<(f64, f64)> = rows
        .records()
        .map(|r| -> Result<_> {
            let r = r?;
            Ok((r[5].parse()?, r[6].parse()?))
        })
        .collect::<Result<_>>()?;
    Ok(events
        .into_iter()
        .zip(errors)
        .map(|(at, (horizontal, vertical))| Shock {
            at,
            horizontal,
            vertical,
        })
        .collect())
}

struct Fields {
    step: f64,
    size: usize,
    origin: f64,
    bed: Vec<Option<f64>>,
    warm: Vec<Option<f64>>,
}

/// South polar stereographic kilometres on WGS84, true at 71 degrees south.
pub fn polar(lat: f64, lon: f64) -> [f64; 2] {
    let e = (0.006_694_379_990_141_33_f64).sqrt();
    let t = |phi: f64| {
        (std::f64::consts::FRAC_PI_4 - phi / 2.).tan()
            / ((1. - e * phi.sin()) / (1. + e * phi.sin())).powf(e / 2.)
    };
    let p = 71_f64.to_radians();
    let scale = 6378.137 * p.cos() / (1. - (e * p.sin()).powi(2)).sqrt() / t(p);
    let r = scale * t(-lat.to_radians());
    let l = lon.to_radians();
    [r * l.sin(), r * l.cos()]
}

impl Fields {
    fn load() -> Result<Self> {
        let v: Value =
            serde_json::from_slice(&std::fs::read(root().join("data/antarctica/fields.json"))?)?;
        let list = |k: &str| v[k].as_array().unwrap().iter().map(Value::as_f64).collect();
        Ok(Self {
            step: v["step_km"].as_f64().unwrap(),
            size: v["size"].as_u64().unwrap() as usize,
            origin: v["origin_km"].as_f64().unwrap(),
            bed: list("bed_m"),
            warm: list("temperature_150km"),
        })
    }
    fn at(&self, f: &[Option<f64>], [x, y]: [f64; 2]) -> Option<f64> {
        let (a, b) = ((x - self.origin) / self.step, (y - self.origin) / self.step);
        let (i, j) = (a.floor(), b.floor());
        if i < 0. || j < 0. || i as usize + 1 >= self.size || j as usize + 1 >= self.size {
            return None;
        }
        let (s, t) = (a - i, b - j);
        let g = |di: usize, dj: usize| f[(j as usize + dj) * self.size + i as usize + di];
        Some(
            (1. - s) * (1. - t) * g(0, 0)?
                + s * (1. - t) * g(1, 0)?
                + (1. - s) * t * g(0, 1)?
                + s * t * g(1, 1)?,
        )
    }
    /// Temperature at 150 km depth, and its change in K per 100 km.
    fn mantle(&self, p: [f64; 2]) -> Option<[f64; 2]> {
        let d = 50.;
        let f = |x: f64, y: f64| self.at(&self.warm, [p[0] + x, p[1] + y]);
        let (gx, gy) = (f(d, 0.)? - f(-d, 0.)?, f(0., d)? - f(0., -d)?);
        Some([f(0., 0.)?, gx.hypot(gy)])
    }
}

fn turn([x, y]: [f64; 2], a: f64) -> [f64; 2] {
    [x * a.cos() - y * a.sin(), x * a.sin() + y * a.cos()]
}

struct Watch {
    cells: Vec<usize>,
    /// Months on record with the fourth nearest live station inside each radius.
    months: Vec<[f64; 4]>,
    nearest: Vec<f64>,
}
const RADII: [f64; 4] = [50., 100., 200., 400.];
const FIRST: i64 = 2000;
const MONTHS: usize = 21 * 12;

fn watch(grid: &Grid, cells: Vec<usize>) -> Result<Watch> {
    let mut reader = csv::Reader::from_path(root().join("data/antarctica/stations.csv"))?;
    let mut stations: Vec<(V3, f64, f64)> = vec![];
    for r in reader.records() {
        let r = r?;
        let day = |s: &str| timestamp(&format!("{s}T00:00:00Z")).ok_or("bad station date");
        stations.push((unit(r[2].parse()?, r[3].parse()?), day(&r[4])?, day(&r[5])?));
    }
    let rows = parallel::map(&cells, |&c| {
        let d: Vec<f64> = stations.iter().map(|s| arc(s.0, grid.centers[c])).collect();
        let (mut months, mut nearest) = ([0.; 4], f64::INFINITY);
        for m in 0..MONTHS {
            let t = year(FIRST) + 30.4375 * (m as f64 + 0.5);
            let mut live: Vec<f64> = stations
                .iter()
                .zip(&d)
                .filter(|(s, _)| s.1 <= t && t <= s.2)
                .map(|(_, d)| *d)
                .collect();
            if live.len() < 4 {
                continue;
            }
            live.sort_by(f64::total_cmp);
            nearest = nearest.min(live[3]);
            for (n, r) in months.iter_mut().zip(RADII) {
                *n += f64::from(live[3] <= r);
            }
        }
        (months, nearest)
    });
    let (months, nearest) = rows.into_iter().unzip();
    Ok(Watch {
        cells,
        months,
        nearest,
    })
}

/// Schuster's test: probability of this much phase alignment by chance.
/// Only the first event in each six hours counts, so bursts weigh once.
fn schuster(times: &[f64], period: f64) -> (usize, f64) {
    let kept: BTreeMap<i64, f64> = times
        .iter()
        .rev()
        .map(|t| ((t * 4.).floor() as i64, *t))
        .collect();
    let (mut c, mut s) = (0., 0.);
    for t in kept.values() {
        let a = std::f64::consts::TAU * t / period;
        c += a.cos();
        s += a.sin();
    }
    let n = kept.len();
    (n, (-(c * c + s * s) / n.max(1) as f64).exp())
}

/// Share of 400 nearby periods, up to 30% away, that align at least as well.
/// Bursts raise all periods together, so this does not mistake them for tides.
fn stands_out(times: &[f64], period: f64) -> f64 {
    let own = schuster(times, period).1;
    let near = (0..400).map(|i| period * (0.7 + 0.6 * (f64::from(i) + 0.5) / 400.));
    // Skip periods too close to tell apart over the record's length.
    let span = times[times.len() - 1] - times[0];
    let near: Vec<f64> = near
        .filter(|p| (p - period).abs() > 2. * period * period / span)
        .collect();
    (near
        .iter()
        .filter(|p| schuster(times, **p).1 <= own)
        .count()
        + 1) as f64
        / (near.len() + 1) as f64
}

fn seed(shocks: &[&Shock], shape: Shape) -> Mixture {
    let cfg = config(shape);
    let events: Vec<Quake> = shocks.iter().map(|s| s.at.clone()).collect();
    let [_, _, groups] = world::hierarchy(&events);
    let parts = parallel::map(&groups, |g| {
        let points: Vec<V3> = g.iter().map(|&i| events[i].at).collect();
        let noise: Vec<M3> = g.iter().map(|&i| shocks[i].noise()).collect();
        (
            g.len(),
            mixture::select(&points, Some(&noise), &cfg, None).expect("nonempty group"),
        )
    });
    world::combine(events.len(), parts)
}
fn config(shape: Shape) -> mixture::Config {
    mixture::Config {
        limits: Limits {
            sigma: 2.,
            spread: 4.,
            ridge: 10.,
            rows: 512,
        },
        max_patches: 4,
        ..world::config(shape)
    }
}

fn geometry(shocks: &[&Shock]) -> [Mixture; 3] {
    let points: Vec<V3> = shocks.iter().map(|s| s.at.at).collect();
    let noise: Vec<M3> = shocks.iter().map(|s| s.noise()).collect();
    let polish = |mut m: Mixture, shape| {
        m.refine(&points, Some(&noise), &config(shape), None);
        m
    };
    let blob = polish(seed(shocks, Shape::Blob), Shape::Blob);
    let flat = polish(seed(shocks, Shape::Flat), Shape::Flat);
    let curved = polish(flat.clone(), Shape::Curved);
    [blob, flat, curved]
}

pub fn study() -> Result<Value> {
    let all = load()?;
    let fields = Fields::load()?;
    let erebus = unit(EREBUS[0], EREBUS[1]);
    let away: Vec<&Shock> = all
        .iter()
        .filter(|s| arc(s.at.unit, erebus) > 50.)
        .collect();
    let grid = Grid::new(320);
    let on: Vec<usize> = (0..grid.len())
        .filter(|&i| {
            let [lat, lon] = grid.latlon[i];
            lat < -64. && arc(grid.centers[i], erebus) > 50. + grid.km() / 2. && {
                let p = polar(lat, lon);
                fields.at(&fields.bed, p).is_some_and(|b| b > -1500.) && fields.mantle(p).is_some()
            }
        })
        .collect();
    let watch = watch(&grid, on)?;
    let slot: BTreeMap<usize, usize> = watch
        .cells
        .iter()
        .enumerate()
        .map(|(k, c)| (*c, k))
        .collect();
    let place = |e: &Quake| slot.get(&grid.index(e.lat, e.lon)).copied();
    eprintln!(
        "{} events away from Erebus, {} cells",
        away.len(),
        watch.cells.len()
    );

    // Location model with exposure first, mantle structure second.
    let positions: Vec<[f64; 2]> = watch
        .cells
        .iter()
        .map(|&c| polar(grid.latlon[c][0], grid.latlon[c][1]))
        .collect();
    let mantle = |angle: f64| -> Vec<[f64; 2]> {
        // Rotated fields can leave the model edge. Clamp to its median there.
        positions
            .iter()
            .map(|p| fields.mantle(turn(*p, angle)).unwrap_or([1000., 100.]))
            .collect()
    };
    let table = |m: &[[f64; 2]]| -> Vec<f64> {
        (0..watch.cells.len())
            .flat_map(|k| {
                let mut x: Vec<f64> = watch.months[k].iter().map(|n| n.ln_1p() / 2.).collect();
                x.extend([
                    (watch.nearest[k].min(3000.) / 200.).ln_1p(),
                    (m[k][0] - 1000.) / 300.,
                    m[k][1] / 150.,
                ]);
                x
            })
            .collect()
    };
    let ladder: [(&str, Vec<usize>); 5] = [
        ("uniform", vec![]),
        ("stations", (0..5).collect()),
        ("temperature", (0..6).collect()),
        ("gradient", vec![0, 1, 2, 3, 4, 6]),
        ("both", (0..7).collect()),
    ];
    let sector: Vec<usize> = watch
        .cells
        .iter()
        .map(|&c| ((grid.latlon[c][1] + 180.) / 45.).floor() as usize % 8)
        .collect();
    let locate = |pick: &dyn Fn(&Shock) -> bool| -> Value {
        // One count per cell and month, so a swarm cannot vote many times.
        let mut seen = BTreeSet::new();
        for s in away.iter().filter(|s| pick(s)) {
            if let Some(k) = place(&s.at) {
                seen.insert((k, ((s.at.time - year(FIRST)) / 30.4375) as usize));
            }
        }
        let mut n = vec![0.; watch.cells.len()];
        seen.iter().for_each(|(k, _)| n[*k] += 1.);
        let score = |x: &[f64], columns: &[usize], held: Option<usize>| -> (Vec<f64>, Vec<f64>) {
            let mask = |keep: bool| {
                Some(
                    sector
                        .iter()
                        .map(|s| held.is_none_or(|h| (*s == h) != keep))
                        .collect::<Vec<_>>(),
                )
            };
            let period = |active| Period {
                x: x.to_vec(),
                width: 7,
                n: n.clone(),
                active,
            };
            let beta = if columns.is_empty() {
                vec![]
            } else {
                calibrate(
                    &[&period(if held.is_some() { mask(true) } else { None })],
                    columns,
                )
            };
            let lp = period(if held.is_some() { mask(false) } else { None })
                .log_probability(&beta, columns);
            (lp, beta)
        };
        let x = table(&mantle(0.));
        let total: f64 = n.iter().sum();
        let mut held = vec![vec![0.; n.len()]; ladder.len()];
        for h in 0..8 {
            if !(0..n.len()).any(|k| sector[k] == h && n[k] > 0.) {
                continue;
            }
            for (v, (_, columns)) in held.iter_mut().zip(&ladder) {
                let (lp, _) = score(&x, columns, Some(h));
                (0..n.len())
                    .filter(|&k| sector[k] == h)
                    .for_each(|k| v[k] = lp[k]);
            }
        }
        let compare = |a: usize, b: usize| {
            let (mut g, mut blocks) = (vec![], vec![]);
            for k in 0..n.len() {
                for _ in 0..n[k] as usize {
                    g.push(held[a][k] - held[b][k]);
                    blocks.push(
                        ((90. + grid.latlon[watch.cells[k]][0]) / 4.) as usize * 1000
                            + (grid.latlon[watch.cells[k]][1] + 180.) as usize / 20,
                    );
                }
            }
            json!({"gain": mean(&g), "interval": bootstrap(&g, &blocks, 2000, 5)})
        };
        // In-sample gain of the mantle terms, against the same field turned
        // about the pole. This keeps its spatial smoothness intact.
        let inside = |x: &[f64], c: &[usize]| {
            let (lp, _) = score(x, c, None);
            lp.iter()
                .zip(&n)
                .filter(|(_, n)| **n > 0.)
                .map(|(l, n)| l * n)
                .sum::<f64>()
                / total
        };
        let floor = inside(&x, &ladder[1].1);
        let turns: Vec<f64> = (2..=34).map(|i| f64::from(i) * 10.).collect();
        let spun = |c: &[usize]| {
            let real = inside(&x, c) - floor;
            let mut other = parallel::map(&turns, |a| {
                inside(&table(&mantle(a.to_radians())), c) - floor
            });
            let above = other.iter().filter(|v| **v >= real).count();
            other.sort_by(f64::total_cmp);
            json!({"gain": real, "rotations": turns.len(), "as_large": above, "p": (above + 1) as f64 / (turns.len() + 1) as f64, "median": other[other.len() / 2], "largest": other[other.len() - 1]})
        };
        let (expected, _) = score(&x, &ladder[1].1, None);
        let sites: Vec<Value> = SITES
            .iter()
            .map(|(name, lat, lon)| {
                let here: Vec<usize> = (0..n.len())
                    .filter(|&k| arc(grid.centers[watch.cells[k]], unit(*lat, *lon)) < 100.)
                    .collect();
                let seen: f64 = here.iter().map(|&k| n[k]).sum();
                let model: f64 = here.iter().map(|&k| expected[k].exp() * total).sum();
                json!({"name": name, "cell_months": seen, "expected_from_stations": model})
            })
            .collect();
        json!({
            "cell_months": total, "occupied_cells": n.iter().filter(|n| **n > 0.).count(),
            "coefficients": ladder.iter().map(|(k, c)| (k.to_string(), json!(score(&x, c, None).1))).collect::<serde_json::Map<_, _>>(),
            "leave_one_sector_out": {"stations over uniform": compare(1, 0), "temperature over stations": compare(2, 1), "gradient over stations": compare(3, 1), "both over stations": compare(4, 1)},
            "rotation_null": {"temperature": spun(&ladder[2].1), "gradient": spun(&ladder[3].1), "both": spun(&ladder[4].1)},
            "sites": sites,
        })
    };
    let location = json!({
        "all": locate(&|_| true),
        "subsurface": locate(&|s| s.subsurface()),
        "deep": locate(&|s| s.deep()),
    });
    eprintln!("location models done");

    // Do deep events sit on steeper mantle gradients than shallow events
    // recorded in the same months and sector? Permute labels inside blocks.
    // Each cell votes once per block and depth class, so a swarm is one vote.
    type Vote = (bool, f64, f64);
    let mut blocks: BTreeMap<(usize, usize), Vec<Vote>> = BTreeMap::new();
    let mut voted = BTreeSet::new();
    for s in away.iter().filter(|s| s.precise() && s.at.depth < FLOOR) {
        let quarter = ((s.at.time - year(FIRST)) / 91.3125) as usize;
        if !voted.insert((grid.index(s.at.lat, s.at.lon), quarter, s.deep())) {
            continue;
        }
        if let Some([t, g]) = fields.mantle(polar(s.at.lat, s.at.lon)) {
            let key = (
                ((s.at.lon + 180.) / 30.) as usize,
                ((s.at.time - year(FIRST)) / 91.3125) as usize,
            );
            blocks.entry(key).or_default().push((s.deep(), g, t));
        }
    }
    blocks.retain(|_, v| v.iter().any(|e| e.0) && v.iter().any(|e| !e.0));
    let contrast = |labels: &BTreeMap<(usize, usize), Vec<bool>>, f: usize| {
        // Weight each block by its number of deep events.
        let (mut sum, mut weight) = (0., 0.);
        for (k, v) in &blocks {
            let side = |want: bool| {
                mean(
                    &v.iter()
                        .zip(&labels[k])
                        .filter(|(_, l)| **l == want)
                        .map(|(e, _)| if f == 0 { e.1 } else { e.2 })
                        .collect::<Vec<_>>(),
                )
            };
            let w = v.iter().filter(|e| e.0).count() as f64;
            sum += w * (side(true) - side(false));
            weight += w;
        }
        sum / weight
    };
    let truth: BTreeMap<_, Vec<bool>> = blocks
        .iter()
        .map(|(k, v)| (*k, v.iter().map(|e| e.0).collect()))
        .collect();
    let observed = [contrast(&truth, 0), contrast(&truth, 1)];
    let mut rng = Rng::new(77);
    let mut extreme = [0_u32; 2];
    for _ in 0..2000 {
        let mut l = truth.clone();
        for v in l.values_mut() {
            for i in (1..v.len()).rev() {
                v.swap(i, rng.below(i + 1));
            }
        }
        for f in 0..2 {
            extreme[f] += u32::from(contrast(&l, f).abs() >= observed[f].abs());
        }
    }
    let matched = json!({
        "blocks": blocks.len(), "votes": "one per 62 km cell, quarter and depth class", "deep": blocks.values().flatten().filter(|e| e.0).count(), "shallow": blocks.values().flatten().filter(|e| !e.0).count(),
        "gradient_difference_k_per_100km": observed[0], "gradient_p": f64::from(extreme[0] + 1) / 2001.,
        "temperature_difference_k": observed[1], "temperature_p": f64::from(extreme[1] + 1) / 2001.,
    });

    // Geometry from well located events with a resolved, nonzero depth.
    let sharp: Vec<&Shock> = away
        .iter()
        .copied()
        .filter(|s| s.precise() && s.at.depth > TOP && s.at.depth < FLOOR)
        .collect();
    let quarter = |s: &Shock| ((s.at.time - year(FIRST)) / 91.3125) as usize;
    let folds: [usize; 2] = [0, 1];
    let scored = parallel::map(&folds, |&f| {
        let (test, train): (Vec<&Shock>, Vec<&Shock>) =
            sharp.iter().copied().partition(|s| quarter(s) % 2 == f);
        let models = geometry(&train);
        test.iter()
            .map(|s| {
                let n = s.noise();
                (
                    models.each_ref().map(|m| {
                        (0.99 * m.log_density(s.at.at, Some(&n)).exp()
                            + 0.01 / (4. * std::f64::consts::PI * R * R * 0.034 * 100.))
                            .ln()
                    }),
                    quarter(s),
                )
            })
            .collect::<Vec<_>>()
    })
    .concat();
    let versus = |a: usize, b: usize| {
        let g: Vec<f64> = scored.iter().map(|(l, _)| l[a] - l[b]).collect();
        let q: Vec<usize> = scored.iter().map(|(_, q)| *q).collect();
        json!({"gain": mean(&g), "interval": bootstrap(&g, &q, 2000, 6)})
    };
    let [_, _, curved] = geometry(&sharp);
    let mut patches: Vec<Value> = curved
        .patches
        .iter()
        .map(|p| {
            let mid = p.surface(0., 0.);
            let [lat, lon, depth] = geodetic(mid);
            let [dip, azimuth] = attitude(p.normal(0., 0.), lat, lon);
            let m = fields.mantle(polar(lat, lon));
            let near = SITES.iter().map(|s| (arc(unit(s.1, s.2), unit(lat, lon)), s.0)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            json!({"lat": lat, "lon": lon, "depth": depth, "dip": dip, "azimuth": azimuth, "n": p.n, "spread": p.spread, "sigma": p.sigma, "curvature": p.curvatures(0., 0.),
                "sheetlike": world::sheetlike(p), "temperature": m.map(|m| m[0]), "gradient": m.map(|m| m[1]), "site": near.1, "site_km": near.0,
                "origin": p.origin, "axes": p.axes, "coef": p.coef})
        })
        .collect();
    patches.sort_by(|a, b| {
        b["n"]
            .as_f64()
            .unwrap()
            .total_cmp(&a["n"].as_f64().unwrap())
    });
    eprintln!("geometry done: {} patches", patches.len());

    let rhythm: Vec<Value> = SITES
        .iter()
        .flat_map(|(name, lat, lon)| {
            let near = unit(*lat, *lon);
            let class = |label: &str, f: &dyn Fn(&Shock) -> bool| {
                let t: Vec<f64> = all.iter().filter(|s| arc(s.at.unit, near) < 100. && f(s)).map(|s| s.at.time).collect();
                (t.len() >= 20).then(|| {
                    let p = [1., 0.517_525, 1.035_05, 14.765].map(|d| schuster(&t, d));
                    json!({"site": name, "depths": label, "events": t.len(), "independent": p[0].0, "solar_day": p[0].1, "m2_tide": p[1].1, "lunar_day": p[2].1, "fortnight": p[3].1,
                        "stands_out": {"solar_day": stands_out(&t, 1.), "m2_tide": stands_out(&t, 0.517_525), "fortnight": stands_out(&t, 14.765)}})
                })
            };
            [class("surface node", &|s| s.at.depth < TOP), class("subsurface", &|s| s.subsurface())]
        })
        .flatten()
        .collect();
    let class = |f: &dyn Fn(&Shock) -> bool| away.iter().filter(|s| f(s)).count();
    let watched = |r: usize| {
        watch.months.iter().filter(|m| m[r] >= 12.).count() as f64 / watch.cells.len() as f64
    };
    Ok(json!({
        "events": all.len(), "near_erebus": all.len() - away.len(),
        "elsewhere": {"n": away.len(), "surface_node": class(&|s| s.at.depth < TOP), "depth_limit": class(&|s| s.at.depth >= FLOOR), "subsurface": class(&|s| s.subsurface()), "deep": class(&|s| s.deep()), "precise": class(&|s| s.precise())},
        "coverage": {"cells": watch.cells.len(), "radius_km": RADII, "share_watched_a_year": [watched(0), watched(1), watched(2), watched(3)]},
        "location": location, "deep_against_shallow": matched,
        "geometry": {"events": sharp.len(), "scored": scored.len(), "flat over blob": versus(1, 0), "curved over flat": versus(2, 1), "patches": patches},
        "rhythm": rhythm,
        "cells": watch.cells.iter().enumerate().map(|(k, &c)| { let [lat, lon] = grid.latlon[c]; json!([lat, lon, watch.months[k][2], watch.nearest[k]]) }).collect::<Vec<_>>(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polar_projection_matches_published_control_values() {
        // The pole maps to the origin and 71 degrees south has true scale.
        assert!(polar(-90., 0.)[0].hypot(polar(-90., 0.)[1]) < 1e-9);
        // EPSG Guidance Note 7-2, method 9829, with its false origin removed.
        let [x, y] = polar(-75., 50.);
        assert!(
            (x - 1_255.380_79).abs() < 0.001 && (y - 1_053.389_56).abs() < 0.001,
            "{x} {y}"
        );
        let [a, b] = [polar(-71., 10.), polar(-71., 11.)];
        let true_km = 6378.137 * 71_f64.to_radians().cos()
            / (1. - 0.006_694_38 * 71_f64.to_radians().sin().powi(2)).sqrt()
            * 1_f64.to_radians();
        assert!(((a[0] - b[0]).hypot(a[1] - b[1]) - true_km).abs() < 0.01);
    }

    #[test]
    fn phase_test_flags_daily_events_and_passes_random_ones() {
        let daily: Vec<f64> = (0..200)
            .map(|i| f64::from(i) + 0.3 + 0.05 * f64::from(i % 5))
            .collect();
        assert!(schuster(&daily, 1.).1 < 1e-20);
        let mut r = Rng::new(1);
        let mut any: Vec<f64> = (0..200).map(|_| 200. * r.unit()).collect();
        any.sort_by(f64::total_cmp);
        assert!(schuster(&any, 1.).1 > 0.001);
    }
}
