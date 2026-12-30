//! Spatial memory at the forecast date. Integrate a declining source rate
//! over both future years without seeing any event in those years.
use super::*;
use data::{timestamp, year};

#[derive(Deserialize)]
struct Entry {
    time: String,
    latitude: f64,
    longitude: f64,
    mag: f64,
}

pub(super) struct Event {
    day: f64,
    lat: f64,
    lon: f64,
    mag: f64,
}
pub(super) fn history() -> Result<Vec<Event>> {
    let mut all = vec![];
    for row in
        csv::Reader::from_path(root().join(".cache/footprint/history.csv"))?.deserialize::<Entry>()
    {
        let e = row?;
        let day = timestamp(&e.time).ok_or("invalid historical time")?;
        if day >= year(ISSUE) || e.mag < 4. {
            return Err("invalid historical record".into());
        }
        if day >= year(1973) {
            all.push(Event {
                day,
                lat: e.latitude,
                lon: e.longitude,
                mag: e.mag,
            });
        }
    }
    assert!(all.windows(2).all(|v| v[0].day <= v[1].day));
    Ok(all)
}
pub(super) const LABELS: [&str; D] = [
    "integrated recent activity",
    "short decay",
    "broad recent activity",
    "largest source share",
    "recent share of activity",
    "last 90 days",
    "last two years",
    "ten-year large events",
    "persistence",
    "local vs regional magnitude mix",
    "active months per event",
    "two-year anomaly",
    "depth coverage",
    "deep share",
    "depth spread",
    "rate vs regional mean",
];

// Omori survival at each endpoint, c=0.1 day. The difference is positive
// and decreases as the event recedes into the past.
fn mass(age: f64, horizon: f64, power: f64) -> f64 {
    assert!(age > 0. && horizon > 0. && power > 1.);
    let survival = |days: f64| (1. + days / 0.1).powf(1. - power);
    survival(age) - survival(age + horizon)
}
pub(super) fn build(g: &Grid, events: &[Event], w: &inputs::Window) -> Vec<Row> {
    let start = year(w.issue);
    let horizon = year(w.issue + 2) - start;
    let mut a = vec![[0_f64; 8]; g.len()];
    let mut sites = Vec::new();
    for e in events
        .iter()
        .rev()
        .skip_while(|e| e.day >= start)
        .take_while(|e| e.day >= year(w.issue - 10))
    {
        let age = start - e.day;
        let productivity = 10_f64.powf(0.8 * (e.mag.min(8.) - 4.8));
        let ordinary = productivity * mass(age, horizon, 1.15);
        let short = productivity * mass(age, horizon, 1.45);
        let width = (22. + 7. * 10_f64.powf((e.mag - 5.) * 0.42)).min(130.);
        sites.clear();
        let mut z = [0.; 2];
        g.near(e.lat, e.lon, 3.5 * width.max(65.), |i, d| {
            let kernel = [width, width.max(65.)].map(|s| (-0.5 * (d / s).powi(2)).exp());
            for (t, x) in z.iter_mut().zip(kernel) {
                *t += x;
            }
            sites.push((i, kernel));
        });
        assert!(z[0] > 0. && z[1] > 0.);
        for &(i, k) in &sites {
            let local = k[0] / z[0];
            let v = &mut a[i];
            v[0] += local * ordinary;
            v[1] += local * short;
            v[2] += k[1] / z[1] * ordinary;
            v[3] = v[3].max(local * ordinary);
            v[4] += if age <= 365.25 { local * ordinary } else { 0. };
            v[5] += if age <= 90. { local } else { 0. };
            v[6] += if age <= 730.5 { local } else { 0. };
            v[7] += if e.mag >= 4.8 { local } else { 0. };
        }
    }
    let mut totals = [0.; 8];
    for v in &a {
        for (t, x) in totals.iter_mut().zip(v) {
            *t += x;
        }
    }
    a.iter()
        .enumerate()
        .map(|(i, v)| {
            let s = w.stats[i];
            let u = w.x[0][i];
            let r = w.x[1][i];
            let rate = |j: usize, prior: f64| ((v[j] + prior) / (totals[j] * s + prior)).ln();
            [
                rate(0, 0.3),
                rate(1, 0.1),
                rate(2, 0.5),
                v[3] / (v[0] + 0.2),
                v[4] / (v[0] + 0.2),
                rate(5, 1.),
                rate(6, 1.),
                rate(7, 2.),
                u[5],
                u[10] - u[9],
                u[6],
                u[8],
                u[11],
                u[12],
                u[13],
                u[3] - r[14],
            ]
            .map(|x| x.clamp(-3., 3.))
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recent_sources_have_more_remaining_mass_and_intervals_add() {
        assert!(mass(2., 730., 1.15) > mass(300., 730., 1.15));
        assert!(
            (mass(2., 730., 1.15) - mass(2., 365., 1.15) - mass(367., 365., 1.15)).abs() < 1e-12
        );
    }
    #[test]
    #[should_panic]
    fn no_future_date() {
        mass(0., 365., 1.15);
    }
}
