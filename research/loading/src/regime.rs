//! Local regime proxy from the preceding ten complete calendar years.
//! P/B/T describe seismic deformation. Their stack provides an indirect
//! estimate of stress orientation and carries no absolute magnitude.
use crate::background::{
    mechanism, year, Estimate, MIN_COHERENCE, MIN_EVENTS, MIN_YEARS, RADIUS_KM,
};
use crate::{dates, elastic::Tensor, tide, Event};
use curved_patches::{dot, linalg::eigen, sub};

const WINDOW: usize = 10;

#[derive(Clone, Copy, Debug)]
pub struct Regime {
    /// 0 extensional, 1 strike-slip, 2 compressional, 3 mixed.
    pub class: usize,
    pub estimate: Estimate,
    /// Vertical component in the tension-positive convention. Positive
    /// for a vertical T axis (horizontal compression), negative for P.
    pub vertical: f64,
    /// Cosine with the target double couple. Only this diagnostic uses
    /// the target's mechanism. It has no influence on regime selection.
    pub alignment: f64,
    /// RMS distance of annual means from their unnormalized grand mean.
    /// This can reflect sampling or a changing mix of active faults.
    pub variability: f64,
}

fn product(a: Tensor, b: Tensor) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + 2. * (a[3] * b[3] + a[4] * b[4] + a[5] * b[5])
}

fn band(z: f64) -> Option<usize> {
    (z > 0. && z <= 150.).then(|| [40., 70.].partition_point(|&limit| z > limit))
}

fn classify([u, s, e, us, ue, se]: Tensor) -> usize {
    // Jacobi eigensolver returns unit axes as rows, largest value first.
    let ([t, b, p], axes) = eigen([[u, us, ue], [us, s, se], [ue, se, e]]);
    if t <= p {
        return 3;
    }
    // At most one axis can plunge 50° or more. Reject it if its direction
    // is poorly determined. The other two axes may coincide in eigenvalue.
    let gap = 0.1 * (t - p);
    let steep = 50_f64.to_radians().sin();
    match axes.iter().position(|axis| axis[0].abs() >= steep) {
        Some(2) if b - p >= gap => 0,
        Some(1) if (t - b).min(b - p) >= gap => 1,
        Some(0) if t - b >= gap => 2,
        _ => 3,
    }
}

/// The history must be sorted by UTC centroid time. Trim it to
/// [Jan 1 of y−10, Jan 1 of y) even when given a longer slice.
pub fn at(e: &Event, past: &[Event]) -> Option<Regime> {
    let depth = band(e.depth)?;
    let y = year(e);
    let first_year = y - WINDOW as i64;
    let start = dates::civil(first_year, 1, 1) as f64;
    let end = dates::civil(y, 1, 1) as f64;
    let first = past.partition_point(|s| s.time < start);
    let last = past.partition_point(|s| s.time < end);
    let angle = RADIUS_KM * 1_000. / tide::RADIUS;
    let chord_squared = (2. * (angle / 2.).sin()).powi(2);
    let mut annual = [(0usize, [0.; 6]); WINDOW];
    let mut events = 0;
    for source in &past[first..last] {
        if source.mw < 5.5 || band(source.depth) != Some(depth) {
            continue;
        }
        let delta = sub(source.site.up, e.site.up);
        if dot(delta, delta) > chord_squared {
            continue;
        }
        let (n, sum) = &mut annual[(year(source) - first_year) as usize];
        *n += 1;
        events += 1;
        for (v, x) in sum.iter_mut().zip(mechanism(source, e.site)) {
            *v += x;
        }
    }
    let years = annual.iter().filter(|(n, _)| *n > 0).count();
    if years < MIN_YEARS || events < MIN_EVENTS {
        return None;
    }
    // Preserve cancellation within each year. A burst contributes at
    // most one year's weight, regardless of the events' scalar moments.
    let mut stack = [0.; 6];
    for (n, mean) in &mut annual {
        if *n > 0 {
            for (v, x) in stack.iter_mut().zip(mean) {
                *x /= *n as f64;
                *v += *x / years as f64;
            }
        }
    }
    let coherence = product(stack, stack).sqrt();
    if coherence < MIN_COHERENCE {
        return None;
    }
    let mut squared = 0.;
    for (n, mean) in annual {
        if n > 0 {
            let d = std::array::from_fn(|i| mean[i] - stack[i]);
            squared += product(d, d);
        }
    }
    let tensor = stack.map(|v| v / coherence);
    Some(Regime {
        class: classify(tensor),
        estimate: Estimate {
            tensor,
            events,
            years,
            coherence: coherence.min(1.),
        },
        vertical: tensor[0],
        alignment: product(tensor, mechanism(e, e.site)).clamp(-1., 1.),
        variability: (squared / years as f64).sqrt(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::example;
    use std::f64::consts::FRAC_1_SQRT_2;

    fn event(y: i64) -> Event {
        let c = FRAC_1_SQRT_2;
        Event {
            planes: [[c, c, 0.], [c, -c, 0.]],
            ..example(dates::civil(y, 1, 1) as f64, 179.9)
        }
    }

    fn opposite(mut e: Event) -> Event {
        e.planes[0] = e.planes[0].map(|v| -v);
        e
    }

    #[test]
    fn complete_years_only_across_dateline_and_target_independent_regime() {
        let mut rows: Vec<_> = (1999..=2012).map(event).collect();
        for s in &mut rows {
            s.lon = -179.9;
            s.site = tide::Site::new(0., s.lon);
        }
        rows[11].time = event(2011).time - 0.01;
        let a = at(&event(2011), &rows).unwrap();
        assert_eq!((a.estimate.years, a.estimate.events), (10, 10));
        assert_eq!(a.class, 2);
        assert!((a.vertical - FRAC_1_SQRT_2).abs() < 1e-12);
        assert!((a.alignment - 1.).abs() + a.variability < 1e-12);
        let b = at(
            &Event {
                time: event(2012).time - 0.01,
                ..opposite(event(2011))
            },
            &rows,
        )
        .unwrap();
        assert_eq!(a.estimate.tensor, b.estimate.tensor);
        assert_eq!(a.class, b.class);
        assert!((b.alignment + 1.).abs() < 1e-12);
    }

    #[test]
    fn supported_years_have_equal_weight_and_conflicts_reduce_coherence() {
        let mut rows = vec![opposite(event(2001)); 100];
        rows.extend((2002..2005).map(event));
        assert!(at(&event(2011), &rows).is_none());
        rows.push(event(2005));
        let r = at(&event(2011), &rows).unwrap();
        assert!((r.estimate.coherence - 0.6).abs() < 1e-12);
        assert!((r.variability - 0.8).abs() < 1e-12);
        rows.extend((2006..2009).map(|y| opposite(event(y))));
        assert!(at(&event(2011), &rows).is_none());
    }

    #[test]
    fn support_respects_depth_distance_and_magnitude() {
        let mut rows: Vec<_> = (2001..2009).map(event).collect();
        let target = Event {
            depth: 40.,
            ..event(2011)
        };
        assert!(at(&target, &rows).is_some());
        rows[0].depth = 40.01;
        assert!(at(&target, &rows).is_none());
        rows[0] = Event {
            mw: 5.49,
            ..event(2001)
        };
        assert!(at(&target, &rows).is_none());
        rows[0] = example(event(2001).time, -177.);
        assert!(at(&target, &rows).is_none());
        assert_eq!(
            [0., 40., 70., 150., 151.].map(band),
            [None, Some(0), Some(1), Some(2), None]
        );
    }

    #[test]
    fn oblique_axes_and_near_degeneracy() {
        let mut e = event(2001);
        let (s, c) = 0.7_f64.sin_cos();
        for (plunge, class) in [(39_f64, 0), (45., 3), (51., 2)] {
            let (up, h) = plunge.to_radians().sin_cos();
            let t = [up, h * c, h * s];
            let p = [-h, up * c, up * s];
            e.planes =
                [1., -1.].map(|sign| std::array::from_fn(|i| (t[i] + sign * p[i]) * FRAC_1_SQRT_2));
            assert_eq!(classify(mechanism(&e, e.site)), class);
        }
        e.planes = [[0., c, s], [0., -s, c]];
        assert_eq!(classify(mechanism(&e, e.site)), 1);
        assert_eq!(classify([1., 0.9, -1.9, 0., 0., 0.]), 3);
        assert_eq!(classify([-1., -0.9, 1.9, 0., 0., 0.]), 3);
        assert_eq!(classify([2., -1., -1., 0., 0., 0.]), 2);
    }
}
