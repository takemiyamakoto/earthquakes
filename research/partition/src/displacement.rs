//! A continuous displacement density shared by quiet-start transport and
//! active forecasts. All angles are measured in the tangent plane at the
//! actual epicenter. Coordinates and magnitude are known, depth is latent.
use crate::{
    data::year,
    geo::{arc, enu, offset, unit, R},
    geometry::Field,
    grid::Grid,
    kernel::Kernel,
    sequences::{self, Case, N},
    Event, ISSUE,
};
use curved_patches::dot;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::f64::consts::TAU;

pub const NAMES: [&str; 4] = [
    "related/background mixture displacement gain",
    "continuous azimuth gain",
    "marginal source depth and radial concentration",
    "strike vs dip alignment",
];
const SAMPLE: usize = 6144;
const DAYS: f64 = 30.;
const T0: f64 = 0.1;
const CUTS: [f64; 4] = [5.2, 5.6, 6., 6.5];

fn class(m: f64) -> usize {
    CUTS.partition_point(|&cut| cut <= m)
}

// u is the fraction of spherical cap area out to a distance of d km.
fn area(d: f64) -> f64 {
    ((d / (2. * R)).sin() / (100. / (2. * R)).sin())
        .powi(2)
        .min(1.)
}

// Relative to a uniform lag on the entire 30-day interval. At issue both
// densities integrate to 1. Observed lag is used only for earlier updates.
fn lag_ratio(dt: f64) -> f64 {
    DAYS / ((T0 + dt) * (1. + DAYS / T0).ln())
}

#[derive(Clone, Copy, Default)]
struct Band {
    associated: f64,
    scale: f64,
    productivity: f64,
}
impl Band {
    // Smooth radial law, decreasing in area density. Its CDF is normalized
    // on the cap and equals the decontaminated inner mass at the first edge.
    fn cdf(self, u: f64) -> f64 {
        u * (1. + self.scale) / (self.scale + u)
    }
    fn density(self, u: f64) -> f64 {
        self.scale * (1. + self.scale) / (self.scale + u).powi(2)
    }
}

fn bands(k: &Kernel) -> [Band; 5] {
    let fast = ((1. + T0) / T0).ln() / ((DAYS + T0) / T0).ln();
    let uniform = 1. / DAYS;
    let total: f64 = k.trace["starts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_f64().unwrap())
        .sum();
    let pooled = k.trace["expectedArrivals"].as_f64().unwrap() / total.max(1.);
    std::array::from_fn(|m| {
        let (q, rapid) = k.active(if m == 0 { 4.8 } else { CUTS[m - 1] });
        let first_day = q
            .iter()
            .zip(rapid)
            .map(|(a, b)| a * f64::from(b))
            .sum::<f64>();
        let associated = ((first_day - uniform) / (fast - uniform)).clamp(0.05, 0.95);
        let inner = ((q[..4].iter().sum::<f64>() - (1. - associated) * 0.04) / associated)
            .clamp(0.055, 0.96);
        let arrivals = k.trace["firstPerStart"][m].as_f64().unwrap()
            + k.trace["laterPerStart"][m].as_f64().unwrap();
        Band {
            associated,
            scale: 0.04 * (1. - inner) / (inner - 0.04),
            productivity: 0.25 * arrivals + 0.75 * pooled,
        }
    })
}

// Sufficient statistics for a first-order density fit from exact observed
// directions. Two depth regimes, with a first and second harmonic per regime,
// plus a common depth modulation of the radial CDF. Every term integrates to
// zero under the baseline, so no fitted intercept is needed.
#[derive(Default, Clone, Copy, Serialize, Deserialize)]
pub struct Law {
    gain: [f64; 5],
    information: [f64; 5],
    count: usize,
    associated_mass: f64,
}
impl Law {
    fn coefficients(self) -> [f64; 5] {
        std::array::from_fn(|i| (self.gain[i] / (self.information[i] + 48.)).clamp(-0.28, 0.28))
    }
}

#[derive(Clone, Copy, Default)]
struct Axis {
    // First harmonic relative to down-dip and second relative to strike.
    dip: [f64; 2],
    strike: [f64; 2],
}
impl Axis {
    fn project(self, d: [f64; 4]) -> [f64; 2] {
        [
            self.dip[0] * d[0] + self.dip[1] * d[1],
            self.strike[0] * d[2] + self.strike[1] * d[3],
        ]
    }
    fn second_moments(self) -> [f64; 2] {
        [self.dip, self.strike].map(|[a, b]| 0.5 * (a * a + b * b))
    }
}
#[derive(Default, Clone, Copy)]
struct Source {
    axes: [Axis; 2],
    depth: f64,
}

impl Source {
    fn from_field(f: &Field) -> Self {
        let q = f.quad;
        let radial = f.sheets.map(|s| f64::from(s.weight * s.reliability));
        let wq = f64::from(q.support * (0.25 + 0.75 * q.skill));
        // Reserve any unsupported mass for the isotropic density.
        let sum = (radial[0] + radial[1] + wq).max(1.);
        let mut s = Self::default();
        // Marginalize branch identity and depth, using three-point quadrature
        // around each inferred branch. These weights describe a model, not
        // measured ambiguity in any individual earthquake's reported depth.
        let mut add = |z: f32, e: f32, n: f32, w: f64, skill: f32, signed: f64| {
            if w <= 0. {
                return;
            }
            let (e, n, z) = (f64::from(e), f64::from(n), f64::from(z));
            let width = 10. + 30. * (1. - f64::from(skill));
            let deep = |h: f64| {
                let a = h.clamp(0., 700.).powi(2);
                a / (a + 70. * 70.)
            };
            let d = 0.25 * (deep(z - width) + 2. * deep(z) + deep(z + width));
            let len = (e * e + n * n + 0.04).sqrt();
            let (u, v) = (e / len, n / len);
            let w = w / sum;
            s.depth += w * (2. * d - 1.);
            for (axis, mass) in s.axes.iter_mut().zip([w * (1. - d), w * d]) {
                axis.dip[0] += mass * u * signed;
                axis.dip[1] += mass * v * signed;
                axis.strike[0] += mass * (v * v - u * u);
                axis.strike[1] -= mass * 2. * u * v;
            }
        };
        // At a vertical fit either dip sign is ambiguous. Suppress the
        // signed term there without losing the strike axis.
        let signed = f64::from(q.normal[2].abs() / 0.15).min(1.);
        add(q.z, -q.normal[0], -q.normal[1], wq, q.skill, signed);
        for (b, w) in f.sheets.iter().zip(radial) {
            add(b.z, b.slope[0], b.slope[1], w, f.stability, 1.);
        }
        s
    }
}

// Tile averages of [east, north, east²-north², 2east*north] for a unit
// direction. Sinc factors integrate each harmonic over its whole sector.
fn angular(j: usize, n: usize) -> [f64; 4] {
    let h = TAU / (2. * n as f64);
    let (e, a) = (h * (2 * j + 1) as f64).sin_cos();
    let s1 = h.sin() / h;
    let s2 = (2. * h).sin() / (2. * h);
    [e * s1, a * s1, (e * e - a * a) * s2, 2. * e * a * s2]
}

struct Site {
    cell: usize,
    baseline: f64,
    related: f64,
    radial: f64,
}
struct Anchor {
    sites: Vec<Site>,
}
struct Observation {
    direction: [f64; 4],
    radial: f64,
    responsibility: f64,
}

// Allocate one draw per occupied sector × magnitude class, then allocate
// the remaining draws proportionally to the remaining reports. Systematic
// temporal midpoints within each stratum have equal expansion weights.
fn sample<'a>(quiet: &[&'a Event]) -> (Vec<(&'a Event, f64)>, [usize; 30], [usize; 30]) {
    let mut bins: [Vec<_>; 30] = Default::default();
    for &e in quiet {
        let sector = (((e.lon + 180.).rem_euclid(360.) / 60.) as usize).min(5);
        bins[sector * 5 + class(e.mag)].push(e);
    }
    let sizes = std::array::from_fn(|i| bins[i].len());
    let mut take = sizes.map(|n| usize::from(n > 0));
    let represented = take.iter().sum::<usize>();
    let limit = quiet.len().min(SAMPLE);
    let mut draws = Vec::with_capacity(limit);
    let mut total = 0;
    let den = (quiet.len() - represented).max(1);
    for (i, bin) in bins.into_iter().enumerate() {
        let before = total;
        total += (bin.len() - take[i]) * (limit - represented);
        take[i] += total / den - before / den;
        let m = take[i];
        for j in 0..m {
            draws.push((
                bin[(2 * j + 1) * bin.len() / (2 * m)],
                bin.len() as f64 / m as f64,
            ));
        }
    }
    assert_eq!(draws.len(), limit);
    (draws, sizes, take)
}

struct Subtile {
    offset: [f64; 2],
    harmonic: [f64; 4],
    low: f64,
    high: f64,
    width: usize,
}

// Split every evaluation tile in half in both azimuth and spherical cap
// area. Integrate probability on each piece, route by its area midpoint.
fn quadrature() -> Vec<Subtile> {
    let mut out = Vec::with_capacity(4 * N);
    let cap = (100. / (2. * R)).sin();
    for r in 0..5 {
        let width = 2 * (4 + 8 * r);
        for half in 0..2 {
            let low = (4 * r * r + half * width / 4) as f64 / N as f64;
            let high = low + (width / 4) as f64 / N as f64;
            let distance = 2. * R * (cap * (0.5 * (low + high)).sqrt()).asin();
            for j in 0..width {
                let (east, north) = (TAU * (j as f64 + 0.5) / width as f64).sin_cos();
                out.push(Subtile {
                    offset: [distance * east, distance * north],
                    harmonic: angular(j, width),
                    low,
                    high,
                    width,
                });
            }
        }
    }
    out
}

#[derive(Default)]
struct Deposit {
    cell: usize,
    mass: f64,
    ambient: f64,
    angular: [f64; 4],
    radial: f64,
}

// Collapse all subtiles reaching the same grid cell into five moments.
// Every geometry assignment can then use that same integration stencil.
fn integrate(
    grid: &Grid,
    e: &Event,
    band: Band,
    association: f64,
    background: &[f64],
    pieces: &[Subtile],
    weight: f64,
) -> Vec<Deposit> {
    let mut deposits: Vec<Deposit> = Vec::with_capacity(12);
    let mut total = 0.;
    for sub in pieces {
        let [lat, lon] = offset(e.lat, e.lon, sub.offset[0], sub.offset[1]);
        let cell = grid.index(lat, lon);
        let site = match deposits.iter().position(|s| s.cell == cell) {
            Some(i) => &mut deposits[i],
            None => {
                deposits.push(Deposit {
                    cell,
                    ..Default::default()
                });
                deposits.last_mut().unwrap()
            }
        };
        let low = band.cdf(sub.low);
        let high = band.cdf(sub.high);
        let mass = weight * association * (high - low) / sub.width as f64;
        site.ambient += background[cell];
        total += background[cell];
        site.mass += mass;
        site.radial += mass * (1. - low - high);
        for (v, x) in site.angular.iter_mut().zip(sub.harmonic) {
            *v += mass * x;
        }
    }
    for d in &mut deposits {
        d.mass += weight * (1. - association) * d.ambient / total;
    }
    deposits
}

fn region(e: &Event) -> usize {
    let row = (((e.lat + 90.) / 5.) as usize).min(35);
    let col = (((e.lon + 180.).rem_euclid(360.) / 5.) as usize).min(71);
    row * 72 + col
}

pub struct Design {
    pub sources: Vec<[f64; 2]>,
    pub static_count: usize,
    pub trace: Value,
    n: usize,
    issue: i64,
    anchors: Vec<Anchor>,
    deposits: Vec<Vec<Deposit>>,
    cluster: Vec<f64>,
    prior: Vec<f64>,
    direction: Vec<[f64; 4]>,
    labels: Vec<Observation>,
}

pub fn prepare(
    grid: &Grid,
    history_targets: &[Event],
    issue: i64,
    cases: &[Case],
    starts: &[Event],
    kernel: &Kernel,
) -> Design {
    assert!(issue <= ISSUE);
    assert_eq!(kernel.trace["historyThrough"], issue - 1);
    let end = year(issue);
    let quiet: Vec<_> = history_targets
        .iter()
        .take_while(|s| s.time < end)
        .filter(|s| {
            s.independent && s.mag >= 4.8 && s.time >= year(1990) + DAYS && s.time + DAYS < end
        })
        .collect();
    let bands = bands(kernel);
    let n = grid.len();
    // Historical quiet starts provide the local background. A unit count in
    // every cell keeps previously empty locations available.
    let mut background = vec![1.; n];
    for s in &quiet {
        background[grid.index(s.lat, s.lon)] += 1.;
    }
    let avg = if quiet.is_empty() {
        1.
    } else {
        (quiet
            .iter()
            .map(|s| f64::ln(background[grid.index(s.lat, s.lon)]))
            .sum::<f64>()
            / quiet.len() as f64)
            .exp()
    };
    // Estimate quiet epicenter intensity from every eligible start. The
    // rate of non-quiet events per quiet start sets the cluster share. Local
    // rate ratios borrow 64 starts at the global rate and are capped to
    // temper historical bursts. No observed successor location at issue.
    let mut regions = vec![[0.; 2]; 36 * 72];
    let mut dependent = 0usize;
    for e in history_targets.iter().take_while(|e| e.time < end) {
        if e.mag >= 4.8 && e.time >= year(1990) + DAYS && e.time + DAYS < end {
            let i = usize::from(!e.independent);
            regions[region(e)][i] += 1.;
            dependent += i;
        }
    }
    let rate = dependent as f64 / quiet.len().max(1) as f64;
    let (sampled, population, allocation) = sample(&quiet);
    let chosen = sampled.len();
    let mut deposits = Vec::with_capacity(chosen);
    let mut cluster = vec![0.; n];
    let pieces = quadrature();
    let mut direction = Vec::with_capacity(N);
    for i in 0..5 {
        let width = 4 + 8 * i;
        for j in 0..width {
            direction.push(angular(j, width));
        }
    }
    let offsets = sequences::offsets();
    let mut sources = Vec::new();
    let mut anchors = vec![];
    let mut labels = vec![];
    let historical = sampled.iter().map(|&(e, _)| e);
    let active = cases.iter().map(|c| &starts[c.source]);
    for (index, e) in historical.chain(active).enumerate() {
        let band = bands[class(e.mag)];
        let anchor = grid.index(e.lat, e.lon);
        // Adjust the historical magnitude-stratum odds for the local
        // prevalence of quiet starts. High background favors coincidences.
        let odds = band.associated / (1. - band.associated) * (avg / background[anchor]).sqrt();
        let association = odds / (1. + odds);
        sources.push([e.lat, e.lon]);
        if index < chosen {
            let [count, followers] = regions[region(e)];
            let ratio = if rate > 0. {
                ((followers + 64. * rate) / ((count + 64.) * rate)).clamp(0.5, 2.)
            } else {
                1.
            };
            let weight = sampled[index].1 * band.productivity * ratio;
            let stencil = integrate(grid, e, band, association, &background, &pieces, weight);
            for d in &stencil {
                cluster[d.cell] += d.mass;
            }
            deposits.push(stencil);
            continue;
        }
        let mut sum = 0.;
        let mut sites = Vec::with_capacity(N);
        for &[east, north] in &offsets {
            let [lat, lon] = offset(e.lat, e.lon, f64::from(east), f64::from(north));
            let cell = grid.index(lat, lon);
            sum += background[cell];
            sites.push(Site {
                cell,
                baseline: 0.,
                related: 0.,
                radial: 0.,
            });
        }
        for r in 0..5 {
            let a = 4 * r * r;
            let b = a + 4 + 8 * r;
            let low = band.cdf(a as f64 / N as f64);
            let high = band.cdf(b as f64 / N as f64);
            let related = association * (high - low) / (b - a) as f64;
            for tile in &mut sites[a..b] {
                tile.related = related;
                tile.baseline = related + (1. - association) * background[tile.cell] / sum;
                // Average of 1-2*CDF over the exact radial interval.
                tile.radial = 1. - low - high;
            }
        }
        if issue < ISSUE {
            // Continuous target vector is a training label only. Its tile
            // index is used solely to evaluate the piecewise background.
            let case = &cases[index - chosen];
            let target = &starts[case.target];
            let dt = target.time - e.time;
            assert!(e.time >= end && target.time < year(issue + 2) && dt > 0. && dt <= DAYS + 1e-8);
            let [east, north, up] = enu(e.lat, e.lon);
            let x = unit(target.lat, target.lon);
            let d = arc(up, x);
            assert!(d <= 100. + 1e-8);
            let (u, v) = (dot(east, x), dot(north, x));
            let norm = u.hypot(v).max(1e-12);
            let (u, v) = (u / norm, v / norm);
            let angular = if d < 1e-8 {
                [0.; 4]
            } else {
                [u, v, u * u - v * v, 2. * u * v]
            };
            let arrival = association * band.density(area(d)) * lag_ratio(dt);
            let ambient = (1. - association) * N as f64 * background[sites[case.label].cell] / sum;
            labels.push(Observation {
                direction: angular,
                radial: 1. - 2. * band.cdf(area(d)),
                responsibility: arrival / (arrival + ambient),
            });
        }
        anchors.push(Anchor { sites });
    }
    // One diffuse pseudo-count keeps the shared prior positive. If no
    // local matches were observed, back off to the quiet distribution.
    let arrivals = cluster.iter().sum::<f64>();
    let count = quiet.len() as f64;
    let mass = if arrivals > 0. { dependent as f64 } else { 0. };
    let mut prior = vec![0.; n];
    for i in 0..n {
        let q = background[i] - 1.;
        let z = if arrivals > 0. {
            mass * cluster[i] / arrivals
        } else {
            0.
        };
        prior[i] = (1. / n as f64 + q + z) / (1. + count + mass);
    }
    assert!((prior.iter().sum::<f64>() - 1.).abs() < 1e-9);
    let trace = json!({"historyThrough":issue-1,"quiet":quiet.len(),"sampled":chosen,
        "population":population,"allocation":allocation,"subtiles":pieces.len(),
        "dependent":dependent,"clusterShare":mass/(count+mass).max(1.),
        "weightedArrivals":arrivals,
        "magnitudeCuts":CUTS,"association":bands.map(|b|b.associated),"radialScale":bands.map(|b|b.scale),
        "arrivalRate":bands.map(|b|b.productivity),"backgroundGeometricMean":avg});
    Design {
        sources,
        static_count: chosen,
        trace,
        n,
        issue,
        anchors,
        deposits,
        cluster,
        prior,
        direction,
        labels,
    }
}

// Probability gain relative to a common spatially varying ambient mixture.
// Angular coefficients are each bounded by 0.28, and the radial modulation
// by 0.28, leaving at least 16% of the isotropic density everywhere.
type Row = [f32; 4];
struct Gain {
    angular: [f64; 4],
    radial: f64,
    depth: f64,
    alignment: [f64; 2],
}
impl Gain {
    fn new(s: Source, w: [f64; 5]) -> Self {
        let [a, b] = s.axes;
        Self {
            angular: [
                w[0] * a.dip[0] + w[2] * b.dip[0],
                w[0] * a.dip[1] + w[2] * b.dip[1],
                w[1] * a.strike[0] + w[3] * b.strike[0],
                w[1] * a.strike[1] + w[3] * b.strike[1],
            ],
            radial: s.depth * w[4],
            depth: 0.5 * s.depth,
            alignment: [
                0.5 * (a.strike[0] + b.strike[0]),
                0.5 * (a.strike[1] + b.strike[1]),
            ],
        }
    }
    #[inline(always)]
    fn at(&self, t: &Site, d: [f64; 4]) -> [f64; 4] {
        let a = self.angular;
        let azimuth = a[0] * d[0] + a[1] * d[1] + a[2] * d[2] + a[3] * d[3];
        let strike = self.alignment[0] * d[2] + self.alignment[1] * d[3];
        [
            azimuth + self.radial * t.radial,
            azimuth,
            self.depth * t.radial,
            strike,
        ]
        .map(|v| v * t.related)
    }
}
impl Design {
    pub fn prior(&self) -> &[f64] {
        &self.prior
    }

    pub fn predict(&self, fields: &[Field], law: &Law) -> (Vec<Row>, Vec<Row>) {
        let mut active = Vec::with_capacity(self.anchors.len() * N);
        let mut shift = vec![[0.; 4]; self.n];
        let w = law.coefficients();
        for (i, stencil) in self.deposits.iter().enumerate() {
            let g = Gain::new(Source::from_field(&fields[self.n + i]), w);
            for t in stencil {
                let a = g.angular;
                let d = t.angular;
                let az = a[0] * d[0] + a[1] * d[1] + a[2] * d[2] + a[3] * d[3];
                let strike = g.alignment[0] * d[2] + g.alignment[1] * d[3];
                let flow = [az + g.radial * t.radial, az, g.depth * t.radial, strike];
                for (s, v) in shift[t.cell].iter_mut().zip(flow) {
                    *s += v;
                }
            }
        }
        for (i, a) in self.anchors.iter().enumerate() {
            let g = Gain::new(
                Source::from_field(&fields[self.n + self.static_count + i]),
                w,
            );
            for (t, &d) in a.sites.iter().zip(&self.direction) {
                active.push(g.at(t, d).map(|x| (x / t.baseline) as f32));
            }
        }
        let globe = shift
            .into_iter()
            .zip(&self.cluster)
            .map(|(q, b)| q.map(|x| (x / (0.05 + b)) as f32))
            .collect();
        (globe, active)
    }

    pub fn learn(&self, fields: &[Field], law: &mut Law) {
        assert!(self.issue < ISSUE, "held-out displacement update");
        assert_eq!(self.labels.len() + self.static_count, self.sources.len());
        for (i, y) in self.labels.iter().enumerate() {
            let s = Source::from_field(&fields[self.n + self.static_count + i]);
            let p = y.responsibility;
            for (r, axis) in s.axes.iter().enumerate() {
                let m = axis.second_moments();
                for (j, x) in axis.project(y.direction).into_iter().enumerate() {
                    law.gain[2 * r + j] += p * x;
                    law.information[2 * r + j] += p * m[j];
                }
            }
            law.gain[4] += p * s.depth * y.radial;
            law.information[4] += p * s.depth * s.depth / 3.;
            law.count += 1;
            law.associated_mass += p;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{geometry::Sheet, screen};

    fn event(y: i64, day: f64, e: f64, n: f64) -> Event {
        let [lat, lon] = offset(0.1, 179.95, e, n);
        Event {
            year: y,
            time: year(y) + day,
            lat,
            lon,
            mag: 5.,
            depth: None,
            independent: false,
        }
    }
    fn history() -> Vec<Event> {
        let mut h = vec![
            event(2001, 1., 0., 0.),
            event(2001, 1.01, 20., 5.),
            event(2001, 52., -75., 0.),
            event(2001, 69., -25., 0.),
        ];
        screen(&mut h);
        h
    }
    fn field() -> Field {
        let mut f = Field::default();
        f.sheets[0] = Sheet {
            z: 24.,
            weight: 1.,
            reliability: 1.,
            slope: [1., 0.],
            ..Default::default()
        };
        f
    }
    #[test]
    fn systematic_draws_represent_even_the_smallest_strata() {
        let mut events = vec![event(2001, 0., 0., 0.); 2 * SAMPLE + 1];
        let n = events.len();
        // Leave exactly one report in the highest magnitude band and a
        // distinct sector. The row is included with unit expansion weight.
        events[n - 1].mag = 7.;
        events[n - 1].lon = -120.;
        let q = events.iter().collect::<Vec<_>>();
        let (draws, sizes, take) = sample(&q);
        assert_eq!(sizes.iter().sum::<usize>(), n);
        assert_eq!(take.iter().sum::<usize>(), SAMPLE);
        assert_eq!(sizes[9], 1);
        assert_eq!(take[9], 1);
        assert_eq!(draws.iter().find(|(e, _)| e.mag == 7.).unwrap().1, 1.);
        assert!((draws.iter().map(|d| d.1).sum::<f64>() - n as f64).abs() < 1e-7);
    }

    #[test]
    fn compressed_subtiles_keep_mass_and_center_the_harmonics_across_the_dateline() {
        let g = Grid::new(240);
        let parts = quadrature();
        let e = event(2001, 1., 0., 0.);
        let band = Band {
            scale: 0.15,
            ..Default::default()
        };
        assert_eq!(parts.len(), 4 * N);
        let out = integrate(&g, &e, band, 0.72, &vec![1.; g.len()], &parts, 3.75);
        assert!(out.iter().any(|d| g.latlon[d.cell][1] < -178.));
        assert!(out.iter().any(|d| g.latlon[d.cell][1] > 178.));
        assert!((out.iter().map(|d| d.mass).sum::<f64>() - 3.75).abs() < 1e-12);
        assert!(out.iter().map(|d| d.radial).sum::<f64>().abs() < 1e-12);
        for j in 0..4 {
            assert!(out.iter().map(|d| d.angular[j]).sum::<f64>().abs() < 1e-12);
        }
    }

    #[test]
    fn source_prior_excludes_depth_and_incomplete_windows() {
        let g = Grid::new(36);
        let mut h = history();
        let forecast = |history: &[Event]| {
            let k = crate::kernel::fit(&g, history, 2004);
            prepare(&g, history, 2004, &[], &[], &k)
        };
        let uniform = forecast(&[]);
        assert!(uniform
            .prior()
            .iter()
            .all(|&x| (x - 1. / g.len() as f64).abs() < 1e-12));
        let orig = forecast(&h);
        assert_eq!(orig.trace["quiet"], 2);
        assert_eq!(orig.trace["dependent"], 2);
        assert_eq!(orig.trace["clusterShare"], 0.5);
        assert!(orig.prior().iter().all(|p| *p > 0.));
        assert!((orig.prior().iter().sum::<f64>() - 1.).abs() < 1e-10);
        h[0].depth = Some(200.);
        h.push(event(2003, 364., 550., 120.));
        h.push(event(2004, 1., 570., 140.));
        screen(&mut h);
        let changed = forecast(&h);
        assert_eq!(orig.prior(), changed.prior());
        assert_eq!(orig.trace, changed.trace);
    }

    #[test]
    fn uncertain_opposite_dips_cancel_signed_but_preserve_strike() {
        let mut f = field();
        f.sheets[0].weight = 0.5;
        f.sheets[1] = f.sheets[0];
        f.sheets[1].slope = [-1., 0.];
        let s = Source::from_field(&f);
        assert!(s.axes[0].dip[0].abs() < 1e-10);
        assert!(s.axes[0].strike[0] < -0.65);
        assert!(s.depth < 0.);
        f.sheets[1].z = 350.;
        assert!(Source::from_field(&f).depth > s.depth);
    }

    #[test]
    fn integrate_over_the_cap_before_depositing_and_exclude_active_starts() {
        let grid = Grid::new(240);
        let h = history();
        let k = crate::kernel::fit(&grid, &h, ISSUE);
        let a = prepare(&grid, &h, ISSUE, &[], &[], &k);
        let w = Law {
            gain: [500.; 5],
            ..Default::default()
        };
        let active = vec![event(ISSUE, 1., 35., 55.), event(ISSUE, 2., 12., 65.)];
        let (mut cases, _) = sequences::cases(&grid, &h, &active, ISSUE);
        assert_eq!(cases.len(), 1);
        // A replay source alone must be sufficient.
        cases[0].target = usize::MAX;
        cases[0].label = usize::MAX;
        let b = prepare(&grid, &h, ISSUE, &cases, &active[..1], &k);
        assert!(b.labels.is_empty());
        assert_eq!(a.trace, b.trace);
        assert_eq!(a.static_count, 2);
        let fields = vec![field(); grid.len() + b.sources.len()];
        let (map, caps) = b.predict(&fields, &w);
        assert_eq!(a.predict(&fields, &w).0, map);
        assert!(map.iter().any(|v| v[0].abs() > 1e-4));
        assert_eq!(caps.len(), 100);
        for feature in 0..4 {
            let sum: f64 = b
                .anchors
                .last()
                .unwrap()
                .sites
                .iter()
                .zip(&caps)
                .map(|(t, v)| {
                    assert!(v[feature].abs() < 1.);
                    t.baseline * (1. + f64::from(v[feature]))
                })
                .sum();
            assert!((sum - 1.).abs() < 1e-7);
        }
    }

    #[test]
    fn continuous_label_distinguishes_same_tile_and_downweights_late_followers() {
        let g = Grid::new(36);
        let h = history();
        let k = crate::kernel::fit(&g, &h, 2004);
        let fit = |e: f64, n: f64, dt: f64, z: Option<f64>| {
            let mut t = vec![event(2004, 1., 0., 0.), event(2004, 1. + dt, e, n)];
            t[0].depth = z;
            t[1].depth = z;
            let (c, _) = sequences::cases(&g, &h, &t, 2004);
            assert_eq!(c[0].label, 0);
            let p = prepare(&g, &h, 2004, &c, &t, &k);
            let f = vec![field(); g.len() + p.sources.len()];
            let mut law = Law::default();
            p.learn(&f, &mut law);
            law
        };
        let a = fit(8., 2., 0.01, None);
        let b = fit(2., 8., 0.01, None);
        assert!(a.gain[1] < 0. && b.gain[1] > 0.);
        assert!(a.associated_mass > fit(8., 2., 28., None).associated_mass);
        assert_eq!(a.gain, fit(8., 2., 0.01, Some(475.)).gain);
    }

    #[test]
    #[should_panic(expected = "held-out displacement update")]
    fn reject_evaluation_updates() {
        let g = Grid::new(12);
        let k = crate::kernel::fit(&g, &[], ISSUE);
        prepare(&g, &[], ISSUE, &[], &[], &k).learn(&[], &mut Law::default());
    }
}
