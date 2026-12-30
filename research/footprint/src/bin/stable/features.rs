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
pub(super) const LABELS: [[&str; D]; 4] = [
    time::LABELS,
    marks::LABELS,
    inputs::LABELS[2],
    shape::LABELS,
];
pub(super) struct Packet {
    pub w: Window,
    pub smooth: Vec<Row>,
}

impl Packet {
    pub fn data(&self, block: usize) -> &[Row] {
        if block == BLOCKS {
            &self.smooth
        } else {
            &self.w.x[block]
        }
    }
}

pub(super) fn windows(g: &Grid, flat: bool, marked: &[Vec<Row>]) -> Result<Vec<Packet>> {
    let archive = inputs::archive(g, "history.csv")?;
    let catalog = inputs::archive(g, "geometry.csv")?;
    let earlier = time::history()?;
    let issues = (0..marked.len()).collect::<Vec<_>>();
    let one = |j: usize| -> Result<Packet> {
        let issue = 2004 + 2 * j as i64;
        let mut w = inputs::load(
            g,
            &archive,
            &catalog,
            issue,
            if flat { Arm::Fixed } else { Arm::Measured },
        )?;
        w.x[0] = time::build(g, &earlier, &w);
        w.x[1].clone_from(&marked[j]);
        for (b, x) in w.x.iter_mut().enumerate() {
            contrast(g, &w.stats, x, [0.5, 0.5, 1.][b]);
        }
        let mut smooth = shape::build(g, &w, flat)?;
        contrast(g, &w.stats, &mut smooth, 1.);
        w.base = learn::reconcile(&w.stats, &w.network);
        if issue == ISSUE && !flat {
            let old = fs::read(root().join("public/data/frontier.bin"))?;
            assert!(
                w.base
                    .iter()
                    .flat_map(|&v| (v as f32).to_le_bytes())
                    .eq(old[12 * g.len()..].iter().copied()),
                "Combined changed"
            );
        }
        Ok(Packet { w, smooth })
    };
    let result = parallel::map(&issues, |&j| one(j).map_err(|e| format!("pair {j}: {e}")));
    Ok(result
        .into_iter()
        .collect::<std::result::Result<Vec<_>, _>>()?)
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
