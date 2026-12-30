//! A velocity-strengthening slider transmits stress to a separate population
//! of earthquake nuclei. Units: seconds are not used; time in days, stress
//! in Pa, slip in m. Normal tension and excess pore pressure both unclamp.
use crate::coupled::FRICTION;

const YEAR: f64 = 365.25;
const SPEED: f64 = 0.010 / YEAR;
const STIFFNESS: f64 = 5e6;
const LOADING: f64 = STIFFNESS * SPEED;
const A: f64 = 0.01;

#[derive(Clone, Copy)]
pub struct Parameters {
    pub compression: f64,
    pub healing: f64,
    pub distance: f64,
    pub skempton: f64,
    pub drainage: f64,
    pub feedback: f64,
    pub prior: bool,
}

pub const BASE: Parameters = Parameters {
    compression: 10e6,
    healing: 0.003,
    distance: 0.001,
    skempton: 0.5,
    drainage: 270.,
    feedback: 1.,
    prior: true,
};

pub const CASES: &[(&str, Parameters)] = &[
    ("full", BASE),
    (
        "steady_history",
        Parameters {
            prior: false,
            ..BASE
        },
    ),
    (
        "locked",
        Parameters {
            feedback: 0.,
            ..BASE
        },
    ),
    (
        "no_healing",
        Parameters {
            healing: 0.,
            ..BASE
        },
    ),
    (
        "drained",
        Parameters {
            skempton: 0.,
            ..BASE
        },
    ),
    (
        "fast_drainage",
        Parameters {
            drainage: 30.,
            ..BASE
        },
    ),
    (
        "short_contact",
        Parameters {
            distance: 1e-5,
            ..BASE
        },
    ),
    (
        "neighbor",
        Parameters {
            feedback: -1.,
            ..BASE
        },
    ),
    (
        "low_compression",
        Parameters {
            compression: 2e6,
            ..BASE
        },
    ),
    (
        "high_compression",
        Parameters {
            compression: 50e6,
            ..BASE
        },
    ),
];

#[derive(Default, Clone, Copy)]
pub struct Load {
    pub shear: f64,
    pub normal: f64,
}

impl Load {
    pub fn coulomb(self) -> f64 {
        self.shear + FRICTION * self.normal
    }
}

#[derive(Clone, Copy)]
pub struct State {
    /// Permanent static shear and normal steps. Pore stress decays separately.
    stress: Load,
    pub pore: f64,
    /// Spring stress anomaly K (slip - V0 t). Positive unloads the slider.
    pub relief: f64,
    /// Normalized contact age theta V0 / Dc, one at steady creep.
    pub age: f64,
    /// Dieterich gamma times reference stressing rate, one at steady state.
    activity_inverse: f64,
    // Large negative stress histories may suppress the rate below the
    // floating-point range. Use a log inverse only for that tail.
    log_inverse: Option<f64>,
    pub min_compression: f64,
    params: Parameters,
}

// Stable limits as increments tend to zero, including an instantaneous step.
fn phi(x: f64) -> f64 {
    if x.abs() < 1e-6 {
        1. - x * (0.5 - x / 6.)
    } else {
        -(-x).exp_m1() / x
    }
}

impl State {
    pub fn new(params: Parameters) -> Self {
        Self {
            stress: Load::default(),
            pore: 0.,
            relief: 0.,
            age: 1.,
            activity_inverse: 1.,
            log_inverse: None,
            min_compression: params.compression,
            params,
        }
    }

    pub fn log_rate(self) -> f64 {
        -self
            .log_inverse
            .unwrap_or_else(|| self.activity_inverse.ln())
    }

    fn external(self, tide: Load) -> Load {
        Load {
            shear: self.stress.shear + tide.shear,
            normal: self.stress.normal + self.pore + tide.normal,
        }
    }

    // Integrate d(gamma)/dt=(1 - gamma * Cdot)/(A sigma') for a linear
    // stress ramp at the segment's mean effective compression. For jumps
    // the same scaling is the small-normal-change approximation.
    fn rate(&mut self, dt: f64, a: Load, b: Load, relief: f64) {
        let sigma = self.params.compression;
        let min = sigma - a.normal.max(b.normal);
        assert!(min > 0., "non-compressive effective stress");
        self.min_compression = self.min_compression.min(min);
        let scale = A * (sigma - 0.5 * (a.normal + b.normal));
        let drive = dt * LOADING / scale;
        let dc = (b.coulomb() - a.coulomb() - self.params.feedback * relief) / scale + drive;
        if self.log_inverse.is_some() || self.activity_inverse > 1e240 || dc < -100. {
            let a = -self.log_rate() - dc;
            let b = if drive == 0. {
                f64::NEG_INFINITY
            } else if dc < -100. {
                drive.ln() - dc - (-dc).ln()
            } else {
                drive.ln() + phi(dc).ln()
            };
            let sum = a.max(b) + (-(a - b).abs()).exp().ln_1p();
            assert!(sum.is_finite());
            self.log_inverse = Some(sum);
            return;
        }
        self.activity_inverse = self.activity_inverse * (-dc).exp() + drive * phi(dc);
        assert!(self.activity_inverse.is_finite() && self.activity_inverse > 0.);
    }

    pub fn earthquake(&mut self, tide: Load, step: [f64; 3]) {
        self.earthquake_with_load(tide, tide, step);
    }

    /// A co-seismic change in local pore pressure can differ from the
    /// host pressure step. Apply both at once with one rate update.
    pub fn earthquake_with_load(&mut self, from: Load, to: Load, step: [f64; 3]) {
        if !self.params.prior {
            return;
        }
        let before = self.external(from);
        self.stress.shear += step[0];
        self.stress.normal += step[1];
        self.pore -= self.params.skempton * step[2];
        self.rate(0., before, self.external(to), 0.);
    }

    /// Initial stress jump from a steady reference to the first tidal load.
    pub fn start_tide(&mut self, tide: Load) {
        self.rate(0., Load::default(), tide, 0.);
    }

    // At a frozen contact age and midpoint load, integrate the spring
    // exactly. w is slip divided by V0, in days. Then integrate the aging
    // law exactly at the mean speed. Correct once using midpoint age.
    fn creep(self, dt: f64, load: Load) -> (f64, f64) {
        let p = self.params;
        if p.feedback == 0. {
            return (0., 1.);
        }
        let time = p.distance / SPEED;
        let scale = A * (p.compression - load.normal);
        let bias = (load.coulomb() - self.relief) / scale;
        let factor = (LOADING * dt / scale).exp_m1();
        let step = |age: f64| {
            let v = (bias - p.healing / A * age.ln()).exp();
            let w = (v * factor).ln_1p() * scale / LOADING;
            let next = self.age * (-w / time).exp() + dt / time * phi(w / time);
            ((w - dt) * LOADING, next)
        };
        let first = step(self.age);
        if p.healing == 0. {
            (first.0, 1.)
        } else {
            step(0.5 * (self.age + first.1))
        }
    }

    pub fn advance(&mut self, dt: f64, from: Load, to: Load) {
        if dt == 0. {
            return;
        }
        assert!(dt > 0.);
        let a = self.external(from);
        let pore = self.pore * (-dt / self.params.drainage).exp();
        let mut b = self.external(to);
        b.normal += pore - self.pore;
        let mid = |x: Load, y: Load| Load {
            shear: 0.5 * (x.shear + y.shear),
            normal: 0.5 * (x.normal + y.normal),
        };
        let (relief, age) = self.creep(dt, mid(a, b));
        // Resolve brief afterslip episodes without clipping velocity. The
        // parent interval was already split at every earthquake time.
        if (age - self.age).abs() > 0.05 * self.age
            || relief.abs() > 0.05 * A * self.params.compression
        {
            assert!(dt > 1e-11, "unresolved creep transient");
            self.advance(dt * 0.5, from, mid(from, to));
            self.advance(dt * 0.5, mid(from, to), to);
            return;
        }
        self.rate(dt, a, b, relief);
        assert!(age.is_finite() && age > 0. && relief.is_finite());
        self.age = age;
        self.relief += relief;
        self.pore = pore;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ZERO: Load = Load {
        shear: 0.,
        normal: 0.,
    };
    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9 * (1. + a.abs()), "{a} vs {b}");
    }

    #[test]
    fn stationary_under_reference_motion() {
        for (_, p) in CASES {
            let mut x = State::new(*p);
            for _ in 0..1000 {
                x.advance(0.1, ZERO, ZERO);
            }
            close(x.log_rate(), 0.);
            close(x.age, 1.);
            close(x.relief, 0.);
        }
    }

    #[test]
    fn positive_step_and_dieterich_recovery() {
        let mut x = State::new(Parameters {
            feedback: 0.,
            ..BASE
        });
        let scale = A * BASE.compression;
        x.earthquake(ZERO, [scale, 0., 0.]);
        close(x.log_rate(), 1.);
        x.advance(scale / LOADING, ZERO, ZERO);
        let decay = (-1_f64).exp();
        close(x.activity_inverse, 1. + (decay - 1.) * decay);
        close(phi(0.), 1.);
        close(phi(-1.), 1_f64.exp() - 1.);
    }

    #[test]
    fn pressure_sign_and_decay() {
        let mut x = State::new(Parameters {
            feedback: 0.,
            ..BASE
        });
        x.earthquake(ZERO, [0., 0., -2e4]);
        close(x.pore, 1e4);
        assert!(x.log_rate() > 0.);
        x.advance(BASE.drainage, ZERO, ZERO);
        close(x.pore, 1e4 / std::f64::consts::E);
        let mut y = State::new(BASE);
        y.earthquake(ZERO, [0., -2e4, 0.]);
        assert!(y.log_rate() < 0.);
    }

    #[test]
    fn creep_unloads_while_hold_heals() {
        for sign in [-1., 1.] {
            let mut x = State::new(BASE);
            x.earthquake(ZERO, [sign * 2e4, 0., 0.]);
            for _ in 0..24 {
                x.advance(1. / 24., ZERO, ZERO);
            }
            assert!(x.relief * sign > 0.);
            assert!((x.age - 1.) * sign < 0.);
        }
    }

    #[test]
    fn no_state_term_matches_exact_spring_solution() {
        let p = Parameters {
            healing: 0.,
            ..BASE
        };
        let mut x = State::new(p);
        let scale = A * p.compression;
        x.earthquake(ZERO, [scale, 0., 0.]);
        for _ in 0..365 {
            x.advance(1., ZERO, ZERO);
        }
        let decay = (-365. * LOADING / scale).exp();
        close(x.relief, scale * (decay + (1. - decay) * 1_f64.exp()).ln());
    }

    #[test]
    fn large_unloading_and_reload_do_not_clip_rates() {
        let mut s = State::new(BASE);
        let drop = Load {
            shear: -80e6,
            normal: 0.,
        };
        s.rate(0., ZERO, drop, 0.);
        close(s.log_rate(), -800.);
        s.rate(0., drop, ZERO, 0.);
        close(s.log_rate(), 0.);
        s.rate(1., ZERO, ZERO, 0.);
        close(s.log_rate(), 0.);
    }
}
