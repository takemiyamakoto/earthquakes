//! Extra control for the active bearing correction. Each input depends on
//! earlier horizontal activity and the known start. Use the same seven
//! 16-column experts as the geometry model in terms of width and count.
//! The caller adds the cutoff expert and holds distance probabilities fixed.
use crate::{
    hierarchy::X,
    inputs::{self, Matrix, RINGS},
    sequences::{self, Case, N},
    Event,
};

// All, sharp, persistent, recent and M4.8+ intensity contrasts. The last
// four fields were supplied as differences from all activity. Recover the
// corresponding contrasts, subject to the original feature clipping, and
// center each inside its own ring. A radial gradient alone gives no bearing.
fn contrasts(case: &Case) -> [[f32; 5]; N] {
    assert_eq!(case.features.len(), N);
    let mut result: [[f32; 5]; N] = std::array::from_fn(|i| {
        let [_, _, _, a, sharp, large, recent, persistent] = case.features[i];
        [a, a + sharp, a + persistent, a + recent, a + large]
    });
    for w in RINGS.windows(2) {
        let rows = &mut result[w[0]..w[1]];
        for j in 0..5 {
            let mean = rows.iter().map(|r| f64::from(r[j])).sum::<f64>() / rows.len() as f64;
            for row in &mut *rows {
                row[j] -= mean as f32;
            }
        }
    }
    result
}

// Each pair of coordinates is used only through a dot product with a
// fitted historical moment. There is no free compass direction.
fn basis([east, north]: [f32; 2]) -> [f32; 4] {
    let radius = east.hypot(north);
    let (x, y) = (east / radius, north / radius);
    [x, y, x * x - y * y, 2. * x * y]
}

fn blocks(f: impl Fn(usize) -> [f32; 4]) -> X {
    let mut out = [0.; 16];
    for (j, row) in out.chunks_exact_mut(4).enumerate() {
        row.copy_from_slice(&f(j));
    }
    out
}

pub fn features(cases: &[Case], targets: &[Event]) -> Matrix {
    let offsets = sequences::offsets();
    let angles: Vec<_> = offsets.iter().copied().map(basis).collect();
    let mut out: Matrix = (0..7)
        .map(|_| Vec::with_capacity(cases.len() * N))
        .collect();
    for case in cases {
        let mag = (targets[case.source].mag as f32 - 5.5).clamp(-1., 2.);
        let x = contrasts(case);
        // Equal-area tile averages over the ring and over the entire cap.
        // First harmonics capture one-sided activity, second harmonics a
        // line through the start with either end equally favored.
        let mut moments = [[[0.; 4]; 4]; 6];
        let mut power = [[0_f32; 4]; 5];
        for (i, angle) in angles.iter().enumerate() {
            let ring = inputs::ring(i);
            let n = (RINGS[ring + 1] - RINGS[ring]) as f32;
            for k in 0..4 {
                power[ring][k] += x[i][k].powi(2) / n;
                for (j, &b) in angle.iter().enumerate() {
                    let value = x[i][k] * b;
                    moments[ring][k][j] += value / n;
                    moments[5][k][j] += value / N as f32;
                }
            }
        }
        for (i, angle) in angles.iter().enumerate() {
            let ring = inputs::ring(i);
            let start = RINGS[ring];
            let len = RINGS[ring + 1] - start;
            let neighbor = |step| x[start + (i - start + step) % len];
            let opposite = neighbor(len / 2);
            let left = neighbor(len - 1);
            let right = neighbor(1);
            let [a, sharp, persistent, recent, large] = x[i];
            let [e, n] = offsets[i];
            let radius = e.hypot(n) / 50. - 1.;
            out[0].push([
                a,
                sharp,
                persistent,
                recent,
                large,
                sharp - a,
                persistent - a,
                recent - a,
                large - a,
                a.abs(),
                sharp.abs(),
                persistent.abs(),
                recent.abs(),
                large.abs(),
                (sharp - a).abs(),
                (recent - persistent).abs(),
            ]);
            out[1].push(blocks(|k| {
                let v = x[i][k];
                let smooth = 0.5 * (left[k] + right[k]);
                [
                    v - opposite[k],
                    v - smooth,
                    smooth - opposite[k],
                    v - left[k].max(right[k]),
                ]
            }));
            for (order, head) in out[2..4].iter_mut().enumerate() {
                let j = 2 * order;
                head.push(blocks(|k| {
                    let project = |b: [f32; 4]| b[j] * angle[j] + b[j + 1] * angle[j + 1];
                    let local = project(moments[ring][k]);
                    let global = project(moments[5][k]);
                    [local, global, mag * global, radius * local]
                }));
            }
            out[4].push(blocks(|k| {
                let v = x[i][k];
                [v * mag, v * radius, v * mag * radius, v * mag.abs()]
            }));
            out[5].push(blocks(|k| {
                // Ring contrast, distinct from a count of reporting stations
                // or events. Shrink changes in nearly uniform rings.
                let v = x[i][k];
                let rms = power[ring][k].sqrt();
                let scaled = v / (0.25 + rms);
                [scaled, v * rms, scaled * radius, scaled * mag]
            }));
            out[6].push(blocks(|k| {
                let v = x[i][k];
                [
                    v * large,
                    v * (sharp - a),
                    v * (recent - persistent),
                    v * (large - a).abs(),
                ]
            }));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (Case, Event) {
        let case = Case {
            cell: 0,
            sector: 0,
            year: 2012,
            source: 0,
            target: 1,
            label: 1,
            features: vec![[0.; 8]; N],
            origin: [0.; 2],
            offsets: vec![],
        };
        let start = Event {
            year: 2012,
            time: 0.,
            lat: 0.,
            lon: 0.,
            depth: None,
            mag: 6.,
            independent: true,
        };
        (case, start)
    }

    #[test]
    fn zero_support_or_radial_activity_has_no_bearing() {
        let (mut case, start) = fixture();
        for activity in [0., 0.125] {
            for (i, row) in case.features.iter_mut().enumerate() {
                *row = [activity * inputs::ring(i) as f32; 8];
            }
            let x = features(std::slice::from_ref(&case), std::slice::from_ref(&start));
            assert_eq!(x.len(), 7);
            assert!(x.iter().all(|v| v.len() == N));
            assert!(x.iter().flatten().flatten().all(|&v| v == 0.));
        }
    }

    #[test]
    fn successor_and_depth_never_enter_horizontal_contrasts() {
        let (mut case, mut start) = fixture();
        case.features[40][3] = 1.;
        let before = features(std::slice::from_ref(&case), std::slice::from_ref(&start));
        start.depth = Some(590.);
        case.label = N - 1;
        case.target = usize::MAX;
        let after = features(&[case], &[start]);
        assert_eq!(before, after);
        assert!(before
            .iter()
            .all(|expert| expert.iter().flatten().any(|v| v.abs() > 0.)));
    }

    #[test]
    fn half_turn_rotates_all_seven_experts_together() {
        let (mut case, start) = fixture();
        case.features[1][3] = 1.;
        case.features[40][6] = 2.;
        let before = features(std::slice::from_ref(&case), std::slice::from_ref(&start));
        for w in RINGS.windows(2) {
            case.features[w[0]..w[1]].rotate_left((w[1] - w[0]) / 2);
        }
        let mut after = features(&[case], &[start]);
        for rows in &mut after {
            for w in RINGS.windows(2) {
                rows[w[0]..w[1]].rotate_left((w[1] - w[0]) / 2);
            }
        }
        for (a, b) in before
            .iter()
            .flatten()
            .flatten()
            .zip(after.iter().flatten().flatten())
        {
            assert!((a - b).abs() < 1e-6);
        }
    }
}
