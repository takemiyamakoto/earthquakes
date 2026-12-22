//! Compare fitted sheets with evidence that never entered the fit.
//!
//! Three checks: do sheets fitted to separate decades agree, do they follow
//! the Slab2 surfaces, and do focal mechanisms align with them?
use crate::data::{proximity, root, threshold, year, Quake, Result};
use crate::depths::{blocks, contrast};
use crate::features::{crossings, measured, Seam};
use crate::geo::{arc, attitude, ecef, enu, geodetic, unit};
use crate::score::{self, column, floored, mean};
use crate::world::{self, sheetlike};
use curved_patches::{
    dot,
    linalg::{cross, norm, scale, sub},
    parallel, regress,
    rng::Rng,
    Mixture, Patch, V3,
};
use serde_json::{json, Value};
use std::collections::HashMap;

fn angle(a: V3, b: V3) -> f64 {
    dot(a, b).abs().min(1.).acos().to_degrees()
}
fn median(v: &[f64]) -> Option<f64> {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied()
}
fn ranks(v: &[f64]) -> Vec<f64> {
    let mut o: Vec<usize> = (0..v.len()).collect();
    o.sort_by(|&a, &b| v[a].total_cmp(&v[b]));
    let mut r = vec![0.; v.len()];
    o.iter().enumerate().for_each(|(i, &k)| r[k] = i as f64);
    r
}
fn spearman(a: &[f64], b: &[f64]) -> f64 {
    let (a, b) = (ranks(a), ranks(b));
    let (p, q) = (mean(&a), mean(&b));
    let s = |x: &[f64], y: &[f64], p: f64, q: f64| {
        x.iter().zip(y).map(|(x, y)| (x - p) * (y - q)).sum::<f64>()
    };
    s(&a, &b, p, q) / (s(&a, &a, p, p) * s(&b, &b, q, q)).sqrt()
}

struct Node {
    slab: String,
    at: V3,
    normal: V3,
}
/// Slab2 nodes in one-degree bins.
pub struct Slabs {
    nodes: Vec<Node>,
    bins: HashMap<(i32, i32), Vec<usize>>,
}
impl Slabs {
    pub fn load() -> Result<Self> {
        let mut raw: HashMap<(String, i32, i32), [f64; 3]> = HashMap::new();
        let mut reader = csv::Reader::from_path(root().join("data/reference/slab2.csv"))?;
        for r in reader.records() {
            let r = r?;
            let (lat, lon, z): (f64, f64, f64) = (r[1].parse()?, r[2].parse()?, r[3].parse()?);
            raw.insert(
                (
                    r[0].to_string(),
                    (lat * 5.).round() as i32,
                    (lon * 5.).round() as i32,
                ),
                [lat, lon, z],
            );
        }
        let mut keys: Vec<_> = raw.keys().cloned().collect();
        keys.sort();
        let (mut nodes, mut bins) = (vec![], HashMap::<_, Vec<usize>>::new());
        for k in keys {
            let get = |a: i32, b: i32| {
                raw.get(&(k.0.clone(), k.1 + a, (k.2 + b + 900).rem_euclid(1800) - 900))
                    .map(|p| ecef(p[0], p[1], p[2]))
            };
            // Central differences where possible, one sided at the edge.
            let along = |a: i32, b: i32| match (get(a, b), get(-a, -b)) {
                (Some(p), Some(q)) => Some(sub(p, q)),
                (Some(p), None) => get(0, 0).map(|o| sub(p, o)),
                (None, Some(q)) => get(0, 0).map(|o| sub(o, q)),
                _ => None,
            };
            if let (Some(n), Some(e)) = (along(1, 0), along(0, 1)) {
                let c = cross(e, n);
                let p = raw[&k];
                bins.entry(((p[0]).floor() as i32, (p[1]).floor() as i32))
                    .or_default()
                    .push(nodes.len());
                nodes.push(Node {
                    slab: k.0.clone(),
                    at: ecef(p[0], p[1], p[2]),
                    normal: scale(c, 1. / norm(c)),
                });
            }
        }
        Ok(Self { nodes, bins })
    }
    fn around(&self, lat: f64, lon: f64) -> impl Iterator<Item = &Node> {
        let reach = (1. / lat.to_radians().cos().max(0.2)).ceil() as i32;
        let (a, b) = (lat.floor() as i32, lon.floor() as i32);
        (-1..=1)
            .flat_map(move |i| {
                (-reach..=reach).map(move |j| (a + i, (b + j + 180).rem_euclid(360) - 180))
            })
            .filter_map(|k| self.bins.get(&k))
            .flatten()
            .map(|&i| &self.nodes[i])
    }
    /// Signed distance along the slab normal, positive above the slab, and
    /// that normal, when the point projects onto a mapped part of a slab.
    fn nearest(&self, p: V3) -> Option<(f64, V3, &str)> {
        let [lat, lon, _] = geodetic(p);
        let (gap, node) = self
            .around(lat, lon)
            .map(|n| (norm(sub(p, n.at)), n))
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        let d = dot(sub(p, node.at), node.normal);
        let up = dot(node.normal, unit(lat, lon)).signum();
        ((gap * gap - d * d).max(0.).sqrt() < 25. && d.abs() < 100.).then_some((
            up * d,
            node.normal,
            node.slab.as_str(),
        ))
    }
}

pub struct Agreement {
    slab: String,
    distance: f64,
    angle: f64,
    curvature: Option<f64>,
    share: f64,
}
/// Samples over one spread of a patch, compared with the nearest slab.
fn follow(p: &Patch, normal: impl Fn(f64, f64) -> V3, slabs: &Slabs) -> Option<Agreement> {
    let (mut d, mut a, mut name, mut tried) = (vec![], vec![], String::new(), 0.);
    for i in -2..=2 {
        for j in -2..=2 {
            let (u, v) = (
                0.5 * f64::from(i) * p.spread[0],
                0.5 * f64::from(j) * p.spread[1],
            );
            let x = p.surface(u, v);
            if !(5. ..=690.).contains(&geodetic(x)[2]) {
                continue;
            }
            tried += 1.;
            if let Some((gap, n, slab)) = slabs.nearest(x) {
                d.push(gap);
                a.push(angle(n, normal(u, v)));
                name = slab.to_string();
            }
        }
    }
    if d.len() < 5 {
        return None;
    }
    // Slab2's own bending inside the patch footprint, in patch coordinates.
    let [lat, lon, _] = geodetic(p.origin);
    let (mut x, mut y) = (vec![], vec![]);
    for n in slabs.around(lat, lon).filter(|n| n.slab == name) {
        let [u, v, w] = p.local(n.at);
        let (s, t) = (u / p.spread[0], v / p.spread[1]);
        if s.hypot(t) < 2. && w.abs() < 100. {
            x.push([s, t, s * s, s * t, t * t]);
            y.push(w);
        }
    }
    let curvature = (x.len() >= 12)
        .then(|| regress::fit(&x, &y, &vec![1.; x.len()], [0.; 5], 1000).ok())
        .flatten()
        .map(|(c, b)| {
            let [s, t] = p.spread;
            let q = Patch {
                coef: [
                    b,
                    c[0] / s,
                    c[1] / t,
                    c[2] / (s * s),
                    c[3] / (s * t),
                    c[4] / (t * t),
                ],
                ..p.clone()
            };
            q.curvatures(0., 0.)[0].abs()
        });
    Some(Agreement {
        slab: name,
        distance: median(&d)?,
        angle: median(&a)?,
        curvature,
        share: d.len() as f64 / tried,
    })
}

struct Tensor {
    at: V3,
    depth: f64,
    planes: [V3; 2],
    pressure: V3,
    tension: V3,
}
/// Global CMT solutions. The catalog itself is not redistributed here.
fn tensors() -> Result<Vec<Tensor>> {
    let text = std::fs::read_to_string(root().join(".cache/sources/gcmt/jan76_dec20.ndk"))?;
    let lines: Vec<&str> = text.lines().collect();
    let mut out = vec![];
    for r in lines.chunks_exact(5) {
        let f = |line: usize, a: usize, b: usize| {
            r[line].get(a..b).and_then(|s| s.trim().parse::<f64>().ok())
        };
        let row = || -> Option<Tensor> {
            let (lat, lon, depth) = (f(2, 22, 29)?, f(2, 34, 42)?, f(2, 48, 53)?);
            let [e, n, up] = enu(lat, lon);
            let world =
                |x: f64, y: f64, z: f64| std::array::from_fn(|i| x * e[i] + y * n[i] + z * up[i]);
            let axis = |a: usize| -> Option<V3> {
                let (plunge, az) = (
                    f(4, a + 8, a + 11)?.to_radians(),
                    f(4, a + 11, a + 15)?.to_radians(),
                );
                Some(world(
                    plunge.cos() * az.sin(),
                    plunge.cos() * az.cos(),
                    -plunge.sin(),
                ))
            };
            let plane = |a: usize| -> Option<V3> {
                let (strike, dip) = (
                    f(4, a, a + 3)?.to_radians(),
                    f(4, a + 4, a + 6)?.to_radians(),
                );
                let az = strike + std::f64::consts::FRAC_PI_2;
                Some(world(dip.sin() * az.sin(), dip.sin() * az.cos(), dip.cos()))
            };
            Some(Tensor {
                at: ecef(lat, lon, depth),
                depth,
                planes: [plane(57)?, plane(69)?],
                pressure: axis(33)?,
                tension: axis(3)?,
            })
        };
        if let Some(t) = row() {
            out.push(t);
        }
    }
    if out.len() * 5 < lines.len() * 9 / 10 {
        return Err("could not read most Global CMT records".into());
    }
    Ok(out)
}

/// Sheets that a fit to separate years places in the same position.
fn replicate(p: &Patch, other: &Mixture) -> Option<(f64, f64)> {
    let mid = p.surface(0., 0.);
    other
        .patches
        .iter()
        .filter(|q| sheetlike(q))
        .filter_map(|q| {
            let [u, v, _] = q.local(mid);
            (q.reach(u, v) < 2.).then(|| (q.distance(mid), angle(q.normal(u, v), p.normal(0., 0.))))
        })
        .min_by(|a, b| (a.0 / 10. + a.1 / 15.).total_cmp(&(b.0 / 10. + b.1 / 15.)))
}

fn line(s: &Seam) -> Vec<V3> {
    s.path
        .iter()
        .flatten()
        .map(|p| ecef(p[0], p[1], p[2]))
        .collect()
}

/// Share of seam points in one fit that lie near a seam of another fit,
/// against ordinary points on the same two sheets.
fn repeated(a: &Mixture, sa: &[Seam], sb: &[Seam]) -> Value {
    let target: Vec<V3> = sb.iter().flat_map(line).collect();
    let near = |p: V3| target.iter().any(|q| norm(sub(p, *q)) < 25.);
    let mut rng = Rng::new(9);
    let mut rows = vec![];
    for s in sa {
        let pts = line(s);
        let hit = pts.iter().filter(|p| near(**p)).count() as f64 / pts.len() as f64;
        let mut other = vec![];
        while other.len() < 200 {
            let p = &a.patches[s.patches[rng.below(2)]];
            let (u, v) = (p.spread[0] * rng.normal(), p.spread[1] * rng.normal());
            let x = p.surface(u, v);
            if p.reach(u, v) < 2. {
                other.push(f64::from(near(x)));
            }
        }
        rows.push((hit, mean(&other)));
    }
    let d: Vec<f64> = rows.iter().map(|r| r.0 - r.1).collect();
    let ids: Vec<usize> = (0..d.len()).collect();
    json!({"seams": rows.len(), "within_25_km": mean(&rows.iter().map(|r| r.0).collect::<Vec<_>>()), "ordinary_points": mean(&rows.iter().map(|r| r.1).collect::<Vec<_>>()),
        "difference": mean(&d), "interval": score::bootstrap(&d, &ids, 2000, 12)})
}

pub fn study(all: &[Quake]) -> Result<Value> {
    let cut = year(2024);
    let past = measured(&all[..all.partition_point(|e| e.time < cut)]);
    let split = past.partition_point(|e| e.time < year(2015));
    let (old, _) = world::pair(&past[..split]);
    let (new, _) = world::pair(&past[split..]);
    let (full, regional) = world::pair(&past);
    eprintln!(
        "geometry ready: {} {} {}",
        old.patches.len(),
        new.patches.len(),
        full.patches.len()
    );

    // Does the longer record place later events better?
    let test: Vec<Quake> = measured(&all[all.partition_point(|e| e.time < cut)..]);
    let near = proximity(all);
    let limit = threshold(&near.iter().map(|p| p.1).collect::<Vec<_>>());
    let lone: HashMap<&str, bool> = all
        .iter()
        .zip(&near)
        .map(|(e, p)| (e.id.as_str(), p.1 > limit))
        .collect();
    let keep: Vec<bool> = test.iter().map(|e| lone[e.id.as_str()]).collect();
    let everyone = vec![true; test.len()];
    let block = blocks(&test);
    let mut place = vec![];
    for (m, train) in [(&new, &past[split..]), (&full, &past[..])] {
        let profile = score::profile(train);
        let p = parallel::map(&test, |e| floored(m.log_density(e.at, None).exp()));
        let d = parallel::map(&test, |e| score::depth(&column(m, e), &profile, e.depth));
        place.push((
            p,
            d.iter().map(|d| -d.crps).collect::<Vec<_>>(),
            mean(&d.iter().map(|d| d.error).collect::<Vec<_>>()),
        ));
    }
    let longer = json!({
        "recent": {"years": [2015, 2023], "events": past.len() - split, "place": mean(&place[0].0), "depth_crps": -mean(&place[0].1), "depth_mae": place[0].2},
        "all": {"years": [1990, 2023], "events": past.len(), "place": mean(&place[1].0), "depth_crps": -mean(&place[1].1), "depth_mae": place[1].2},
        "place": contrast(&place[1].0, &place[0].0, &everyone, &block), "place_declustered": contrast(&place[1].0, &place[0].0, &keep, &block),
        "depth_crps": contrast(&place[1].1, &place[0].1, &everyone, &block),
    });

    let sheets: Vec<usize> = (0..full.patches.len())
        .filter(|&i| sheetlike(&full.patches[i]))
        .collect();
    let seams = crossings(&full);
    let (seams_old, seams_new) = (crossings(&old), crossings(&new));

    // Independent decades.
    let copies: Vec<Option<(f64, f64)>> = old
        .patches
        .iter()
        .filter(|p| sheetlike(p))
        .map(|p| replicate(p, &new))
        .collect();
    let same = |r: &Option<(f64, f64)>| r.is_some_and(|(d, a)| d < 15. && a < 20.);
    let decades = json!({
        "earlier": {"years": [1990, 2014], "events": split, "sheets": copies.len(), "seams": seams_old.len()},
        "later": {"years": [2015, 2023], "events": past.len() - split, "sheets": new.patches.iter().filter(|p| sheetlike(p)).count(), "seams": seams_new.len()},
        "overlapping": copies.iter().flatten().count(),
        "within_15_km_and_20_degrees": copies.iter().filter(|r| same(r)).count(),
        "median_distance_km": median(&copies.iter().flatten().map(|r| r.0).collect::<Vec<_>>()),
        "median_angle": median(&copies.iter().flatten().map(|r| r.1).collect::<Vec<_>>()),
        "seams_repeated": repeated(&old, &seams_old, &seams_new),
        "seams_repeated_reverse": repeated(&new, &seams_new, &seams_old),
    });
    eprintln!("decades compared");

    // Slab2. The null keeps each sheet in place and borrows another normal,
    // expressed in local east, north and up.
    let slabs = Slabs::load()?;
    let fits: Vec<Option<Agreement>> = parallel::map(&sheets, |&i| {
        let p = &full.patches[i];
        follow(p, |u, v| p.normal(u, v), &slabs)
    });
    let on: Vec<usize> = (0..sheets.len()).filter(|&k| fits[k].is_some()).collect();
    let local = |p: &Patch| {
        let [lat, lon, _] = geodetic(p.origin);
        let n = p.normal(0., 0.);
        enu(lat, lon).map(|a| dot(a, n))
    };
    let mut rng = Rng::new(21);
    let borrowed: Vec<f64> = (0..200)
        .map(|_| {
            let v: Vec<f64> = on
                .iter()
                .map(|&k| {
                    let p = &full.patches[sheets[k]];
                    let c = local(&full.patches[sheets[on[rng.below(on.len())]]]);
                    let [lat, lon, _] = geodetic(p.origin);
                    let axes = enu(lat, lon);
                    let n: V3 = std::array::from_fn(|i| (0..3).map(|j| c[j] * axes[j][i]).sum());
                    let mid = slabs.nearest(p.surface(0., 0.));
                    mid.map_or(90., |m| angle(m.1, n))
                })
                .collect();
            median(&v).unwrap()
        })
        .collect();
    let got: Vec<&Agreement> = fits.iter().flatten().collect();
    let bends: Vec<(f64, f64)> = on
        .iter()
        .filter_map(|&k| {
            let a = fits[k].as_ref()?;
            Some((
                full.patches[sheets[k]].curvatures(0., 0.)[0].abs(),
                a.curvature?,
            ))
        })
        .collect();
    let (ours, theirs): (Vec<f64>, Vec<f64>) = bends.into_iter().unzip();
    let rho = spearman(&ours, &theirs);
    let mut other = theirs.clone();
    let above = (0..2000)
        .filter(|_| {
            for i in (1..other.len()).rev() {
                other.swap(i, rng.below(i + 1));
            }
            spearman(&ours, &other).abs() >= rho.abs()
        })
        .count();
    let slab2 = json!({
        "sheets": sheets.len(), "on_slab": got.len(),
        "median_distance_km": median(&got.iter().map(|a| a.distance.abs()).collect::<Vec<_>>()),
        "median_offset_km": median(&got.iter().map(|a| a.distance).collect::<Vec<_>>()),
        "median_angle": median(&got.iter().map(|a| a.angle).collect::<Vec<_>>()),
        "within_20_degrees": got.iter().filter(|a| a.angle < 20.).count(),
        "borrowed_angle": {"median": median(&borrowed), "smallest": borrowed.iter().copied().fold(f64::INFINITY, f64::min)},
        "curvature": {"n": ours.len(), "spearman": rho, "p": (above + 1) as f64 / 2001., "median_sheet": median(&ours), "median_slab": median(&theirs)},
    });
    eprintln!("slab2 compared");

    // Focal mechanisms near a sheet, by depth.
    let cmt = tensors()?;
    let matched: Vec<(usize, &Tensor, V3)> = parallel::map(&cmt, |t| {
        sheets
            .iter()
            .enumerate()
            .filter_map(|(k, &i)| {
                let p = &full.patches[i];
                let [u, v, _] = p.local(t.at);
                let d = p.distance(t.at);
                (p.reach(u, v) < 1.5 && d < 2. * p.sigma + 10.).then(|| (k, d, p.normal(u, v)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _, n)| (k, n))
    })
    .into_iter()
    .zip(&cmt)
    .filter_map(|(m, t)| m.map(|(k, n)| (k, t, n)))
    .collect();
    let nearest_plane =
        |t: &Tensor, n: V3| t.planes.iter().map(|p| angle(*p, n)).fold(90., f64::min);
    // How far the closer of the P and T axes lies out of the sheet.
    let axis = |t: &Tensor, n: V3| {
        [t.pressure, t.tension]
            .iter()
            .map(|a| 90. - angle(*a, n))
            .fold(90., f64::min)
    };
    let bands: [(&str, f64, f64); 4] = [
        ("0-35 km", 0., 35.),
        ("35-70 km", 35., 70.),
        ("70-300 km", 70., 300.),
        ("300-700 km", 300., 701.),
    ];
    let mechanisms: Vec<Value> = bands.iter().map(|&(name, lo, hi)| {
        let here: Vec<&(usize, &Tensor, V3)> = matched.iter().filter(|m| (lo..hi).contains(&m.1.depth)).collect();
        // Each sheet votes once through its median, so long sequences do not dominate.
        let per = |f: &dyn Fn(&Tensor, V3) -> f64, swap: Option<&[V3]>| {
            let mut by: std::collections::BTreeMap<usize, Vec<f64>> = Default::default();
            for (i, m) in here.iter().enumerate() {
                by.entry(m.0).or_default().push(f(m.1, swap.map_or(m.2, |s| s[i])));
            }
            by.values().filter(|v| v.len() >= 5).filter_map(|v| median(v)).collect::<Vec<_>>()
        };
        let mut draws = [vec![], vec![]];
        let mut r = Rng::new(31);
        for _ in 0..200 {
            // Keep the sheet's dip and turn its dip direction at random.
            let mut turn: HashMap<usize, (f64, f64)> = HashMap::new();
            let swap: Vec<V3> = here.iter().map(|m| {
                let (s, c) = turn.entry(m.0).or_insert_with(|| (r.unit() * std::f64::consts::TAU).sin_cos());
                let [lat, lon, _] = geodetic(m.1.at);
                let [e, n, up] = enu(lat, lon);
                let [x, y, z] = [e, n, up].map(|a| dot(a, m.2));
                let (x, y) = (x * *c - y * *s, x * *s + y * *c);
                std::array::from_fn(|i| x * e[i] + y * n[i] + z * up[i])
            }).collect();
            draws[0].push(mean(&per(&nearest_plane, Some(&swap))));
            draws[1].push(mean(&per(&axis, Some(&swap))));
        }
        let test = |f: &dyn Fn(&Tensor, V3) -> f64, d: &[f64]| {
            let v = per(f, None);
            let real = mean(&v);
            json!({"sheets": v.len(), "mean_angle": real, "turned": mean(d), "p": (d.iter().filter(|x| **x <= real).count() + 1) as f64 / (d.len() + 1) as f64})
        };
        json!({"depths": name, "mechanisms": here.len(), "nodal_plane": test(&nearest_plane, &draws[0]), "stress_axis": test(&axis, &draws[1])})
    }).collect();
    eprintln!("mechanisms compared: {} of {}", matched.len(), cmt.len());

    let mut by_sheet: HashMap<usize, Vec<f64>> = HashMap::new();
    matched.iter().for_each(|m| {
        by_sheet
            .entry(m.0)
            .or_default()
            .push(nearest_plane(m.1, m.2))
    });
    let place: HashMap<usize, usize> = sheets.iter().enumerate().map(|(k, i)| (*i, k)).collect();
    let patches: Vec<Value> = full.patches.iter().enumerate().map(|(i, p)| {
        let mid = p.surface(0., 0.);
        let [lat, lon, depth] = geodetic(mid);
        let [dip, azimuth] = attitude(p.normal(0., 0.), lat, lon);
        let k = place.get(&i);
        let slab = k.and_then(|k| fits[*k].as_ref());
        let cmt = k.and_then(|k| by_sheet.get(k)).filter(|v| v.len() >= 5);
        // A sheet in the full fit is replicated when each half has a match.
        let twin = k.is_some() && same(&replicate(p, &old)) && same(&replicate(p, &new));
        json!({
            "origin": geodetic(p.origin), "axes": p.axes, "coef": p.coef, "spread": p.spread, "sigma": p.sigma, "n": p.n, "weight": p.weight,
            "center": [lat, lon, depth], "dip": dip, "azimuth": azimuth, "curvature": p.curvatures(0., 0.), "sheet": k.is_some(), "replicated": twin,
            "slab": slab.map(|s| json!({"name": s.slab, "offset": s.distance, "angle": s.angle, "share": s.share})),
            "mechanisms": cmt.map(|v| json!({"n": v.len(), "angle": median(v)})),
        })
    }).collect();
    let later: Vec<V3> = seams_new.iter().flat_map(line).collect();
    let earlier: Vec<V3> = seams_old.iter().flat_map(line).collect();
    let lines: Vec<Value> = seams.iter().map(|s| {
        let pts = line(s);
        let seen = |t: &[V3]| pts.iter().filter(|p| t.iter().any(|q| norm(sub(**p, *q)) < 25.)).count() as f64 / pts.len() as f64;
        let length: f64 = s.path.iter().map(|e| norm(sub(ecef(e[0][0], e[0][1], e[0][2]), ecef(e[1][0], e[1][1], e[1][2])))).sum();
        json!({"patches": s.patches, "angle": s.angle, "km": length, "earlier": seen(&earlier), "later": seen(&later), "path": s.path})
    }).collect();
    let _ = arc;
    Ok(json!({
        "fit": {"years": [1990, 2023], "events": past.len(), "excluded": all.partition_point(|e| e.time < cut) - past.len()},
        "longer_record": longer, "decades": decades, "slab2": slab2, "mechanisms": mechanisms,
        "patches": patches, "seams": lines, "regional": regional.patches.len(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slab_surfaces_report_signed_distance_and_normal() {
        let s = Slabs::load().unwrap();
        // Take a real interior node and step along its normal.
        let n = s
            .nodes
            .iter()
            .find(|n| n.slab == "ker" && (200. ..260.).contains(&geodetic(n.at)[2]))
            .unwrap();
        let [lat, lon, _] = geodetic(n.at);
        let up = dot(n.normal, unit(lat, lon)).signum();
        let p = std::array::from_fn(|i| n.at[i] + up * 12. * n.normal[i]);
        let (d, normal, name) = s.nearest(p).unwrap();
        assert_eq!(name, "ker");
        assert!((d - 12.).abs() < 3. && angle(normal, n.normal) < 8., "{d}");
        assert!(s.nearest(ecef(0., -30., 10.)).is_none());
    }

    #[test]
    fn rank_correlation_has_the_right_sign() {
        let a: Vec<f64> = (0..20).map(f64::from).collect();
        let b: Vec<f64> = a.iter().map(|x| (-x).exp()).collect();
        assert!((spearman(&a, &a) - 1.).abs() < 1e-12 && (spearman(&a, &b) + 1.).abs() < 1e-12);
    }
}
