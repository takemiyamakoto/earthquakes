//! Read one JSON array of weighted regressions. Each output row starts with
//! the intercept, followed by coefficients in the input feature order.
use curved_patches::regress;
use serde::Deserialize;
use std::io::{self, Read};

const D: usize = 12;
const SCALE: f64 = 100.;
type Model = [f64; D + 1];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    x: Vec<[f64; D]>,
    y: Vec<f64>,
    w: Vec<f64>,
    ridge: f64,
}

fn fit(mut job: Job) -> Result<Model, String> {
    if job.x.len() != job.w.len() || job.y.len() != job.w.len() {
        return Err("x, y and w must have equal lengths".into());
    }
    let total: f64 = job.w.iter().sum();
    if !total.is_finite() || total <= 0. || job.w.iter().any(|&w| w < 0.) {
        return Err("weights must be nonnegative with a positive finite sum".into());
    }
    let penalty = job.ridge * total;
    if job.ridge < 0. || !penalty.is_finite() {
        return Err("ridge must give a finite nonnegative penalty".into());
    }
    for y in &mut job.y {
        *y *= SCALE;
    }
    let (coef, intercept) = regress::fit(&job.x, &job.y, &job.w, [penalty; D], 4000)?;
    let mut model = [intercept / SCALE; D + 1];
    model[1..].copy_from_slice(&coef.map(|v| v / SCALE));
    if !model.iter().all(|v| v.is_finite()) {
        return Err("nonfinite regression output".into());
    }
    Ok(model)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    io::stdin().read_to_end(&mut bytes)?;
    let jobs: Vec<Job> = serde_json::from_slice(&bytes)?;
    drop(bytes);
    let models: Result<Vec<_>, _> = jobs
        .into_iter()
        .enumerate()
        .map(|(i, job)| fit(job).map_err(|e| format!("job {i}: {e}")))
        .collect();
    serde_json::to_writer(io::stdout().lock(), &models?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(ridge: f64) -> Job {
        // Twelve orthogonal, centered columns with unit variance.
        let x: Vec<[f64; D]> = (0..16)
            .map(|i| {
                std::array::from_fn(|j| {
                    if (i & (j + 1)).count_ones().is_multiple_of(2) {
                        1.
                    } else {
                        -1.
                    }
                })
            })
            .collect();
        let y = x.iter().map(|r| 0.75 - 0.5 * r[0] + 0.25 * r[11]).collect();
        Job {
            x,
            y,
            w: vec![3.; 16],
            ridge,
        }
    }

    #[test]
    fn recovers_intercept_and_order_with_weight_scaled_ridge() {
        for ridge in [0., 1.] {
            let mut input = job(ridge);
            input.x.push([2.; D]);
            input.y.push(10.);
            input.w.push(0.);
            let model = fit(input).unwrap();
            let shrink = 1. / (1. + ridge);
            assert!((model[0] - 0.75).abs() < 1e-6);
            assert!((model[1] + 0.5 * shrink).abs() < 1e-4);
            assert!(model[2..D].iter().all(|b| b.abs() < 1e-4));
            assert!((model[D] - 0.25 * shrink).abs() < 1e-4);
        }
        assert_eq!(fit(job(0.1)).unwrap(), fit(job(0.1)).unwrap());
    }

    #[test]
    fn rejects_invalid_jobs() {
        assert!(serde_json::from_str::<Job>(r#"{"x":[[1]],"w":[1],"y":[0],"ridge":0}"#).is_err());
        assert!(fit(job(-1.)).is_err());
        let mut input = job(0.);
        input.w[0] = -1.;
        assert!(fit(input).is_err());
        let mut input = job(0.);
        input.w.fill(0.);
        assert!(fit(input).is_err());
        let mut input = job(0.);
        input.y.pop();
        assert!(fit(input).is_err());
    }
}
