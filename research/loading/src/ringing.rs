//! Relative phase templates, not seismograms. See docs/loading.md for the
//! surface eigenfunctions, phase convention and approximations.
use crate::{distance, stats::Comparison, Event};
use curved_patches::V3;
use num_complex::Complex64 as C;
use serde_json::{json, Value};
use std::f64::consts::TAU;

const MIN_DAYS: f64 = 2. / 24.;
const MAX_DAYS: f64 = 7.;
// Frequencies in microhertz. Rosat et al. (2007), Deuss et al. (2011).
const BREATHING: f64 = 814.6566;
const SPLIT: [f64; 5] = [299.93, 304.63, 309.28, 313.86, 318.40];

/// Solid harmonics of degree two for m = 0, 1, 2. The real and imaginary
/// parts form five real harmonics normalized to sum of squares 1 on a sphere.
fn harmonics([x, y, z]: V3) -> [C; 3] {
    let xy = C::new(x, y);
    let k = 3_f64.sqrt();
    [
        C::from(z * z - (x * x + y * y) / 2.),
        k * z * xy,
        k * xy * xy / 2.,
    ]
}

/// Project the surface strain of u = Y up + b grad(Y) onto the mechanism.
/// For any tangent unit vector v, Hess(Y)[v,v] = 2(Y(v) - Y(up)).
/// The radial strain follows from zero normal stress at Poisson ratio 1/4.
fn quadrupole(e: &Event) -> [C; 3] {
    let b = 0.030 / (1.329 * 6_f64.sqrt());
    let site = e.site;
    let up = harmonics(site.up);
    let s = harmonics(site.south);
    let east = harmonics(site.east);
    let diagonal = harmonics(std::array::from_fn(|j| site.south[j] + site.east[j]));
    let d = e.shear;
    std::array::from_fn(|j| {
        let ss = up[j] + 2. * b * (s[j] - up[j]);
        let ee = up[j] + 2. * b * (east[j] - up[j]);
        let se = b * (diagonal[j] - s[j] - east[j]);
        let rr = -(ss + ee) / 3.;
        d.rr * rr + d.ss * ss + d.ee * ee + 2. * d.se * se
    })
}

fn breathing(e: &Event) -> f64 {
    e.shear.ss + e.shear.ee - (2. / 3.) * e.shear.rr
}

fn oscillation(days: f64, microhz: f64, q: f64) -> C {
    let angle = TAU * days * 86400. * microhz * 1e-6;
    C::from_polar((-angle / (2. * q)).exp(), angle)
}

/// Ringing part of a step in moment. Negative cosine relative to the static
/// offset, amplitude proportional to moment. Separate scales for each mode.
fn response(source: &Event, receiver: &Event) -> [C; 2] {
    let days = receiver.time - source.time;
    let amplitude = -10_f64.powf(1.5 * (source.mw - 8.));
    let radial =
        amplitude * breathing(source) * breathing(receiver) * oscillation(days, BREATHING, 5506.);
    let (a, b) = (quadrupole(source), quadrupole(receiver));
    let mut shape = C::default();
    for (i, f) in SPLIT.into_iter().enumerate() {
        let m = i.abs_diff(2);
        let product = a[m].conj() * b[m];
        let coupling = match i {
            2 => product,
            0 | 1 => product.conj() / 2.,
            _ => product / 2.,
        };
        shape += coupling * (SPLIT[2] / f).powi(2) * oscillation(days, f, 580.);
    }
    [radial, amplitude * shape]
}

#[derive(Clone)]
pub struct Source {
    event: Event,
    group: i64,
}

pub fn sources(events: &[Event], start: f64) -> Vec<Source> {
    let mut previous = f64::NEG_INFINITY;
    let mut group = 0;
    events
        .iter()
        .filter(|e| e.time >= start - MAX_DAYS && e.mw >= 7.5 && e.depth <= 70.)
        .map(|&event| {
            if event.time - previous > MAX_DAYS {
                group += 1;
            }
            previous = event.time;
            Source { event, group }
        })
        .collect()
}

/// Retain the original groups even if deleting one source breaks a chain.
pub fn omit_largest(sources: &[Source]) -> Vec<Source> {
    let mut out = sources.to_vec();
    if let Some((i, _)) = sources
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.event.mw.total_cmp(&b.event.mw))
    {
        out.remove(i);
    }
    out
}

pub fn field(e: &Event, sources: &[Source]) -> Option<(i64, [C; 2])> {
    let mut field = [C::default(); 2];
    let mut group = None;
    for source in sources {
        let s = &source.event;
        if !(MIN_DAYS..=MAX_DAYS).contains(&(e.time - s.time)) || distance(s, e) <= 2000. {
            continue;
        }
        group = Some(source.group);
        let [r, q] = response(s, e);
        field[0] += r;
        field[1] += q;
    }
    group.map(|g| (g, field))
}

#[derive(Default)]
pub struct Modes {
    radial: Comparison,
    shape: Comparison,
}

impl Modes {
    pub fn record(&mut self, e: &Event, sources: &[Source]) {
        if let Some((group, [radial, shape])) = field(e, sources) {
            // Same phase rotation for every member of an overlapping group.
            let phases = |z: C| -> [f64; 24] {
                std::array::from_fn(|i| (z * C::from_polar(1., TAU * i as f64 / 24.)).re)
            };
            self.radial.add(group, &phases(radial));
            self.shape.add(group, &phases(shape));
        }
    }

    pub fn summary(&self) -> Value {
        json!({
            "0S0": self.radial.summary("relative"),
            "0S2": self.shape.summary("relative")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::example;

    #[test]
    fn angular_pattern_matches_legendre_addition_theorem() {
        let a = crate::tide::Site::new(-12., 179.).up;
        for lon in [-179., -90., 0., 120., 179.] {
            let b = crate::tide::Site::new(52., lon).up;
            let p2 = (3. * curved_patches::dot(a, b).powi(2) - 1.) / 2.;
            let x: f64 = harmonics(a)
                .iter()
                .zip(harmonics(b))
                .map(|(u, v)| (u.conj() * v).re)
                .sum();
            assert!((x - p2).abs() < 1e-12);
        }
    }

    #[test]
    fn east_and_west_receivers_distinguish_the_two_split_frequencies() {
        // On the equator m=1 vanishes for this mechanism. At ±45 degrees
        // the m=2 factors are ±i and m=0 cancels in the difference.
        let mut s = example(0., 0.);
        s.mw = 8.;
        let t = 0.25;
        let east = response(&s, &example(t, 45.))[1];
        let west = response(&s, &example(t, -45.))[1];
        let sine = |f: f64| (SPLIT[2] / f).powi(2) * oscillation(t, f, 580.).im;
        let expected = quadrupole(&s)[2].norm_sqr() * (sine(SPLIT[4]) - sine(SPLIT[0]));
        assert!(expected.abs() > 1e-3);
        assert!((east.re - west.re - expected).abs() < 1e-12);
    }

    #[test]
    fn period_damping_moment_sign_and_superposition() {
        let period = 1e6 / (86400. * BREATHING);
        let z = oscillation(period * 0.5, BREATHING, 5506.);
        assert!(z.re < -0.999 && z.im.abs() < 1e-12);
        let decay = 5506. * period / std::f64::consts::PI;
        assert!((oscillation(decay, BREATHING, 5506.).norm() - (-1_f64).exp()).abs() < 1e-12);
        let mut s = example(1., 0.);
        s.mw = 8.;
        let mut e = example(1. + 10. * period, 100.);
        let a = response(&s, &e);
        assert!(a[0].re < 0.);
        s.mw += 2. / 3.;
        e.shear.rr *= -1.;
        e.shear.ss *= -1.;
        let b = response(&s, &e);
        let list = sources(&[s, s], 1.);
        let (_, total) = field(&e, &list).unwrap();
        for i in 0..2 {
            assert!((b[i] + 10. * a[i]).norm() < 1e-12);
            assert!((total[i] - 2. * b[i]).norm() < 1e-12);
        }
    }

    #[test]
    fn only_earlier_distant_sources_in_window_count() {
        let mut s = example(5., 0.);
        s.mw = 7.5;
        let mut other = s;
        other.time += 2.;
        other.mw = 8.5;
        let mut last = s;
        last.time += 12.;
        let list = sources(&[s, other, last], 5.);
        assert_eq!(list[0].group, list[1].group);
        assert_ne!(list[0].group, list[2].group);
        let cut = omit_largest(&list);
        assert_eq!(cut.len(), 2);
        let get = |t, lon| field(&example(t, lon), &cut);
        for t in [4., 5., 5.08, 12.01, 16.] {
            assert!(get(t, 90.).is_none());
        }
        assert!(get(5.09, 15.).is_none());
        assert!(get(5.09, 20.).is_some());
        assert_eq!(get(12., 80.), field(&example(12., 80.), &list[..1]));
        assert_eq!(get(6., 80.), field(&example(6., 80.), &list[..1]));
    }
}
