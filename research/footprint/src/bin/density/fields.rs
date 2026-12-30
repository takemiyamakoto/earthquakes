//! Distinguish recurrence from bursts and the reporting mix from activity.
//! Each issue recomputes the bandwidths from that issue's available months.
use super::*;
use data::pinned;

#[derive(Deserialize)]
struct Row {
    time: String,
    latitude: f64,
    longitude: f64,
    mag: f64,
    depth: Option<f64>,
}
pub(super) struct Event {
    pub year: i64,
    month: i64,
    lat: f64,
    lon: f64,
    mag: f64,
    depth: Option<f64>,
}

pub(super) fn load() -> Result<Vec<Event>> {
    let mut events = vec![];
    for row in
        csv::Reader::from_path(root().join(".cache/footprint/history.csv"))?.deserialize::<Row>()
    {
        let row = row?;
        let year = row.time[..4].parse::<i64>()?;
        let month = row.time[5..7].parse::<i64>()?;
        if year >= ISSUE || row.mag < 4. || !(1..=12).contains(&month) {
            return Err("expected the M4+ training archive through 2023".into());
        }
        if year >= 1973 {
            events.push(Event {
                year,
                month: year * 12 + month - 1,
                lat: row.latitude,
                lon: row.longitude,
                mag: row.mag,
                depth: row
                    .depth
                    .filter(|&z| (0. ..=700.).contains(&z) && !pinned(z)),
            });
        }
    }
    assert!(events.windows(2).all(|w| w[0].month <= w[1].month));
    Ok(events)
}

#[derive(Clone, Default)]
struct Cell {
    // Only the exact cell contributes to these counts.
    raw: [f64; 9],
    last: [i64; 4],
    this_year: f64,
    peak: f64,
    // Gaussian deposits with different widths.
    smooth: [f64; 13],
    depth: [f64; 6],
}

// Each occupied cell-month receives one unit whether it contained one
// shock or two hundred. The raw events remain a separate input.
fn count(events: &[Event], grid: &Grid) -> (Vec<Cell>, Vec<f64>) {
    let mut cells = vec![Cell::default(); grid.len()];
    let mut weights = Vec::with_capacity(events.len());
    let mut start = 0;
    while start < events.len() {
        let month = events[start].month;
        let end = start + events[start..].partition_point(|e| e.month == month);
        let mut same = std::collections::HashMap::new();
        for e in &events[start..end] {
            let i = grid.index(e.lat, e.lon);
            *same.entry(i).or_insert(0usize) += 1;
            let c = &mut cells[i];
            let large = e.mag >= 4.8;
            if e.year != c.last[2] {
                c.this_year = 0.;
            }
            c.this_year += 1.;
            c.peak = c.peak.max(c.this_year);
            let keep = [true, large, true, large];
            let dates = [e.month, e.month, e.year, e.year];
            for j in 0..4 {
                if keep[j] && c.last[j] != dates[j] {
                    c.last[j] = dates[j];
                    c.raw[j] += 1.;
                }
            }
            for (j, yes) in [true, large, e.mag >= 4.5, e.mag >= 5.5, e.mag >= 6.]
                .into_iter()
                .enumerate()
            {
                if yes {
                    c.raw[4 + j] += 1.;
                }
            }
        }
        for e in &events[start..end] {
            weights.push(1. / same[&grid.index(e.lat, e.lon)] as f64);
        }
        start = end;
    }
    (cells, weights)
}

fn bandwidth(months: f64) -> f64 {
    // Shrink the width as distinct calendar months accumulates.
    (90. / (months + 1.).sqrt()).clamp(16., 65.)
}
fn gaussian(d: f64, width: f64) -> f64 {
    (-0.5 * (d / width).powi(2)).exp()
}

fn smooth(grid: &Grid, events: &[Event], issue: i64) -> Vec<Cell> {
    let (mut cells, weights) = count(events, grid);
    let mut sites = vec![];
    for (e, w) in events.iter().zip(weights) {
        assert!(e.year < issue);
        let age = issue - e.year;
        let large = e.mag >= 4.8;
        let i = grid.index(e.lat, e.lon);
        let width = bandwidth(cells[i].raw[0]);
        let flags = [
            true,
            large,
            true,
            large,
            e.mag >= 4.5,
            e.mag >= 5.5,
            age <= 2,
            age <= 8,
            age == 1,
            age <= 6 && large,
            issue * 12 - e.month <= 3,
        ];
        let mut sums = [0.; 2];
        sites.clear();
        grid.near(e.lat, e.lon, (3.5 * width).max(130.), |j, d| {
            let k = [gaussian(d, 24.), gaussian(d, width)];
            sums[0] += k[0];
            sums[1] += k[1];
            sites.push((j, k));
        });
        assert!(sums[0] > 0. && sums[1] > 0.);
        for &(j, k) in &sites {
            let c = &mut cells[j];
            let s = k[0] / sums[0];
            let a = k[1] / sums[1];
            for (t, yes) in flags.iter().enumerate() {
                if *yes {
                    c.smooth[t] += if t < 2 { s } else { a };
                }
            }
            c.smooth[11] += w * a;
            c.smooth[12] += w * s;
            if let Some(z) = e.depth {
                c.depth[0] += a;
                for (t, threshold) in [35., 70., 180.].iter().enumerate() {
                    if z > *threshold {
                        c.depth[t + 1] += a;
                    }
                }
                c.depth[4] += a * z;
                c.depth[5] += a * z * z;
            }
        }
    }
    cells
}

pub(super) const LABELS: [[&str; N]; 4] = [
    [
        "sharp M4+",
        "sharp M4.8+",
        "variable M4+",
        "variable M4.8+",
        "variable M4.5+",
        "variable M5.5+",
        "exact M4+",
        "exact M4.8+",
        "exact M4.5+",
        "exact M5.5+",
        "months M4+",
        "months M4.8+",
        "years M4+",
        "years M4.8+",
        "variable months",
        "sharp months",
    ],
    [
        "two years",
        "eight years",
        "last year",
        "recent large",
        "last quarter",
        "peak year",
        "months per event",
        "years per exposure",
        "regional large share",
        "local large share",
        "regional M6 share",
        "regional burst fraction",
        "months × history",
        "regional share × small",
        "log history",
        "log history squared",
    ],
    [
        "direct log ratio",
        "shape change",
        "log length",
        "log width",
        "log thickness",
        "deep components",
        "dip",
        "bend",
        "component persistence",
        "component concentration",
        "recent share",
        "dominance",
        "ratio × support",
        "ratio × deep",
        "ratio × recurrence",
        "ratio × history",
    ],
    [
        "eligible share",
        "fraction below 35 km",
        "fraction below 70 km",
        "fraction below 180 km",
        "mean depth",
        "depth spread",
        "deep × persistence",
        "deep × magnitude",
        "deep × recent",
        "deep × history",
        "deep × clustering",
        "deep × dip",
        "deep × bend",
        "ratio × dip",
        "ratio × bend",
        "ratio × depth spread",
    ],
];

type Blocks = [Vec<Block>; 2];
pub(super) fn build(
    grid: &Grid,
    events: &[Event],
    issue: i64,
    s: [&Snapshot; 2],
) -> (Blocks, [Blocks; 3]) {
    let cells = smooth(grid, events, issue);
    let n = grid.len();
    let mut activity: Blocks = std::array::from_fn(|_| Vec::with_capacity(n));
    let mut shape: [Blocks; 3] =
        std::array::from_fn(|_| std::array::from_fn(|_| Vec::with_capacity(n)));
    let mut totals = [0.; 16];
    let rates = |c: &Cell| {
        let a = c.smooth;
        let b = c.raw;
        [
            a[0], a[1], a[2], a[3], a[4], a[5], b[4], b[5], b[6], b[7], b[0], b[1], b[2], b[3],
            a[11], a[12],
        ]
    };
    for c in &cells {
        for (v, r) in totals.iter_mut().zip(rates(c)) {
            *v += r;
        }
    }
    for (i, c) in cells.iter().enumerate() {
        let a = c.smooth;
        let b = c.raw;
        let mut regional = [0.; 4];
        let [lat, lon] = grid.latlon[i];
        grid.near(lat, lon, 390., |j, d| {
            let k = gaussian(d, 130.);
            for (v, t) in regional.iter_mut().zip([4, 5, 8, 0]) {
                *v += k * cells[j].raw[t];
            }
        });
        let [all, big, major, occupied] = regional;
        let hist = (s[0].history[i] as f64 * n as f64).ln_1p();
        let h = 0.6 * (hist - 3.);
        let r = rates(c);
        let x: Block =
            std::array::from_fn(|j| (r[j] * n as f64 / totals[j].max(1.)).ln_1p() - hist);
        let months = ((b[0] + 2.) / (b[4] + 3.)).ln();
        let years = b[2] / (issue - 1973) as f64;
        let local = ((a[3] + 1.) / (a[2] + 4.) * 4.).ln();
        let large = ((big + 3.) / (all + 12.) * 4.).ln();
        let recent =
            |v: f64, t: f64, years: f64| ((v + 1.) / (1. + t * years / (issue - 1973) as f64)).ln();
        let two = recent(a[6], a[2], 2.);
        activity[0].push(bound(x));
        activity[1].push(bound([
            two,
            recent(a[7], a[2], 8.),
            recent(a[8], a[2], 1.),
            recent(a[9], a[3], 6.),
            recent(a[10], a[2], 0.25),
            c.peak / (b[4] + 2.),
            months,
            years,
            large,
            local,
            ((major + 1.) / (all + 100.) * 100.).ln(),
            ((occupied + 5.) / (all + 10.) * 2.).ln(),
            months * h,
            large * x[2],
            h,
            h * h,
        ]));
        for (j, snap) in s.iter().enumerate() {
            let log = (snap.geometry[i] as f64 / snap.history[i] as f64).ln();
            let shift = (snap.geometry[i] as f64 / snap.initial[i] as f64).ln();
            let [length, width, thick, deep, dip, bend, persist, cluster, recent, dominance] =
                snap.context[i].map(f64::from);
            let (support, f35, f70, f180, mean, spread) = marks(c, snap.fixed);
            shape[j][0].push(bound([
                log,
                shift,
                length,
                width,
                thick,
                deep,
                dip,
                bend,
                persist,
                cluster,
                recent,
                dominance,
                log * support,
                log * f70,
                log * months,
                log * h,
            ]));
            shape[j][1].push(bound([
                support,
                f35,
                f70,
                f180,
                mean,
                spread,
                f70 * years,
                f70 * local,
                f70 * two,
                f70 * h,
                f70 * months,
                f70 * dip,
                f70 * bend,
                log * dip,
                log * bend,
                log * spread,
            ]));
        }
    }
    // The depths-only comparison retains precisely terms 0..11 of
    // block 2. Its first block and all five surface interactions are zero.
    shape[2][0] = vec![[0.; N]; n];
    shape[2][1] = shape[0][1]
        .iter()
        .map(|&mut_row| {
            let mut row = mut_row;
            row[11..].fill(0.);
            row
        })
        .collect();
    (activity, shape)
}

// Replace depths only after checking eligibility. Keep every eligible source
// and its kernel, including for cells whose only measurements are deep.
fn marks(c: &Cell, fixed: bool) -> (f64, f64, f64, f64, f64, f64) {
    let [n, s, d, v, z, z2] = c.depth;
    let support = n / (c.smooth[2] + 3.);
    let w = n / (n + 5.);
    if fixed {
        return (support, 0., 0., 0., 0.3 * w, 0.);
    }
    let mean = z / n.max(1e-10);
    let spread = (z2 / n.max(1e-10) - mean * mean).max(0.).sqrt();
    (
        support,
        s / (n + 5.),
        d / (n + 5.),
        v / (n + 5.),
        mean * w / 100.,
        spread * w / 60.,
    )
}
fn bound(x: Block) -> Block {
    x.map(|v| {
        assert!(v.is_finite());
        v.clamp(-3., 3.)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn event(month: i64, lon: f64, z: f64) -> Event {
        Event {
            lat: 1.,
            lon,
            month: 2000 * 12 + month,
            year: 2000,
            mag: 5.,
            depth: Some(z),
        }
    }
    #[test]
    fn repeat_caps_preserve_both_raw_and_month_mass() {
        let g = Grid::new(240);
        let events = [
            event(0, -179.8, 30.),
            event(0, 180.2, 160.),
            event(1, 180.2, 190.),
        ];
        let c = smooth(&g, &events, 2002);
        let i = g.index(1., -179.8);
        assert_eq!(c[i].raw[..6], [2., 2., 1., 1., 3., 3.]);
        for (j, target) in [(0, 3.), (2, 3.), (11, 2.), (12, 2.)] {
            assert!((c.iter().map(|v| v.smooth[j]).sum::<f64>() - target).abs() < 1e-10);
        }
        assert!(c[g.index(1., 179.8)].smooth[2] > 0.);
        assert_eq!(bandwidth(0.), 65.);
        assert_eq!(bandwidth(350.), 16.);
    }
    #[test]
    fn constant_depth_drops_all_depth_variation_preserving_support() {
        let mut c = Cell::default();
        c.smooth[2] = 10.;
        c.depth = [10., 10., 10., 5., 2000., 500000.];
        let observed = marks(&c, false);
        let fixed = marks(&c, true);
        assert_eq!(fixed.0, observed.0);
        assert!(observed.3 > 0. && observed.5 > 0.);
        assert_eq!((fixed.1, fixed.2, fixed.3, fixed.5), (0., 0., 0., 0.));
        assert!((fixed.4 - 0.2).abs() < 1e-12);
        c.depth = [10., 0., 0., 0., 300., 9000.];
        let at_thirty = marks(&c, false);
        assert!((at_thirty.4 - fixed.4).abs() < 1e-12);
        assert_eq!(
            (
                at_thirty.0,
                at_thirty.1,
                at_thirty.2,
                at_thirty.3,
                at_thirty.5
            ),
            (fixed.0, fixed.1, fixed.2, fixed.3, fixed.5)
        );
        assert_eq!(
            marks(&Cell::default(), true),
            marks(&Cell::default(), false)
        );
    }
    #[test]
    #[should_panic]
    fn rejects_inputs_from_the_issue_year() {
        smooth(&Grid::new(60), &[event(0, 0., 30.)], 2000);
    }
}
