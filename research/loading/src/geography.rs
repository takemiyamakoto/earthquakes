//! Compare deep (>70 km) and shallow (≤40 km) mean excesses, in Pa.
//! The same event supplies both receiver depths and both loading models.
//! A shared stratum has s shallow and d deep events. Each side gets total
//! weight sd/(s+d), split equally within that side. Thus both weighted
//! means average over exactly the same distribution of strata.
//! "support" includes explicit exclusions (e.g. non-free depths for
//! free_depth) as well as strata lacking one side. "mix" is the change
//! from equal event weights to common stratum weights among shared events.
//! Intervals are pointwise, conditional on retaining both groups (and at
//! least one shared stratum for adjusted summaries). Omit intervals with
//! fewer than 40 valid draws. Report the number of usable draws.
use crate::Event;
use curved_patches::rng::Rng;
use serde_json::{json, Value};
use std::collections::BTreeMap;

const DRAWS: usize = 1999;

#[derive(Clone)]
pub struct Row {
    pub year: i64,
    pub event: Event,
    pub slab: Option<String>,
    pub fault: usize,
    pub actual: [f64; 2],
    pub at15: [f64; 2],
}

#[derive(Clone, Copy, PartialEq)]
enum Scheme {
    Primary,
    Half,
    Two,
    Shifted,
    Fault,
    Slab,
    Time,
    Free,
}

type Cell = (i32, i32);

// Unshifted cells are centered on multiples of size. The low edge is
// inclusive. In particular the primary grid straddles the antimeridian.
fn cell(e: &Event, size: f64, shifted: bool) -> Cell {
    let offset = if shifted { 0. } else { 0.5 };
    let index = |x: f64| (x / size + offset).floor() as i32;
    (index(e.lat), index(e.lon).rem_euclid((360. / size) as i32))
}

impl Scheme {
    fn key(self, r: &Row) -> Option<(Cell, usize, &str, i64)> {
        let mut key = (cell(&r.event, 1., false), 0, "", 0);
        match self {
            Self::Half => key.0 = cell(&r.event, 0.5, false),
            Self::Two => key.0 = cell(&r.event, 2., false),
            Self::Shifted => key.0 = cell(&r.event, 1., true),
            Self::Fault => key.1 = r.fault,
            Self::Slab => key.2 = r.slab.as_deref()?,
            Self::Time => key.3 = r.year.div_euclid(5),
            Self::Free if !r.event.free_depth => return None,
            _ => {}
        }
        Some(key)
    }
}

#[derive(Default, Clone, Copy)]
struct Total {
    // Sides [shallow, deep], outcomes [reference, combined] at actual,
    // then the same two at fixed depth. Counts can also be weight sums.
    n: [f64; 2],
    sum: [[f64; 4]; 2],
}

impl Total {
    fn add(&mut self, r: &Row) {
        let side = usize::from(r.event.depth > 70.);
        self.n[side] += 1.;
        for j in 0..2 {
            self.sum[side][j] += r.actual[j];
            self.sum[side][j + 2] += r.at15[j];
        }
    }

    fn merge(&mut self, other: &Self, scale: [f64; 2]) {
        for (side, m) in scale.into_iter().enumerate() {
            self.n[side] += m * other.n[side];
            for j in 0..4 {
                self.sum[side][j] += m * other.sum[side][j];
            }
        }
    }

    fn both(&self) -> bool {
        self.n[0] > 0. && self.n[1] > 0.
    }

    fn means(&self, j: usize) -> [f64; 2] {
        std::array::from_fn(|i| self.sum[i][j] / self.n[i])
    }

    fn gap(&self, j: usize) -> f64 {
        let [shallow, deep] = self.means(j);
        deep - shallow
    }
}

#[derive(Default)]
struct Stratum {
    zone: Cell,
    years: BTreeMap<usize, Total>,
}

impl Stratum {
    fn total(&self, copies: &[f64]) -> Total {
        let mut total = Total::default();
        for (&year, subset) in &self.years {
            total.merge(subset, [copies[year]; 2]);
        }
        total
    }
}

#[derive(Default, Clone, Copy)]
struct Sample {
    all: Total,
    shared: Total,
    matched: Total,
}

impl Sample {
    // Returns each side's sum of squared event weights for effective n.
    fn include(&mut self, t: &Total) -> [f64; 2] {
        if !t.both() {
            return [0.; 2];
        }
        let [s, d] = t.n;
        let w = s * d / (s + d);
        self.shared.merge(t, [1.; 2]);
        self.matched.merge(t, [w / s, w / d]);
        [w * w / s, w * w / d]
    }

    fn merge(&mut self, zone: &Self, m: f64) {
        self.all.merge(&zone.all, [m; 2]);
        self.shared.merge(&zone.shared, [m; 2]);
        self.matched.merge(&zone.matched, [m; 2]);
    }
}

fn bootstrap(n: usize, seed: u64, mut draw: impl FnMut(&[f64]) -> Sample) -> Vec<Sample> {
    if n < 2 {
        return vec![];
    }
    let mut rng = Rng::new(seed);
    let mut copies = vec![0.; n];
    (0..DRAWS)
        .map(|_| {
            copies.fill(0.);
            for _ in 0..n {
                copies[rng.below(n)] += 1.;
            }
            draw(&copies)
        })
        .collect()
}

fn bounds(samples: &[&Sample], read: &dyn Fn(&Sample) -> f64, trim: bool) -> Option<[f64; 2]> {
    let mut v: Vec<_> = samples.iter().map(|s| read(s)).collect();
    let tail = if trim { v.len() / 40 } else { 0 };
    if v.is_empty() || (trim && tail == 0) {
        return None;
    }
    v.sort_unstable_by(f64::total_cmp);
    Some([v[tail], v[v.len() - 1 - tail]])
}

#[derive(Default)]
struct Results {
    observed: Sample,
    years: Vec<Sample>,
    spatial: Vec<Sample>,
    leave: Vec<Sample>,
}

impl Results {
    fn summary(&self, all: bool) -> Value {
        let valid = |s: &Sample| if all { s.all.both() } else { s.shared.both() };
        let years: Vec<_> = self.years.iter().filter(|s| valid(s)).collect();
        let spatial: Vec<_> = self.spatial.iter().filter(|s| valid(s)).collect();
        let leave: Vec<_> = self.leave.iter().filter(|s| valid(s)).collect();
        let mut result = json!({"year_successes":years.len()});
        if !self.spatial.is_empty() {
            result["spatial_successes"] = json!(spatial.len());
        }
        if !valid(&self.observed) {
            return result;
        }
        let metric = |read: &dyn Fn(&Sample) -> f64| {
            let mut m = json!({"estimate":read(&self.observed),"year_95":bounds(&years,read,true)});
            if !self.spatial.is_empty() {
                m["spatial_95"] = json!(bounds(&spatial, read, true));
                m["leave_one_out"] = json!(bounds(&leave, read, false));
            }
            m
        };
        for (j, model) in ["reference", "combined"].into_iter().enumerate() {
            let gaps = |get: fn(&Sample) -> &Total| {
                let actual = |s: &Sample| get(s).gap(j);
                let at15 = |s: &Sample| get(s).gap(j + 2);
                json!({"actual":metric(&actual), "at15":metric(&at15),
                    "depth_increment":metric(&|s| actual(s) - at15(s)),
                    "actual_means":get(&self.observed).means(j),
                    "at15_means":get(&self.observed).means(j + 2)})
            };
            result[model] = if all {
                gaps(|s| &s.all)
            } else {
                // All actual = support + mix + matched at15 + matched depth increment.
                json!({"shared":gaps(|s| &s.shared),"matched":gaps(|s| &s.matched),
                    "support":metric(&|s| s.all.gap(j) - s.shared.gap(j)),
                    "mix":metric(&|s| s.shared.gap(j) - s.matched.gap(j))})
            };
        }
        result
    }
}

/// Report both models with identical year draws, recomputing the shared
/// strata and weights in each sample. The primary grid nests exactly into
/// the 5° spatial resampling blocks used for the additional intervals.
pub fn report(rows: &[Row]) -> Value {
    let mut years = BTreeMap::new();
    for r in rows {
        assert!(r.event.depth <= 40. || r.event.depth > 70.);
        years.insert(r.year, 0);
    }
    for (i, index) in years.values_mut().enumerate() {
        *index = i;
    }
    let mut all = Stratum::default();
    let mut zones = BTreeMap::<Cell, Sample>::new();
    for r in rows {
        all.years.entry(years[&r.year]).or_default().add(r);
        zones
            .entry(cell(&r.event, 5., false))
            .or_default()
            .all
            .add(r);
    }
    let once = vec![1.; years.len()];
    let mut output = json!({
        "unit":"Pa", "gap":"deep minus shallow", "side_order":["shallow","deep"],
        "years":years.len(), "spatial_blocks":zones.len(), "draws_requested":DRAWS,
    });
    for (name, scheme) in [
        ("one_degree", Scheme::Primary),
        ("half_degree", Scheme::Half),
        ("two_degrees", Scheme::Two),
        ("shifted", Scheme::Shifted),
        ("same_fault", Scheme::Fault),
        ("same_slab", Scheme::Slab),
        ("five_years", Scheme::Time),
        ("free_depth", Scheme::Free),
    ] {
        let mut groups = BTreeMap::<_, Stratum>::new();
        let mut eligible = [0usize; 2];
        for r in rows {
            if let Some(key) = scheme.key(r) {
                eligible[usize::from(r.event.depth > 70.)] += 1;
                let g = groups.entry(key).or_default();
                g.zone = cell(&r.event, 5., false);
                g.years.entry(years[&r.year]).or_default().add(r);
            }
        }
        let occupied = groups.len();
        let mut results = Results::default();
        results.observed.all = all.total(&once);
        let mut squares = [0.; 2];
        // An originally one-sided stratum cannot gain support by resampling.
        let mut shared = vec![];
        for g in groups.into_values() {
            let t = g.total(&once);
            if t.both() {
                let sq = results.observed.include(&t);
                for i in 0..2 {
                    squares[i] += sq[i];
                }
                if scheme == Scheme::Primary {
                    zones.get_mut(&g.zone).unwrap().include(&t);
                }
                shared.push(g);
            }
        }
        results.years = bootstrap(years.len(), 0x5945_4152, |copies| {
            let mut sample = Sample {
                all: all.total(copies),
                ..Sample::default()
            };
            for g in &shared {
                sample.include(&g.total(copies));
            }
            sample
        });
        if scheme == Scheme::Primary {
            // Multiplying all events in a 5° block by m multiplies each of
            // its nested 1° weights by m, so entire blocks add exactly.
            results.spatial = bootstrap(zones.len(), 0x5a4f_4e45, |copies| {
                let mut sample = Sample::default();
                for (zone, &m) in zones.values().zip(copies) {
                    sample.merge(zone, m);
                }
                sample
            });
            for zone in zones.values() {
                let mut sample = results.observed;
                sample.merge(zone, -1.);
                results.leave.push(sample);
            }
            output["all"] = results.summary(true);
            output["all"]["events"] = json!(results.observed.all.n.map(|x| x as usize));
            let supported = zones.values().filter(|z| z.shared.both()).count();
            output["shared_spatial_blocks"] = json!(supported);
            // Keep every occupied block. Even a shallow-only block
            // can change the support term via the full-sample gap.
            if supported < 2 {
                results.spatial.clear();
            }
        }
        let n = results.observed.matched.n;
        let mut detail = results.summary(false);
        detail["eligible"] = json!(eligible);
        detail["strata"] = json!(occupied);
        detail["shared_strata"] = json!(shared.len());
        detail["shared_events"] = json!(results.observed.shared.n.map(|x| x as usize));
        if !shared.is_empty() {
            detail["effective_n"] = json!([n[0].powi(2) / squares[0], n[1].powi(2) / squares[1]]);
        }
        output[name] = detail;
    }
    output
}

/// Post-inspection diagnostic. Give the same 1° cells the same weights
/// in *both* periods, since the primary analysis can cover different
/// places in different years. All four counts must be positive.
/// Sum complete 5° blocks before resampling so all four sides stay paired.
pub fn across_periods(periods: &[Vec<Row>; 2]) -> Value {
    type Pair = [Total; 2];
    let mut cells = BTreeMap::<Cell, (Cell, Pair)>::new();
    for (i, rows) in periods.iter().enumerate() {
        for r in rows {
            let (_, pair) = cells
                .entry(cell(&r.event, 1., false))
                .or_insert_with(|| (cell(&r.event, 5., false), Pair::default()));
            pair[i].add(r);
        }
    }
    let mut counts = [[0usize; 2]; 2];
    let mut zones = BTreeMap::<Cell, Pair>::new();
    let mut shared = 0;
    for (zone, pair) in cells.into_values() {
        if !pair.iter().all(Total::both) {
            continue;
        }
        shared += 1;
        let weight = 1. / pair.iter().flat_map(|t| t.n).map(|n| 1. / n).sum::<f64>();
        let block = zones.entry(zone).or_default();
        for (i, t) in pair.iter().enumerate() {
            for (v, n) in counts[i].iter_mut().zip(t.n) {
                *v += n as usize;
            }
            block[i].merge(t, t.n.map(|n| weight / n));
        }
    }
    let mut out = json!({"post_inspection":true,"cell_degrees":1,"unit":"Pa",
        "shared_cells":shared,"blocks":zones.len(),"events":counts,
        "order":["pooled","repeat"],"side_order":["shallow","deep"]});
    if shared == 0 {
        return out;
    }
    let blocks: Vec<_> = zones.into_values().collect();
    let total = |indices: &[usize]| {
        let mut sum = Pair::default();
        for &i in indices {
            for (t, x) in sum.iter_mut().zip(&blocks[i]) {
                t.merge(x, [1.; 2]);
            }
        }
        sum
    };
    let full = total(&(0..blocks.len()).collect::<Vec<_>>());
    let mut rng = Rng::new(0x464f_5552);
    let mut draws = vec![];
    if blocks.len() > 1 {
        let mut indices = vec![0; blocks.len()];
        for _ in 0..DRAWS {
            for i in &mut indices {
                *i = rng.below(blocks.len());
            }
            draws.push(total(&indices));
        }
    }
    out["spatial_draws"] = json!(draws.len());
    for (j, model) in ["reference", "combined"].into_iter().enumerate() {
        let metric = |get: fn(f64, f64) -> f64| {
            let read = |pair: &Pair| {
                let [x, y] = pair.map(|t| get(t.gap(j), t.gap(j + 2)));
                [x, y, y - x]
            };
            let mut result = json!({"estimate":read(&full)});
            if !draws.is_empty() {
                let ranges: [[f64; 2]; 3] = std::array::from_fn(|i| {
                    let mut v: Vec<_> = draws.iter().map(|pair| read(pair)[i]).collect();
                    v.sort_unstable_by(f64::total_cmp);
                    [v[DRAWS / 40], v[DRAWS * 39 / 40]]
                });
                result["spatial_95"] = json!(ranges);
            }
            result
        };
        out[model] = json!({"gap_order":["pooled","repeat","repeat_minus_pooled"],
            "actual":metric(|a,_|a),"at15":metric(|_,b|b),"depth_increment":metric(|a,b|a-b)});
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(lon: f64, deep: bool, baseline: f64) -> Row {
        let mut event = crate::tests::example(0., lon);
        event.depth = if deep { 71. } else { 40. };
        let actual = baseline + if deep { 1. } else { 0. };
        Row {
            year: if deep { 2005 } else { 2004 },
            event,
            slab: Some("A".to_owned()),
            fault: usize::from(deep),
            actual: [actual, -2. * actual],
            at15: [baseline, -2. * baseline],
        }
    }

    #[test]
    fn both_periods_require_all_four_groups_with_identical_cell_weights() {
        let mut a = vec![
            row(0., false, 0.),
            row(0., true, 5.),
            row(20., false, 0.),
            row(20., true, 25.),
        ];
        let mut b = a.clone();
        a.extend([
            row(10., false, 0.),
            row(10., true, 1000.),
            row(0., false, 0.),
        ]);
        b.extend([row(10., true, 1.), row(20., true, 25.)]);
        let out = across_periods(&[a, b]);
        assert_eq!(out["events"], json!([[3, 2], [2, 3]]));
        assert_eq!(out["shared_cells"], 2);
        let gap = &out["reference"]["actual"];
        for (x, y) in gap["estimate"]
            .as_array()
            .unwrap()
            .iter()
            .zip([16., 16., 0.])
        {
            assert!((x.as_f64().unwrap() - y).abs() < 1e-12);
        }
        assert_eq!(out["spatial_draws"], DRAWS);
        assert_eq!(across_periods(&[vec![], vec![]])["shared_cells"], 0);
    }

    #[test]
    fn shared_wraps_and_resampling_can_lose_support() {
        let mut pair = [row(179.9, true, 1.), row(-179.9, false, 1.)];
        pair[0].event.free_depth = false;
        pair[1].slab = None;
        let output = report(&pair);
        for name in ["one_degree", "half_degree", "two_degrees"] {
            assert_eq!(output[name]["shared_strata"], 1);
            let n = output[name]["year_successes"].as_u64().unwrap();
            assert!(n > 800 && n < 1200);
        }
        for name in [
            "shifted",
            "same_slab",
            "same_fault",
            "five_years",
            "free_depth",
        ] {
            assert_eq!(output[name]["shared_events"], json!([0, 0]));
            assert!(output[name].get("reference").is_none());
        }
        assert_eq!(output["same_slab"]["eligible"], json!([0, 1]));
        assert_eq!(output["free_depth"]["eligible"], json!([1, 0]));
        assert_eq!(output["spatial_blocks"], 1);
        assert_eq!(report(&[])["all"]["events"], json!([0, 0]));
    }

    #[test]
    fn location_mix_can_reverse_the_sign_with_a_constant_depth_increment() {
        // Within each shared location the deep excess is 1 Pa higher.
        // Shallow events concentrate at A (10 Pa), deep at B (0 Pa).
        // A third, shallow-only location further depresses the pooled gap.
        let mut rows = vec![
            row(0., true, 10.),
            row(10., false, 0.),
            row(20., false, 20.),
        ];
        for _ in 0..3 {
            rows.push(row(0., false, 10.));
            rows.push(row(10., true, 0.));
        }
        let output = report(&rows);
        let primary = &output["one_degree"];
        assert_eq!(primary["shared_events"], json!([4, 4]));
        assert_eq!(primary["effective_n"], json!([3., 3.]));
        assert_eq!(output["shared_spatial_blocks"], 2);
        for (model, factor) in [("reference", 1.), ("combined", -2.)] {
            let m = &primary[model];
            assert_eq!(output["all"][model]["actual"]["estimate"], -6.5 * factor);
            assert_eq!(m["shared"]["actual"]["estimate"], -4. * factor);
            assert_eq!(m["support"]["estimate"], -2.5 * factor);
            let leave = m["support"]["leave_one_out"].as_array().unwrap();
            assert!(leave.iter().any(|x| x.as_f64().unwrap().abs() < 1e-10));
            assert_eq!(m["mix"]["estimate"], -5. * factor);
            assert_eq!(m["matched"]["at15"]["estimate"], 0.);
            assert_eq!(m["matched"]["depth_increment"]["estimate"], factor);
            for key in ["year_95", "spatial_95", "leave_one_out"] {
                let interval = m["matched"]["actual"][key].as_array().unwrap();
                assert_eq!(interval.len(), 2);
                for endpoint in interval {
                    assert!((endpoint.as_f64().unwrap() - factor).abs() < 1e-12);
                }
            }
        }
    }
}
