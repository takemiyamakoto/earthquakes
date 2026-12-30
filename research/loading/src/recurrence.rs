//! Past activity near a receiver, frozen at a supplied cutoff.
//! Similar double couples need not rupture the same fault. Neither this
//! elapsed time nor a short series of intervals measures cycle phase.
use crate::{background::mechanism, dates, elastic::Tensor, tide, Event};
use curved_patches::{dot, sub};

#[derive(Debug, Clone, Copy, Default)]
pub struct History {
    /// Raw count and count after grouping successive family matches.
    pub matches: usize,
    pub episodes: usize,
    /// Days since the last match. None means right-censored at the
    /// history limit, never a known long interval.
    pub age_days: Option<f64>,
    /// Log age in 30-day units with a common ten-year cap.
    pub log_age: Option<f64>,
    /// Age divided by the median episode-end interval, if two or more
    /// complete intervals are observed. Values may exceed one.
    pub elapsed: Option<f64>,
    /// Independent broad-band Mw ≥ 6.5 clock within 100 km, also censored.
    pub large_age_days: Option<f64>,
}

fn band(z: f64) -> Option<usize> {
    (z > 0. && z <= 150.).then(|| [40., 70.].partition_point(|&edge| z > edge))
}

/// Signed Frobenius cosine, including both entries of each shear pair.
pub(crate) fn similarity(a: Tensor, b: Tensor) -> f64 {
    let inner = |x: Tensor, y: Tensor| {
        x[0] * y[0] + x[1] * y[1] + x[2] * y[2] + 2. * (x[3] * y[3] + x[4] * y[4] + x[5] * y[5])
    };
    inner(a, b) / (inner(a, a) * inner(b, b)).sqrt()
}

/// Use ten full calendar years for Jan 1 00:00 UTC cutoffs, and a
/// rolling ten Julian years for other cutoffs. All times are UTC days.
pub fn start(cutoff: f64) -> f64 {
    let year = dates::date(cutoff.floor() as i64).0;
    if cutoff == dates::civil(year, 1, 1) as f64 {
        dates::civil(year - 10, 1, 1) as f64
    } else {
        cutoff - 3652.5
    }
}

/// `past` must be sorted by centroid time and cover [start(cutoff), cutoff).
/// The elapsed numerator uses the supplied cutoff, never the target time.
pub fn at(e: &Event, past: &[Event], cutoff: f64) -> History {
    let mut h = History::default();
    let Some(group) = band(e.depth) else {
        return h;
    };
    let first = start(cutoff);
    let lo = past.partition_point(|p| p.time < first);
    let hi = past.partition_point(|p| p.time < cutoff);
    let target = mechanism(e, e.site);
    // Exact spherical arc thresholds expressed as squared unit chords.
    let limit = |km: f64| (2. * (km * 500. / tide::RADIUS).sin()).powi(2);
    let near = limit(50.);
    let wide = limit(100.);
    let mut ends: Vec<f64> = Vec::new();
    for p in &past[lo..hi] {
        if p.mw < 5.5 || band(p.depth) != Some(group) {
            continue;
        }
        let delta = sub(p.site.up, e.site.up);
        let r2 = dot(delta, delta);
        if p.mw >= 6.5 && r2 <= wide {
            h.large_age_days = Some(cutoff - p.time);
        }
        if r2 <= near
            && (e.depth - p.depth).abs() <= 25.
            && similarity(target, mechanism(p, e.site)) >= 0.7
        {
            h.matches += 1;
            // Chain consecutive matches up to 30 days apart. A chain can
            // exceed 30 days in total. Only its last observed time counts.
            match ends.last_mut() {
                Some(last) if p.time - *last <= 30. => *last = p.time,
                _ => ends.push(p.time),
            }
        }
    }
    h.episodes = ends.len();
    if let Some(&last) = ends.last() {
        let age = cutoff - last;
        h.age_days = Some(age);
        h.log_age = Some((age.min(3652.5) / 30.).ln_1p());
        if ends.len() >= 3 {
            let mut gaps: Vec<_> = ends.windows(2).map(|t| t[1] - t[0]).collect();
            gaps.sort_unstable_by(f64::total_cmp);
            let median = (gaps[(gaps.len() - 1) / 2] + gaps[gaps.len() / 2]) / 2.;
            h.elapsed = Some(age / median);
        }
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::example;

    #[test]
    fn ten_calendar_years_censored_or_frozen_at_jan_1() {
        let start = dates::civil(2000, 1, 1) as f64;
        let cutoff = dates::civil(2010, 1, 1) as f64;
        let rows = [start - 0.01, start, cutoff, cutoff + 0.01].map(|time| Event {
            mw: 6.5,
            ..example(time, 0.)
        });
        for t in [cutoff, cutoff + 364.9] {
            let e = example(t, 0.);
            let h = at(&e, &rows, cutoff);
            assert_eq!((h.matches, h.episodes), (1, 1));
            assert_eq!(h.age_days, Some(3653.));
            assert_eq!(h.large_age_days, h.age_days);
            assert_eq!(h.log_age, Some((3652.5_f64 / 30.).ln_1p()));
            assert_eq!(h.elapsed, None);
            let unknown = at(&e, &[rows[0], rows[2]], cutoff);
            assert_eq!((unknown.matches, unknown.episodes), (0, 0));
            assert!(unknown.age_days.is_none() && unknown.log_age.is_none());
            assert!(unknown.elapsed.is_none() && unknown.large_age_days.is_none());
        }
    }

    #[test]
    fn rolling_history_is_half_open_and_preserves_fractional_days() {
        let jan = dates::civil(2010, 1, 1) as f64;
        assert_eq!(start(jan), jan - 3653.);
        let cutoff = jan + 0.25;
        assert_eq!(start(cutoff), cutoff - 3652.5);
        let target = example(cutoff + 7., 0.);
        let rows = [3652.51, 3652.5, 0.125, 0., -1.].map(|age| example(cutoff - age, 0.));
        let h = at(&target, &rows, cutoff);
        assert_eq!((h.matches, h.episodes), (2, 2));
        assert_eq!(h.age_days, Some(0.125));
    }

    #[test]
    fn episodes_use_successive_gaps_and_the_last_time_in_each_chain() {
        let cutoff = dates::civil(2012, 1, 1) as f64;
        let target = example(cutoff + 100., 179.9);
        let rows =
            [600., 570., 540., 240., 210., 120., 29.].map(|age| example(cutoff - age, -179.9));
        let short = at(&target, &rows[..5], cutoff);
        assert_eq!((short.matches, short.episodes), (5, 2));
        assert_eq!(short.age_days, Some(210.));
        assert_eq!(short.elapsed, None);
        let h = at(&target, &rows[..6], cutoff);
        assert_eq!((h.matches, h.episodes), (6, 3));
        assert_eq!(h.elapsed, Some(120. / 210.)); // median of 330 and 90
        assert_eq!(at(&target, &rows, cutoff).elapsed, Some(29. / 91.));
    }

    #[test]
    fn transport_across_pole_preserves_sign_and_plane_swap() {
        let cutoff = dates::civil(2012, 1, 1) as f64;
        let polar = |time, lon| Event {
            lat: 89.9,
            site: tide::Site::new(89.9, lon),
            ..example(time, lon)
        };
        let target = polar(cutoff, 0.);
        // Local south reverses across the pole. An identical array at
        // the other longitude therefore represents opposite slip.
        let mut same = polar(cutoff - 40., 180.);
        same.planes = [[1., 0., 0.], [0., -1., 0.]];
        let opposite = Event {
            mw: 6.5,
            ..polar(cutoff - 2., 180.)
        };
        let h = at(&target, &[same, opposite], cutoff);
        assert_eq!(h.matches, 1);
        assert_eq!(h.age_days, Some(40.));
        assert_eq!(h.large_age_days, Some(2.));
    }

    #[test]
    fn family_and_large_event_windows_are_distinct() {
        let cutoff = dates::civil(2012, 1, 1) as f64;
        let target = Event {
            depth: 40.,
            ..example(cutoff, 0.)
        };
        let event = |age, km: f64, depth, mw| Event {
            depth,
            mw,
            ..example(cutoff - age, (km * 1000. / tide::RADIUS).to_degrees())
        };
        let rows = [
            event(70., 49.99, 15., 5.5),
            event(60., 50.01, 15., 5.5),
            event(50., 99.99, 14., 6.5),
            event(40., 100.01, 15., 6.5),
            event(30., 1., 40.01, 6.5),
            event(20., 1., 14.99, 6.49),
            event(10., 1., 15., 5.49),
        ];
        let h = at(&target, &rows, cutoff);
        assert_eq!(h.matches, 1);
        assert_eq!(h.age_days, Some(70.));
        assert_eq!(h.large_age_days, Some(50.));
    }

    #[test]
    fn signed_similarity_and_deep_band_cut() {
        let cutoff = dates::civil(2012, 1, 1) as f64;
        let target = Event {
            depth: 95.,
            ..example(cutoff, 0.)
        };
        let rotate = |age, depth, c: f64| Event {
            time: cutoff - age,
            depth,
            planes: [[0., c, (1. - c * c).sqrt()], [1., 0., 0.]],
            ..target
        };
        let rows = [
            rotate(60., 70.01, 0.701),
            rotate(50., 70., 1.),
            rotate(40., 95., 0.699),
            rotate(30., 95., -1.),
        ];
        let h = at(&target, &rows, cutoff);
        assert_eq!(h.matches, 1);
        assert_eq!(h.age_days, Some(60.));
    }
}
