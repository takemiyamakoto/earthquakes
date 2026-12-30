//! Two competing causes for the first assigned follow-up. Both use the
//! exposure from every eligible start. A match ends both exposures at its
//! lag. An unmatched start contributes all 30 days to both. "Rapid" and
//! "diffuse" are latent temporal components, not physical classifications.
use crate::{data, geo, sequences, stable, train::Role, Event, Grid, ISSUE, SECOND};
use curved_patches::V3;
use serde_json::{json, Value};

const D: usize = 7;
type Features = [f64; D];
const WARMUP: i64 = 1990;
const DAYS: f64 = 30.;
const DELAY: f64 = 0.1;
// Prior cumulative hazard of each cause over 30 days, before covariates.
const BASE: [f64; 2] = [0.2, 0.2];
const RIDGE: Features = [2., 30., 40., 40., 50., 60., 70.];

// Unit-integral lag densities and cumulative exposures.
fn exposure(t: f64) -> [f64; 2] {
    [(t / DELAY).ln_1p() / (DAYS / DELAY).ln_1p(), t / DAYS]
}
fn density(t: f64) -> [f64; 2] {
    [1. / ((t + DELAY) * (DAYS / DELAY).ln_1p()), 1. / DAYS]
}

struct Row {
    x: Features,
    exposure: [f64; 2],
    // Zero density for a censored observation.
    density: Option<[f64; 2]>,
}

impl Row {
    fn new(x: Features, lag: Option<f64>) -> Self {
        let t = lag.unwrap_or(DAYS);
        assert!((0. ..=DAYS).contains(&t));
        Self {
            x,
            exposure: exposure(t),
            density: lag.map(density),
        }
    }
}

#[derive(Default)]
struct Hazards {
    coef: [Features; 2],
    rows: Vec<Row>,
    matched: usize,
}

impl Hazards {
    fn rates(&self, x: &Features) -> [f64; 2] {
        std::array::from_fn(|k| {
            let dot: f64 = self.coef[k].iter().zip(x).map(|(b, v)| b * v).sum();
            BASE[k] * dot.clamp(-5., 4.).exp()
        })
    }

    // Five damped EM / Fisher scoring passes. Attribute each recorded match
    // probabilistically, then update log rates using the full exposure.
    fn update(&mut self) {
        for _ in 0..5 {
            let mut info = [[[0.; D]; D]; 2];
            let mut score = [[0.; D]; 2];
            for row in &self.rows {
                let rates = self.rates(&row.x);
                let counts = if let Some(f) = row.density {
                    let a = rates[0] * f[0];
                    let b = rates[1] * f[1];
                    [a / (a + b), b / (a + b)]
                } else {
                    [0.; 2]
                };
                for k in 0..2 {
                    let mu = rates[k] * row.exposure[k];
                    for j in 0..D {
                        score[k][j] += row.x[j] * (counts[k] - mu);
                        for l in j..D {
                            info[k][j][l] += mu * row.x[j] * row.x[l];
                        }
                    }
                }
            }
            for k in 0..2 {
                for j in 0..D {
                    score[k][j] -= RIDGE[j] * self.coef[k][j];
                }
                let delta = stable::ridge(info[k], score[k], RIDGE);
                for (v, step) in self.coef[k].iter_mut().zip(delta) {
                    *v += 0.75 * step.clamp(-1., 1.);
                }
            }
        }
    }
}

// Integrate over the unavailable lag. The probability of the first arrival
// in a bin is its exact drop in survival. Allocate that drop in proportion
// to the two integrated hazards there. Short bins near t=0 resolve rapid decay.
fn rapid_share([a, b]: [f64; 2]) -> f64 {
    const BINS: usize = 64;
    let mut rapid = 0.;
    let mut survival = 1.;
    let mut prev = [0.; 2];
    for j in 1..=BINS {
        let t = DELAY * ((DAYS / DELAY).ln_1p() * j as f64 / BINS as f64).exp_m1();
        let next = exposure(t);
        let u = a * (next[0] - prev[0]);
        let v = b * (next[1] - prev[1]);
        let loss = survival * -(-(u + v)).exp_m1();
        rapid += loss * u / (u + v);
        survival -= loss;
        prev = next;
    }
    (rapid / (1. - survival)).clamp(0.01, 0.99)
}

struct Report {
    point: V3,
    quiet: bool,
    year: i64,
}

pub struct Competition<'a> {
    grid: &'a Grid,
    issue: i64,
    past: Vec<Vec<Report>>,
    model: Hazards,
}

impl Competition<'_> {
    // Pre-issue rates of starts in the candidate's cap and in the 100–200
    // km annulus, where other quiet starts can have overlapping windows.
    fn features(&self, start: &Event) -> Features {
        let (lat, lon) = (start.lat, start.lon);
        let center = geo::unit(lat, lon);
        let mut inner = 0.;
        let mut nearby = 0.;
        let mut other = 0.;
        let mut recent = 0.;
        self.grid
            .near(lat, lon, 200. + 2. * self.grid.km(), |i, _| {
                for report in &self.past[i] {
                    let r = geo::arc(report.point, center);
                    if r > 200. {
                        continue;
                    }
                    if r <= 100. {
                        if report.quiet {
                            inner += 1.;
                        } else {
                            other += 1.;
                        }
                    } else if report.quiet {
                        nearby += 1.;
                    }
                    if report.quiet && report.year >= self.issue - 5 {
                        recent += 1.;
                    }
                }
            });
        let span = (self.issue - WARMUP).max(1) as f64;
        let near = (inner / span).ln_1p();
        let far = (nearby / span).ln_1p();
        let magnitude = ((start.mag - 5.3) / 0.8).clamp(-1., 3.);
        [
            1.,
            magnitude,
            near,
            far,
            (other / span).ln_1p() - near,
            (recent / span.min(5.)).ln_1p() - ((inner + nearby) / span).ln_1p(),
            magnitude * near,
        ]
    }
    // During training, conditioning on the recorded lag cancels the
    // common survival term. Use the raw rate ratio with the lag densities,
    // reserving the integrated share for predictions without a known lag.
    pub(crate) fn shares(&self, start: &Event) -> (f64, f64) {
        let rates = self.model.rates(&self.features(start));
        (rapid_share(rates), rates[0] / (rates[0] + rates[1]))
    }

    pub fn predict(&self, start: &Event) -> f64 {
        self.shares(start).0
    }

    pub fn audit(&self) -> Value {
        json!({
            "issue":self.issue, "eligible":self.model.rows.len(), "matched":self.model.matched,
            "firstTrainingYear":WARMUP+1, "days":DAYS, "delayDays":DELAY,
            "priors":BASE, "ridge":RIDGE, "coefficients":self.model.coef,
            "components":["rapid","diffuse"],
            "features":["constant","magnitude","quietWithin100","quiet100to200",
                "companionContrast","recentContrast","magnitudeTimesQuiet"]
        })
    }

    pub(super) fn advance(&mut self, targets: &[Event], year: i64) -> (usize, usize) {
        assert_eq!(self.issue, year);
        assert!(year < ISSUE);
        let end = data::year(year + 1);
        let before = &targets[..targets.partition_point(|e| e.time < end)];
        let begin = before.partition_point(|e| e.year < year);
        let mut eligible = 0;
        let mut matched = 0;
        if year > WARMUP {
            // Reuse the same one-to-one assignment rule on a closed prefix.
            // Late starts without 30 full days never enter the likelihood.
            let fit = year < SECOND || matches!(Role::at(year), Role::Slopes);
            // Keep the original two-year issue date. A late December
            // competitor in the second year lacks a full window and cannot
            // claim an otherwise eligible, earlier start's match.
            let pair_issue = year - year.rem_euclid(2);
            let (pairs, _) = sequences::pairs_above(before, pair_issue, 4.8);
            let mut lag = vec![None; before.len() - begin];
            for (a, b) in pairs {
                if a >= begin && before[a].time + DAYS < end {
                    lag[a - begin] = Some(before[b].time - before[a].time);
                    assert!(before[a].independent);
                }
            }
            for (e, delay) in before[begin..].iter().zip(lag) {
                if !e.independent || e.time + DAYS >= end {
                    continue;
                }
                eligible += 1;
                matched += usize::from(delay.is_some());
                if fit {
                    self.model.rows.push(Row::new(self.features(e), delay));
                }
            }
            if fit && eligible > 0 {
                self.model.matched += matched;
                self.model.update();
            }
        }
        for e in &before[begin..] {
            self.past[self.grid.index(e.lat, e.lon)].push(Report {
                point: geo::unit(e.lat, e.lon),
                quiet: e.independent,
                year,
            });
        }
        self.issue += 1;
        (eligible, matched)
    }
}

// Fit exclusively on the historical target snapshot (M4.8+, no depth).
pub fn competition<'a>(grid: &'a Grid, targets: &[Event], issue: i64) -> Competition<'a> {
    assert!((WARMUP + 1..=ISSUE).contains(&issue));
    let mut result = Competition {
        grid,
        issue: WARMUP,
        past: (0..grid.len()).map(|_| Vec::new()).collect(),
        model: Hazards::default(),
    };
    for year in WARMUP..issue {
        result.advance(targets, year);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn event(year: i64, day: f64, lon: f64) -> Event {
        Event {
            year,
            time: data::year(year) + day,
            lat: 0.,
            lon,
            mag: 5.,
            depth: None,
            independent: false,
        }
    }

    #[test]
    fn exposures_and_integrated_rapid_share() {
        assert_eq!(exposure(0.), [0.; 2]);
        assert_eq!(exposure(DAYS), [1.; 2]);
        let censored = Row::new([1.; D], None);
        assert!(censored.density.is_none());
        assert_eq!(censored.exposure, [1.; 2]);
        let z = rapid_share([0.2, 0.2]);
        assert!(z > 0.5 && z < 0.6);
        assert!(rapid_share([0.4, 0.2]) > z);
        assert!(rapid_share([0.2, 0.4]) < z);
    }

    #[test]
    fn one_assignment_for_overlapping_windows_and_complete_starts_only() {
        let grid = Grid::new(240);
        let mut targets = vec![
            event(1991, 1., 179.35),
            event(1991, 2., -179.35),
            event(1991, 3., 180.),
            event(1991, 335., 30.),
            event(1992, 5., 35.),
        ];
        crate::screen(&mut targets);
        let mut fit = competition(&grid, &targets, 1991);
        let prior = fit.predict(&targets[0]);
        assert_eq!(prior, rapid_share(BASE));
        assert_eq!(fit.shares(&targets[0]).1, 0.5);
        // Both quiet starts can reach the same candidate. The first is
        // censored, the second matched. Day 335 cannot close before Jan 1.
        assert_eq!(fit.advance(&targets, 1991), (2, 1));
        assert_eq!(fit.model.rows[0].exposure, [1.; 2]);
        assert_eq!(fit.model.rows[1].exposure, exposure(1.));
        let mut masked = event(1992, 0., 179.35);
        masked.depth = Some(300.);
        masked.time = f64::NAN;
        assert_eq!(fit.predict(&targets[0]), fit.predict(&masked));
        assert_eq!(fit.audit(), competition(&grid, &targets[..4], 1992).audit());
        assert_eq!(fit.audit()["eligible"], 2);
        assert_eq!(fit.audit()["matched"], 1);
        assert!(fit.features(&masked)[3] > 0.);
    }

    #[test]
    fn incomplete_december_start_cannot_claim_a_match_at_the_pair_end() {
        let grid = Grid::new(24);
        let mut targets = vec![
            event(1991, 330., 179.35),
            event(1991, 338., -179.35),
            event(1991, 339., 180.),
        ];
        crate::screen(&mut targets);
        let mut fit = competition(&grid, &targets, 1991);
        assert_eq!(fit.advance(&targets, 1991), (1, 1));
        assert_eq!(fit.model.rows[0].exposure, exposure(9.));
    }

    #[test]
    fn excluded_years_add_background_but_never_hazard_labels() {
        let grid = Grid::new(24);
        let mut targets = vec![event(2010, 50., 170.), event(2011, 60., 170.)];
        crate::screen(&mut targets);
        let fit = competition(&grid, &targets, 2012);
        assert_eq!(fit.audit()["eligible"], 0);
        assert!(fit.features(&targets[0])[2] > 0.);
    }
}
