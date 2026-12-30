//! Replay the frozen Density training schedule on each expanding prefix.
//! The original code is locked. Keep the two update formulas in step and
//! compare the final maps byte-for-byte before accepting the cache.
use super::*;
use curved_patches::regress;

#[derive(Clone, Copy, Serialize, Default)]
pub(super) struct Fit {
    beta: [Block; 2],
    steps: usize,
    focus: f64,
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

fn packet(pairs: &[Pair], end: usize) -> Packet {
    let w = &pairs[end];
    assert!(pairs[..end]
        .iter()
        .all(|p| p.issue + 2 <= w.issue && p.y.iter().sum::<usize>() > 0));
    let samples = activity(&pairs[..=end]);
    let (past, last) = samples.split_at(end);
    let spec = |steps| Fit {
        steps,
        focus: 3.,
        ..Fit::default()
    };
    let base = refit(past, spec(64));
    let baseline = last[0].predict(base);
    let mut maps = vec![];
    for arm in 0..4 {
        let s: Vec<_> = past
            .iter()
            .zip(&pairs[..end])
            .map(|(p, q)| Sample {
                pair: q,
                x: &q.shape[arm],
                base: p.predict(base),
            })
            .collect();
        let fit = refit(&s, spec(32));
        maps.push(corrections(last, base, arm)[0].predict(fit));
    }
    let [geometry, flat, stats, flat_stats]: [Vec<f64>; 4] = maps.try_into().unwrap();
    let maps = [geometry, baseline, stats, flat, flat_stats]
        .map(|v| v.into_iter().map(|x| x as f32).collect());
    let activity = (0..w.h.len())
        .map(|i| {
            let a = w.activity[1][i];
            [a[7], a[6], a[5], a[0], a[8], a[9]].map(|v| v as f32)
        })
        .collect();
    let context = std::array::from_fn(|j| {
        (0..w.h.len())
            .map(|i| {
                let x = w.shape[j][0][i];
                let y = w.shape[j][1][i];
                [y[0], y[2], y[5], x[4], x[6], x[7], x[8], x[11]].map(|v| v as f32)
            })
            .collect()
    });
    Packet {
        issue: w.issue,
        pairs: end,
        through: w.issue - 1,
        maps,
        activity,
        context,
        counts: w.y.clone(),
    }
}
pub(super) fn prepare(grid: &Grid) -> Result<()> {
    let events = fields::load()?;
    let issues: Vec<_> = (2002..=ISSUE).step_by(2).collect();
    let pairs = parallel::map(&issues, |&i| read(grid, &events, i).unwrap());
    fs::create_dir_all(path(ISSUE).parent().unwrap())?;
    for end in 1..pairs.len() {
        let w = packet(&pairs, end);
        if w.issue == ISSUE {
            let density = fs::read(root().join("public/data/density.bin"))?;
            let width = grid.len() * 4;
            for (i, j) in [0, 2, 4, 1].into_iter().enumerate() {
                assert!(
                    w.maps[i]
                        .iter()
                        .flat_map(|v| v.to_le_bytes())
                        .eq(density[j * width..(j + 1) * width].iter().copied()),
                    "Density forecast {j} mismatch"
                );
            }
        }
        fs::write(path(w.issue), serde_json::to_vec(&w)?)?;
        eprintln!(
            "Saved {} forecasts fitted on {} earlier pairs",
            w.issue, w.pairs
        );
    }
    Ok(())
}
