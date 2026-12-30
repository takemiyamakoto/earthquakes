//! Learn local softmax weights by projecting the derivative of the spatial
//! forecast score through the actual mixture, including its normalization.
use super::*;
use context::Window;
use curved_patches::regress;

type Triple = [f64; 3];
const TEMP: f64 = 0.3;
#[derive(Default, Clone, Copy, Serialize)]
pub(super) struct Gate {
    pub(super) slopes: [Block; 3],
    pub(super) bias: Triple,
    pub without: bool,
    pub global: bool,
    pub steps: usize,
    pub focus: f64,
}

fn softmax(mut v: Triple, without: bool) -> Triple {
    let start = usize::from(without);
    let max = v[start..].iter().copied().fold(f64::NEG_INFINITY, f64::max);
    for (j, a) in v.iter_mut().enumerate() {
        *a = if j < start { 0. } else { (*a - max).exp() };
    }
    let sum = v.iter().sum::<f64>();
    v.map(|w| w / sum)
}
fn mix(p: Triple, w: Triple) -> f64 {
    p.iter().zip(w).map(|(q, v)| q * v).sum()
}

pub(super) struct Forecast {
    pub p: Vec<f64>,
    pub weights: Vec<Triple>,
}
impl Gate {
    fn weights(&self, x: &Block) -> Triple {
        let logits = std::array::from_fn(|j| {
            self.bias[j]
                + self.slopes[j]
                    .iter()
                    .zip(x)
                    .map(|(a, b)| a * b)
                    .sum::<f64>()
        });
        softmax(logits, self.without)
    }
    pub fn predict(&self, w: &Window) -> Forecast {
        let weights: Vec<_> = w.x.iter().map(|x| self.weights(x)).collect();
        let mut p: Vec<_> = w.p.iter().zip(&weights).map(|(&q, &a)| mix(q, a)).collect();
        let z = p.iter().sum::<f64>();
        for v in &mut p {
            *v /= z;
            assert!(*v > 0. && v.is_finite());
        }
        Forecast { p, weights }
    }
}

// Derivative wrt log unnormalized mass. Smooth the area cut only while
// training. A moving cutoff must preserve the same total selected area.
fn residuals(p: &[f64], y: &[usize], focus: f64) -> Vec<f64> {
    let n = y.iter().sum::<usize>() as f64;
    let mut g: Vec<_> = p.iter().zip(y).map(|(&q, &k)| k as f64 - n * q).collect();
    if focus == 0. {
        return g;
    }
    let goal = (p.len() as f64 * AREA).ceil();
    let mut cut = cutoff(p).ln();
    let a: Vec<_> = p.iter().map(|v| v.powf(1. / TEMP)).collect();
    let mut slope = vec![0.; p.len()];
    let mut center = 0.;
    for _ in 0..25 {
        let mut total = 0.;
        let mut sum = 0.;
        let mut hits = 0.;
        let b = (cut / TEMP).exp();
        for (i, &v) in a.iter().enumerate() {
            let s = v / (v + b);
            total += s;
            slope[i] = s * (1. - s) / TEMP;
            sum += slope[i];
            hits += slope[i] * y[i].min(3) as f64;
        }
        center = hits / sum;
        if (total - goal).abs() < 1e-7 {
            break;
        }
        cut += ((total - goal) / sum).clamp(-2., 2.);
    }
    for (i, r) in g.iter_mut().enumerate() {
        *r += focus * slope[i] * (y[i].min(3) as f64 - center);
    }
    g
}
fn log_derivative(p: Triple, w: Triple) -> Triple {
    let q = mix(p, w);
    std::array::from_fn(|j| w[j] * (p[j] / q - 1.))
}

fn project(w: &Window, gate: Gate) -> Gate {
    assert!(w.issue + 2 <= ISSUE && w.events > 0);
    let f = gate.predict(w);
    let n = w.events as f64;
    let g = residuals(&f.p, &w.y, gate.focus);
    let mut weights = Vec::with_capacity(g.len());
    let mut response: [Vec<f64>; 3] = std::array::from_fn(|_| Vec::with_capacity(g.len()));
    for (i, &v) in g.iter().enumerate() {
        let d = log_derivative(w.p[i], f.weights[i]);
        let mass = (n * f.p[i] + w.y[i] as f64) * 0.5;
        weights.push(mass);
        for j in 0..3 {
            response[j].push(1000. * v * d[j] / mass);
        }
    }
    let mut result = Gate::default();
    for j in usize::from(gate.without)..3 {
        if gate.global {
            result.bias[j] = g
                .iter()
                .enumerate()
                .map(|(i, &v)| v * log_derivative(w.p[i], f.weights[i])[j])
                .sum::<f64>()
                / n;
        } else {
            let (m, b) = regress::fit(&w.x, &response[j], &weights, [0.04 * n; N], 4000)
                .expect("Makoto mixture gate");
            result.slopes[j] = m.map(|v| v / 1000.);
            result.bias[j] = b / 1000.;
        }
    }
    result
}

pub(super) fn update(train: &[Window], gate: &mut Gate) {
    let directions = parallel::map(train, |w| project(w, *gate));
    let rate = 40. / (1. + 0.2 * gate.steps as f64).sqrt() / train.len() as f64;
    for j in usize::from(gate.without)..3 {
        // Limit each step in coefficient space and shrink toward equal weights.
        let b = directions.iter().map(|d| d.bias[j]).sum::<f64>() * rate;
        let step: Block =
            std::array::from_fn(|i| directions.iter().map(|d| d.slopes[j][i]).sum::<f64>() * rate);
        let norm = (b * b + step.iter().map(|v| v * v).sum::<f64>()).sqrt();
        let scale = 0.6 / norm.max(0.6);
        gate.bias[j] = 0.99 * gate.bias[j] + b * scale;
        for i in 0..N {
            gate.slopes[j][i] = 0.99 * gate.slopes[j][i] + step[i] * scale;
        }
    }
    gate.steps += 1;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn log_gradient_includes_every_other_expert() {
        let q = [0.02, 0.04, 0.03];
        let x = [0.2, -0.5, 0.4];
        for without in [true, false] {
            let d = log_derivative(q, softmax(x, without));
            for j in 0..3 {
                let f = |step| {
                    let mut a = x;
                    a[j] += step;
                    mix(q, softmax(a, without)).ln()
                };
                assert!((d[j] - (f(1e-6) - f(-1e-6)) / 2e-6).abs() < 1e-8);
            }
            assert!(d.iter().sum::<f64>().abs() < 1e-14);
        }
    }
    #[test]
    fn no_shape_and_large_logits() {
        assert_eq!(softmax([1e6, 500., 500.], true), [0., 0.5, 0.5]);
        assert_eq!(softmax([1e6; 3], false), [1. / 3.; 3]);
    }
    #[test]
    fn score_gradient_is_invariant_to_global_rescaling() {
        let p = vec![0.01; 100];
        let mut y = vec![0; 100];
        y[90] = 26;
        y[70] = 1;
        let g = residuals(&p, &y, 1.);
        assert!(g.iter().sum::<f64>().abs() < 1e-8);
        assert!(g[2] < 0. && g[70] > 0. && g[90] > 25.);
    }
}
