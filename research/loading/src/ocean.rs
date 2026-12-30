//! Nonoverlapping years for the ocean-only contrast. Design in ocean-plan.md.
//! Retain only aggregate quantities. All reported stress changes are in Pa.
use crate::coast::Coast;
use crate::contrasts::Contrasts;
use crate::coupled::{shift, Resolved, STEPS};
use crate::elastic::{Ocean, Surface};
use crate::stats::{mean, Comparison, DRAWS};
use crate::{catalog, dates, quiet, verified, Error, Event};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

const DEPTH: [&str; 3] = ["0_15", "15_25", "25_40"];
const COAST: [&str; 5] = [
    "inland_over_50",
    "inland_to_50",
    "offshore_0_50",
    "offshore_50_200",
    "offshore_200_plus",
];
const FAULT: [&str; 4] = ["reverse", "normal", "strike_slip", "mixed"];

fn bands(e: &Event, coast_km: f64) -> [usize; 3] {
    let depth = [15., 25.].partition_point(|&v| e.depth > v);
    let coast = [-50., 0., 50., 200.].partition_point(|&v| coast_km >= v);
    [depth, coast, fault_class(e)]
}

pub(crate) fn fault_class(e: &Event) -> usize {
    let [t, b, p] = e.plunges;
    if t > 50. {
        0
    } else if p > 60. {
        1
    } else if b > 60. {
        2
    } else {
        3
    }
}

struct Exposure {
    values: [f64; STEPS],
    excess: f64,
    rms: f64,
    percentile: f64,
}

impl Exposure {
    fn new(values: [f64; STEPS]) -> Self {
        let center = mean(&values);
        let rms = mean(&values.map(|v| (v - center).powi(2))).sqrt();
        // Site-specific comparison to the 126 alternatives. A flat series
        // gives 50%, including sites with no water in the integration disk.
        let wins = values[1..]
            .iter()
            .map(|&v| {
                if values[0] > v {
                    1.
                } else if values[0] == v {
                    0.5
                } else {
                    0.
                }
            })
            .sum::<f64>();
        Self {
            excess: values[0] - center,
            rms,
            percentile: 100. * wins / (STEPS - 1) as f64,
            values,
        }
    }
}

#[derive(Default)]
struct Year {
    n: usize,
    excess: f64,
    squares: f64,
}

#[derive(Default)]
struct Period {
    main: Comparison,
    groups: BTreeMap<&'static str, BTreeMap<&'static str, Comparison>>,
    percentile_sum: f64,
    flat: usize,
    years: BTreeMap<i64, Year>,
}

impl Period {
    fn record(&mut self, year: i64, free: bool, [d, c, f]: [usize; 3], x: &Exposure) {
        self.main.add(year, &x.values);
        self.percentile_sum += x.percentile;
        self.flat += usize::from(x.rms == 0.);
        let y = self.years.entry(year).or_default();
        y.n += 1;
        y.excess += x.excess;
        y.squares += x.rms * x.rms;
        for (factor, key) in [
            ("depth", DEPTH[d]),
            ("coast", COAST[c]),
            ("fault", FAULT[f]),
            ("free_depth", DEPTH[d]),
        ] {
            if factor == "free_depth" && !free {
                continue;
            }
            self.groups
                .entry(factor)
                .or_default()
                .entry(key)
                .or_default()
                .add(year, &x.values);
        }
    }

    fn report(&self) -> Value {
        let mut groups = json!({});
        for (factor, group) in &self.groups {
            for (key, c) in group {
                groups[*factor][*key] = c.summary("Pa");
            }
        }
        let n: usize = self.years.values().map(|v| v.n).sum();
        json!({"overall":self.main.summary("Pa"),"groups":groups,
             "mean_percentile":self.percentile_sum/n as f64,"zero_rms":self.flat,
             "influence_pa":self.main.influence()})
    }

    fn annual(&self) -> Value {
        let n: usize = self.years.values().map(|v| v.n).sum();
        let sum: f64 = self.years.values().map(|v| v.excess).sum();
        let mut table = json!({});
        for (year, y) in &self.years {
            table[year.to_string()] = json!({"events":y.n,"mean_excess_pa":y.excess/y.n as f64,
                "matched_rms_pa":(y.squares/y.n as f64).sqrt(),
                "without_year_pa":(sum-y.excess)/(n-y.n) as f64});
        }
        table
    }
}

/// Shift all events in a UTC year by the same whole number of days.
/// This preserves the solar semidiurnal phase and local time of day.
fn same_hour(t: f64, year: i64) -> impl Iterator<Item = f64> {
    let first = dates::civil(year, 1, 1);
    let days = dates::civil(year + 1, 1, 1) - first;
    (0..days).map(move |i| first as f64 + (t - first as f64 + i as f64).rem_euclid(days as f64))
}

fn daily_stress(e: &Event, year: i64, surface: &Surface) -> Vec<f64> {
    same_hour(e.time, year)
        .map(|t| 1000. * Resolved::new(surface.water(t), e.planes).coupled())
        .collect()
}

/// Descriptive follow-up only, selected after seeing the secondary depth
/// results. This does not change any planned tests or group membership.
#[derive(Default)]
struct FollowUp {
    stress: Comparison,
    daily: Comparison,
    n: usize,
    ranks: f64,
    by_era: [Year; 2],
}

impl FollowUp {
    fn record(&mut self, year: i64, x: &Exposure, daily: &[f64]) {
        self.stress.add(year, &x.values);
        self.daily.add(year, daily);
        self.ranks += x.percentile;
        self.n += 1;
        let era = &mut self.by_era[usize::from(year >= 2014)];
        era.n += 1;
        era.excess += x.excess;
    }

    fn report(&self) -> Value {
        let era = |y: &Year| json!({"events":y.n,"mean_excess_pa":y.excess/y.n as f64});
        json!({"stress":self.stress.summary("Pa"), "influence_pa":self.stress.influence(),
            "same_utc_hour":self.daily.summary("Pa"),"mean_percentile":self.ranks/self.n as f64,
            "earlier":era(&self.by_era[0]),"later":era(&self.by_era[1])})
    }
}

#[derive(Default)]
struct Diagnostics(BTreeMap<&'static str, Comparison>);

impl Diagnostics {
    fn add(&mut self, key: &'static str, year: i64, v: &[f64]) {
        self.0.entry(key).or_default().add(year, v);
    }

    fn shallow(
        &mut self,
        year: i64,
        e: &Event,
        daily: &[f64],
        loads: &[Resolved; STEPS],
        x: &Exposure,
    ) {
        if e.free_depth {
            self.add("free_depth", year, &x.values)
        }
        if e.depth != 10. {
            self.add("without_10_km", year, &x.values)
        }
        self.add("drained", year, &loads.map(|r| 1000. * r.dry));
        self.add("B_one", year, &loads.map(|r| 1000. * r.saturated_limit()));
        self.add(
            "shallower_dip",
            year,
            &loads.map(|r| 1000. * (r.coupled() + r.offset)),
        );
        self.add(
            "steeper_dip",
            year,
            &loads.map(|r| 1000. * (r.coupled() - r.offset)),
        );
        self.add("same_utc_hour", year, daily);
    }

    fn report(&self) -> Value {
        let mut rows = json!({});
        for (name, c) in &self.0 {
            rows[*name] = c.summary("Pa");
        }
        rows
    }
}

fn evaluate(events: &[Event], ocean: &Ocean, coast: &Coast) -> Value {
    let [mut earlier, mut original, mut later, mut pooled] =
        std::array::from_fn(|_| Period::default());
    let mut checks = Diagnostics::default();
    let mut contrasts = Contrasts::default();
    let [mut free, mut constrained, mut deep] = std::array::from_fn(|_| FollowUp::default());
    for (i, e) in events.iter().enumerate() {
        let year = dates::date(e.time.floor() as i64).0;
        if !(1977..=2025).contains(&year) || e.mw < 5.5 || e.depth <= 0. || e.depth > 150. {
            continue;
        }
        let discovery = (2000..=2013).contains(&year);
        let keep = quiet(e, &events[..i]);
        // Deeper controls use only quiet events in comparison years.
        if e.depth > 40. && (discovery || !keep) {
            continue;
        }
        if discovery && !keep {
            continue;
        }
        let surface = Surface::new(e, ocean, None, 500., 32, 64);
        let loads =
            std::array::from_fn(|j| Resolved::new(surface.water(shift(e.time, year, j)), e.planes));
        let x = Exposure::new(loads.map(|r| 1000. * r.coupled()));
        if e.depth > 40. {
            let bin = if e.depth <= 70. {
                "depth_40_70"
            } else {
                deep.record(year, &x, &daily_stress(e, year, &surface));
                "depth_70_150"
            };
            checks.add(bin, year, &x.values);
            continue;
        }
        if !discovery {
            checks.add("include_sequences", year, &x.values);
        }
        if !keep {
            continue;
        }
        let labels = bands(e, coast.km(e.lat, e.lon));
        if discovery {
            original.record(year, e.free_depth, labels, &x);
            continue;
        }
        let era = if year < 2000 {
            &mut earlier
        } else {
            &mut later
        };
        era.record(year, e.free_depth, labels, &x);
        pooled.record(year, e.free_depth, labels, &x);
        contrasts.add(year, labels, x.rms, x.excess);
        let daily = daily_stress(e, year, &surface);
        checks.shallow(year, e, &daily, &loads, &x);
        if e.depth <= 15. {
            let group = if e.free_depth {
                &mut free
            } else {
                &mut constrained
            };
            group.record(year, &x, &daily);
        }
    }
    json!({
        "plan_sha256":format!("{:x}",Sha256::digest(include_bytes!("../ocean-plan.md"))),
        "steps":STEPS, "draws":DRAWS, "comparison_years":[[1977,1999],[2014,2025]],
        "original_years":[2000,2013],
        "bands":{"depth":DEPTH,"fault":FAULT,"coast":COAST},
        "earlier":earlier.report(), "original":original.report(), "later":later.report(),
        "pooled":pooled.report(), "annual":pooled.annual(),
        "diagnostics":checks.report(), "contrasts":contrasts.report(),
        "post_hoc":{"free_0_15":free.report(), "constrained_0_15":constrained.report(),
            "depth_70_150":deep.report()}
    })
}

pub fn history(root: &Path, archive: &[u8]) -> Result<Vec<Event>, Error> {
    let book: Value =
        serde_json::from_slice(&std::fs::read(root.join("research/loading/gcmt.json"))?)?;
    let later = verified(
        &root.join(".cache/loading/later.ndk"),
        &book["outputs"]["later.ndk"],
    )?;
    catalog::ocean_history(archive, &later)
}

pub fn study(root: &Path, archive: &[u8]) -> Result<Value, Error> {
    let events = history(root, archive)?;
    let result = evaluate(&events, &Ocean::read(root)?, &Coast::read(root)?);
    // Detect a changed catalog, load or baseline before publishing a comparison.
    let prior: Value =
        serde_json::from_slice(&std::fs::read(root.join("research/loading/coupled.json"))?)?;
    let reference = &prior["quiet"]["diagnostics"]["ocean"];
    let replay = &result["original"]["overall"];
    if reference["events"] != replay["events"]
        || ["mean_excess", "matched_rms"].iter().any(|key| {
            (1000. * reference[*key].as_f64().unwrap() - replay[*key].as_f64().unwrap()).abs()
                > 1e-6
        })
    {
        return Err("ocean calculation did not reproduce the discovery sample".into());
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_coastal_and_plunge_boundaries() {
        let mut e = crate::tests::example(0., 179.9);
        assert_eq!(bands(&e, -50.1), [0, 0, 0]);
        e.depth = 15.1;
        e.plunges = [50., 0., 61.];
        assert_eq!(bands(&e, -50.), [1, 1, 1]);
        e.depth = 25.;
        e.plunges = [0., 61., 0.];
        assert_eq!(bands(&e, 0.), [1, 2, 2]);
        e.depth = 25.1;
        e.plunges = [50., 60., 60.];
        assert_eq!(bands(&e, 50.), [2, 3, 3]);
        assert_eq!(bands(&e, 200.), [2, 4, 3]);
    }

    #[test]
    fn ranking_counts_ties_and_keeps_unloaded_sites() {
        let flat = Exposure::new([0.; STEPS]);
        assert_eq!((flat.rms, flat.percentile), (0., 50.));
        let x = Exposure::new(std::array::from_fn(|i| i as f64));
        assert_eq!(x.percentile, 0.);
        assert_eq!(x.excess, -63.);
        let mut p = Period::default();
        p.record(2000, false, [0, 0, 0], &flat);
        p.record(2001, true, [2, 1, 3], &x);
        assert_eq!(p.annual()["2000"]["without_year_pa"], -63.);
        assert_eq!(p.report()["overall"]["events"], 2);
    }

    #[test]
    fn time_of_day_control_covers_exactly_one_calendar_year() {
        for year in [1981, 2024] {
            let t = dates::civil(year, 12, 31) as f64 + 0.25;
            let days: Vec<_> = same_hour(t, year).collect();
            assert_eq!(days[0], t);
            assert_eq!(days[1], dates::civil(year, 1, 1) as f64 + 0.25);
            assert_eq!(days.len(), if year == 2024 { 366 } else { 365 });
            assert!(days
                .iter()
                .all(|v| v.fract() == 0.25 && dates::date(*v as i64).0 == year));
        }
    }
}
