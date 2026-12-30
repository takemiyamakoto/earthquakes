//! Local pressure diffusion in a saturated zone between two host walls.
//! The host supplies the boundary pressure, not a second pressure source.
use crate::coupled::{B, STEPS};
use crate::friction::{Load, State, BASE};
use crate::hankel::Waves;
use crate::state::{self, Action, Knot};
use crate::{dates, Error};
use num_complex::Complex64 as C;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{f64::consts::PI, path::Path, thread};

const K0: f64 = 3e-17; // m²
const STORAGE: f64 = 3e-10; // Pa⁻¹
const ETA: f64 = 1e-3; // Pa s
const LENGTH: f64 = 1.; // m, distance to either wall
const LOCAL_B: f64 = 0.8;

#[derive(Clone, Copy)]
pub enum Study {
    Hydraulics,
    Beats,
}

#[derive(Clone, Copy)]
struct Case {
    sensitivity: f64, // Pa⁻¹
    compression: f64,
    normal: bool,
}
const MAIN: Case = Case {
    sensitivity: 1e-6,
    compression: BASE.compression,
    normal: false,
};

// With excess v = p_core - p_host and uniform forcing f = p_u - p_host,
// v_t = D v_xx + f_t with zero boundary values at ±L. Cosine modes of
// the unit source have weights 2(-1)^j / ((j+1/2)π) at the center.
// Lump the unresolved tail into the last mode to preserve jumps exactly.
#[derive(Clone, Copy)]
struct Modes<const N: usize> {
    decay: [f64; N],
    weights: [f64; N],
    x: [f64; N],
    center: f64,
}

impl<const N: usize> Modes<N> {
    fn new() -> Self {
        let q: [f64; N] = std::array::from_fn(|j| PI * (j as f64 + 0.5));
        let mut weights = std::array::from_fn(|j| if j % 2 == 0 { 2. / q[j] } else { -2. / q[j] });
        weights[N - 1] = 1. - weights[..N - 1].iter().sum::<f64>();
        Self {
            decay: q.map(|x| (x / LENGTH).powi(2) / (ETA * STORAGE)),
            weights,
            x: [0.; N],
            center: 0.,
        }
    }

    fn jump(&mut self, forcing: f64) {
        for x in &mut self.x {
            *x += forcing;
        }
        self.center += forcing;
    }

    fn advance(&mut self, seconds: f64, k: f64, forcing_delta: f64) {
        if seconds == 0. {
            return;
        }
        let scaled = k * seconds;
        self.center = 0.;
        for j in 0..N {
            let a = scaled * self.decay[j];
            let loss = if a > 40. { 1. } else { -(-a).exp_m1() };
            // Exact evolution for a linear forcing ramp at fixed D.
            self.x[j] = (1. - loss) * self.x[j] + (loss / a) * forcing_delta;
            self.center += self.weights[j] * self.x[j];
        }
    }
}

struct History<const N: usize> {
    fault: State,
    modes: Modes<N>,
    load: Load,
    static_normal: f64,
    driver: f64,
    wet: bool,
    case: Case,
    rates: Vec<f64>,
    k_min: f64,
    k_max: f64,
    peak: f64,
    max_n: f64,
    samples: usize,
}

impl<const N: usize> History<N> {
    fn new(case: Case, wet: bool, first: &Knot) -> Self {
        let mut s = Self {
            fault: State::new(crate::friction::Parameters {
                compression: case.compression,
                ..BASE
            }),
            modes: Modes::new(),
            load: Load::default(),
            static_normal: 0.,
            driver: 0.,
            wet,
            case,
            rates: vec![f64::NAN; STEPS],
            k_min: K0,
            k_max: K0,
            peak: 0.,
            max_n: case.compression,
            samples: 0,
        };
        let (mut load, driver) = s.tide(first);
        s.driver = driver;
        s.modes.jump(driver);
        load.normal += s.modes.center;
        s.load = load;
        s.fault.start_tide(load);
        s
    }

    fn tide(&self, k: &Knot) -> (Load, f64) {
        if !self.wet {
            return (Load::default(), 0.);
        }
        // Here the third path channel carries local minus host forcing.
        // For the normal-traction case p_u = -normal, so f = -unclamp.
        (
            k.tide,
            if self.case.normal {
                -k.tide.normal
            } else {
                k.mean
            },
        )
    }

    fn step(&mut self, dt: f64, next: &Knot) {
        let (mut load, driver) = self.tide(next);
        let unclamp = self.static_normal + self.fault.pore + self.load.normal;
        let permeability = K0 * (self.case.sensitivity * unclamp).exp();
        self.k_min = self.k_min.min(permeability);
        self.k_max = self.k_max.max(permeability);
        self.max_n = self.max_n.max(self.case.compression - unclamp);
        let decay = -self.fault.pore * (-dt / BASE.drainage).exp_m1();
        self.modes
            .advance(dt * 86400., permeability, driver - self.driver + decay);
        self.driver = driver;
        load.normal += self.modes.center;
        self.fault.advance(dt, self.load, load);
        match next.action {
            Action::Quake(jump) => {
                let local = if self.case.normal {
                    -jump[1]
                } else {
                    -LOCAL_B * jump[2]
                };
                let difference = local + B * jump[2];
                self.modes.jump(difference);
                let before = load;
                load.normal += difference;
                self.fault.earthquake_with_load(before, load, jump);
                self.static_normal += jump[1];
            }
            Action::Sample(i) => {
                self.rates[i] = self.fault.log_rate();
                self.peak = self.peak.max(self.modes.center.abs());
                self.samples += 1;
            }
            _ => (),
        }
        self.load = load;
    }
}

fn simulate<const N: usize>(path: &[Knot], case: Case, wet: bool) -> History<N> {
    let mut h = History::new(case, wet, &path[0]);
    for pair in path.windows(2) {
        h.step(pair[1].time - pair[0].time, &pair[1]);
    }
    assert_eq!(h.samples, STEPS);
    assert!(h.rates.iter().all(|v| v.is_finite()));
    h
}

fn run<const N: usize>(path: &[Knot], case: Case) -> Value {
    let wet = simulate::<N>(path, case, true);
    let dry = simulate::<N>(path, case, false);
    json!({"with":wet.rates,"without":dry.rates,
        "min_k":wet.k_min,"max_k":wet.k_max,
        "min_n_pa":wet.fault.min_compression,"max_n_pa":wet.max_n,
        "peak_sample_difference_pa":wet.peak})
}

fn waves(field: &Value) -> Waves {
    let v: [[f64; 2]; 4] = serde_json::from_value(field.clone()).unwrap();
    v.map(|[r, i]| C::new(r, i))
}

// Suppress a constituent in all three channels before evolving any
// pressure or friction state. Prior earthquake steps stay in every run.
fn subset(forcing: &[Waves; 3], mask: usize) -> [Waves; 3] {
    forcing.map(|mut channel| {
        for (j, coefficient) in channel.iter_mut().enumerate() {
            if mask & (1 << j) == 0 {
                *coefficient = C::default();
            }
        }
        channel
    })
}

fn evaluate(row: &Value, event: &Value, study: Study) -> Value {
    let time = event["time"].as_f64().unwrap();
    let year = event["year"].as_i64().unwrap();
    assert!((time - row["time"].as_f64().unwrap()).abs() < 1e-8 && row["year"] == year);
    let normal = waves(&event["normal_pa"]);
    let mean = waves(&event["mean_pa"]);
    let extra = waves(&event["correction_pa"][3]);
    let host: Waves = std::array::from_fn(|i| -B * mean[i] + extra[i]);
    let forcing = [
        waves(&event["shear_pa"]),
        std::array::from_fn(|i| normal[i] + host[i]),
        std::array::from_fn(|i| -LOCAL_B * mean[i] - host[i]),
    ];
    let start = dates::civil(year - 10, 1, 1) as f64;
    let steps: Vec<[f64; 4]> = serde_json::from_value(row["steps"].clone()).unwrap();
    let special = state::ordered(time, year, &steps);
    if matches!(study, Study::Beats) {
        let logs: Vec<_> = (0..16)
            .map(|mask| {
                let path = state::path(start, &special, &subset(&forcing, mask), 24);
                simulate::<6>(&path, MAIN, true).rates
            })
            .collect();
        return json!({"time":time,"logs":logs});
    }
    let path = state::path(start, &special, &forcing, 24);
    let mut cases = json!({});
    cases["full"] = run::<6>(&path, MAIN);
    cases["fixed_k"] = run::<6>(
        &path,
        Case {
            sensitivity: 0.,
            ..MAIN
        },
    );
    cases["sensitive"] = run::<6>(
        &path,
        Case {
            sensitivity: 1e-5,
            ..MAIN
        },
    );
    cases["low_n"] = run::<6>(
        &path,
        Case {
            compression: 2e6,
            ..MAIN
        },
    );
    cases["normal"] = run::<6>(
        &path,
        Case {
            normal: true,
            ..MAIN
        },
    );
    cases["more_modes"] = run::<12>(&path, MAIN);
    drop(path);
    let half = state::path(start, &special, &forcing, 48);
    cases["half_hour"] = run::<6>(&half, MAIN);
    json!({"time":time,"cases":cases})
}

pub fn export(root: &Path, study: Study) -> Result<(), Error> {
    let (prior, hash) = state::inputs(root)?;
    let bytes = std::fs::read(root.join(".cache/loading/hydraulic-input.json"))?;
    let source: Value = serde_json::from_slice(&bytes)?;
    let rows = prior["targets"].as_array().unwrap();
    let targets = source["targets"].as_array().unwrap();
    if source["state_sha256"] != hash
        || source["diffusivities_m2_s"][3] != 1.
        || source["skempton"] != B
        || rows.len() != targets.len()
    {
        return Err("changed hydraulic input".into());
    }
    let workers = thread::available_parallelism().map_or(1, |n| n.get().min(8));
    let n = rows.len().div_ceil(workers);
    let results: Vec<_> = thread::scope(|scope| {
        let jobs: Vec<_> = rows
            .chunks(n)
            .zip(targets.chunks(n))
            .map(|(r, t)| {
                scope.spawn(move || {
                    r.iter()
                        .zip(t)
                        .map(|(a, b)| evaluate(a, b, study))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        jobs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let digest = |v: &[u8]| format!("{:x}", Sha256::digest(v));
    let mut output = json!({"targets":results, "input_sha256":digest(&bytes),
        "k0":K0,"storage":STORAGE,"eta":ETA,"half_width":LENGTH,"local_b":LOCAL_B});
    match study {
        Study::Hydraulics => {
            output["plan_sha256"] = json!(digest(include_bytes!("../hydraulics-plan.md")));
        }
        Study::Beats => {
            output["mask_bits"] = json!(["M2", "S2", "K1", "O1"]);
        }
    }
    serde_json::to_writer(std::io::stdout().lock(), &output)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diffusion::PERIOD_HOURS;

    #[test]
    fn masks_remove_the_whole_constituent_in_every_channel() {
        let forcing: [Waves; 3] =
            std::array::from_fn(|i| std::array::from_fn(|j| C::new(1. + i as f64, 1. + j as f64)));
        for mask in 0..16 {
            let keep = subset(&forcing, mask);
            let rest = subset(&forcing, 15 ^ mask);
            for channel in 0..3 {
                for wave in 0..4 {
                    let c = keep[channel][wave];
                    assert_eq!(c + rest[channel][wave], forcing[channel][wave]);
                    assert_eq!(c != C::default(), mask >> wave & 1 == 1);
                }
            }
        }
    }

    #[test]
    fn endpoint_masks_replay_paired_histories_including_the_prior_step() {
        let mut special = vec![(0.12, Action::Quake([800., -500., -900.]))];
        special.extend((0..STEPS).map(|i| (1. + i as f64 / 24., Action::Sample(i))));
        let forcing = [[C::new(150., -80.); 4]; 3];
        let path = state::path(0., &special, &forcing, 24);
        let paired = run::<6>(&path, MAIN);
        for (mask, key) in [(0, "without"), (15, "with")] {
            let knots = state::path(0., &special, &subset(&forcing, mask), 24);
            let rates = simulate::<6>(&knots, MAIN, true).rates;
            assert_eq!(json!(rates), paired[key]);
            assert!(rates.iter().any(|v| v.abs() > 1e-4));
        }
        assert_ne!(paired["with"], paired["without"]);
    }

    #[test]
    fn transient_relaxes_to_host_and_preserves_instant_jump() {
        let mut modes = Modes::<6>::new();
        modes.jump(1200.);
        assert_eq!(modes.center, 1200.);
        modes.advance(1e-5, K0, 0.);
        assert!((modes.center - 1200.).abs() < 1e-4);
        modes.advance(10. * 86400., K0, 0.);
        assert!(modes.center.abs() < 1e-10);
        modes.advance(86400., K0, 0.);
        assert!(modes.center.abs() < 1e-10);
    }

    #[test]
    fn harmonic_pressure_agrees_with_exact_midplane_for_all_four_waves() {
        // v = p - host. Set p_u=0, host=cos, so v is driven by -cos.
        for h in PERIOD_HOURS {
            let seconds = h * 3600.;
            let x = LENGTH * (PI * STORAGE * ETA / (seconds * K0)).sqrt();
            let expected = 1. / C::new(x, x).cosh();
            let mut modes = Modes::<12>::new();
            modes.jump(-1.);
            let phase = |i: i32| C::from_polar(1., 2. * PI * f64::from(i) / 512.);
            let mut observed = C::default();
            for i in 1..=6 * 512 {
                modes.advance(seconds / 512., K0, phase(i - 1).re - phase(i).re);
                if i > 5 * 512 {
                    observed += (phase(i).re + modes.center) * phase(i).conj() / 256.;
                }
            }
            assert!(
                (expected - observed).norm() < 2e-4,
                "{expected} vs {observed}"
            );
            assert!(observed.im < 0.);
        }
    }

    fn knot(action: Action) -> Knot {
        Knot {
            time: 0.,
            action,
            tide: Load::default(),
            mean: 0.,
        }
    }

    #[test]
    fn shock_pressure_enters_once_and_modulates_permeability() {
        let mut s = History::<6>::new(MAIN, true, &knot(Action::Grid));
        s.step(0., &knot(Action::Quake([0., -10000., -10000.])));
        assert_eq!(s.fault.pore, 5000.);
        assert_eq!(s.modes.center, 3000.);
        // Net compression increases 2 kPa, not 10 kPa or 5 kPa.
        let expected = -1200. / (0.01 * (BASE.compression + 1000.));
        assert!((s.fault.log_rate() - expected).abs() < 1e-12);
        s.step(0.02, &knot(Action::Grid));
        assert!(s.k_min < K0 && s.modes.center < 3000.);
        let mut normal = History::<6>::new(
            Case {
                normal: true,
                ..MAIN
            },
            true,
            &knot(Action::Grid),
        );
        normal.step(0., &knot(Action::Quake([0., -10000., -2000.])));
        assert!(normal.fault.log_rate().abs() < 1e-12);
    }
}
