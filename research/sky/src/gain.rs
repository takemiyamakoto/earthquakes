//! How much better one forecast does than another, with two ranges.
use crate::grid::Grid;
use crate::trial::Spot;
use curved_patches::rng::Rng;

// The next function is copied from ../../next/src/trial.rs without a change,
// because that file cannot be included alone. A test compares the two.

/// Gain in log score per event of counts `a` over counts `b`, for windows in
/// step with `spots`. Ranges resample areas 1,100 km across by quarter. Each
/// holds its earthquakes and the difference in expected counts.
pub fn gain(grid: &Grid, spots: &[&[Spot]], a: &[&[f64]], b: &[&[f64]]) -> (usize, f64, [f64; 2]) {
    let wide = Grid::new(18);
    let mut sums: std::collections::BTreeMap<usize, [f64; 2]> = Default::default();
    for ((spots, a), b) in spots.iter().zip(a).zip(b) {
        for ((s, a), b) in spots.iter().zip(*a).zip(*b) {
            let [lat, lon] = grid.latlon[s.cell];
            let v = sums
                .entry(wide.index(lat, lon) + 10_000 * (s.issue / 91.3125) as usize)
                .or_default();
            if s.event.is_some() {
                v[0] += (a / b).ln();
                v[1] += 1.;
            } else {
                v[0] -= s.mass * (a - b);
            }
        }
    }
    let blocks: Vec<[f64; 2]> = sums.into_values().collect();
    let n: f64 = blocks.iter().map(|b| b[1]).sum();
    let mean = blocks.iter().map(|b| b[0]).sum::<f64>() / n;
    let mut rng = Rng::new(3);
    let mut found: Vec<f64> = (0..2000)
        .map(|_| {
            let (mut g, mut m) = (0., 0.);
            for _ in 0..blocks.len() {
                let b = blocks[rng.below(blocks.len())];
                g += b[0];
                m += b[1];
            }
            g / m
        })
        .collect();
    found.sort_by(f64::total_cmp);
    (n as usize, mean, [found[50], found[1949]])
}

/// The gain of each quarter of the whole Earth, and its earthquakes.
fn quarters(spots: &[&[Spot]], a: &[&[f64]], b: &[&[f64]]) -> Vec<[f64; 2]> {
    let mut sums: std::collections::BTreeMap<usize, [f64; 2]> = Default::default();
    for ((spots, a), b) in spots.iter().zip(a).zip(b) {
        for ((s, a), b) in spots.iter().zip(*a).zip(*b) {
            let v = sums.entry((s.issue / 91.3125) as usize).or_default();
            if s.event.is_some() {
                v[0] += (a / b).ln();
                v[1] += 1.;
            } else {
                v[0] -= s.mass * (a - b);
            }
        }
    }
    sums.into_values().collect()
}

/// A gain in nats per event with its two 95% ranges.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Gain {
    pub n: usize,
    pub gain: f64,
    /// Resampling areas 1,100 km across by quarter, as in ../next.
    pub areas: [f64; 2],
    /// Resampling whole quarters of the whole Earth, because most signals are
    /// the same everywhere at one time.
    pub quarters: [f64; 2],
}

impl Gain {
    pub fn new(grid: &Grid, spots: &[&[Spot]], a: &[&[f64]], b: &[&[f64]]) -> Self {
        let (n, gain, areas) = gain(grid, spots, a, b);
        let blocks = quarters(spots, a, b);
        // The same draws as above, from other blocks.
        let mut rng = Rng::new(3);
        let mut found: Vec<f64> = (0..2000)
            .map(|_| {
                let (mut g, mut m) = (0., 0.);
                for _ in 0..blocks.len() {
                    let b = blocks[rng.below(blocks.len())];
                    g += b[0];
                    m += b[1];
                }
                g / m
            })
            .collect();
        found.sort_by(f64::total_cmp);
        Self {
            n,
            gain,
            areas,
            quarters: [found[50], found[1949]],
        }
    }
    /// The end of the wider range on each side. The rule goes by the lower one.
    pub fn range(&self) -> [f64; 2] {
        [
            self.areas[0].min(self.quarters[0]),
            self.areas[1].max(self.quarters[1]),
        ]
    }
    pub fn show(&self) -> String {
        format!(
            "{:+.5} areas [{:+.5}, {:+.5}] quarters [{:+.5}, {:+.5}]",
            self.gain, self.areas[0], self.areas[1], self.quarters[0], self.quarters[1]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text of the function in a source file.
    fn text(source: &str) -> &str {
        let from = source.find("/// Gain in log score per event").unwrap();
        let end = source[from..].find("\n}\n").unwrap();
        &source[from..from + end]
    }

    #[test]
    fn the_copied_function_is_the_original() {
        let theirs = text(include_str!("../../next/src/trial.rs"));
        assert!(theirs.len() > 1000 && theirs.contains("Rng::new(3)"));
        assert_eq!(text(include_str!("gain.rs")), theirs);
    }

    #[test]
    fn whole_quarters_give_a_wider_range_when_the_whole_earth_errs_together() {
        let grid = Grid::new(40);
        let mut rng = Rng::new(4);
        let (mut spots, mut a, mut b) = (vec![], vec![], vec![]);
        for q in 0..40 {
            // In each quarter the whole Earth is busy or quiet, and the forecast
            // is high or low, whether or not it should be.
            let busy = if rng.unit() < 0.5 { 0.4 } else { 0.6 };
            let high = if rng.unit() < 0.5 { 0.1_f64 } else { -0.1 };
            for i in 0..2000 {
                let event = (rng.unit() < busy).then_some(i);
                spots.push(Spot {
                    cell: rng.below(grid.len()),
                    issue: (91.3125 * f64::from(q) + 50.).floor(),
                    event,
                    mass: if event.is_some() { 0. } else { 1. },
                    live: 1.,
                    folded: 1.,
                });
                a.push(high.exp());
                b.push(1.);
            }
        }
        let g = Gain::new(&grid, &[&spots], &[&a], &[&b]);
        let first = gain(&grid, &[&spots], &[&a], &[&b]);
        assert_eq!((g.n, g.gain, g.areas), first);
        assert_eq!(g.n, spots.iter().filter(|s| s.event.is_some()).count());
        let width = |r: [f64; 2]| r[1] - r[0];
        assert!(width(g.quarters) > 3. * width(g.areas), "{}", g.show());
        assert_eq!(g.range(), g.quarters);
        // By hand: the sum of logs less the extra expected events.
        let by_hand: f64 = (0..spots.len())
            .map(|i| {
                if spots[i].event.is_some() {
                    a[i].ln()
                } else {
                    1. - a[i]
                }
            })
            .sum::<f64>()
            / g.n as f64;
        assert!((g.gain - by_hand).abs() < 1e-12);
        // Nothing gained over itself.
        let none = Gain::new(&grid, &[&spots], &[&a], &[&a]);
        assert_eq!((none.gain, none.quarters), (0., [0., 0.]));
    }
}
