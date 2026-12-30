//! Local deviatoric orientation proxy from other years' focal mechanisms.
//! The directions of seismic deformation need not be principal stress axes.
//! This retrospective stack has no absolute magnitude or confining pressure.
use crate::{coupled::Resolved, dates, elastic::Tensor, tide, Event};
use curved_patches::{add, dot, scale, sub, V3};
use std::collections::BTreeMap;
use std::f64::consts::FRAC_1_SQRT_2;

pub(crate) const RADIUS_KM: f64 = 200.;
pub(crate) const MIN_EVENTS: usize = 8;
pub(crate) const MIN_YEARS: usize = 5;
pub(crate) const MIN_COHERENCE: f64 = 0.35;

#[derive(Clone, Copy, Debug)]
pub struct Estimate {
    /// Unit Frobenius norm. Positive in tension, [uu, ss, ee, us, ue, se].
    pub tensor: Tensor,
    pub events: usize,
    pub years: usize,
    /// Norm of the annual-mean stack before normalization.
    pub coherence: f64,
}

impl Estimate {
    /// Relative τ + μ σₙ for the two planes in catalog order. Shear is
    /// shared. The difference is due solely to differential unclamping.
    pub fn favorability(&self, e: &Event) -> [f64; 2] {
        let r = Resolved::new(self.tensor, e.planes);
        [r.dry + r.offset, r.dry - r.offset]
    }
}

/// Parallel transport the tangent component along the short great circle.
/// The radial component follows local up. The 200 km cutoff keeps 1+p·q
/// far from zero, even for a path across a pole or the antimeridian.
pub(crate) fn transport([u, s, e]: V3, from: tide::Site, to: tide::Site) -> V3 {
    let v = add(scale(from.south, s), scale(from.east, e));
    let k = dot(v, to.up) / (1. + dot(from.up, to.up));
    let w = sub(v, scale(add(from.up, to.up), k));
    [u, dot(w, to.south), dot(w, to.east)]
}

/// For orthogonal plane normals a,b, T=(a+b)/√2, P=(a−b)/√2 up to
/// sign. (TTᵀ−PPᵀ)/√2 gives a trace-free unit double couple, unchanged
/// if the two planes are interchanged. No moment weighting.
pub(crate) fn mechanism(source: &Event, target: tide::Site) -> Tensor {
    let [a, b] = source.planes.map(|v| transport(v, source.site, target));
    let m = |i: usize, j: usize| (a[i] * b[j] + b[i] * a[j]) * FRAC_1_SQRT_2;
    [m(0, 0), m(1, 1), m(2, 2), m(0, 1), m(0, 2), m(1, 2)]
}

pub(crate) fn year(e: &Event) -> i64 {
    dates::date(e.time.floor() as i64).0
}

/// Separate periods and broad depth groups, including endpoints as in
/// the depth study. The first year of catalog history is excluded.
fn group(e: &Event) -> Option<usize> {
    let y = year(e);
    if !(1977..=2025).contains(&y) || e.depth <= 0. || e.depth > 150. {
        return None;
    }
    let band = [40., 70.].partition_point(|&z| e.depth > z);
    Some(3 * usize::from((2000..=2013).contains(&y)) + band)
}

/// Geographic index by geocentric vertical coordinate. A chord-length
/// window prefilters neighbors without longitude-dependent edge cases.
pub struct Background([Vec<Event>; 6]);

impl Background {
    pub fn new(events: &[Event]) -> Self {
        let mut groups: [Vec<Event>; 6] = Default::default();
        for e in events.iter().filter(|e| e.mw >= 5.5) {
            if let Some(i) = group(e) {
                groups[i].push(*e);
            }
        }
        for sites in &mut groups {
            sites.sort_by(|a, b| a.site.up[2].total_cmp(&b.site.up[2]));
        }
        Self(groups)
    }

    /// Exclude the entire target year and both 30-day buffers. This
    /// estimate stays fixed for all time shifts inside the target year.
    /// None signals insufficient support. Never enlarge the search radius.
    pub fn at(&self, e: &Event) -> Option<Estimate> {
        let sites = &self.0[group(e)?];
        let y = year(e);
        let start = dates::civil(y, 1, 1) as f64 - 30.;
        let end_exclusive = dates::civil(y + 1, 1, 1) as f64 + 30.;
        let held = start..end_exclusive;
        let angle = RADIUS_KM * 1_000. / tide::RADIUS;
        let chord = 2. * (angle / 2.).sin();
        let z = e.site.up[2];
        let first = sites.partition_point(|s| s.site.up[2] < z - chord);
        let end = sites.partition_point(|s| s.site.up[2] <= z + chord);
        let mut annual = BTreeMap::<i64, (usize, Tensor)>::new();
        let mut events = 0;
        for s in &sites[first..end] {
            let delta = sub(s.site.up, e.site.up);
            if held.contains(&s.time) || dot(delta, delta) > chord * chord {
                continue;
            }
            let (n, sum) = annual.entry(year(s)).or_default();
            *n += 1;
            events += 1;
            for (v, x) in sum.iter_mut().zip(mechanism(s, e.site)) {
                *v += x;
            }
        }
        let years = annual.len();
        if events < MIN_EVENTS || years < MIN_YEARS {
            return None;
        }
        // Equal weight per year limits the leverage of a burst. A year
        // containing opposing mechanisms contributes their partial sum.
        let mut stack = [0.; 6];
        for (n, sum) in annual.values() {
            for (v, x) in stack.iter_mut().zip(sum) {
                *v += x / (*n * years) as f64;
            }
        }
        let [u, s, e, us, ue, se] = stack;
        let coherence = (u * u + s * s + e * e + 2. * (us * us + ue * ue + se * se)).sqrt();
        if coherence < MIN_COHERENCE {
            return None;
        }
        Some(Estimate {
            tensor: stack.map(|x| x / coherence),
            events,
            years,
            coherence: coherence.min(1.),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::example;

    fn event(y: i64) -> Event {
        example(dates::civil(y, 6, 1) as f64, 179.9)
    }

    #[test]
    fn excludes_other_period_year_buffers_and_unsuitable_neighbors() {
        let base = event(2018);
        let mut rows: Vec<_> = (1980..1988).map(event).collect();
        let early = dates::civil(2018, 1, 1) as f64;
        let late = dates::civil(2019, 1, 1) as f64;
        rows.extend([
            event(1976),
            event(2003),
            base,
            Event {
                time: early - 29.,
                ..base
            },
            Event {
                time: late + 29.,
                ..base
            },
            Event {
                depth: 40.1,
                ..event(1991)
            },
            Event {
                mw: 5.49,
                ..event(1991)
            },
            example(event(1991).time, -177.),
        ]);
        let bg = Background::new(&rows);
        for time in [early, late - 0.01] {
            let m = bg.at(&Event { time, ..base }).unwrap();
            assert_eq!((m.events, m.years), (8, 8));
            assert!((m.coherence - 1.).abs() < 1e-12);
            assert!((m.tensor[3] - FRAC_1_SQRT_2).abs() < 1e-12);
        }
        assert!(bg.at(&event(2005)).is_none());
        assert!(Background::new(&rows[..7]).at(&base).is_none());
    }

    #[test]
    fn conflicts_cancel_and_a_long_sequence_counts_as_one_year() {
        let opposite = |mut e: Event| {
            e.planes[0] = scale(e.planes[0], -1.);
            e
        };
        let mut rows: Vec<_> = (1980..1984).map(event).collect();
        rows.extend(std::iter::repeat_n(opposite(event(1984)), 100));
        let m = Background::new(&rows).at(&event(2017)).unwrap();
        assert!((m.coherence - 0.6).abs() < 1e-12 && m.tensor[3] > 0.);
        rows.extend((1985..1988).map(|y| opposite(event(y))));
        assert!(Background::new(&rows).at(&event(2017)).is_none());
        assert!(Background::new(&[event(1980); 100])
            .at(&event(2017))
            .is_none());
    }

    #[test]
    fn transport_and_locality_across_pole_and_dateline() {
        let p = tide::Site::new(89.9, 0.);
        let q = tide::Site::new(89.9, 180.);
        let v = transport([0., 1., 0.], p, q);
        assert!((v[1] + 1.).abs() + v[2].abs() < 1e-12);
        let rows: Vec<_> = (1980..1988)
            .map(|y| example(event(y).time, -179.9))
            .collect();
        assert!(Background::new(&rows).at(&event(1999)).is_some());
    }

    #[test]
    fn plane_order_affects_normal_stress_but_preserves_signed_shear() {
        let rows: Vec<_> = (1980..1988).map(event).collect();
        let estimate = Background::new(&rows).at(&event(1990)).unwrap();
        let mut receiver = event(1990);
        let [a, b] = estimate.favorability(&receiver);
        assert!((a - FRAC_1_SQRT_2).abs() + (a - b).abs() < 1e-12);
        let x = FRAC_1_SQRT_2;
        receiver.planes = [[x, x, 0.], [x, -x, 0.]];
        let [a, b] = estimate.favorability(&receiver);
        assert!(a > 0. && b < 0. && (a + b).abs() < 1e-12);
        receiver.planes.swap(0, 1);
        assert_eq!(estimate.favorability(&receiver), [b, a]);
    }
}
