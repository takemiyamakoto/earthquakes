//! Build locally centered contrasts before fitting. Each cell contributes
//! to four overlapping neighborhoods. Longitude wraps at the dateline.
use super::*;
use inputs::Window;

const COLS: usize = 72;
const ROWS: usize = 37;
fn nodes([lat, lon]: [f64; 2]) -> [(usize, f64); 4] {
    let x = lon.rem_euclid(360.) / 5.;
    let y = (lat + 90.) / 5.;
    let i = x.floor() as usize % COLS;
    let j = (y.floor() as usize).min(ROWS - 2);
    let (u, v) = (x.fract(), y - j as f64);
    // One common node at each pole.
    let at = |i: usize, j: usize| j * COLS + if j == 0 || j == ROWS - 1 { 0 } else { i % COLS };
    [
        (at(i, j), (1. - u) * (1. - v)),
        (at(i + 1, j), u * (1. - v)),
        (at(i, j + 1), (1. - u) * v),
        (at(i + 1, j + 1), u * v),
    ]
}

fn contrast(g: &Grid, p: &[f64], x: &mut [Row], strength: f64) {
    let mut sums = vec![([0.; D], 0.); COLS * ROWS];
    for (i, r) in x.iter().enumerate() {
        for (j, k) in nodes(g.latlon[i]) {
            let w = p[i] * k;
            sums[j].1 += w;
            for (t, v) in sums[j].0.iter_mut().zip(r) {
                *t += w * v;
            }
        }
    }
    for (i, r) in x.iter_mut().enumerate() {
        for (j, k) in nodes(g.latlon[i]) {
            if k == 0. {
                continue;
            }
            let (mean, z) = sums[j];
            for (t, v) in r.iter_mut().zip(mean) {
                *t -= strength * k * v / z;
            }
        }
        for t in r {
            assert!(t.is_finite());
            *t = t.clamp(-3., 3.);
        }
    }
}
pub(super) const LABELS: [[&str; D]; BLOCKS] = [time::LABELS, volume::LABELS, inputs::LABELS[2]];
pub(super) fn windows(g: &Grid, flat: bool, include_issue: bool) -> Result<Vec<Window>> {
    let archive = inputs::archive(g, "history.csv")?;
    let catalog = inputs::archive(g, "geometry.csv")?;
    let earlier = time::history()?;
    let issues = (2004..=if include_issue { ISSUE } else { ISSUE - 2 })
        .step_by(2)
        .collect::<Vec<_>>();
    let one = |issue: i64| -> Result<Window> {
        let arm = if flat { Arm::Fixed } else { Arm::Measured };
        let mut w = inputs::load(g, &archive, &catalog, issue, arm)?;
        w.x[0] = time::build(g, &earlier, &w);
        w.x[1] = volume::build(g, issue, flat)?;
        // Keep half of the broad temporal signal. Geometry competes only
        // for relative local weight, against a common spatial reference.
        for (j, b) in w.x.iter_mut().enumerate() {
            contrast(g, &w.stats, b, if j == 0 { 0.5 } else { 1. });
        }
        w.base = learn::reconcile(&w.stats, &w.network);
        if issue == ISSUE && !flat {
            let bytes = fs::read(root().join("public/data/frontier.bin"))?;
            let width = 4 * g.len();
            assert_eq!(bytes.len(), 4 * width);
            assert!(
                w.base
                    .iter()
                    .flat_map(|&v| (v as f32).to_le_bytes())
                    .eq(bytes[3 * width..].iter().copied()),
                "Combined is not reproduced"
            );
        }
        Ok(w)
    };
    let ws = parallel::map(&issues, |&issue| {
        one(issue).map_err(|e| format!("issue {issue}: {e}"))
    });
    Ok(ws.into_iter().collect::<std::result::Result<Vec<_>, _>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wraps_and_conserves_expected_contrast() {
        assert_eq!(nodes([20., -179.]), nodes([20., 181.]));
        let g = Grid::new(24);
        let p = normalize((1..=g.len()).map(|i| i as f64).collect());
        let mut rows: Vec<Row> = g.latlon.iter().map(|a| [a[0] / 90.; D]).collect();
        contrast(&g, &p, &mut rows, 1.);
        let sum = rows.iter().zip(&p).map(|(r, a)| a * r[0]).sum::<f64>();
        assert!(sum.abs() < 1e-10);
        let mut uniform = vec![[1.; D]; g.len()];
        contrast(&g, &p, &mut uniform, 1.);
        assert!(uniform.iter().flatten().all(|x| x.abs() < 1e-10));
    }
}
