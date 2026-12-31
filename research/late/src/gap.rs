//! What the record misses.
//!
//! Small earthquakes go unrecorded for minutes to days after a large one. An
//! earthquake of magnitude m that strikes s days after one of magnitude M
//! nearby is recorded with chance Phi((m - mu) / width), where
//!
//!   mu = size M - a - b log10(s)
//!
//! is the magnitude seen half the time, and the largest mu over earlier
//! earthquakes counts. With sizes that thin out as exp(-thin (m - floor)),
//! the share of earthquakes at or above the floor that is recorded is
//!
//!   Phi(-d) + exp(-thin (mu - floor) + z^2 / 2) Phi(d - z),
//!   d = (mu - floor) / width,  z = thin width.
//!
//! The constants maximize the likelihood of the magnitudes, not the times or
//! places, of earthquakes of M4.5+ that struck within 20 days and two rupture
//! lengths of one of M6+.
use crate::data::Quake;
use crate::engine::left;
use crate::geo::arc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Law {
    size: f64,
    a: f64,
    b: f64,
    width: f64,
    thin: f64,
    /// Magnitude seen half the time when nothing hides it.
    usual: f64,
}
/// From 23,458 earthquakes of 1992-2011. It looks past the start of the scored
/// windows before 2012.
pub const WHOLE: Law = Law {
    size: 0.7,
    a: 2.22,
    b: 1.06,
    width: 0.36,
    thin: 2.46,
    usual: 4.35,
};
/// From 6,096 earthquakes of 1992-1999, before every scored window.
pub const EARLY: Law = Law {
    size: 0.5,
    a: 1.05,
    b: 1.19,
    width: 0.35,
    thin: 2.2,
    usual: 4.15,
};
/// Smallest earthquake that hides others for long enough to matter.
pub const LOUD: f64 = 6.;
/// Longest time in days that a gap is followed.
pub const LONGEST: f64 = 20.;

/// Standard normal distribution function, to about 1e-7.
fn normal(z: f64) -> f64 {
    let x = z.abs() / std::f64::consts::SQRT_2;
    let t = 1. / (1. + 0.5 * x);
    let terms = [
        -1.265_512_23,
        1.000_023_68,
        0.374_091_96,
        0.096_784_18,
        -0.186_288_06,
        0.278_868_07,
        -1.135_203_98,
        1.488_515_87,
        -0.822_152_23,
        0.170_872_77,
    ];
    let sum = terms.iter().rev().fold(0., |s, c| s * t + c);
    let tail = 0.5 * t * (sum - x * x).exp();
    if z > 0. {
        1. - tail
    } else {
        tail
    }
}

impl Law {
    /// Share of the earthquakes at or above `floor` that is recorded.
    fn share(&self, floor: f64, mu: f64) -> f64 {
        let (d, z) = ((mu - floor) / self.width, self.thin * self.width);
        if d < -6. {
            return 1.;
        }
        normal(-d) + (-self.thin * (mu - floor) + 0.5 * z * z).exp() * normal(d - z)
    }
    /// Magnitude seen half the time, `s` days after an earthquake of magnitude m.
    fn blind(&self, m: f64, s: f64) -> f64 {
        self.size * m - self.a - self.b * s.max(1e-5).log10()
    }
    /// Days until an earthquake no longer hides those at or above the floor.
    fn lasts(&self, m: f64, floor: f64) -> f64 {
        10_f64
            .powf((self.size * m - self.a - floor + 2.5 * self.width) / self.b)
            .min(LONGEST)
    }
}
fn zone(m: f64) -> f64 {
    30. + 2. * 10_f64.powf(0.5 * m - 1.8)
}

/// The large earthquakes of a catalog, in time order.
pub struct Loud {
    events: Vec<Quake>,
    /// When each was listed. One that is not listed yet hides nothing that anyone
    /// could know of.
    told: Vec<f64>,
    pub floor: f64,
    law: Law,
}
/// Large earthquakes that still hide others: time and magnitude.
pub type Hiding = Vec<(f64, f64)>;

impl Loud {
    pub fn new(events: &[Quake], told: &[f64], floor: f64, law: Law) -> Self {
        let some = events.iter().zip(told).filter(|v| v.0.mag >= LOUD);
        let (events, told) = some.map(|(e, t)| (e.clone(), t)).unzip();
        Self {
            events,
            told,
            floor,
            law,
        }
    }
    /// The same earthquakes, hiding others from a higher floor up.
    pub fn above(&self, floor: f64) -> Self {
        Self {
            events: self.events.clone(),
            told: self.told.clone(),
            floor: floor.max(self.floor),
            law: self.law,
        }
    }
    /// What hides small earthquakes at a place at a time, from earlier large
    /// ones only, as far as listed before `until`. `own` adds one that strikes at
    /// that very time.
    pub fn hiding(
        &self,
        at: &curved_patches::V3,
        time: f64,
        own: Option<f64>,
        until: f64,
    ) -> Hiding {
        let a = self.events.partition_point(|e| e.time < time - LONGEST);
        let b = self.events.partition_point(|e| e.time < time);
        let mut out: Hiding = self.events[a..b]
            .iter()
            .zip(&self.told[a..b])
            .filter(|(e, told)| {
                **told < until
                    && time - e.time < self.law.lasts(e.mag, self.floor)
                    && arc(e.unit, *at) < zone(e.mag)
            })
            .map(|(e, _)| (e.time, e.mag))
            .collect();
        out.extend(own.filter(|m| *m >= LOUD).map(|m| (time, m)));
        out
    }
    /// Days since the last large earthquake within `km` when an event struck, itself
    /// or one listed before `until`. Infinite if there was none within `days`.
    pub fn since(&self, e: &Quake, until: f64, (km, days): (f64, f64)) -> f64 {
        if e.mag >= LOUD {
            return 0.;
        }
        let near = |l: &(&Quake, &f64)| *l.1 < until && arc(l.0.unit, e.unit) < km;
        let from = self.events.partition_point(|l| l.time <= e.time - days);
        let to = self.events.partition_point(|l| l.time < e.time);
        let mut some = self.events[from..to].iter().zip(&self.told[from..to]).rev();
        some.find(near).map_or(f64::INFINITY, |l| e.time - l.0.time)
    }
    /// Share of earthquakes at or above the floor recorded at a time.
    pub fn recorded(&self, hiding: &Hiding, time: f64) -> f64 {
        if hiding.is_empty() {
            return 1.;
        }
        // Below M4.4 many go unrecorded at any time. That is not a gap.
        let always = if self.floor < 4.4 {
            self.law.usual
        } else {
            f64::NEG_INFINITY
        };
        let mu = hiding
            .iter()
            .map(|(t, m)| self.law.blind(*m, time - t))
            .fold(always, f64::max);
        self.law.share(self.floor, mu) / self.law.share(self.floor, always)
    }
}

const STEPS: usize = 40;
/// Ages at which missing offspring are tabulated, from about 1 second.
fn age(k: usize) -> f64 {
    1e-5 * (2. * LONGEST / 1e-5).powf(k as f64 / STEPS as f64)
}

/// Share of an event's offspring that struck by each age and went unrecorded.
pub struct Missing(Vec<f32>);
impl Missing {
    /// None where nothing hides them.
    pub fn new(loud: &Loud, e: &Quake, decay: [f64; 2], until: f64) -> Option<Self> {
        let hiding = loud.hiding(&e.unit, e.time, Some(e.mag), until);
        if hiding.is_empty() {
            return None;
        }
        let (mut sum, mut before, mut from) = (0., 1., 0.);
        let mut out = vec![0.];
        for k in 0..=STEPS {
            let to = age(k);
            let now = left(decay, to);
            let middle = (from * to).sqrt().max(0.3 * to);
            sum += (before - now) * (1. - loud.recorded(&hiding, e.time + middle));
            out.push(sum as f32);
            (before, from) = (now, to);
        }
        Some(Self(out))
    }
    pub fn by(&self, s: f64) -> f64 {
        if s <= 0. {
            return 0.;
        }
        let at = 1. + (s / age(0)).ln() / (2. * LONGEST / 1e-5).ln() * STEPS as f64;
        let at = at.clamp(0., (STEPS + 1) as f64);
        let i = (at as usize).min(STEPS);
        let w = at - i as f64;
        f64::from(self.0[i]) * (1. - w) + f64::from(self.0[i + 1]) * w
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::tests::quake;

    #[test]
    fn recorded_share_matches_a_direct_sum() {
        let Law { thin, width, .. } = WHOLE;
        for mu in [3., 4.3, 4.6, 5.5, 7.] {
            let floor = 4.45;
            let (mut sum, step) = (0., 1e-3);
            for i in 0..12_000 {
                let m = floor + (f64::from(i) + 0.5) * step;
                sum += thin * (-thin * (m - floor)).exp() * normal((m - mu) / width) * step;
            }
            assert!((WHOLE.share(floor, mu) - sum).abs() < 1e-4, "{mu} {sum}");
        }
        assert!((normal(1.) - 0.841_344_7).abs() < 1e-6);
        assert!((normal(-2.) - 0.022_750_1).abs() < 1e-6);
    }

    #[test]
    fn a_large_earthquake_hides_small_ones_for_a_while() {
        let events = vec![quake(10., 38., 142., 8.5), quake(11., 0., 0., 6.1)];
        let told = [10., 11.5];
        let loud = Loud::new(&events, &told, 4.45, WHOLE);
        let near = quake(0., 38.5, 142.5, 5.).unit;
        let at = |t: f64| loud.recorded(&loud.hiding(&near, t, None, t), t);
        assert_eq!(at(9.9), 1.);
        assert!(at(10.01) < 0.1 && at(10.01) < at(10.5) && at(10.5) < at(12.));
        assert!(at(29.) > 0.99);
        // Far away nothing is hidden, and nothing later is read.
        let far = quake(0., 0., 60., 5.).unit;
        assert_eq!(
            loud.recorded(&loud.hiding(&far, 10.1, None, 10.1), 10.1),
            1.
        );
        // Nor is anything hidden by one that is not listed yet.
        let beside = quake(0., 0., 0.1, 5.).unit;
        let by = |until: f64| loud.recorded(&loud.hiding(&beside, 11.002, None, until), 11.002);
        assert!(by(11.5) == 1. && by(11.6) < 0.9);

        // The table agrees with a fine sum over age.
        let decay = [0.005, 0.1];
        let gone = Missing::new(&loud, &events[0], decay, f64::INFINITY).unwrap();
        let hiding = loud.hiding(&events[0].unit, 10., Some(8.5), f64::INFINITY);
        for until in [0.01, 0.3, 4., 400.] {
            let (mut sum, n) = (0., 200_000);
            let part = |i: usize| 1e-7 * (until / 1e-7_f64).powf(i as f64 / n as f64);
            for i in 0..n {
                let (a, b) = (part(i), part(i + 1));
                sum += (left(decay, a) - left(decay, b))
                    * (1. - loud.recorded(&hiding, 10. + 0.5 * (a + b)));
            }
            assert!(
                (gone.by(until) - sum).abs() < 0.01,
                "{until} {} {sum}",
                gone.by(until)
            );
        }
        assert!(Missing::new(&loud, &quake(500., 0., 0., 5.), decay, 1e9).is_none());
    }
}
