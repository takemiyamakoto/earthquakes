//! Matched comparisons with loads superposed on the same mechanisms and
//! dates. This is a retrospective association study, see docs/coupled.md.
use crate::elastic::{Ocean, Surface, Tensor};
use crate::stats::{mean, Comparison};
use crate::thermal::{self, Ground};
use crate::{dates, gravity, quiet, ringing, Error, Event, Weather};
use curved_patches::V3;
use num_complex::Complex64 as C;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::path::Path;

pub const STEPS: usize = 127;
pub const FRICTION: f64 = 0.6;
pub const B: f64 = 0.5;
const NAMES: [&str; 4] = ["body", "ocean", "air", "rock"];

/// Bilinear form a' S b, including both copies of every shear.
pub(crate) fn traction(s: Tensor, a: V3, b: V3) -> f64 {
    let [u, v, w, x, y, z] = s;
    a[0] * (u * b[0] + x * b[1] + y * b[2])
        + a[1] * (x * b[0] + v * b[1] + z * b[2])
        + a[2] * (y * b[0] + z * b[1] + w * b[2])
}

#[derive(Default, Clone, Copy)]
pub struct Resolved {
    pub shear: f64,
    pub dry: f64,    // shear + friction times mean normal stress
    pressure: f64,   // Skempton response, positive in compression
    pub offset: f64, // shallower-plane difference from the mean
}

impl Resolved {
    pub fn new(s: Tensor, [a, b]: [V3; 2]) -> Self {
        let shear = traction(s, a, b);
        let normal_a = traction(s, a, a);
        let normal_b = traction(s, b, b);
        Self {
            shear,
            dry: shear + FRICTION * (normal_a + normal_b) / 2.,
            pressure: -B * (s[0] + s[1] + s[2]) / 3.,
            offset: FRICTION * (normal_a - normal_b) / 2.,
        }
    }

    pub fn coupled(self) -> f64 {
        self.dry + FRICTION * self.pressure
    }

    pub fn saturated_limit(self) -> f64 {
        self.dry + FRICTION * self.pressure / B
    }
}

#[derive(Clone, Copy, Default)]
struct Sample {
    loads: [f64; 4],
    shear: [f64; 4],
    pore: [f64; 4],
    offset: f64,
}

impl Sample {
    fn new(e: &Event, tensors: [Tensor; 4]) -> Self {
        // Pressure is linear in stress trace. Include it once per load
        // so deleting a load also removes its own pore pressure response.
        let loads = tensors.map(|s| Resolved::new(s, e.planes));
        Self {
            loads: loads.map(Resolved::coupled),
            shear: loads.map(|r| r.shear),
            pore: loads.map(|r| r.pressure),
            offset: loads.iter().map(|r| r.offset).sum(),
        }
    }
    fn total(&self) -> f64 {
        self.loads.iter().sum()
    }
    fn pressure(&self) -> f64 {
        self.pore.iter().sum()
    }
}

/// Remove constants (including mean atmospheric pressure and orography)
/// before forming products or comparing signs. Step zero is the actual date.
fn centered(mut x: [Sample; STEPS]) -> [Sample; STEPS] {
    let loads: [f64; 4] = std::array::from_fn(|i| mean(&x.map(|s| s.loads[i])));
    let shear: [f64; 4] = std::array::from_fn(|i| mean(&x.map(|s| s.shear[i])));
    let pore: [f64; 4] = std::array::from_fn(|i| mean(&x.map(|s| s.pore[i])));
    let offset = mean(&x.map(|s| s.offset));
    for s in &mut x {
        for i in 0..4 {
            s.loads[i] -= loads[i];
            s.shear[i] -= shear[i];
            s.pore[i] -= pore[i];
        }
        s.offset -= offset;
    }
    x
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Centered product with both main effects removed over the candidate
/// times. A constant or collinear main effect supplies no extra direction.
fn interaction(fast: [f64; STEPS], slow: [f64; STEPS]) -> [f64; STEPS] {
    let mut product = std::array::from_fn(|i| fast[i] * slow[i]);
    let m = mean(&product);
    for x in &mut product {
        *x -= m;
    }
    let remove = |a: &mut [f64], b: &[f64]| {
        let ss = dot(b, b);
        if ss > 1e-18 {
            let slope = dot(a, b) / ss;
            for (x, y) in a.iter_mut().zip(b) {
                *x -= slope * y;
            }
        }
    };
    let mut second = slow;
    remove(&mut second, &fast);
    remove(&mut product, &fast);
    remove(&mut product, &second);
    product
}

#[derive(Default)]
struct Timing {
    total: Comparison,
    product: Comparison,
    ocean: Comparison,
}

impl Timing {
    fn record(&mut self, year: i64, x: &[Sample; STEPS]) {
        self.total.add(year, &x.map(|s| s.total()));
        self.ocean.add(year, &x.map(|s| s.loads[1]));
        let fast = x.map(|s| s.loads[0] + s.loads[1]);
        let slow = x.map(|s| s.loads[2] + s.loads[3]);
        self.product.add(year, &interaction(fast, slow));
    }
    fn report(&self) -> Value {
        json!({"combined":self.total.summary("kPa"),
            "tides_times_air_and_rock":self.product.summary("kPa²"),
            "descriptive_kpa":{"combined":self.total.influence(), "ocean":self.ocean.influence()}})
    }
}

#[derive(Default)]
struct Details {
    timing: Timing,
    checks: BTreeMap<String, Comparison>,
    cross: [[f64; 4]; 4],
    terms: [[f64; 3]; 4],
    reversals: usize,
    ocean_reversals: usize,
    n: usize,
}

impl Details {
    fn record(&mut self, year: i64, x: &[Sample; STEPS]) {
        self.timing.record(year, x);
        let mut add =
            |name: String, v: [f64; STEPS]| self.checks.entry(name).or_default().add(year, &v);
        for (i, key) in NAMES.iter().enumerate() {
            add(key.to_string(), x.map(|s| s.loads[i]));
            add(format!("without_{key}"), x.map(|s| s.total() - s.loads[i]));
            let shear = x[0].shear[i];
            let fluid = FRICTION * x[0].pore[i];
            self.terms[i][0] += shear;
            self.terms[i][1] += x[0].loads[i] - shear - fluid;
            self.terms[i][2] += fluid;
        }
        add("pressure".into(), x.map(|s| s.pressure()));
        add(
            "drained".into(),
            x.map(|s| s.total() - FRICTION * s.pressure()),
        );
        add(
            "B_one".into(),
            x.map(|s| s.total() + FRICTION * (1. / B - 1.) * s.pressure()),
        );
        add(
            "drained_air_and_rock".into(),
            x.map(|s| s.total() - FRICTION * (s.pore[2] + s.pore[3])),
        );
        add("shallow_plane".into(), x.map(|s| s.total() + s.offset));
        add("steep_plane".into(), x.map(|s| s.total() - s.offset));
        for s in x {
            self.n += 1;
            self.reversals += usize::from(s.total() * (s.total() - FRICTION * s.pressure()) < 0.);
            self.ocean_reversals += usize::from(s.total() * (s.total() - s.loads[1]) < 0.);
            for (i, &a) in s.loads.iter().enumerate() {
                for (j, &b) in s.loads.iter().enumerate() {
                    self.cross[i][j] += a * b;
                }
            }
        }
    }

    fn report(&self) -> Value {
        let mut checks = json!({});
        for (name, c) in &self.checks {
            checks[name] = c.summary("kPa");
        }
        let mut pairs = json!({});
        let mut terms = json!({});
        let mut independent = 0.;
        for (i, key) in NAMES.iter().enumerate() {
            let [shear, normal, fluid] = self.terms[i].map(|x| x / (self.n / STEPS) as f64);
            terms[*key] = json!({"shear":shear,"friction_times_normal":normal,"friction_times_pressure":fluid});
            independent += self.cross[i][i];
            for (j, k) in NAMES.iter().enumerate().skip(i + 1) {
                pairs[format!("{key}_{k}")] = json!(2. * self.cross[i][j] / self.n as f64);
            }
        }
        json!({"timing":self.timing.report(),"diagnostics":checks,
            "mean_terms_kpa":terms,
            "variance_without_cross_terms_kpa2":independent/self.n as f64,
            "pair_variance_kpa2":pairs,
            "fraction_reversed_by_ocean":self.ocean_reversals as f64/self.n as f64,
            "fraction_reversed_by_pore_response":self.reversals as f64/self.n as f64})
    }
}

/// Relative mode amplitudes have no kPa calibration. Test a load-dependent
/// phase preference instead. Project z * load off z over all phase rotations,
/// giving a weighted centering of load with weights |z|².
#[derive(Default)]
struct Modulation(Vec<(i64, [C; 2], f64)>);

impl Modulation {
    fn record(&mut self, e: &Event, sources: &[ringing::Source], load: f64) {
        if let Some((group, z)) = ringing::field(e, sources) {
            self.0.push((group, z, load));
        }
    }
    fn mode(&self, index: usize) -> Value {
        let (mut w, mut wx) = (0., 0.);
        let mut moments = BTreeMap::<i64, [f64; 5]>::new();
        for (group, z, x) in &self.0 {
            let v = z[index].norm_sqr();
            w += v;
            wx += v * x;
            let r = z[index].re;
            let block = moments.entry(*group).or_default();
            for (sum, value) in block.iter_mut().zip([1., v, v * x, r, r * x]) {
                *sum += value;
            }
        }
        if w == 0. {
            return json!({"events":self.0.len()});
        }
        let mut c = Comparison::default();
        for (g, z, x) in &self.0 {
            let amplitude = z[index] * (x - wx / w);
            let rotations: [f64; 24] =
                std::array::from_fn(|i| (amplitude * C::from_polar(1., TAU * i as f64 / 24.)).re);
            c.add(*g, &rotations);
        }
        c.summary_with("relative × kPa", |groups, _| {
            // The load center depends on the sampled sources. Refit it
            // in each draw. Phase rotations preserve the original weights.
            let mut totals = [0.; 5];
            for g in groups {
                for (sum, value) in totals.iter_mut().zip(moments[g]) {
                    *sum += value;
                }
            }
            let [n, w, wx, r, rx] = totals;
            if w > 0. {
                (rx - wx / w * r) / n
            } else {
                0.
            }
        })
    }
    fn report(&self) -> Value {
        json!({"0S0":self.mode(0),"0S2":self.mode(1)})
    }
}

pub fn shift(t: f64, year: i64, i: usize) -> f64 {
    let first = dates::civil(year, 1, 1) as f64;
    let span = dates::civil(year + 1, 1, 1) as f64 - first;
    first + (t - first + span * i as f64 / STEPS as f64).rem_euclid(span)
}

fn samples(
    e: &Event,
    year: i64,
    weather: &Weather,
    surface: &Surface,
    rock: crate::elastic::Wave,
) -> [Sample; STEPS] {
    centered(std::array::from_fn(|i| {
        let t = shift(e.time, year, i);
        let mut body = [0.; 6];
        for part in gravity::gravity(&e.site, t) {
            body[1] += part.ss;
            body[2] += part.ee;
            body[5] += part.se;
        }
        let [ocean, air] = surface.at(t, weather);
        Sample::new(e, [body, ocean, air, thermal::evaluate(rock, t)])
    }))
}

pub fn study(root: &Path, events: &[Event], weather: &Weather) -> Result<Value, Error> {
    let ocean = Ocean::read(root)?;
    let ground = Ground::read(root)?;
    let start = dates::civil(2000, 1, 1) as f64;
    let sources = ringing::sources(events, start);
    let smaller = ringing::omit_largest(&sources);
    let [mut main, mut land] = std::array::from_fn(|_| Details::default());
    let [mut all, mut free, mut wider] = std::array::from_fn(|_| Timing::default());
    let [mut modes, mut omitted] = std::array::from_fn(|_| Modulation::default());
    let (mut checked, mut reference, mut refined, mut extended) = (0, 0., 0., 0.);
    for (i, e) in events.iter().enumerate() {
        if e.time < start || e.depth > 40. || e.mw < 5.5 {
            continue;
        }
        let year = dates::date(e.time.floor() as i64).0;
        let surface = Surface::new(e, &ocean, Some(weather), 500., 32, 64);
        let rock = ground.at(e);
        let x = samples(e, year, weather, &surface, rock);
        all.record(year, &x);
        if !quiet(e, &events[..i]) {
            continue;
        }
        // Numerical sensitivity of the centered Coulomb stress. Use a
        // fixed systematic sample independent of the calculated stresses.
        if (main.n / STEPS).is_multiple_of(20) {
            checked += 1;
            reference += x.iter().map(|s| s.total().powi(2)).sum::<f64>();
            for (radius, error) in [(500., &mut refined), (1000., &mut extended)] {
                let surface = Surface::new(e, &ocean, Some(weather), radius, 64, 128);
                let y = samples(e, year, weather, &surface, rock);
                *error += x
                    .iter()
                    .zip(y)
                    .map(|(a, b)| (a.total() - b.total()).powi(2))
                    .sum::<f64>();
            }
        }
        main.record(year, &x);
        let wide = Surface::new(e, &ocean, Some(weather), 1000., 32, 64);
        wider.record(year, &samples(e, year, weather, &wide, rock));
        if e.free_depth {
            free.record(year, &x);
        }
        if weather.fraction(e.lat, e.lon) >= 0.75 {
            land.record(year, &x);
        }
        modes.record(e, &sources, x[0].total());
        omitted.record(e, &smaller, x[0].total());
    }
    Ok(
        json!({"years":[2000,2013],"steps":STEPS,"draws":crate::stats::DRAWS,
        "design":"Retrospective matched-year stress contrasts, see docs/coupled.md",
        "surface_check":{"events":checked, "baseline_rms_kpa":(reference/(checked*STEPS) as f64).sqrt(),
        "refined_relative_rms_difference":(refined/reference).sqrt(),
        "extended_and_refined_relative_rms_difference":(extended/reference).sqrt()},
        "friction":FRICTION,"skempton":B,"quiet":main.report(),"land":land.report(),
        "all":all.report(),"quiet_free_depth":free.report(),"quiet_1000_km":wider.report(),
        "ringing_by_load":modes.report(),
        "ringing_by_load_without_largest":omitted.report()}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    const PLANES: [V3; 2] = [[1., 0., 0.], [0., 1., 0.]];
    #[test]
    fn hydrostatic_pressure_and_plane_ambiguity() {
        let r = Resolved::new([-3., -3., -3., 0., 0., 0.], PLANES);
        assert_eq!(r.pressure, 1.5);
        assert!((r.coupled() + 0.9).abs() < 1e-12);
        let s = [-2., 0., 0., 1., 0., 0.];
        let a = Resolved::new(s, PLANES);
        let b = Resolved::new(s, [PLANES[1], PLANES[0]]);
        assert_eq!(a.coupled(), b.coupled());
        assert_eq!(a.offset, -b.offset);
        assert!((a.dry - a.offset - 1.).abs() < 1e-12);
    }
    #[test]
    fn pressure_on_the_sum_is_counted_once() {
        let e = crate::tests::example(1., 0.);
        let a = [1., 2., -3., 1., -4., 5.];
        let b = [-3., -1., 0., 1., 1., 1.];
        let x = Sample::new(&e, [a, b, [0.; 6], [0.; 6]]);
        let sum = Resolved::new(std::array::from_fn(|i| a[i] + b[i]), e.planes);
        assert!((x.total() - sum.coupled()).abs() < 1e-12);
        assert_eq!(x.pressure(), sum.pressure);
    }
    #[test]
    fn product_is_orthogonal_to_main_effects() {
        let fast = std::array::from_fn(|i| (i as f64 * TAU / STEPS as f64).cos());
        let slow =
            std::array::from_fn(|i| 0.4 * fast[i] + (2. * i as f64 * TAU / STEPS as f64).cos());
        let v = interaction(fast, slow);
        assert!(dot(&v, &fast).abs() + dot(&v, &slow).abs() + mean(&v).abs() < 1e-10);
        assert!(dot(&v, &v) > 0.1);
        assert_eq!(interaction(fast, [0.; STEPS]), [0.; STEPS]);
    }
    #[test]
    fn mode_bootstrap_refits_the_load_center() {
        let v = [C::from(1.), C::from(0.)];
        let m = Modulation(vec![(0, v, -1.), (1, v.map(|z| -z), 1.)]);
        let row = m.mode(0);
        assert_eq!(row["mean_excess"], -1.);
        // Resampling either group twice leaves no load contrast.
        assert_eq!(row["block_95"], json!([-1., 0.]));
        assert_eq!(m.mode(1), json!({"events":2}));
    }
    #[test]
    fn shifts_stay_in_the_same_year_and_identity_is_exact() {
        for year in [2000, 2001] {
            let t = dates::civil(year, 12, 31) as f64 + 0.92;
            assert_eq!(shift(t, year, 0), t);
            for i in 1..STEPS {
                assert_eq!(dates::date(shift(t, year, i).floor() as i64).0, year);
            }
        }
    }
}
