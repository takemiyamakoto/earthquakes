//! A common activity forecast and two independently fitted spatial corrections.
//! All three use Makoto on the gradient of the conditional location likelihood.
use super::*;
use curved_patches::regress;
use serde::Serialize;

#[derive(Clone, Copy, Serialize, Default)]
pub(super) struct Fit {
    beta: [Block; 2],
    steps: usize,
    focus: f64,
}

fn cutoff(p: &[f64]) -> f64 {
    let mut q = p.to_vec();
    let k = (AREA * p.len() as f64).ceil() as usize;
    *q.select_nth_unstable_by(k - 1, |a, b| b.total_cmp(a)).1
}
fn top(p: &[f64]) -> Vec<bool> {
    // Evaluate the same Float32 maps, area budget and tie break as the globe.
    let k = (AREA * p.len() as f64).ceil() as usize;
    let mut ids: Vec<_> = (0..p.len()).collect();
    ids.select_nth_unstable_by(k - 1, |&a, &b| {
        (p[b] as f32).total_cmp(&(p[a] as f32)).then(a.cmp(&b))
    });
    let mut mask = vec![false; p.len()];
    for &i in &ids[..k] {
        mask[i] = true;
    }
    mask
}
struct Sample<'a> {
    pair: &'a Pair,
    x: &'a [Vec<Block>; 2],
    base: Vec<f64>,
}
impl Sample<'_> {
    fn predict(&self, fit: Fit) -> Vec<f64> {
        let mut p = self.base.clone();
        for (i, v) in p.iter_mut().enumerate() {
            let mut offset = 0.;
            for t in 0..2 {
                for j in 0..N {
                    offset += fit.beta[t][j] * self.x[t][i][j];
                }
            }
            *v *= offset.clamp(-2.5, 2.5).exp();
        }
        let sum = p.iter().sum::<f64>();
        for v in &mut p {
            *v /= sum;
            assert!(v.is_finite() && *v > 0.);
        }
        p
    }
    fn step(&self, fit: Fit) -> Block {
        let p = self.predict(fit);
        let cut = cutoff(&p);
        let events = self.pair.y.iter().sum::<usize>() as f64;
        assert!(self.pair.issue + 2 <= ISSUE && events > 0.);
        let mut y = Vec::with_capacity(p.len());
        let mut weights = Vec::with_capacity(p.len());
        for (&q, &count) in p.iter().zip(&self.pair.y) {
            let observed = count as f64;
            let expected = q * events;
            // Boost exposure on both sides of the cutoff. Weighting both
            // zero and nonzero cells keeps the expected residual at zero
            // for a calibrated forecast. Bound the regression response.
            let w = 0.5 * (expected + observed);
            y.push(100. * (observed - expected) / w);
            weights.push(w * (1. + fit.focus * (-0.5 * (q / cut).ln().powi(2)).exp()));
        }
        let x = &self.x[fit.steps % 2];
        let (coefs, _) =
            regress::fit(x, &y, &weights, [0.035 * events; N], 4000).expect("Makoto residual");
        coefs.map(|v| v / 100.)
    }
}

fn update(samples: &[Sample], fit: &mut Fit) {
    let steps = parallel::map(samples, |s| s.step(*fit));
    let t = fit.steps % 2;
    let rate = 0.45 / (1. + 0.04 * fit.steps as f64).sqrt();
    for j in 0..N {
        let step = steps.iter().map(|x| x[j]).sum::<f64>() / steps.len() as f64;
        fit.beta[t][j] += rate * step;
    }
    fit.steps += 1;
}

#[derive(Clone, Copy, Serialize, Default)]
struct Score {
    issue: i64,
    events: usize,
    hits: usize,
    gain: f64,
}
fn score(w: &Pair, p: &[f64]) -> Score {
    let mask = top(p);
    let events = w.y.iter().sum::<usize>();
    assert!(events > 0 && w.issue < ISSUE);
    let hits =
        w.y.iter()
            .zip(mask)
            .filter(|(_, m)| *m)
            .map(|(&y, _)| y)
            .sum();
    let gain =
        w.y.iter()
            .enumerate()
            .map(|(i, &y)| y as f64 * (p[i] / w.h[i]).ln())
            .sum::<f64>()
            / events as f64;
    Score {
        issue: w.issue,
        events,
        hits,
        gain,
    }
}
fn validate(samples: &[Sample], fit: Fit) -> Vec<Score> {
    samples
        .iter()
        .map(|s| score(s.pair, &s.predict(fit)))
        .collect()
}
fn summary(scores: &[Score]) -> Score {
    let events = scores.iter().map(|s| s.events).sum::<usize>();
    let hits = scores.iter().map(|s| s.hits).sum();
    let gain = scores.iter().map(|s| s.gain * s.events as f64).sum::<f64>() / events as f64;
    Score {
        issue: 0,
        events,
        hits,
        gain,
    }
}
#[derive(Serialize)]
struct Trial {
    steps: usize,
    focus: f64,
    by_pair: Vec<Vec<Score>>,
    total: Vec<Score>,
}
impl Trial {
    fn merit(&self) -> f64 {
        // Give both geometry arms equal voice in choosing the common schedule.
        self.total
            .iter()
            .map(|s| s.gain + 2. * s.hits as f64 / s.events as f64)
            .sum::<f64>()
            / self.total.len() as f64
    }
}
fn select(arms: &[Vec<Sample>], checkpoints: &[usize]) -> (Vec<Fit>, serde_json::Value) {
    let mut trials = vec![];
    let mut best = vec![];
    let mut index = 0;
    let mut merit = f64::NEG_INFINITY;
    for focus in [0., 3.] {
        let mut fits = vec![
            Fit {
                focus,
                ..Fit::default()
            };
            arms.len()
        ];
        for &steps in checkpoints {
            let mut by_pair = vec![];
            let mut total = vec![];
            for (arm, fit) in arms.iter().zip(&mut fits) {
                assert_eq!(arm[TRAIN - 1].pair.issue, 2014);
                while fit.steps < steps {
                    update(&arm[..TRAIN], fit);
                }
                let scores = validate(&arm[TRAIN..], *fit);
                let avg = summary(&scores);
                eprintln!(
                    "focus {focus} · {steps} updates · {} hits · {:+.6} nats/event · {:?}",
                    avg.hits,
                    avg.gain,
                    scores.iter().map(|s| s.hits).collect::<Vec<_>>()
                );
                total.push(avg);
                by_pair.push(scores);
            }
            let trial = Trial {
                steps,
                focus,
                by_pair,
                total,
            };
            if trial.merit() > merit {
                index = trials.len();
                merit = trial.merit();
                best = fits.clone();
            }
            trials.push(trial);
        }
    }
    eprintln!("selected trial {index}");
    (best, serde_json::json!({"index":index,"trials":trials}))
}
fn refit(samples: &[Sample], config: Fit) -> Fit {
    let mut fit = Fit {
        focus: config.focus,
        ..Fit::default()
    };
    for _ in 0..config.steps {
        update(samples, &mut fit);
    }
    fit
}

fn activity(pairs: &[Pair]) -> Vec<Sample<'_>> {
    pairs
        .iter()
        .map(|pair| Sample {
            pair,
            x: &pair.activity,
            base: pair.h.clone(),
        })
        .collect()
}
fn corrections<'a>(samples: &[Sample<'a>], common: Fit, arm: usize) -> Vec<Sample<'a>> {
    samples
        .iter()
        .map(|s| Sample {
            pair: s.pair,
            x: &s.pair.shape[arm],
            base: s.predict(common),
        })
        .collect()
}

pub(super) fn run(pairs: &[Pair], final_fit: bool) -> Result<()> {
    let past = &pairs[..11];
    let history: Vec<_> = past[TRAIN..].iter().map(|w| score(w, &w.h)).collect();
    let count = |ws: &[Pair]| ws.iter().map(|w| w.y.iter().sum::<usize>()).sum::<usize>();
    assert_eq!(
        (count(&past[..TRAIN]), count(&past[TRAIN..])),
        (45165, 24665)
    );
    let inputs = activity(past);
    eprintln!("Activity");
    let (base, a) = select(std::slice::from_ref(&inputs), &[8, 16, 32, 64]);
    let arms = [
        corrections(&inputs, base[0], 0),
        corrections(&inputs, base[0], 1),
    ];
    eprintln!("3D / 30 km");
    let (chosen, b) = select(&arms, &[2, 4, 8, 16, 32]);
    // This diagnostic has no vote in selecting either schedule. Give it
    // all raw depth summaries and remove every term involving a fitted shape.
    let depth = corrections(&inputs, base[0], 2);
    let depth_fit = refit(&depth[..TRAIN], chosen[0]);
    let depth_scores = validate(&depth[TRAIN..], depth_fit);
    eprintln!(
        "Without surfaces: {} hits, {:+.6} nats/event",
        summary(&depth_scores).hits,
        summary(&depth_scores).gain
    );

    let validation =
        serde_json::json!({"history":history,"activity":a,"shape":b,"withoutSurface":depth_scores});
    if !final_fit {
        fs::write(
            root().join(".cache/footprint/density-dev.json"),
            serde_json::to_vec_pretty(&validation)?,
        )?;
        return Ok(());
    }
    let common = refit(&inputs, base[0]);
    let last = activity(&pairs[11..]);
    assert_eq!(last[0].pair.issue, ISSUE);
    assert_eq!(count(&pairs[11..]), 0);
    let mut models = vec![];
    let mut maps = vec![];
    for (arm, &config) in chosen.iter().enumerate() {
        let fit = refit(&corrections(&inputs, common, arm), config);
        maps.push(corrections(&last, common, arm)[0].predict(fit));
        models.push(fit);
    }
    maps.push(last[0].predict(common));
    maps.push(last[0].base.clone());
    let depth = refit(&corrections(&inputs, common, 2), chosen[0]);
    maps.push(corrections(&last, common, 2)[0].predict(depth));
    let bytes: Vec<_> = maps
        .into_iter()
        .flatten()
        .flat_map(|q| (q as f32).to_le_bytes())
        .collect();
    let model = serde_json::json!({
        "area":AREA,"bands":240,"issue":ISSUE,"through":2025,"minimum":4.8,
        "trainingThrough":2015,"validationThrough":2023,"trainingTargetsAtIssue":0,
        "trainingEvents":45165,"validationEvents":24665,"refitEvents":count(past),
        "order":["trained","fixed","activity","history","depthOnly"],
        "features":fields::LABELS,"validation":validation,"activity":common,"shape":models,"withoutSurface":depth
    });
    let output = root().join("public/data");
    for (file, content) in [
        ("density-model.json", serde_json::to_vec_pretty(&model)?),
        ("density.bin", bytes),
    ] {
        let path = output.join(file);
        if output.join("density-lock.json").exists() {
            if fs::read(path)? != content {
                return Err(format!("{file} changed since freeze").into());
            }
        } else {
            fs::write(path, content)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ties_use_cell_order_after_conversion_to_f32() {
        let mut p = vec![1.; 100];
        p[9] += 1e-12;
        p[99] = 2.;
        let mask = top(&p);
        assert_eq!(mask.iter().filter(|&&m| m).count(), 5);
        assert!(mask[..4].iter().all(|&m| m) && mask[99] && !mask[9]);
    }
}
