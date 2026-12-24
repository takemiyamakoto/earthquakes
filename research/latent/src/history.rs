//! The raw past around a cell as one long, sparse vector of counts.
//!
//! Every earthquake of M4.8 and above in the ten years before an issue falls
//! into one bin of distance, age, size and role (background or follower).
//! Nothing at or after the issue is read, and depth is never read, because the
//! live page discards it.
use crate::data::Quake;
use crate::geo::{unit, R};
use crate::reference::MEMORY;
use curved_patches::dot;

/// Upper edges of distance, km. The last bin holds the rest of the Earth.
const FAR: [f64; 9] = [25., 45., 70., 105., 160., 240., 360., 550., 1000.];
/// Upper edges of age, days.
const OLD: [f64; 14] = [
    1. / 24.,
    0.2,
    0.5,
    1.,
    2.,
    4.,
    8.,
    16.,
    32.,
    64.,
    128.,
    365.,
    1095.,
    MEMORY,
];
/// Lower edges of size above the smallest. Catalogs round to 0.1.
const LARGE: [f64; 5] = [4.95, 5.45, 5.95, 6.45, 7.15];
const NR: usize = FAR.len() + 1;
const NT: usize = OLD.len();
const NM: usize = LARGE.len() + 1;
/// Bins with role, and without it.
pub const FULL: usize = 2 * PLAIN;
pub const PLAIN: usize = NR * NT * NM;
/// Coordinates that describe a bin.
pub const F: usize = 5;

/// Where a bin lies: log distance, log age, size, whole Earth, role.
/// Each is scaled to about unit size.
pub fn node(bin: usize) -> [f32; F] {
    let (bin, role) = (bin / 2, bin % 2);
    let (r, t, m) = (bin / (NT * NM), bin / NM % NT, bin % NM);
    let whole = r == FAR.len();
    let km = match r {
        0 => 15.,
        r if whole => FAR[r - 1],
        r => (FAR[r - 1] * FAR[r]).sqrt(),
    };
    let days = if t == 0 {
        0.015
    } else {
        (OLD[t - 1] * OLD[t]).sqrt()
    };
    let size = [4.85, 5.2, 5.65, 6.15, 6.75, 7.6][m];
    [
        ((km.ln() - 4.7) / 1.5) as f32,
        (days.ln() / 3.) as f32,
        ((size - 5.5) / 0.8) as f32,
        f32::from(u8::from(whole)),
        role as f32 - 0.5,
    ]
}

/// Counts in the bins that hold anything, for a cell center at an issue.
/// `lone` marks background events.
pub fn past(events: &[Quake], lone: &[bool], [lat, lon]: [f64; 2], issue: f64) -> Vec<(u16, f32)> {
    let p = unit(lat, lon);
    let near = (FAR[FAR.len() - 1] / R).cos();
    let mut bins = vec![0_f32; FULL];
    let first = events.partition_point(|e| e.time < issue - MEMORY);
    let last = events.partition_point(|e| e.time < issue);
    for (e, lone) in events[first..last].iter().zip(&lone[first..last]) {
        let t = OLD.partition_point(|v| *v <= issue - e.time).min(NT - 1);
        let m = LARGE.partition_point(|v| *v <= e.mag);
        let d = dot(p, e.unit);
        let r = if d < near {
            FAR.len()
        } else {
            let km = R * d.min(1.).acos();
            FAR.partition_point(|v| *v <= km).min(FAR.len() - 1)
        };
        bins[2 * ((r * NT + t) * NM + m) + usize::from(!lone)] += 1.;
    }
    bins.iter()
        .enumerate()
        .filter(|b| *b.1 > 0.)
        .map(|(i, n)| (i as u16, *n))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::tests::quake;

    fn at(events: &[Quake], lat: f64, lon: f64, issue: f64) -> Vec<(u16, f32)> {
        past(events, &vec![true; events.len()], [lat, lon], issue)
    }

    #[test]
    fn only_the_past_counts_and_the_dateline_is_no_edge() {
        let e = [
            quake(-3600., 0., 0., 8.),
            quake(99.99, 10., 179.95, 7.2),
            quake(100., 10., 179.95, 5.),
        ];
        // The event at the issue time and the one past its memory add nothing.
        let v = at(&e, 10., -179.95, 100.);
        assert_eq!(v.len(), 1);
        let n = node(v[0].0 as usize);
        // Eleven km away, a quarter hour old, among the largest, not far off.
        assert!(n[0] < -1. && n[1] < -1. && n[2] > 2. && n[3] == 0. && n[4] == -0.5);
        let far = at(&e, -40., 20., 100.);
        assert_eq!(node(far[0].0 as usize)[3], 1.);
        assert_eq!(
            at(&e, 10., 179., 100.5).iter().map(|v| v.1).sum::<f32>(),
            2.
        );
        let follower = past(&e[..2], &[true, false], [10., 180.], 100.);
        assert_eq!(node(follower[0].0 as usize)[4], 0.5);
    }
}
