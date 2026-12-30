//! Prefix-only magnitude and persistence contrasts. Each earthquake is
//! projected once at its true epicenter. Never read depth or target labels.
use super::*;
use std::collections::VecDeque;

pub(super) const LABELS: [&str; D] = [
    "M4.8+ 40 vs 90 km",
    "M4.8+ exact vs 40 km",
    "M4.8+ occupied 60-day bins vs smoothed events",
    "M4+ occupied 60-day bins vs smoothed events",
    "M4.8+ effective years",
    "M4+ effective years",
    "M4.8+ annual saturation vs region",
    "M4.8+ fraction local vs regional",
    "regional M4.8+ fraction",
    "M5.5+ fraction local vs regional",
    "M5.5+ 90 vs 175 km",
    "60-year M6.5+ vs M5.5+",
    "excess magnitude local vs regional",
    "decade M4.8+ change vs regional",
    "decade M4+ change vs M4.8+",
    "decade M4.8+ fraction",
];

#[derive(serde::Deserialize)]
struct Event {
    time: String,
    latitude: f64,
    longitude: f64,
    mag: f64,
}

#[derive(Clone, Copy, Default)]
struct Band {
    all: f64,
    large: f64,
    major: f64,
    excess: f64,
}
impl Band {
    fn add(&mut self, p: f64, m: f64) {
        self.all += p;
        if m >= 4.8 {
            self.large += p;
            self.excess += p * (m - 4.8).min(1.7);
        }
        if m >= 5.5 {
            self.major += p;
        }
    }
}
#[derive(Clone, Default)]
struct Cell {
    local: Band,
    region: Band,
    exact: f64,
    last: [i64; 2],
    bins: [f64; 2],
    wide: f64,
    historic: f64,
    annual: [f64; 3],
    squares: [f64; 2],
    occupied: [f64; 2],
    recent: [f64; 3],
    oldest: f64,
}

impl Cell {
    fn record(&mut self, bin: i64, mag: f64) {
        for (j, threshold) in [4., 4.8].into_iter().enumerate() {
            if mag >= threshold && self.last[j] != bin {
                self.last[j] = bin;
                self.bins[j] += 1.;
            }
        }
        if mag >= 4.8 {
            self.exact += 1.;
        }
    }
    fn end_year(&mut self) -> ([f64; 3], f64) {
        let counts = std::mem::take(&mut self.annual);
        for (j, x) in counts.iter().enumerate() {
            self.recent[j] += x;
            if j < 2 {
                self.squares[j] += x * x;
            }
            if j > 0 {
                self.occupied[j - 1] += 1. - (-x).exp();
            }
        }
        let major = std::mem::take(&mut self.oldest);
        self.historic += major;
        (counts, major)
    }
    fn row(&self, years: f64) -> Row {
        let (a, b) = (self.local, self.region);
        // Shrink fractions to common reference rates in sparse cells.
        let ratio = |x: f64, y: f64, base: f64, n: f64| ((x + base * n) / (base * (y + n))).ln();
        let large = |v: Band| ratio(v.large, v.all, 0.2, 10.);
        let major = |v: Band| ratio(v.major, v.large, 0.2, 5.);
        let excess = |v: Band| (v.excess - 0.4 * v.large) / (v.large + 5.);
        let recent = |j: usize, y: f64| ratio(self.recent[j], y, 10. / years, 5.);
        let effective = |j: usize, count: f64| {
            // Inverse concentration by year, relative to a homogeneous
            // Poisson reference with the same cumulative count.
            let active = count.powi(2) / self.squares[j].max(1e-12);
            let expected = count / (1. + count / years);
            ((2. + active) / (2. + expected)).ln() * count / (count + 3.)
        };
        [
            ratio(a.large, b.large, 1., 1.),
            ratio(self.exact, a.large, 1., 2.),
            ratio(self.bins[1], a.large, 1., 2.),
            ratio(self.bins[0], a.all, 1., 5.),
            effective(1, a.large),
            effective(0, a.all),
            ratio(self.occupied[0], self.occupied[1], 1., 1.),
            large(a) - large(b),
            large(b),
            major(a) - major(b),
            ratio(b.major, self.wide, 1., 0.5),
            ratio(self.historic, self.wide, 0.1 * 60. / years, 2.),
            excess(a) - excess(b),
            recent(1, a.large) - recent(2, b.large),
            recent(0, a.all) - recent(1, a.large),
            recent(1, a.large),
        ]
    }
}

fn deposit(
    g: &Grid,
    cells: &mut [Cell],
    sites: &mut Vec<(usize, [f64; 3])>,
    e: &Event,
    year: i64,
    day: f64,
) {
    let modern = year >= 1973;
    if !modern && e.mag < 6.5 {
        return;
    }
    if modern {
        let bin = 1 + ((day - data::year(1973)) / 60.).floor() as i64;
        cells[g.index(e.latitude, e.longitude)].record(bin, e.mag);
    }
    sites.clear();
    let wide = e.mag >= 5.5;
    let mut sums = [0.; 3];
    let width = if wide { 175. } else { 90. };
    g.near(e.latitude, e.longitude, 3.5 * width, |i, d| {
        let k = [40., 90., 175.].map(|h| {
            if d <= 3.5 * h && (h < 175. || wide) {
                (-0.5 * (d / h).powi(2)).exp()
            } else {
                0.
            }
        });
        for (v, x) in sums.iter_mut().zip(k) {
            *v += x;
        }
        sites.push((i, k));
    });
    assert!(sums[0] > 0. && sums[1] > 0. && (!wide || sums[2] > 0.));
    for &(i, k) in sites.iter() {
        let c = &mut cells[i];
        if modern {
            let (a, b) = (k[0] / sums[0], k[1] / sums[1]);
            c.local.add(a, e.mag);
            c.region.add(b, e.mag);
            c.annual[0] += a;
            if e.mag >= 4.8 {
                c.annual[1] += a;
                c.annual[2] += b;
            }
            if wide {
                c.wide += k[2] / sums[2];
            }
        }
        if e.mag >= 6.5 {
            c.oldest += k[2] / sums[2];
        }
    }
}

fn snapshot(cells: &[Cell], issue: i64) -> Vec<Row> {
    let mut rows: Vec<_> = cells.iter().map(|c| c.row((issue - 1973) as f64)).collect();
    // Persistent cells get more weight, but one cluster contributes at
    // most one unit per year. No evaluation counts enter calibration.
    let sum = cells.iter().map(|c| c.occupied[0]).sum::<f64>().max(1.);
    for j in 0..D {
        let mean = rows
            .iter()
            .zip(cells)
            .map(|(r, c)| c.occupied[0] * r[j])
            .sum::<f64>()
            / sum;
        let var = rows
            .iter()
            .zip(cells)
            .map(|(r, c)| c.occupied[0] * (r[j] - mean).powi(2))
            .sum::<f64>()
            / sum;
        for r in &mut rows {
            r[j] = (0.8 * (r[j] - mean) / var.sqrt().max(0.04)).clamp(-3., 3.);
            assert!(r[j].is_finite());
        }
    }
    rows
}

pub(super) fn build(g: &Grid, last: i64) -> Result<Vec<Vec<Row>>> {
    assert!((2004..=ISSUE).contains(&last) && last % 2 == 0);
    let mut file = csv::Reader::from_path(root().join(".cache/footprint/history.csv"))?;
    let mut rows = file.deserialize::<Event>();
    let mut next = rows.next().transpose()?;
    let mut out = vec![];
    let mut cells = vec![Cell::default(); g.len()];
    let mut sites = Vec::new();
    let mut decade = VecDeque::new();
    let mut majors = VecDeque::new();
    let mut previous = f64::NEG_INFINITY;
    for year in 1944..last {
        while let Some(e) = next.as_ref() {
            let y = e.time[..4].parse::<i64>()?;
            if y > year {
                break;
            }
            let day = data::timestamp(&e.time).ok_or("invalid time")?;
            assert!(day >= previous && e.mag >= 4.);
            previous = day;
            if y >= 1944 {
                deposit(g, &mut cells, &mut sites, e, y, day);
            }
            next = rows.next().transpose()?;
        }
        let (recent, large): (Vec<_>, Vec<_>) = cells.iter_mut().map(Cell::end_year).unzip();
        decade.push_back(recent);
        majors.push_back(large);
        if decade.len() > 10 {
            for (c, row) in cells.iter_mut().zip(decade.pop_front().unwrap()) {
                for (v, x) in c.recent.iter_mut().zip(row) {
                    *v = (*v - x).max(0.);
                }
            }
        }
        if majors.len() > 60 {
            for (c, x) in cells.iter_mut().zip(majors.pop_front().unwrap()) {
                c.historic = (c.historic - x).max(0.);
            }
        }
        if year >= 2003 && year % 2 == 1 {
            out.push(snapshot(&cells, year + 1));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bins_saturate_separately_by_magnitude() {
        let mut c = Cell::default();
        for m in [4., 4.8, 5.9] {
            c.record(1, m);
        }
        c.record(2, 4.2);
        assert_eq!(c.bins, [2., 1.]);
        assert_eq!(c.exact, 2.);
    }
    #[test]
    fn repeated_years_raise_persistence_at_fixed_total() {
        let mut a = Cell::default();
        let mut b = Cell::default();
        for i in 0..5 {
            for (cell, n) in [(&mut a, 2.), (&mut b, if i == 0 { 10. } else { 0. })] {
                cell.local.add(n, 5.);
                cell.annual = [n; 3];
                cell.end_year();
            }
        }
        assert!(a.row(40.)[4] > b.row(40.)[4]);
        assert!(a.occupied[0] > b.occupied[0]);
        assert!(Cell::default().row(40.).iter().all(|v| v.abs() < 1e-12));
    }
    #[test]
    fn old_major_only_contributes_to_the_widest_history() {
        let g = Grid::new(240);
        let mut cells = vec![Cell::default(); g.len()];
        let e = Event {
            time: String::new(),
            latitude: 1.,
            longitude: 179.99,
            mag: 6.5,
        };
        deposit(&g, &mut cells, &mut vec![], &e, 1950, data::year(1950));
        assert!((cells.iter().map(|c| c.oldest).sum::<f64>() - 1.).abs() < 1e-10);
        assert!(cells.iter().all(|c| c.local.all == 0. && c.wide == 0.));
    }
}
