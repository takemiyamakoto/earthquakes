use crate::{geometry::Frame, Event};
use makoto_learn::{search, Architecture, Bounds, Config, Model, Objective, Sample};
use serde::Serialize;

const XY: Bounds = Bounds {
    min: -20100,
    max: 20100,
};
const DEPTH: Bounds = Bounds { min: 0, max: 7000 };

#[derive(Serialize, Debug)]
pub struct Plane {
    pub weights: [i64; 2],
    pub bias: i64,
    pub divisor: i64,
}

pub fn median(mut values: Vec<i64>) -> i64 {
    let mid = values.len() / 2;
    *values.select_nth_unstable(mid).1
}

impl Plane {
    pub fn fit(frame: &Frame, events: &[&Event]) -> Result<Self, String> {
        let rows: Vec<_> = events
            .iter()
            .map(|e| Sample {
                x: frame.xy(e.point).map(|v| v.round() as i64).to_vec(),
                y: (e.depth * 10.).round() as i64,
            })
            .collect();
        let fit = search(
            &rows,
            &[XY; 2],
            DEPTH,
            Config {
                architecture: Architecture::Affine,
                objective: Objective::Accuracy,
                max_error: u32::MAX,
            },
        )?;
        let Some(Model::Affine { linear, divisor }) =
            fit.ranked.into_iter().next().map(|c| c.model)
        else {
            return Err(format!("No affine fit: {:?}", fit.trials));
        };
        let weights = [linear.weights[0], linear.weights[1]];
        // Makoto's intercept optimizes worst-case error. Recenter its learned
        // slopes at the median residual for the long-tailed depth observations.
        let bias = median(
            rows.iter()
                .map(|r| {
                    r.y * divisor + (divisor - 1) / 2 - weights[0] * r.x[0] - weights[1] * r.x[1]
                })
                .collect(),
        );
        Ok(Self {
            weights,
            bias,
            divisor,
        })
    }

    pub fn predict(&self, xy: [f64; 2]) -> f64 {
        let [x, y] = xy.map(|v| v.round() as i64);
        let numerator = self.bias + self.weights[0] * x + self.weights[1] * y;
        (numerator / self.divisor).clamp(DEPTH.min, DEPTH.max) as f64 / 10.
    }
}
