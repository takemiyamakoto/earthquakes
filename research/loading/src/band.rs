//! Slab mantle scenario in SI units. The band can relax shear transmitted
//! to an adjacent seismogenic patch. Its confining pressure for phase
//! equilibrium is distinct from that patch's effective normal stress.
use crate::friction::Load;
use crate::olivine::{flow, CAPACITY, KAPPA};
use serde_json::{json, Value};

const YEAR: f64 = 365.25 * 86400.;
const INITIAL: f64 = 0.05; // mass of antigorite per kg of rock
const WATER: f64 = 0.12312; // kg per kg decomposed
const WIDTH: f64 = 1.;
const SPRING: f64 = 5e6 * WIDTH;
const DRAIN: f64 = 270. * 86400.;
const MASH: &[(f64, f64)] = &[(2., 680.), (2.9, 670.), (5.25, 600.)];
const MSH: &[(f64, f64)] = &[(1.6, 640.), (2.5, 640.), (3.9, 640.), (4.75, 520.)];

fn boundary(pa: f64, pure: bool) -> Option<f64> {
    let p = pa / 1e9;
    let line = if pure { MSH } else { MASH };
    line.windows(2).find_map(|w| {
        let [(a, x), (b, y)] = [w[0], w[1]];
        (a..=b)
            .contains(&p)
            .then(|| x + (y - x) * (p - a) / (b - a))
    })
}

fn lithostatic(km: f64) -> f64 {
    3300. * 9.81 * km * 1000.
}
fn activation(excess: f64) -> f64 {
    (excess / 20.).clamp(0., 1.)
}

#[derive(Clone, Copy)]
pub struct Case {
    pub name: &'static str,
    offset: f64,
    grain: f64,
    diffusion_length: f64,
    years: f64,
}
pub const MAIN: Case = Case {
    name: "full",
    offset: 0.,
    grain: 50.,
    diffusion_length: 100.,
    years: 10000.,
};
pub const CASES: &[Case] = &[
    MAIN,
    Case {
        name: "refined_burial",
        ..MAIN
    },
    Case {
        name: "transient",
        ..MAIN
    },
    Case {
        name: "warm",
        offset: 100.,
        ..MAIN
    },
    Case {
        name: "cold",
        offset: -100.,
        ..MAIN
    },
    Case {
        name: "fine",
        grain: 10.,
        ..MAIN
    },
    Case {
        name: "warm_fine",
        offset: 100.,
        grain: 5.,
        ..MAIN
    },
    Case {
        name: "fast_cooling",
        diffusion_length: 10.,
        ..MAIN
    },
    Case {
        name: "no_flow",
        ..MAIN
    },
    Case {
        name: "fixed_temp",
        ..MAIN
    },
    Case {
        name: "no_water",
        ..MAIN
    },
    Case {
        name: "pure_in_range",
        ..MAIN
    },
    Case {
        name: "slow",
        years: 100000.,
        ..MAIN
    },
    Case {
        name: "fresh",
        ..MAIN
    },
    Case {
        name: "reactive",
        ..MAIN
    },
];

#[derive(Clone, Copy)]
pub struct Band {
    case: Case,
    pure: bool,
    pressure: f64,
    background: f64,
    initial_margin: f64,
    initial_stock: f64,
    burial_intervals: usize,
    tau: f64,
    heat: f64,
    stock: f64,
    consumed: f64,
    pub added: Load,
    max_pore: f64,
    max_gain: f64,
    max_rate: f64,
    max_heat: f64,
    min_heat: f64,
    seconds_above: f64,
    min_margin: f64,
    max_margin: f64,
    steps: usize,
}

impl Band {
    pub fn new(case: Case, profile: &Value) -> Self {
        let temp = |p: &Value| {
            p[if case.name == "transient" { 2 } else { 1 }]
                .as_f64()
                .unwrap()
                + case.offset
        };
        let point = &profile["point"];
        let pressure = lithostatic(point[0].as_f64().unwrap());
        let pure = case.name == "pure_in_range" && boundary(pressure, true).is_some();
        let phase = boundary(pressure, pure).unwrap();
        let background = if case.name == "reactive" {
            phase + 20.
        } else {
            temp(point)
        };
        let mut integral = 0.;
        let mut burial_intervals = 0;
        let (key, steps) = if case.name == "refined_burial" {
            ("refined", 100)
        } else {
            ("burial", 10)
        };
        let burial = profile[key].as_array().unwrap();
        assert_eq!(burial.len(), steps);
        for p in burial.iter().filter(|p| !p.is_null()) {
            if let Some(eq) = boundary(lithostatic(p[0].as_f64().unwrap()), pure) {
                integral += activation(temp(p) - eq) * (200_000. / steps as f64) / case.years;
                burial_intervals += 1;
            }
        }
        let stock = match case.name {
            "no_water" => 0.,
            "reactive" | "fresh" => INITIAL,
            _ => INITIAL * (-integral).exp(),
        };
        let margin = background - phase;
        Self {
            case,
            pure,
            pressure,
            background,
            initial_margin: margin,
            initial_stock: stock,
            burial_intervals,
            tau: 80e6,
            heat: 0.,
            stock,
            consumed: 0.,
            added: Load::default(),
            max_pore: 0.,
            max_gain: 0.,
            max_rate: 0.,
            max_heat: 0.,
            min_heat: 0.,
            seconds_above: 0.,
            min_margin: margin,
            max_margin: margin,
            steps: 0,
        }
    }
    // Tension positive. Neither hydraulic pressure nor fault-normal
    // traction is the mean solid stress used for this equilibrium curve.
    pub fn jump(&mut self, shear: f64, mean: f64) {
        self.tau += shear;
        self.pressure -= mean;
    }

    pub fn advance(&mut self, seconds: f64, shear: f64, mean: f64) -> Result<(), &'static str> {
        if seconds == 0. {
            return Ok(());
        }
        let cooling = KAPPA / (WIDTH * self.case.diffusion_length);
        let tau = self.tau + 0.5 * (shear + 50_000. * seconds / YEAR);
        let t = self.background + self.heat;
        let eq = boundary(self.pressure - 0.5 * mean, self.pure).ok_or("phase_domain")?;
        let margin = t - eq;
        let reacted =
            self.stock * -(-activation(margin) * seconds / (self.case.years * YEAR)).exp_m1();
        let isothermal = self.case.name == "fixed_temp";
        let (rate, gain) = if self.case.name == "no_flow" {
            (0., 0.)
        } else {
            let f = flow(tau, t + 273.15, self.case.grain, SPRING, cooling);
            (f.strain_rate, if isothermal { 0. } else { f.gain })
        };
        let relief = SPRING * rate * seconds;
        // 400 kJ/kg antigorite is an assumed heat sink. Integrate the
        // linear cooling and drainage terms exactly for constant sources.
        let heat = tau * rate * seconds / CAPACITY - 400_000. * reacted / 1250.;
        if heat.abs() > 0.05 || relief.abs() > 5_000. {
            if seconds < 1e-6 {
                return Err("unresolved_acceleration");
            }
            for _ in 0..2 {
                self.advance(seconds * 0.5, shear * 0.5, mean * 0.5)?;
            }
            return Ok(());
        }
        self.steps += 1;
        self.min_margin = self.min_margin.min(margin);
        self.max_margin = self.max_margin.max(margin);
        self.max_rate = self.max_rate.max(rate.abs());
        self.max_gain = self.max_gain.max(gain);
        if gain > 1. {
            self.seconds_above += seconds;
        }
        self.stock -= reacted;
        self.consumed += reacted;
        let hydraulic = reacted * WATER * 3300. / 1000. / 1e-10;
        self.added.normal = decay(self.added.normal, hydraulic, seconds / DRAIN);
        self.max_pore = self.max_pore.max(self.added.normal);
        if !isothermal {
            self.heat = decay(self.heat, heat, seconds * cooling);
        }
        self.max_heat = self.max_heat.max(self.heat);
        self.min_heat = self.min_heat.min(self.heat);
        self.jump(shear + 50_000. * seconds / YEAR - relief, mean);
        self.added.shear -= relief;
        if self.background + self.heat >= 1400. {
            return Err("temperature_domain");
        }
        Ok(())
    }

    pub fn diagnostics(self) -> Value {
        json!({"temperature_c":self.background,"margin_k":self.initial_margin,
            "stock_fraction":self.initial_stock, "water_mg_kg":self.consumed*WATER*1e6,
            "pure":self.pure,"burial_intervals":self.burial_intervals,
            "peak_pore_pa":self.max_pore,"peak_gain":self.max_gain,"peak_per_s":self.max_rate,
            "peak_rise_k":self.max_heat,"min_change_k":self.min_heat,"relief_pa":-self.added.shear,
            "above_days":self.seconds_above/86400.,"margin_span_k":self.max_margin-self.min_margin,
            "crossing":self.min_margin<=0. && self.max_margin>0., "steps":self.steps})
    }
}

fn decay(value: f64, source: f64, x: f64) -> f64 {
    let loss = -(-x).exp_m1();
    value * (1. - loss) + source * (loss / x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic(t: f64) -> Value {
        json!({"point":[100.,t,t],"burial":vec![[100.,t,t];10]})
    }

    #[test]
    fn pressure_units_slopes_and_compositional_support() {
        assert!((lithostatic(100.) - 3.2373e9).abs() < 1e-5);
        assert_eq!(boundary(2.9e9, false), Some(670.));
        assert_eq!(boundary(4.75e9, true), Some(520.));
        assert_eq!(boundary(4.76e9, true), None);
        assert_eq!(boundary(1.9e9, false), None);
        let mut b = Band::new(MAIN, &synthetic(650.));
        b.jump(0., 1e6);
        assert!(boundary(b.pressure, false).unwrap() > boundary(lithostatic(100.), false).unwrap());
        assert_eq!(
            [activation(-1.), activation(10.), activation(50.)],
            [0., 0.5, 1.]
        );
    }

    #[test]
    fn burial_depletes_stock_once_and_release_cools_and_unclamps() {
        let t = synthetic(710.);
        let spent = Band::new(MAIN, &t);
        assert!((spent.stock / INITIAL - (-20_f64).exp()).abs() < 1e-20);
        let mut b = Band::new(
            Case {
                name: "fresh",
                ..MAIN
            },
            &t,
        );
        b.advance(86400., 0., 0.).unwrap();
        let delta = INITIAL * (1. - (-1. / (365.25 * 10000_f64)).exp());
        assert!((b.consumed / delta - 1.).abs() < 1e-8);
        assert!(b.added.normal > 0. && b.heat < 0. && b.added.shear < 0.);
        assert!((b.added.normal / (delta * WATER * 3.3e10) - 1.).abs() < 0.002);
        assert!((b.stock + b.consumed - INITIAL).abs() < 1e-14);
        let p = b.added.normal;
        b.background = 500.;
        b.advance(DRAIN, 0., 0.).unwrap();
        assert!((b.added.normal / p - (-1_f64).exp()).abs() < 1e-10);
    }

    #[test]
    fn cold_band_conserves_mineral_and_isothermal_switch_keeps_flow() {
        let mut cold = Band::new(MAIN, &synthetic(350.));
        cold.advance(YEAR, 0., 0.).unwrap();
        assert_eq!(cold.stock, INITIAL);
        assert_eq!(cold.added.normal, 0.);
        let mut b = Band::new(
            Case {
                name: "fixed_temp",
                ..MAIN
            },
            &synthetic(900.),
        );
        b.advance(3600., 0., 0.).unwrap();
        assert!(b.added.shear < 0.);
        assert_eq!(b.heat, 0.);
        assert_eq!(b.max_gain, 0.);
    }

    #[test]
    fn unstable_hot_fine_band_accelerates_then_unloads() {
        let mut b = Band::new(Case { grain: 5., ..MAIN }, &synthetic(950.));
        let n = 24 * 365 * 4;
        for _ in 0..n {
            b.advance(3600., 0., 0.).unwrap();
        }
        assert!(b.max_gain > 1. && b.max_heat > 100.);
        assert!(b.max_rate > 2. * 7.17e-8);
        assert!(b.tau < 5e6 && b.heat < b.max_heat);
        assert!(b.steps > n);
    }
}
