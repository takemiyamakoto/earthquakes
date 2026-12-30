//! Makoto Learn sees only groups from training. It proposes a partition or
//! a chain of activations. Integer leaf values and readouts stay diagnostic.
use makoto_learn::{search, Architecture, Bounds, Config, Linear, Model, Objective, Sample, Tree};
use serde::{Deserialize, Serialize};

const D: usize = 16;
const CAP: usize = 3;
const INPUT: i64 = 512;
const TARGET: i64 = 65536;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Family {
    Geometry,
    Tree,
    Deep,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Form {
    bias: i64,
    terms: Vec<(usize, i64)>,
}

impl From<&Linear> for Form {
    fn from(linear: &Linear) -> Self {
        Self {
            bias: linear.bias,
            terms: linear
                .weights
                .iter()
                .copied()
                .enumerate()
                .filter(|&(_, w)| w != 0)
                .collect(),
        }
    }
}

impl Form {
    fn value(&self, x: &[i64]) -> i64 {
        self.terms.iter().fold(self.bias, |v, &(i, w)| v + w * x[i])
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum Node {
    Leaf {
        slot: usize,
        midpoint: i64,
    },
    Split {
        first: Form,
        second: Option<Form>,
        threshold: i64,
        left: Box<Node>,
        right: Box<Node>,
    },
}

impl Node {
    fn copy(
        tree: &Tree,
        axes: Option<&[makoto_learn::oblique::Coordinate]>,
        width: &mut usize,
    ) -> Self {
        match tree {
            Tree::Leaf(value) => {
                let slot = *width;
                *width += 1;
                Self::Leaf {
                    slot,
                    midpoint: *value,
                }
            }
            Tree::Split {
                feature,
                threshold,
                left,
                right,
            } => {
                let (first, second) = match axes {
                    Some(axes) => {
                        let c = &axes[*feature];
                        (Form::from(&c.first), c.second.as_ref().map(Form::from))
                    }
                    None => (
                        Form {
                            bias: 0,
                            terms: vec![(*feature, 1)],
                        },
                        None,
                    ),
                };
                Self::Split {
                    first,
                    second,
                    threshold: *threshold,
                    left: Box::new(Self::copy(left, axes, width)),
                    right: Box::new(Self::copy(right, axes, width)),
                }
            }
        }
    }
    fn leaf(&self, x: &[i64]) -> (usize, i64) {
        let mut n = self;
        loop {
            match n {
                Self::Leaf { slot, midpoint } => return (*slot, *midpoint),
                Self::Split {
                    first,
                    second,
                    threshold,
                    left,
                    right,
                } => {
                    let a = first.value(x);
                    let v = second.as_ref().map_or(a, |b| a.max(b.value(x)));
                    n = if v <= *threshold { left } else { right };
                }
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum Proposal {
    None,
    Partition(Node),
    Chain {
        units: Vec<Form>,
        readout: Form,
        divisor: i64,
    },
}

/// Keep even the unused depths in the audit trail. No errors guide the
/// capacity choice here. Makoto ranks the returned proposals internally.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Trial {
    capacity: usize,
    rejection: Option<String>,
    max_error: Option<u64>,
    total_error: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Basis {
    family: Family,
    input_scale: i64,
    target_scale: i64,
    groups: usize,
    trials: Vec<Trial>,
    selected_capacity: Option<usize>,
    width: usize,
    proposal: Proposal,
}

fn integer(v: f64) -> i64 {
    assert!(v.is_finite());
    (v.clamp(-4., 4.) * INPUT as f64).round() as i64
}

fn propose(kind: Family, samples: &[([f64; D], f64)]) -> makoto_learn::Search {
    // The pinned deep fitter screens at most 8192/d groups. Keep them all.
    assert!((1..=512).contains(&samples.len()));
    let rows: Vec<_> = samples
        .iter()
        .map(|(z, y)| {
            assert!((-2.0..=2.0).contains(y));
            Sample {
                x: z.map(integer).into(),
                y: (y * TARGET as f64).round() as i64,
            }
        })
        .collect();
    let architecture = match kind {
        Family::Tree => Architecture::Tree,
        Family::Geometry => Architecture::Geometry,
        Family::Deep => Architecture::Deep,
    };
    let found = search(
        &rows,
        &[Bounds {
            min: -4 * INPUT,
            max: 4 * INPUT,
        }; D],
        Bounds {
            min: -2 * TARGET,
            max: 2 * TARGET,
        },
        Config {
            architecture,
            objective: Objective::Accuracy,
            max_error: u32::MAX,
        },
    )
    .expect("bounded residual proposals");
    assert_eq!(found.refit_rows, samples.len());
    found
}

fn select(kind: Family, found: &makoto_learn::Search) -> Basis {
    let capacity = |c: &makoto_learn::Candidate| found.trials[c.trial].capacity;
    let choice = found
        .ranked
        .iter()
        .filter(|c| capacity(c) <= CAP)
        .max_by_key(|c| capacity(c));
    let mut width = 0;
    let proposal = match choice.map(|c| &c.model) {
        None => Proposal::None,
        Some(Model::Geometry { coordinates, tree }) => {
            Proposal::Partition(Node::copy(tree, Some(coordinates), &mut width))
        }
        Some(Model::Tree(tree)) => Proposal::Partition(Node::copy(tree, None, &mut width)),
        Some(Model::Deep {
            layers,
            readout,
            divisor,
        }) => {
            width = layers.len();
            assert!((2..=CAP).contains(&width));
            let units = layers
                .iter()
                .enumerate()
                .map(|(i, layer)| {
                    assert_eq!(layer.len(), 1);
                    assert_eq!(layer[0].weights.len(), D + i);
                    Form::from(&layer[0])
                })
                .collect();
            Proposal::Chain {
                units,
                readout: Form::from(readout),
                divisor: *divisor,
            }
        }
        _ => unreachable!("search restricted to one architecture"),
    };
    // A single leaf is a constant. Do not give the rate fit an extra intercept.
    if width == 1 {
        width = 0;
    }
    assert!(width <= 1 << CAP);
    Basis {
        family: kind,
        input_scale: INPUT,
        target_scale: TARGET,
        groups: found.refit_rows,
        trials: found
            .trials
            .iter()
            .map(|t| Trial {
                capacity: t.capacity,
                rejection: t.rejection.map(String::from),
                max_error: t.score.map(|s| s.max_error),
                total_error: t.score.map(|s| s.total_error),
            })
            .collect(),
        selected_capacity: choice.map(capacity),
        width,
        proposal,
    }
}

pub fn discover(kind: Family, samples: &[([f64; D], f64)]) -> Basis {
    select(kind, &propose(kind, samples))
}

impl Basis {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn eval(&self, z: &[f64; D], out: &mut [f64]) {
        if self.width == 0 {
            return;
        }
        let out = &mut out[..self.width];
        let mut x = [0; D + CAP];
        for (slot, &v) in x.iter_mut().zip(z) {
            *slot = integer(v);
        }
        match &self.proposal {
            Proposal::Partition(tree) => {
                out.fill(0.);
                out[tree.leaf(&x).0] = 1.;
            }
            Proposal::Chain { units, .. } => {
                for (j, unit) in units.iter().enumerate() {
                    x[D + j] = unit.value(&x).max(0);
                    out[j] = x[D + j] as f64 / self.input_scale as f64;
                }
            }
            Proposal::None => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<([f64; D], f64)> {
        (0..512)
            .map(|n| {
                let mut z = [0.; D];
                z[0] = ((n % 16) as f64 - 7.5) / 4.;
                z[1] = (((n / 16) % 16) as f64 - 7.5) / 4.;
                z[2] = ((n / 256) as f64 - 0.5) * 2.;
                let y = 0.7 * (z[0] - z[1]).abs().max(z[2]) - 1.;
                (z, y)
            })
            .collect()
    }

    #[test]
    fn refitted_partitions_and_chains_match_makoto() {
        let samples = fixture();
        for kind in [Family::Geometry, Family::Tree, Family::Deep] {
            let mut result = propose(kind, &samples);
            let basis = select(kind, &result);
            assert!(basis.width() > 1);
            let depth = basis.selected_capacity.unwrap();
            assert!(depth <= CAP);
            assert!(result.ranked.iter().all(|c| {
                let d = result.trials[c.trial].capacity;
                d > CAP || d <= depth
            }));
            result.ranked.reverse();
            let bytes = serde_json::to_vec(&basis).unwrap();
            assert_eq!(bytes, serde_json::to_vec(&select(kind, &result)).unwrap());
            let b: Basis = serde_json::from_slice(&bytes).unwrap();
            let model = &result
                .ranked
                .iter()
                .find(|c| result.trials[c.trial].capacity == depth)
                .unwrap()
                .model;
            let mut probes = samples.iter().map(|(z, _)| *z).collect::<Vec<_>>();
            probes.extend([
                [4.; D],
                [-4.; D],
                [0.5 / INPUT as f64; D],
                [-1.51 / INPUT as f64; D],
            ]);
            for z in probes {
                let mut out = [f64::NAN; 9];
                b.eval(&z, &mut out);
                assert!(out[b.width()].is_nan());
                let values = &out[..b.width()];
                assert!(values.iter().all(|x| x.is_finite() && *x >= 0.));
                let mut x = z.map(integer).to_vec();
                let bounds = Bounds {
                    min: -2 * TARGET,
                    max: 2 * TARGET,
                };
                let expected = model.predict(&x, bounds).unwrap();
                let raw = match &b.proposal {
                    Proposal::Partition(node) => {
                        let (slot, midpoint) = node.leaf(&x);
                        assert_eq!(values.iter().sum::<f64>(), 1.);
                        assert_eq!(values[slot], 1.);
                        midpoint
                    }
                    Proposal::Chain {
                        readout, divisor, ..
                    } => {
                        x.extend(values.iter().map(|v| (v * INPUT as f64) as i64));
                        readout.value(&x) / divisor
                    }
                    Proposal::None => unreachable!(),
                };
                assert_eq!(raw.clamp(bounds.min, bounds.max), expected);
            }
        }
    }

    #[test]
    fn constant_response_adds_no_column() {
        for kind in [Family::Geometry, Family::Tree, Family::Deep] {
            let b = discover(kind, &[([0.; D], 0.); 32]);
            assert_eq!(b.width(), 0);
            b.eval(&[0.; D], &mut []);
        }
    }

    #[test]
    fn equality_is_left_and_fold_is_a_maximum() {
        let node = Node::Split {
            first: Form {
                bias: 0,
                terms: vec![(0, 1), (1, -1)],
            },
            second: Some(Form {
                bias: 0,
                terms: vec![(0, -1), (1, 1)],
            }),
            threshold: 5,
            left: Box::new(Node::Leaf {
                slot: 0,
                midpoint: -7,
            }),
            right: Box::new(Node::Leaf {
                slot: 1,
                midpoint: 8,
            }),
        };
        for row in [[4, 9], [9, 4], [0, 0]] {
            assert_eq!(node.leaf(&row), (0, -7));
        }
        for row in [[3, 9], [9, 3]] {
            assert_eq!(node.leaf(&row), (1, 8));
        }
        assert_eq!(integer(-0.5 / INPUT as f64), -1);
        assert_eq!(integer(8.), 4 * INPUT);
    }

    #[test]
    fn saved_scale_keeps_a_zero_input_on_the_cut() {
        // 2004 development, 30-day background, first CART, feature 6.
        // An adjacent f64 for the scale changes the leaf of a zero input.
        let values = [
            -0.33268147030646766_f64,
            0.41621793230647364,
            0.7992963408926466,
        ];
        let [center, sd, cut]: [f64; 3] =
            serde_json::from_slice(&serde_json::to_vec(&values).unwrap()).unwrap();
        assert_eq!(values, [center, sd, cut]);
        assert_eq!(-center / sd, cut);
        assert!(-center / sd.next_down() > cut);
    }
}
