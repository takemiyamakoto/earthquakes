//! Catalog loading, reporting conventions and declustering.
use crate::geo::{arc, ecef, unit};
use curved_patches::{parallel, V3};
use std::{collections::HashMap, error::Error, path::PathBuf};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Clone, Debug)]
pub struct Quake {
    pub id: String,
    /// Days since 1970-01-01 UTC.
    pub time: f64,
    pub lat: f64,
    pub lon: f64,
    pub depth: f64,
    pub mag: f64,
    pub unit: V3,
    pub at: V3,
}

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

/// Days from the civil date, after Howard Hinnant's public-domain algorithm.
pub fn civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}
pub fn year(y: i64) -> f64 {
    civil(y, 1, 1) as f64
}

pub fn timestamp(s: &str) -> Option<f64> {
    let n = |a: usize, b: usize| s.get(a..b)?.parse::<f64>().ok();
    let day = civil(n(0, 4)? as i64, n(5, 7)? as i64, n(8, 10)? as i64) as f64;
    let sec = s.get(17..)?.trim_end_matches('Z').parse::<f64>().ok()?;
    Some(day + (n(11, 13)? * 3600. + n(14, 16)? * 60. + sec) / 86400.)
}

/// AUDIT: nothing at or after this day is read from any file.
static CUT: std::sync::Mutex<f64> = std::sync::Mutex::new(16071.); // 2014-01-01
/// AUDIT: days added to every time in small.csv, for the placebo runs.
static SHIFT: std::sync::Mutex<f64> = std::sync::Mutex::new(0.);
pub fn set_cut(t: f64) {
    assert!(t <= 16071., "nothing after 2013");
    *CUT.lock().unwrap() = t;
}
pub fn set_shift(t: f64) {
    *SHIFT.lock().unwrap() = t;
}

pub fn read(path: &str) -> Result<Vec<Quake>> {
    let mut all = read_whole(path)?;
    let cut = *CUT.lock().unwrap();
    if path.ends_with("small.csv") {
        // The cut comes first, so that nothing after 2013 is ever moved in.
        all.retain(|e| e.time < cut);
        let shift = *SHIFT.lock().unwrap();
        all.iter_mut().for_each(|e| e.time += shift);
    } else {
        all.retain(|e| e.time < cut);
    }
    Ok(all)
}
fn read_whole(path: &str) -> Result<Vec<Quake>> {
    let mut out = vec![];
    let mut reader = csv::Reader::from_path(root().join(path))?;
    for row in reader.deserialize::<HashMap<String, String>>() {
        let row = row?;
        let f = |k: &str| {
            row[k]
                .parse::<f64>()
                .map_err(|e| format!("{path} {k}: {e}"))
        };
        let (lat, lon, depth) = (f("latitude")?, f("longitude")?, f("depth")?);
        out.push(Quake {
            id: row.get("id").cloned().unwrap_or_default(),
            time: timestamp(&row["time"]).ok_or("bad time")?,
            lat,
            lon,
            depth,
            mag: f("mag")?,
            unit: unit(lat, lon),
            at: ecef(lat, lon, depth),
        });
    }
    if !out.windows(2).all(|w| w[0].time <= w[1].time) {
        return Err(format!("{path} is not in time order").into());
    }
    Ok(out)
}

/// The project's 2015-2025 catalog.
pub fn catalog() -> Result<Vec<Quake>> {
    read("data/catalog.csv")
}
/// 1990-2025. The years before 2015 were not used in earlier versions.
#[allow(dead_code)]
pub fn full() -> Result<Vec<Quake>> {
    let mut all = read("data/history.csv")?;
    all.extend(catalog()?);
    Ok(all)
}

/// Default depths assigned when data cannot constrain the source. The
/// catalog used 33 km until about 2008, then 35 km, and 10 km throughout.
/// Older records also favor 100, 150, ... 600 km exactly.
pub fn pinned(depth: f64) -> bool {
    [5., 10., 33., 35.].contains(&depth) || (depth >= 100. && depth % 50. == 0.)
}

/// Nearest-neighbor proximity of Zaliapin and Ben-Zion (2013) with fractal
/// dimension 1.6 and b = 1. Returns each event's parent and log10 proximity.
pub fn proximity(events: &[Quake]) -> Vec<(Option<usize>, f64)> {
    let ids: Vec<usize> = (0..events.len()).collect();
    parallel::map(&ids, |&j| {
        let e = &events[j];
        let mut best = (None, f64::INFINITY);
        for i in (0..j).rev() {
            let p = &events[i];
            let years = ((e.time - p.time) / 365.25).max(1e-7);
            // No earlier event can win once time alone exceeds the best value
            // for a magnitude 9.5 parent at the 1 km distance floor.
            if years.log10() - 9.5 > best.1 {
                break;
            }
            let r = arc(e.unit, p.unit).max(1.);
            let eta = years.log10() + 1.6 * r.log10() - p.mag;
            if eta < best.1 {
                best = (Some(i), eta);
            }
        }
        best
    })
}

/// Split the bimodal log proximities with two Gaussians and return the point
/// where an event is equally likely to be background or clustered.
pub fn threshold(values: &[f64]) -> f64 {
    let v: Vec<f64> = values.iter().copied().filter(|x| x.is_finite()).collect();
    let mut sorted = v.clone();
    sorted.sort_by(f64::total_cmp);
    let q = |p: f64| sorted[((sorted.len() - 1) as f64 * p) as usize];
    let mut g = [(0.5, q(0.2), 1.), (0.5, q(0.8), 1.)];
    let pdf = |x: f64, (w, m, s): (f64, f64, f64)| w / s * (-0.5 * ((x - m) / s).powi(2)).exp();
    for _ in 0..200 {
        let mut acc = [(0., 0., 0.); 2];
        for &x in &v {
            let p = g.map(|c| pdf(x, c));
            for k in 0..2 {
                let r = p[k] / (p[0] + p[1]).max(1e-300);
                acc[k].0 += r;
                acc[k].1 += r * x;
                acc[k].2 += r * x * x;
            }
        }
        g = acc.map(|(n, a, b)| {
            (
                n / v.len() as f64,
                a / n,
                (b / n - (a / n).powi(2)).max(1e-3).sqrt(),
            )
        });
    }
    let (mut lo, mut hi) = (g[0].1, g[1].1);
    for _ in 0..60 {
        let m = (lo + hi) / 2.;
        if pdf(m, g[0]) > pdf(m, g[1]) {
            lo = m
        } else {
            hi = m
        }
    }
    lo
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timestamps_count_days_across_leap_years() {
        assert_eq!(timestamp("1970-01-02T12:00:00.000Z"), Some(1.5));
        assert_eq!(year(2025) - year(2024), 366.);
        assert_eq!(timestamp("2024-03-01T00:00:00.0Z"), Some(year(2024) + 60.));
    }
    #[test]
    fn reporting_defaults_are_recognized() {
        assert!([10., 33., 35., 100., 600.].into_iter().all(pinned));
        assert!(![10.1, 9.99, 34., 50., 101.].into_iter().any(pinned));
    }
    #[test]
    fn an_aftershock_attaches_to_its_mainshock() {
        let q = |time, lat, mag| Quake {
            id: String::new(),
            time,
            lat,
            lon: 0.,
            depth: 20.,
            mag,
            unit: unit(lat, 0.),
            at: ecef(lat, 0., 20.),
        };
        let p = proximity(&[
            q(0., 0., 7.5),
            q(10., 60., 5.),
            q(11., 0.1, 5.),
            q(4000., -50., 5.),
        ]);
        assert_eq!(p[2].0, Some(0));
        assert!(p[2].1 < p[3].1 - 3.);
    }
}
