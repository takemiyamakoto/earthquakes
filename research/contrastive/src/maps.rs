//! A pre-issue map for all events. Quiet starts contribute their own mass,
//! their expected number of companions, and the spatial spread of those
//! companions. Only earlier fit years have observed cluster membership.
//! The correction is a ratio to the same construction at zero coefficients,
//! so historical smoothing alone cannot change the supplied reference map.
use crate::{
    data::pinned,
    grid::Grid,
    inputs::{region, REGIONS},
    spatial::Field,
    stable::ridge,
    Event, Obs,
};
use serde::{Deserialize, Serialize};
use std::ops::Range;

const D: usize = 8;
type Row = [f64; D];
const UNKNOWN: usize = 2;
const FLOOR: f64 = 1e-10;

struct Site {
    region: usize,
    reporting: usize,
    quiet: f64,
    neighbors: Range<usize>,
}

pub struct Prepared {
    sites: Vec<Site>,
    destinations: Vec<(usize, f64)>,
}

impl Prepared {
    pub fn reporting(&self, cell: usize) -> Option<usize> {
        let k = self.sites[cell].reporting;
        (k != UNKNOWN).then_some(k)
    }
}

// Reuse these exposure and transport estimates across all assignments.
// Depth enters this preparation only as a historical reporting indicator.
pub fn prepare(grid: &Grid, history: &[Event], issue: i64) -> Prepared {
    assert!(issue <= crate::ISSUE);
    let mut reports = vec![[0usize; 2]; REGIONS];
    let mut events = vec![[0usize; 2]; grid.len()];
    let mut provinces = vec![[0usize; 2]; REGIONS];
    let mut total = [0usize; 2];
    for e in history {
        if e.year < 1973 || e.year >= issue || e.mag < 4. {
            continue;
        }
        let i = grid.index(e.lat, e.lon);
        let r = region(grid, i);
        if let Some(z) = e.depth.filter(|z| (0. ..=700.).contains(z)) {
            reports[r][usize::from(pinned(z))] += 1;
        }
        if e.mag >= 4.8 {
            let j = usize::from(e.independent);
            events[i][j] += 1;
            provinces[r][j] += 1;
            total[j] += 1;
        }
    }
    let frequency = |[repeat, quiet]: [usize; 2], mean: f64, strength: f64| {
        (quiet as f64 + strength * mean) / ((quiet + repeat) as f64 + strength)
    };
    let world = frequency(total, 0.5, 2.);
    let volume: Vec<_> = events.iter().map(|[a, b]| a + b).collect();
    let mut destinations = Vec::new();
    let mut sites = Vec::with_capacity(grid.len());
    for (i, &[lat, lon]) in grid.latlon.iter().enumerate() {
        let r = region(grid, i);
        let [free, fixed] = reports[r];
        let reporting = if fixed + free < 8 {
            UNKNOWN
        } else {
            usize::from(fixed >= free)
        };
        let regional = frequency(provinces[r], world, 80.);
        let quiet = frequency(events[i], regional, 24.).clamp(0.05, 0.95);
        // Permit movement out of known source cells. A companion can
        // arrive in an empty cell. The spherical query crosses the dateline.
        let first = destinations.len();
        if volume[i] > 0 {
            let mut sum = 0.;
            grid.near(lat, lon, 200., |j, d| {
                if i != j {
                    let weight = (-0.5 * (d / 90.).powi(2)).exp() * (1. + volume[j] as f64).sqrt();
                    destinations.push((j, weight));
                    sum += weight;
                }
            });
            for (_, w) in &mut destinations[first..] {
                *w /= sum;
            }
        }
        sites.push(Site {
            region: r,
            reporting,
            quiet,
            neighbors: first..destinations.len(),
        });
    }
    Prepared {
        sites,
        destinations,
    }
}

// Every input vanishes on the conditional expectation of the fitted
// surface. Default prevalence discounts unreliable local depth information.
// The last interaction lets a depth residual differ with reporting practice.
fn features(f: &Field) -> Row {
    if f.support == 0. || f.pinned_share == 1. {
        return [0.; D];
    }
    let pin = f64::from(f.pinned_share).clamp(0., 1.);
    let w = f64::from(f.support) * (1. - pin).sqrt();
    let z = f64::from(f.residual_depth);
    let z = z / (5. + z.abs());
    let x = f64::from(f.residual_east);
    let y = f64::from(f.residual_north);
    let slope = (x * x + y * y).sqrt();
    let scale = 0.05 + slope;
    let norm = |a: f32, b: f32| (f64::from(a).powi(2) + f64::from(b).powi(2)).sqrt();
    let dip = norm(f.east, f.north) - norm(f.shared_east, f.shared_north);
    let bend = f64::from(f.residual_bend);
    [
        w * z,
        w * z.abs(),
        w * x / scale,
        w * y / scale,
        w * slope / scale,
        w * dip / scale,
        w * bend / (0.05 + bend.abs()),
        w * z * (2. * pin - 1.),
    ]
}

// Fit reporting-stratum intercepts as nuisance terms. Subtracting each
// stratum's information-weighted feature mean projects out those intercepts.
// This removes differences in overall rates between reporting regimes
// before estimating residual slopes. Forecasts use the slopes alone.
#[derive(Default)]
struct Group {
    gradient: f64,
    information: f64,
    first: Row,
}

#[derive(Default)]
struct Equation {
    xx: [Row; D],
    xy: Row,
    groups: [Group; 3],
}

impl Equation {
    fn add(&mut self, regime: usize, x: Row, gradient: f64, information: f64) {
        let g = &mut self.groups[regime];
        g.gradient += gradient;
        g.information += information;
        if x == [0.; D] {
            return;
        }
        for j in 0..D {
            self.xy[j] += x[j] * gradient;
            let a = x[j] * information;
            g.first[j] += a;
            for k in j..D {
                self.xx[j][k] += a * x[k];
            }
        }
    }

    fn solve(mut self, penalty: f64) -> Row {
        for g in self.groups {
            if g.information > 0. {
                for j in 0..D {
                    let a = g.first[j] / g.information;
                    self.xy[j] -= a * g.gradient;
                    for k in j..D {
                        self.xx[j][k] -= a * g.first[k];
                    }
                }
            }
        }
        if self.xy.iter().all(|v| v.abs() < FLOOR) {
            return [0.; D];
        }
        ridge(self.xx, self.xy, [penalty; D])
    }
}

// Use annual connected groups as a statistical approximation. A later
// event belongs to the latest preceding quiet member of its group. A
// group entering January without an observed start supplies no size or
// spread labels. No group receives two copies of the same companion.
#[derive(Default)]
struct Counts {
    starts: usize,
    repeats: usize,
    moved: usize,
}

fn counts(n: usize, events: &[Obs]) -> Vec<Counts> {
    let mut cells: Vec<_> = (0..n).map(|_| Counts::default()).collect();
    let mut origin = vec![None; events.len()];
    for e in events {
        if e.quiet {
            cells[e.cell].starts += 1;
            origin[e.cluster] = Some(e.cell);
        } else if let Some(i) = origin[e.cluster] {
            cells[i].repeats += 1;
            cells[i].moved += usize::from(e.cell != i);
        }
    }
    cells
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Validation {
    pub years: usize,
    pub wins: usize,
    pub log: f64,
    pub strata: [f64; 2],
}

impl Validation {
    fn add(&mut self, prep: &Prepared, events: &[Obs], q: &[f64], reference: &[f64]) {
        if events.is_empty() {
            return;
        }
        let mut gain = 0.;
        for e in events {
            let i = e.cell;
            let diff = (q[i] / reference[i]).ln();
            let regime = prep.sites[i].reporting;
            gain += diff;
            if regime != UNKNOWN {
                self.strata[regime] += diff;
            }
        }
        self.years += 1;
        self.wins += usize::from(gain > FLOOR);
        self.log += gain;
    }

    fn passed(&self) -> bool {
        self.years >= 2
            && 2 * self.wins > self.years
            && self.log > FLOOR
            && self.strata.iter().all(|&v| v > FLOOR)
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Roll {
    years: usize,
    quiet: Row,
    size: Row,
    spread: Row,
    repeats: usize,
    moved: usize,
    protected: Validation,
    regional: Validation,
    combined: Validation,
}

fn effect(x: &Row, b: &Row) -> f64 {
    x.iter()
        .zip(b)
        .map(|(a, b)| a * b)
        .sum::<f64>()
        .clamp(-0.5, 0.5)
}

impl Roll {
    // Prior mean departure rate has ten pseudo-companions, four outside
    // their source cell. Update the rate only from complete fit years.
    fn departure(&self) -> f64 {
        (self.moved as f64 + 4.) / (self.repeats as f64 + 10.)
    }

    pub fn fit_year(&mut self, prep: &Prepared, fields: &[Field], prior: &[f64], events: &[Obs]) {
        assert_eq!(prep.sites.len(), prior.len());
        assert_eq!(fields.len(), prior.len());
        if events.is_empty() {
            return;
        }
        let by_cell = counts(prior.len(), events);
        let mut quiet = Equation::default();
        let mut size = Equation::default();
        let mut spread = Equation::default();
        let rate = self.departure();
        let mut exposure = [0.; 3];
        let mut observed = [0.; 3];
        for (i, s) in prep.sites.iter().enumerate() {
            exposure[s.reporting] += prior[i] * s.quiet;
            observed[s.reporting] += by_cell[i].starts as f64;
        }
        for (i, s) in prep.sites.iter().enumerate() {
            let c = &by_cell[i];
            let h = s.reporting;
            let x = features(&fields[i]);
            // One Fisher scoring step for quiet rates with reference p*q,
            // expected companions per quiet start, and departure log odds.
            let expected = observed[h] * prior[i] * s.quiet / exposure[h];
            quiet.add(h, x, c.starts as f64 - expected, expected);
            if c.starts > 0 {
                let count = c.starts as f64 * (1. - s.quiet) / s.quiet;
                size.add(h, x, c.repeats as f64 - count, count);
            }
            if c.repeats > 0 {
                spread.add(
                    h,
                    x,
                    c.moved as f64 - c.repeats as f64 * rate,
                    c.repeats as f64 * rate * (1. - rate),
                );
                self.repeats += c.repeats;
                self.moved += c.moved;
            }
        }
        self.years += 1;
        let update = |b: &mut Row, x: Row| {
            for (a, v) in b.iter_mut().zip(x) {
                *a += (v - *a) / self.years as f64;
            }
        };
        update(&mut self.quiet, quiet.solve(48.));
        update(&mut self.size, size.solve(96.));
        update(&mut self.spread, spread.solve(48.));
    }

    // Regional mass can change only after a distinct benefit from moving
    // mass and an overall benefit in disjoint, earlier calibration years.
    pub fn gate_year(&mut self, prep: &Prepared, fields: &[Field], prior: &[f64], events: &[Obs]) {
        let (regional, full) = self.candidates(prep, fields, prior);
        self.protected.add(prep, events, &regional, prior);
        self.regional.add(prep, events, &full, &regional);
        self.combined.add(prep, events, &full, prior);
    }

    pub fn released(&self) -> bool {
        self.regional.passed() && self.combined.passed()
    }

    pub fn eligible(&self) -> bool {
        self.released() || self.protected.passed()
    }

    fn candidates(&self, prep: &Prepared, fields: &[Field], prior: &[f64]) -> (Vec<f64>, Vec<f64>) {
        assert_eq!(fields.len(), prior.len());
        assert_eq!(prep.sites.len(), prior.len());
        if self.years == 0 {
            return (prior.to_vec(), prior.to_vec());
        }
        let mut reference = vec![0.; prior.len()];
        let mut changed = vec![0.; prior.len()];
        let departure = self.departure();
        let mut any = false;
        for (i, s) in prep.sites.iter().enumerate() {
            let x = features(&fields[i]);
            let before = if s.neighbors.is_empty() {
                0.
            } else {
                prior[i] * (1. - s.quiet) * departure
            };
            let (total, moved) = if x == [0.; D] {
                (prior[i], before)
            } else {
                any = true;
                let rate = prior[i] * effect(&x, &self.quiet).exp();
                let root = rate * s.quiet;
                let extra = rate * (1. - s.quiet) * effect(&x, &self.size).exp();
                let moved = if s.neighbors.is_empty() {
                    0.
                } else {
                    let odds = departure / (1. - departure) * effect(&x, &self.spread).exp();
                    extra * odds / (1. + odds)
                };
                (root + extra, moved)
            };
            reference[i] += prior[i] - before;
            changed[i] += total - moved;
            for &(j, w) in &prep.destinations[s.neighbors.clone()] {
                reference[j] += before * w;
                changed[j] += moved * w;
            }
        }

        if !any {
            return (prior.to_vec(), prior.to_vec());
        }

        // Normalize the all-event intensity ratio both globally and
        // conditionally within each 5° square. Convex combinations with
        // the prior retain the same target mass at every intermediate step.
        let mut original = vec![0.; REGIONS];
        let mut updated = vec![0.; REGIONS];
        for (i, s) in prep.sites.iter().enumerate() {
            changed[i] *= prior[i] / reference[i];
            original[s.region] += prior[i];
            updated[s.region] += changed[i];
        }
        let total = changed.iter().sum::<f64>() / prior.iter().sum::<f64>();
        let mut regional = Vec::with_capacity(prior.len());
        for (v, s) in changed.iter_mut().zip(&prep.sites) {
            regional.push(*v * original[s.region] / updated[s.region]);
            *v /= total;
        }
        (regional, changed)
    }

    pub fn forecasts(
        &self,
        prep: &Prepared,
        fields: &[Field],
        prior: &[f64],
        steps: &[f64],
    ) -> Vec<Vec<f64>> {
        if steps.iter().all(|&s| s == 0.) {
            return vec![prior.to_vec(); steps.len()];
        }
        let (within, full) = self.candidates(prep, fields, prior);
        let candidate = if self.released() { full } else { within };
        steps.iter().map(|&s| blend(prior, &candidate, s)).collect()
    }

    pub fn unconstrained(
        &self,
        prep: &Prepared,
        fields: &[Field],
        prior: &[f64],
        step: f64,
    ) -> Vec<f64> {
        let (_, full) = self.candidates(prep, fields, prior);
        blend(prior, &full, step)
    }
}

fn blend(prior: &[f64], candidate: &[f64], step: f64) -> Vec<f64> {
    assert!((0. ..=1.).contains(&step));
    prior
        .iter()
        .zip(candidate)
        .map(|(&p, &q)| p + step * (q - p))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(cell: usize, cluster: usize, quiet: bool) -> Obs {
        Obs {
            cell,
            cluster,
            month: 1,
            weight: 1.,
            quiet,
        }
    }

    fn pair() -> Prepared {
        Prepared {
            sites: (0..4)
                .map(|i| Site {
                    region: i / 2,
                    reporting: i / 2,
                    quiet: 0.5,
                    neighbors: i..i + 1,
                })
                .collect(),
            destinations: vec![(1, 1.), (0, 1.), (3, 1.), (2, 1.)],
        }
    }

    fn contrast() -> [Field; 4] {
        let mut f = [Field::default(); 4];
        f[0].support = 1.;
        f[0].residual_depth = 5.;
        f
    }

    #[test]
    fn grouping_uses_quiet_origins_and_never_counts_a_companion_twice() {
        let groups = counts(
            3,
            &[
                obs(1, 0, false), // origin belongs to a previous year
                obs(0, 1, true),
                obs(0, 1, false),
                obs(1, 1, false),
                obs(2, 1, true),
                obs(1, 1, false),
            ],
        );
        assert_eq!(
            (groups[0].starts, groups[0].repeats, groups[0].moved),
            (1, 2, 1)
        );
        assert_eq!((groups[1].starts, groups[1].repeats), (0, 0));
        assert_eq!(
            (groups[2].starts, groups[2].repeats, groups[2].moved),
            (1, 1, 1)
        );
    }

    #[test]
    fn earlier_dates_only_and_spherical_transport() {
        let grid = Grid::new(240);
        let i = grid.index(0., 179.9);
        let j = grid.index(0., -179.9);
        let event = |year: i64, z: f64| Event {
            time: crate::data::year(year),
            year,
            lat: 0.,
            lon: 179.9,
            independent: true,
            depth: Some(z),
            mag: 5.,
        };
        let mut history = vec![event(2017, 10.); 8];
        history.extend(vec![event(2018, 23.); 12]);
        let a = prepare(&grid, &history, 2018);
        let b = prepare(&grid, &history, 2019);
        assert_eq!(a.sites[i].reporting, 1);
        assert_eq!(b.sites[i].reporting, 0);
        let neighbors = &a.destinations[a.sites[i].neighbors.clone()];
        assert!(neighbors.iter().any(|&(k, _)| k == j));
        assert!((neighbors.iter().map(|p| p.1).sum::<f64>() - 1.).abs() < 1e-12);
        assert_eq!(a.sites[j].reporting, UNKNOWN);
    }

    #[test]
    fn fit_recovers_distinct_start_size_and_departure_effects() {
        let mut fit = Roll::default();
        let mut rows = Vec::new();
        for i in 0..40 {
            let cell = usize::from(i >= 30);
            let id = rows.len();
            rows.push(obs(cell, id, true));
            if cell == 0 {
                rows.push(obs(0, id, false));
                rows.push(obs(1, id, false));
                rows.push(obs(1, id, false));
            } else {
                rows.push(obs(1, id, false));
            }
        }
        fit.fit_year(&pair(), &contrast(), &[0.25; 4], &rows);
        assert!(fit.quiet[0] > 0.);
        assert!(fit.size[0] > 0.);
        assert!(fit.spread[0] > 0.);
        assert_eq!((fit.repeats, fit.moved), (100, 60));
        assert_eq!(fit.protected.years, 0);
    }

    #[test]
    fn protected_map_preserves_every_region_and_zero_contrast_is_identity() {
        let prep = pair();
        let mut fit = Roll {
            years: 1,
            ..Roll::default()
        };
        fit.quiet[0] = 1.;
        let prior = [0.4, 0.3, 0.2, 0.1];
        let fields = contrast();
        let forecasts = fit.forecasts(&prep, &fields, &prior, &[0., 0.5, 1.]);
        assert_eq!(forecasts[0], prior);
        assert!(forecasts[2][0] > forecasts[1][0] && forecasts[1][0] > prior[0]);
        for q in forecasts {
            assert!(q.iter().all(|v| *v > 0.));
            for i in [0, 2] {
                assert!((q[i] + q[i + 1] - prior[i] - prior[i + 1]).abs() < 1e-12);
            }
        }
        let full = fit.unconstrained(&prep, &fields, &prior, 1.);
        assert!(full[0] + full[1] > 0.7);
        assert!((full.iter().sum::<f64>() - 1.).abs() < 1e-12);
        let shared = fields.map(Field::shared);
        assert_eq!(fit.forecasts(&prep, &shared, &prior, &[1.])[0], prior);
        let mut pinned = fields;
        pinned[0].pinned_share = 1.;
        assert_eq!(fit.forecasts(&prep, &pinned, &prior, &[1.])[0], prior);
    }

    #[test]
    fn spread_moves_only_the_companion_contribution() {
        let mut fit = Roll {
            years: 1,
            ..Roll::default()
        };
        fit.spread[0] = 1.;
        let q = fit.unconstrained(&pair(), &contrast(), &[0.25; 4], 1.);
        assert!(q[0] < 0.25 && q[1] > 0.25);
        assert!((q[0] + q[1] - 0.5).abs() < 1e-12);
        assert_eq!(effect(&[1.; D], &[1.; D]), 0.5);
        assert_eq!(effect(&[-1.; D], &[1.; D]), -0.5);
    }

    #[test]
    fn release_requires_separate_gain_and_both_reporting_strata() {
        let mut fit = Roll::default();
        let prep = pair();
        let events = [obs(0, 0, true), obs(2, 1, true)];
        let p = [0.25; 4];
        let q = [0.30, 0.20, 0.29, 0.21];
        fit.protected.add(&prep, &events, &q, &p);
        assert!(!fit.eligible());
        fit.protected.add(&prep, &events, &q, &p);
        assert!(fit.eligible() && !fit.released());
        fit.combined = fit.protected.clone();
        for _ in 0..2 {
            fit.regional
                .add(&prep, &events, &[0.35, 0.24, 0.2, 0.21], &p);
        }
        assert!(fit.regional.log > 0. && !fit.released());
        fit.regional = fit.protected.clone();
        assert!(fit.released());
        fit.regional.add(&prep, &events, &p, &p);
        fit.regional.add(&prep, &events, &p, &p);
        assert!(!fit.released());
    }
}
