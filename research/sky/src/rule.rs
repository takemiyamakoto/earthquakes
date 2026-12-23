//! The two tests of docs/sky.md, applied without judgment.
use crate::gain::Gain;
use serde::{Deserialize, Serialize};

/// The most that an idea may cost at 30 days, in nats per event.
const COST: f64 = 0.005;
pub const DAYS: [f64; 3] = [1., 7., 30.];

/// One idea at 1, 7 and 30 days, with the gains of its placebos where they ran.
#[derive(Clone, Debug)]
pub struct Case {
    pub real: [Gain; 3],
    pub placebos: [Vec<f64>; 3],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Verdict {
    /// Ahead at 24 hours and at 7 days.
    pub ahead: bool,
    /// The wider range lies above zero, at 24 hours and at 7 days.
    pub clear: [bool; 2],
    /// Costs no more than allowed at 30 days.
    pub cheap: bool,
    pub first: bool,
    /// Gains more than every placebo at each time window with a clear range.
    /// Nothing if no range is clear, or if a placebo that decides it is missing.
    pub second: Option<bool>,
    /// Nothing only if the first test passes and a placebo is missing.
    pub pass: Option<bool>,
    /// Place among the real sky and its placebos, 1 for the largest gain.
    pub rank: [Option<usize>; 3],
    pub why: String,
}

/// Placebos in a full set.
pub const PLACEBOS: usize = 6;

pub fn judge(case: &Case) -> Verdict {
    let [day, week, month] = &case.real;
    let ahead = day.gain > 0. && week.gain > 0.;
    let clear = [day, week].map(|g| g.range()[0] > 0.);
    let cheap = month.gain >= -COST;
    let first = ahead && (clear[0] || clear[1]) && cheap;
    let rank = [0, 1, 2].map(|k| {
        (case.placebos[k].len() == PLACEBOS).then(|| {
            let above = |v: &&f64| **v >= case.real[k].gain;
            1 + case.placebos[k].iter().filter(above).count()
        })
    });
    let asked: Vec<usize> = (0..2).filter(|&k| clear[k]).collect();
    let second = if asked.is_empty() {
        None
    } else if asked.iter().any(|&k| rank[k].is_some_and(|r| r > 1)) {
        Some(false)
    } else {
        asked.iter().all(|&k| rank[k].is_some()).then_some(true)
    };
    let pass = if first { second } else { Some(false) };
    let mut why = vec![];
    for (k, name) in ["24 hours", "7 days"].into_iter().enumerate() {
        if case.real[k].gain <= 0. {
            why.push(format!("no gain at {name}"));
        }
    }
    if !clear[0] && !clear[1] {
        why.push("no range above zero".into());
    }
    if !cheap {
        why.push("costs too much at 30 days".into());
    }
    match second {
        Some(false) => why.push("a placebo does as well".into()),
        None if first => why.push("placebos not run".into()),
        _ => {}
    }
    if why.is_empty() {
        why.push("passes both tests".into());
    }
    Verdict {
        ahead,
        clear,
        cheap,
        first,
        second,
        pass,
        rank,
        why: why.join(", "),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn score(gain: f64, low: f64) -> Gain {
        Gain {
            n: 100,
            gain,
            areas: [low, 2. * gain - low],
            quarters: [low + 0.001, 2. * gain - low],
        }
    }
    fn case(real: [(f64, f64); 3], placebos: [f64; 3]) -> Case {
        Case {
            real: real.map(|(g, l)| score(g, l)),
            placebos: placebos.map(|p| vec![p; PLACEBOS]),
        }
    }

    #[test]
    fn both_tests_must_pass() {
        let good = [(0.01, 0.002), (0.004, -0.001), (-0.004, -0.02)];
        let v = judge(&case(good, [0.; 3]));
        assert_eq!((v.first, v.second, v.pass), (true, Some(true), Some(true)));
        assert_eq!(v.rank, [Some(1), Some(1), Some(7)]);
        // A placebo that ties or wins where the range is clear.
        assert_eq!(judge(&case(good, [0.01, 0., 0.])).pass, Some(false));
        // One that wins where it is not does no harm.
        assert_eq!(judge(&case(good, [0., 0.5, 0.5])).pass, Some(true));
        // The first test: both gains, one clear range, little cost.
        for bad in [
            [(0.01, 0.002), (-0.0001, -0.01), (0., 0.)],
            [(0.01, -0.0005), (0.004, -0.001), (0., 0.)],
            [(0.01, 0.002), (0.004, 0.001), (-0.0051, -0.02)],
        ] {
            let v = judge(&case(bad, [-1.; 3]));
            assert_eq!((v.first, v.pass), (false, Some(false)), "{}", v.why);
        }
    }

    #[test]
    fn the_smaller_lower_bound_counts() {
        let mut c = case([(0.01, 0.002), (0.004, 0.001), (0., 0.)], [0.; 3]);
        c.real[0].quarters[0] = -0.001;
        c.real[1].areas[0] = -0.001;
        assert_eq!(judge(&c).clear, [false, false]);
        assert_eq!(judge(&c).second, None);
    }

    #[test]
    fn missing_placebos_leave_only_a_passing_idea_open() {
        let mut c = case([(0.01, 0.002), (0.004, 0.001), (0., 0.)], [0.; 3]);
        c.placebos[1].clear();
        assert_eq!(judge(&c).pass, None);
        // One that already lost needs no more.
        c.placebos[0][3] = 1.;
        assert_eq!(judge(&c).pass, Some(false));
        c.real[2].gain = -1.;
        c.placebos[0][3] = 0.;
        assert_eq!(judge(&c).pass, Some(false));
    }
}
