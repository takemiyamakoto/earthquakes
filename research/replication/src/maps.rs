//! A pre-issue map for all events. Quiet starts contribute their own mass,
//! their expected number of companions, and the spatial spread of those
//! companions. Only earlier fit years have observed cluster membership.
//! The correction is a ratio to the same construction at zero coefficients,
//! so historical smoothing alone cannot change the supplied reference map.
use crate::{
    data::pinned,
    geo::{enu, unit},
    grid::Grid,
    inputs::{region, REGIONS},
    spatial::Field,
    stable::ridge,
    Event, Obs,
};
use curved_patches::dot;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, ops::Range};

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

#[derive(Clone, Copy)]
struct Edge {
    cell: usize,
    weight: f64,
    // East and north of the receiver as seen at the source, on the unit sphere.
    axis: [f32; 2],
}

#[derive(Clone, Copy, Default)]
struct Region {
    quality: f64,
    support: f64,
}

#[derive(Clone, Copy)]
struct Candidate {
    cell: usize,
    // Mean history/fixed inclusion minus summary inclusion at 5% area.
    disagreement: f64,
}

pub struct Prepared {
    sites: Vec<Site>,
    destinations: Vec<Edge>,
    regions: Vec<Region>,
    contest: Vec<Candidate>,
}

fn contest(history: &[f64], fixed: &[f64], summary: &[f64]) -> Vec<Candidate> {
    let n = summary.len();
    let k = n.div_ceil(20);
    let ranks = |q: &[f64]| {
        assert_eq!(q.len(), n);
        let mut order = (0..n).collect::<Vec<_>>();
        order.sort_unstable_by(|&i, &j| (q[j] as f32).total_cmp(&(q[i] as f32)).then(i.cmp(&j)));
        let mut rank = vec![0; n];
        for (r, i) in order.into_iter().enumerate() {
            rank[i] = r + 1;
        }
        rank
    };
    let [a, b, c] = [history, fixed, summary].map(ranks);
    (0..n)
        .filter_map(|i| {
            let disagreement =
                0.5 * (f64::from(a[i] <= k) + f64::from(b[i] <= k)) - f64::from(c[i] <= k);
            let near = c[i] > n / 25 && c[i] <= (n * 6).div_ceil(100);
            (near || disagreement != 0.).then_some(Candidate {
                cell: i,
                disagreement,
            })
        })
        .collect()
}

impl Prepared {
    pub fn reporting(&self, cell: usize) -> Option<usize> {
        let k = self.sites[cell].reporting;
        (k != UNKNOWN).then_some(k)
    }
}

// Reuse these exposure and transport estimates across all assignments.
// Depth enters this preparation only as a historical reporting indicator.
pub fn prepare(
    grid: &Grid,
    history: &[Event],
    issue: i64,
    history_map: &[f64],
    fixed_map: &[f64],
    summary: &[f64],
) -> Prepared {
    assert_eq!(grid.len(), summary.len());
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
            let [east, north, _] = enu(lat, lon);
            grid.near(lat, lon, 200., |j, d| {
                if i != j {
                    let weight = (-0.5 * (d / 90.).powi(2)).exp() * (1. + volume[j] as f64).sqrt();
                    let [a, b] = grid.latlon[j];
                    let p = unit(a, b);
                    let (e, n) = (dot(east, p), dot(north, p));
                    let scale = e.hypot(n).max(1e-12);
                    destinations.push(Edge {
                        cell: j,
                        weight,
                        axis: [(e / scale) as f32, (n / scale) as f32],
                    });
                    sum += weight;
                }
            });
            for edge in &mut destinations[first..] {
                edge.weight /= sum;
            }
        }
        sites.push(Site {
            region: r,
            reporting,
            quiet,
            neighbors: first..destinations.len(),
        });
    }
    let regions = reports
        .iter()
        .zip(provinces)
        .map(|(&[free, pinned], [a, b])| {
            let count = (a + b) as f64;
            Region {
                quality: (free as f64 + 4.) / ((free + pinned) as f64 + 8.),
                support: if free + pinned >= 8 {
                    count / (count + 24.)
                } else {
                    0.
                },
            }
        })
        .collect();
    Prepared {
        sites,
        destinations,
        regions,
        contest: contest(history_map, fixed_map, summary),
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
    outcomes: usize,
    arrivals: Vec<(usize, f64)>,
}

fn counts(n: usize, events: &[Obs]) -> Vec<Counts> {
    let mut cells: Vec<_> = (0..n).map(|_| Counts::default()).collect();
    let mut origin = vec![None; events.len()];
    for e in events {
        cells[e.cell].outcomes += 1;
        if e.quiet {
            cells[e.cell].starts += 1;
            origin[e.cluster] = Some(e.cell);
        } else if let Some(i) = origin[e.cluster] {
            cells[i].repeats += 1;
            if e.cell != i {
                cells[i].moved += 1;
                cells[i].arrivals.push((e.cell, e.weight.sqrt()));
            }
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
    movement: Row,
    entry: Row,
    transfers: usize,
    contests: usize,
    empty_contests: usize,
    pool: Pool,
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
        let mut transport = Equation::default();
        let mut membership = Equation::default();
        for &Candidate { cell, disagreement } in &prep.contest {
            let expected = events.len() as f64 * prior[cell];
            let outcomes = by_cell[cell].outcomes;
            let weight = if disagreement == 0. { 0.25 } else { 1. };
            let x = entry(features(&fields[cell]), disagreement);
            membership.add(
                prep.sites[cell].reporting,
                x,
                weight * (outcomes as f64 - expected),
                weight * expected,
            );
            self.contests += 1;
            self.empty_contests += usize::from(outcomes == 0);
        }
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
                self.transfers += observe_moves(
                    &mut transport,
                    &prep.destinations[s.neighbors.clone()],
                    fields,
                    i,
                    &c.arrivals,
                );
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
        update(&mut self.movement, transport.solve(32.));
        update(&mut self.entry, membership.solve(12.));
    }

    // Evaluate the pre-issue regional weights before the reliability
    // year's scores become available to the next calibration.
    pub fn gate_year(&mut self, prep: &Prepared, fields: &[Field], prior: &[f64], events: &[Obs]) {
        let (regional, full) = self.candidates(prep, fields, prior);
        let pooled = self.pool.adjust(prep, &regional, &full);
        self.protected.add(prep, events, &regional, prior);
        self.regional.add(prep, events, &pooled, &regional);
        self.combined.add(prep, events, &pooled, prior);
        self.pool.observe(prep, prior, &full, events);
    }

    pub fn released(&self) -> bool {
        self.eligible() && self.pool.years >= 2
    }

    pub fn eligible(&self) -> bool {
        self.combined.passed()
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
        let mut kernel = Vec::new();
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
            let edges = &prep.destinations[s.neighbors.clone()];
            if !edges.is_empty() {
                distribute(edges, fields, i, &self.movement, &mut kernel);
                for (edge, &w) in edges.iter().zip(&kernel) {
                    reference[edge.cell] += before * edge.weight;
                    changed[edge.cell] += moved * w;
                }
            }
        }

        if !any {
            return (prior.to_vec(), prior.to_vec());
        }

        // Normalize the all-event intensity ratio both globally and
        // conditionally within each 5° square. Convex combinations with
        // the prior retain the same target mass at every intermediate step.
        for (i, v) in changed.iter_mut().enumerate() {
            *v *= prior[i] / reference[i];
        }
        calibrate(&prep.contest, fields, prior, &mut changed, &self.entry);
        let mut original = vec![0.; REGIONS];
        let mut updated = vec![0.; REGIONS];
        for (i, s) in prep.sites.iter().enumerate() {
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
        let candidate = self.pool.adjust(prep, &within, &full);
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

// Conditional destination likelihood given a departure. Compare the source
// gradient along the geodesic and the depth offset across cells with their
// quadrant expectations. Gradients are in km per km, offsets in km.
// Every term vanishes for the quadrant reference.
fn movement(a: &Field, b: &Field, edge: Edge) -> Row {
    let quality = |f: &Field| f64::from(f.support * (1. - f.pinned_share));
    let w = quality(a);
    if w <= 0. {
        return [0.; D];
    }
    let [e, n] = edge.axis;
    let slope = f64::from(e * a.east + n * a.north);
    let expected = f64::from(e * a.shared_east + n * a.shared_north);
    let depth = f64::from(b.depth - a.depth);
    let baseline = f64::from(b.shared_depth - a.shared_depth);
    let pair = w * quality(b);
    let scale = |x: f64, s: f64| x / (s + x.abs());
    let along = scale(slope - expected, 0.08);
    [
        w * along,
        w * scale(slope.abs() - expected.abs(), 0.08),
        pair * scale(depth - baseline, 5.),
        pair * scale(depth.abs() - baseline.abs(), 5.),
        pair * scale(f64::from(b.residual_depth), 5.),
        pair * scale(f64::from(b.residual_bend), 0.05),
        pair * scale(f64::from(b.crossing - b.shared_crossing), 0.1),
        pair * along * scale(f64::from(a.residual_bend), 0.05),
    ]
}

// One multinomial Newton step at the horizontal kernel. Centering the
// features within each source eliminates its intercept. Downweight each
// companion by the inverse square root of its connected group size.
fn observe_moves(
    equation: &mut Equation,
    edges: &[Edge],
    fields: &[Field],
    source: usize,
    labels: &[(usize, f64)],
) -> usize {
    if edges.len() < 2 || labels.is_empty() {
        return 0;
    }
    let mut rows = Vec::with_capacity(edges.len());
    let mut expectation = [0.; D];
    let mut total = 0.;
    let mut n = 0;
    for &edge in edges {
        let x = movement(&fields[source], &fields[edge.cell], edge);
        let mut weight = 0.;
        for &(target, mass) in labels {
            if target == edge.cell {
                weight += mass;
                n += 1;
            }
        }
        for k in 0..D {
            expectation[k] += edge.weight * x[k];
        }
        rows.push((weight, edge.weight, x));
        total += weight;
    }
    for (count, probability, x) in rows {
        let centered = std::array::from_fn(|k| x[k] - expectation[k]);
        let predicted = total * probability;
        equation.add(0, centered, count - predicted, predicted);
    }
    n
}

// Reweight the actual candidate destinations, preserving each source's
// departure mass even when the geometric preference is strongly asymmetric.
fn distribute(edges: &[Edge], fields: &[Field], source: usize, beta: &Row, scratch: &mut Vec<f64>) {
    scratch.clear();
    let mut sum = 0.;
    for &edge in edges {
        let x = movement(&fields[source], &fields[edge.cell], edge);
        let v = edge.weight * effect(&x, beta).exp();
        sum += v;
        scratch.push(v);
    }
    for v in scratch {
        *v /= sum;
    }
}

// The expected number of events in a contested cell is the sufficient
// statistic for membership at fixed area. Density learning elsewhere has
// its own likelihood. Interactions allow opposite adjustments when the
// history/fixed controls favor adding versus dropping the cell.
fn entry(x: Row, disagreement: f64) -> Row {
    [
        x[0],
        x[1],
        x[4],
        x[5],
        x[6],
        disagreement * x[0],
        disagreement * x[4],
        disagreement * x[5],
    ]
}

// Condition on the density head's available probability values within the
// contest, assigning their quantiles in expected-count order. Keep the
// density ranking at zero contrast. A later mass calibration constrains the
// resulting probabilities by region, so the issued top 5% is scored anew.
fn calibrate(
    contest: &[Candidate],
    fields: &[Field],
    prior: &[f64],
    density: &mut [f64],
    beta: &Row,
) {
    if *beta == [0.; D] {
        return;
    }
    let mut scores = Vec::with_capacity(contest.len());
    let mut values = Vec::with_capacity(contest.len());
    for &Candidate { cell, disagreement } in contest {
        let x = entry(features(&fields[cell]), disagreement);
        if x == [0.; D] {
            continue;
        }
        let rate = prior[cell] * (effect(&x, beta).clamp(-0.2, 0.2)).exp();
        scores.push((cell, rate));
        values.push(density[cell]);
    }
    scores.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    values.sort_unstable_by(|a, b| b.total_cmp(a));
    for ((cell, _), v) in scores.into_iter().zip(values) {
        density[cell] = v;
    }
}

// The pooled prior for a region's multiplier uses three coefficients
// shared by all squares. An individual score and information update this
// prior in squares with at least eight expected reports in a gate year.
// Zero counts still carry information. Unknown reporting uses weight zero.
#[derive(Clone, Default, Serialize, Deserialize)]
struct Pool {
    years: usize,
    xx: [[f64; 3]; 3],
    xy: [f64; 3],
    beta: [f64; 3],
    local: BTreeMap<usize, [f32; 2]>,
}

impl Pool {
    fn observe(&mut self, prep: &Prepared, prior: &[f64], full: &[f64], events: &[Obs]) {
        if events.is_empty() {
            return;
        }
        let mut rows = vec![[0.; 3]; prep.regions.len()];
        for (i, s) in prep.sites.iter().enumerate() {
            rows[s.region][0] += prior[i];
            rows[s.region][1] += full[i];
        }
        for e in events {
            rows[prep.sites[e.cell].region][2] += 1.;
        }
        for (r, [p, q, observed]) in rows.into_iter().enumerate() {
            let region = prep.regions[r];
            if p == 0. || region.support == 0. {
                continue;
            }
            let slope = (q / p).ln();
            let expected = p * events.len() as f64;
            let g = slope * (observed - expected);
            let info = slope * slope * expected;
            let x = region.predictors();
            for j in 0..3 {
                self.xy[j] += x[j] * g;
                for k in j..3 {
                    self.xx[j][k] += x[j] * x[k] * info;
                }
            }
            if expected >= 8. && info > 0. {
                let item = self.local.entry(r).or_default();
                item[0] += g as f32;
                item[1] += info as f32;
            }
        }
        self.years += 1;
        self.beta = ridge(self.xx, self.xy, [0.5, 1., 1.]);
    }

    fn weight(&self, r: usize, region: Region) -> f64 {
        if self.years < 2 || region.support == 0. {
            return 0.;
        }
        let prior = dot(region.predictors(), self.beta).clamp(0., 1.);
        let [g, h] = self
            .local
            .get(&r)
            .copied()
            .unwrap_or_default()
            .map(f64::from);
        region.support * ((g + 0.5 * prior) / (h + 0.5)).clamp(0., 1.)
    }

    fn adjust(&self, prep: &Prepared, protected: &[f64], full: &[f64]) -> Vec<f64> {
        let alpha = prep
            .regions
            .iter()
            .enumerate()
            .map(|(r, &region)| self.weight(r, region))
            .collect::<Vec<_>>();
        let mut before = 0.;
        let mut after = 0.;
        for (i, s) in prep.sites.iter().enumerate() {
            before += alpha[s.region] * protected[i];
            after += alpha[s.region] * full[i];
        }
        if after <= FLOOR {
            return protected.to_vec();
        }
        // Normalize only the transferable mass. This leaves the entire
        // protected probability of every unsupported region unchanged.
        let factor = before / after;
        prep.sites
            .iter()
            .enumerate()
            .map(|(i, s)| protected[i] + alpha[s.region] * (factor * full[i] - protected[i]))
            .collect()
    }
}

impl Region {
    fn predictors(self) -> [f64; 3] {
        [1., 2. * self.quality - 1., 2. * self.support - 1.]
    }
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
            destinations: [1, 0, 3, 2]
                .map(|cell| Edge {
                    cell,
                    weight: 1.,
                    axis: [1., 0.],
                })
                .to_vec(),
            regions: vec![Region::default(); REGIONS],
            contest: vec![],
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
        let q = vec![1. / grid.len() as f64; grid.len()];
        let a = prepare(&grid, &history, 2018, &q, &q, &q);
        let b = prepare(&grid, &history, 2019, &q, &q, &q);
        assert_eq!(a.sites[i].reporting, 1);
        assert_eq!(b.sites[i].reporting, 0);
        let neighbors = &a.destinations[a.sites[i].neighbors.clone()];
        assert!(neighbors.iter().any(|edge| edge.cell == j));
        assert!((neighbors.iter().map(|p| p.weight).sum::<f64>() - 1.).abs() < 1e-12);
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
    fn observed_departures_train_a_normalized_conditional_direction() {
        let mut fields = contrast();
        fields[0].east = 0.08;
        fields[0].residual_east = 0.08;
        let links = [
            Edge {
                cell: 1,
                axis: [1., 0.],
                weight: 0.5,
            },
            Edge {
                cell: 2,
                axis: [-1., 0.],
                weight: 0.5,
            },
        ];
        let mut eq = Equation::default();
        let departures = [(1, 1.), (1, 1.), (2, 1.), (3, 1.)];
        assert_eq!(observe_moves(&mut eq, &links, &fields, 0, &departures), 3);
        let b = eq.solve(1.);
        assert!(b[0] > 0.);
        let mut probability = Vec::new();
        distribute(&links, &fields, 0, &b, &mut probability);
        assert!(probability[0] > probability[1]);
        assert!((probability.iter().sum::<f64>() - 1.).abs() < 1e-12);
        distribute(&links, &fields.map(Field::shared), 0, &b, &mut probability);
        assert_eq!(probability, [0.5, 0.5]);
    }

    #[test]
    fn partial_pooling_learns_from_earlier_errors_and_leaves_unknowns_alone() {
        let mut prep = pair();
        prep.sites[3].region = 2;
        prep.regions[0] = Region {
            quality: 0.8,
            support: 0.7,
        };
        prep.regions[1] = Region {
            quality: 0.6,
            support: 0.7,
        };
        let prior = [0.25; 4];
        let free = [0.3, 0.3, 0.1, 0.3];
        let mut pool = Pool::default();
        let events = vec![obs(0, 0, true); 40];
        pool.observe(&prep, &prior, &free, &events);
        assert_eq!(pool.adjust(&prep, &prior, &free), prior);
        pool.observe(&prep, &prior, &free, &events);
        let pooled = pool.adjust(&prep, &prior, &free);
        assert!(pool.weight(0, prep.regions[0]) > 0.);
        assert!(pooled[0] > prior[0] && pooled[2] < prior[2]);
        assert_eq!(pooled[3], prior[3]);
        assert!((pooled.iter().sum::<f64>() - 1.).abs() < 1e-12);
        assert!(pool.local[&1][0] > 0.);
        let encoded = serde_json::to_vec(&pool).unwrap();
        let replay: Pool = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(replay.adjust(&prep, &prior, &free), pooled);
    }

    #[test]
    fn membership_learns_from_zeros_and_preserves_the_density_quantiles() {
        let mut prep = pair();
        let prior = [0.26, 0.25, 0.25, 0.24];
        let history = [0.25, 0.26, 0.25, 0.24];
        prep.contest = contest(&history, &history, &prior);
        assert_eq!(prep.contest.len(), 2);
        assert_eq!(prep.contest[0].disagreement, -1.);
        assert_eq!(prep.contest[1].disagreement, 1.);
        let mut fields = contrast();
        fields[1] = fields[0];
        fields[1].residual_depth = -5.;
        let mut fit = Roll::default();
        let rows = vec![obs(1, 0, true); 20];
        fit.fit_year(&prep, &fields, &prior, &rows);
        assert_eq!((fit.contests, fit.empty_contests), (2, 1));
        assert!(fit.entry[0] < 0.);
        let mut output = prior;
        calibrate(&prep.contest, &fields, &prior, &mut output, &fit.entry);
        assert_eq!(output, history);
        let mut reference = prior;
        calibrate(
            &prep.contest,
            &fields.map(Field::shared),
            &prior,
            &mut reference,
            &fit.entry,
        );
        assert_eq!(reference, prior);
    }

    #[test]
    fn selection_requires_prequential_gains_in_both_reporting_groups() {
        let mut fit = Roll::default();
        let prep = pair();
        let events = [obs(0, 0, true), obs(2, 1, true)];
        let p = [0.25; 4];
        let q = [0.30, 0.20, 0.29, 0.21];
        fit.pool.years = 2;
        for _ in 0..2 {
            fit.combined
                .add(&prep, &events, &[0.35, 0.25, 0.20, 0.20], &p);
        }
        assert!(fit.combined.log > 0. && !fit.eligible() && !fit.released());
        for _ in 0..4 {
            fit.combined.add(&prep, &events, &q, &p);
        }
        assert!(fit.eligible() && fit.released());
    }
}
