//! A graph z(x,y) over each group's east/north chart. The pooled surface gives
//! one depth from position alone. The optional pair models separate depth bands
//! in the training cloud. Choosing the closest band requires a measured depth
//! and is never a valid way to score a prediction on a new earthquake.

use crate::{geometry::Frame, Event};
use makoto_learn::{search, Architecture, Bounds, Config, Model, Objective, Sample};
use serde::Serialize;

pub type Coefficients = [f64; 6];

#[derive(Debug, Serialize)]
pub struct Surface {
    pub pooled: Coefficients,
    pub sheets: Vec<Sheet>,
}

#[derive(Debug, Serialize)]
pub struct Sheet {
    pub coef: Coefficients,
    pub n: usize,
    pub center: [f64; 2],
    /// Principal RMS spreads in km and major axis angle from east in radians.
    pub spread: [f64; 3],
}

pub fn depth(coef: &Coefficients, [x, y]: [f64; 2]) -> f64 {
    let [a, b, c, d, e, f] = *coef;
    a + x * (b + d * x + e * y) + y * (c + f * y)
}

#[derive(Clone, Copy)]
struct Reading {
    xy: [f64; 2],
    z: f64,
}

fn support(rows: &[Reading]) -> ([f64; 2], [f64; 3]) {
    let n = rows.len() as f64;
    let center = [0, 1].map(|i| rows.iter().map(|r| r.xy[i]).sum::<f64>() / n);
    let (mut xx, mut xy, mut yy) = (0., 0., 0.);
    for r in rows {
        let (x, y) = (r.xy[0] - center[0], r.xy[1] - center[1]);
        xx += x * x;
        xy += x * y;
        yy += y * y;
    }
    let delta = (xx - yy).hypot(2. * xy);
    let major = ((xx + yy + delta) / (2. * n)).sqrt();
    let minor = ((xx + yy - delta).max(0.) / (2. * n)).sqrt();
    (center, [major, minor, (2. * xy).atan2(xx - yy) / 2.])
}

fn lifted(r: Reading, center: [f64; 2], scale: f64) -> Sample {
    let x = (r.xy[0] - center[0]) / scale;
    let y = (r.xy[1] - center[1]) / scale;
    Sample {
        x: [x, y, x * x, x * y, y * y]
            .map(|v| (v * 1000.).round() as i64)
            .to_vec(),
        y: (r.z * 1000.).round() as i64,
    }
}

/// Paired pseudo-observations at the feature means have zero covariance
/// with depth and add a diagonal penalty to the learner's normal equations.
/// Penalize quadratic terms more strongly than slopes in thin point clouds.
fn ridge(rows: &mut Vec<Sample>) {
    let n = rows.len() as f64;
    let avg = |sum: i64| (sum as f64 / n).round() as i64;
    let center = Sample {
        x: (0..5)
            .map(|i| avg(rows.iter().map(|r| r.x[i]).sum()))
            .collect(),
        y: avg(rows.iter().map(|r| r.y).sum()),
    };
    for (i, lambda) in [0.001, 0.001, 0.005, 0.005, 0.005].into_iter().enumerate() {
        let offset = (1000. * (lambda * n / 2.).sqrt()).round() as i64;
        for sign in [-1, 1] {
            let mut sample = center.clone();
            sample.x[i] += sign * offset;
            rows.push(sample);
        }
    }
}

fn sheet(rows: &[Reading]) -> Result<Sheet, String> {
    let (center, spread) = support(rows);
    let scale = spread[0].hypot(spread[1]).max(40.);
    // Reserve ten of Makoto's 4096 refit slots for regularization. For larger
    // catalogs, take evenly spaced indices in the supplied chronological order.
    let n = rows.len().min(4086);
    let mut samples: Vec<_> = (0..n)
        .map(|i| lifted(rows[i * rows.len() / n], center, scale))
        .collect();
    ridge(&mut samples);
    let bounds: [Bounds; 5] = std::array::from_fn(|i| Bounds {
        min: samples.iter().map(|r| r.x[i]).min().unwrap(),
        max: samples.iter().map(|r| r.x[i]).max().unwrap(),
    });
    let fit = search(
        &samples,
        &bounds,
        Bounds {
            min: 0,
            max: 700000,
        },
        Config {
            architecture: Architecture::Affine,
            objective: Objective::Accuracy,
            max_error: u32::MAX,
        },
    )?;
    let Some(Model::Affine { linear, divisor }) = fit.ranked.into_iter().next().map(|c| c.model)
    else {
        return Err(format!("No quadratic fit: {:?}", fit.trials));
    };

    // A normalized feature unit and a km of depth both equal 1000 integer
    // units. Expand the translated quadratic back into the common node frame.
    let [cx, cy] = center;
    let w = |i: usize| linear.weights[i] as f64 / divisor as f64;
    let [d, e, f] = [2, 3, 4].map(|i| w(i) / scale.powi(2));
    let b = w(0) / scale - 2. * d * cx - e * cy;
    let c = w(1) / scale - e * cx - 2. * f * cy;
    let mut coef = [0., b, c, d, e, f];
    // As for the original planes, use the upper median of residuals for
    // the intercept, including all actual observations and no ridge rows.
    let mut residuals: Vec<_> = rows.iter().map(|r| r.z - depth(&coef, r.xy)).collect();
    coef[0] = *residuals
        .select_nth_unstable_by(rows.len() / 2, f64::total_cmp)
        .1;
    Ok(Sheet {
        coef,
        n: rows.len(),
        center,
        spread,
    })
}

fn error(curve: &Sheet, r: &Reading) -> f64 {
    (r.z - depth(&curve.coef, r.xy)).abs()
}

/// Hard assignment and alternating Makoto refits. Multiple starts let the
/// labels swap above and below each other across the chart. No ordering of
/// the fitted depths is imposed.
fn separate(rows: &[Reading], pooled: &Sheet) -> Result<Option<[Sheet; 2]>, String> {
    let n = rows.len() as f64;
    let min = 24.max(rows.len().div_ceil(20));
    let pooled_mae = rows.iter().map(|r| error(pooled, r)).sum::<f64>() / n;
    if rows.len() < 2 * min || pooled_mae <= 5. {
        return Ok(None);
    }
    // These are descriptive training reconstruction thresholds. A second
    // sheet costs six coefficients and a latent assignment for every event.
    let mut best_mae = (pooled_mae * 0.55).min(pooled_mae - 5.);
    let mut best = None;
    for seed in 0..4 {
        let mut labels: Vec<bool> = rows
            .iter()
            .map(|r| {
                let above = r.z > depth(&pooled.coef, r.xy);
                match seed {
                    0 => r.z >= 70.,
                    1 => above,
                    i => above ^ (r.xy[i - 2] < pooled.center[i - 2]),
                }
            })
            .collect();
        for _ in 0..8 {
            let mut groups = [Vec::new(), Vec::new()];
            for (&r, &label) in rows.iter().zip(&labels) {
                groups[label as usize].push(r);
            }
            if groups.iter().any(|g| g.len() < min || support(g).1[1] < 5.) {
                break;
            }
            let pair = [sheet(&groups[0])?, sheet(&groups[1])?];
            let mut total = 0.;
            let mut changed = false;
            for (r, label) in rows.iter().zip(&mut labels) {
                let a = error(&pair[0], r);
                let b = error(&pair[1], r);
                total += if *label { b } else { a };
                if a != b && *label != (b < a) {
                    *label = !*label;
                    changed = true;
                }
            }
            if total / n < best_mae {
                best = Some(pair);
                best_mae = total / n;
            }
            if !changed {
                break;
            }
        }
    }
    Ok(best)
}

fn readings(frame: &Frame, events: &[&Event]) -> Result<Vec<Reading>, String> {
    if events.is_empty() {
        return Err("No observations for surface fit".into());
    }
    let rows: Vec<_> = events
        .iter()
        .map(|e| Reading {
            xy: frame.xy(e.point),
            z: e.depth,
        })
        .collect();
    Ok(rows)
}

pub fn pooled(frame: &Frame, events: &[&Event]) -> Result<Coefficients, String> {
    Ok(sheet(&readings(frame, events)?)?.coef)
}

pub fn fit(frame: &Frame, events: &[&Event]) -> Result<Surface, String> {
    let rows = readings(frame, events)?;
    let full = sheet(&rows)?;
    let pooled = full.coef;
    let sheets = match separate(&rows, &full)? {
        Some([a, b]) => vec![a, b],
        None => vec![full],
    };
    Ok(Surface { pooled, sheets })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::unit;

    fn grid() -> impl Iterator<Item = [f64; 2]> {
        (-5..=5).flat_map(|i| (-5..=5).map(move |j| [20. * i as f64, 20. * j as f64]))
    }

    #[test]
    fn lifted_fit_recovers_an_off_center_saddle_in_km() {
        let expected = [180., 0.2, -0.1, 0.001, 0.002, -0.001];
        let rows: Vec<_> = grid()
            .map(|[x, y]| {
                let xy = [x + 80., y - 30.];
                Reading {
                    xy,
                    z: depth(&expected, xy),
                }
            })
            .collect();
        let fitted = sheet(&rows).unwrap();
        assert_eq!(fitted.center, [80., -30.]);
        for xy in [[12., -0.5], [57., 20.], [148., -107.]] {
            assert!((depth(&fitted.coef, xy) - depth(&expected, xy)).abs() < 1.);
        }
        assert!(separate(&rows, &fitted).unwrap().is_none());
    }

    #[test]
    fn two_latent_sheets_can_swap_depth_order() {
        let rows: Vec<_> = grid()
            .flat_map(|[x, y]| {
                [-0.5, 0.5].map(|slope| Reading {
                    xy: [x, y],
                    z: 200. + slope * x + 0.001 * y * y,
                })
            })
            .collect();
        let pooled = sheet(&rows).unwrap();
        let [a, b] = separate(&rows, &pooled).unwrap().unwrap();
        assert_eq!(a.n + b.n, rows.len());
        let gap = |x| depth(&a.coef, [x, 0.]) - depth(&b.coef, [x, 0.]);
        assert!(gap(100.) * gap(-100.) < 0.);
        assert!(gap(0.).abs() < 1.);
        assert!((gap(100.).abs() - 100.).abs() < 2.);
        for sheet in [a, b] {
            assert!((depth(&sheet.coef, [0., 100.]) - 210.).abs() < 1.);
        }
    }

    #[test]
    fn sparse_and_collocated_rows_do_not_invent_a_second_sheet() {
        let point = unit(5., 179.99);
        let frame = Frame::new(point);
        let single = Event { point, depth: 10. };
        let other = Event { point, depth: 100. };
        assert!(fit(&frame, &[]).is_err());
        let first = fit(&frame, &[&single]).unwrap();
        assert_eq!(first.sheets.len(), 1);
        assert_eq!(depth(&first.pooled, [0., 0.]), 10.);
        let mut events = vec![&single; 60];
        events.extend(vec![&other; 50]);
        let full = fit(&frame, &events).unwrap();
        assert_eq!(full.sheets.len(), 1);
        assert_eq!(full.sheets[0].coef, full.pooled);
        assert_eq!(full.pooled, [10., 0., 0., 0., 0., 0.]);
    }

    #[test]
    fn depth_returns_raw_value_even_outside_display_bounds() {
        let coef = [200., 1., 0., 0., 0., 0.];
        assert_eq!(depth(&coef, [-300., 0.]), -100.);
        assert_eq!(depth(&coef, [800., 0.]), 1000.);
    }
}
