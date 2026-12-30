//! Four-dimensional grouped search for occurrence and excess counts.
//! Adapted from the previous two-input directions program in reliability-next.
//! The Python learner fits all selected terms simultaneously on individual cells.

use makoto_learn::{search, Architecture, Bounds, Config, Linear, Model, Objective, Sample, Tree};
use serde_json::{json, Value};
use std::{error::Error, io};

const SCALE: i64 = 512;
const LABEL: i64 = 65_536;
const CAP: usize = 3;
const MIN_LEAF: usize = 6;
const IN: Bounds = Bounds {
    min: -4 * SCALE,
    max: 4 * SCALE,
};
const OUT: Bounds = Bounds {
    min: -2 * LABEL,
    max: 2 * LABEL,
};

fn rows(data: &[[f64; 5]]) -> Result<Vec<Sample>, String> {
    if !(16..=256).contains(&data.len()) {
        return Err("expected 16–256 groups in each search".into());
    }
    data.iter()
        .enumerate()
        .map(|(i, &[x, z, u, v, y])| {
            if !(x.abs() <= 4. && z.abs() <= 4. && u.abs() <= 4. && v.abs() <= 4. && y.abs() <= 2.)
            {
                return Err(format!("group {i} outside input or response bounds"));
            }
            Ok(Sample {
                x: [x, z, u, v]
                    .map(|v| (v * SCALE as f64).round() as i64)
                    .into(),
                y: (y * LABEL as f64).round() as i64,
            })
        })
        .collect()
}

fn selected(data: &[Sample], architecture: Architecture) -> Result<Option<Model>, String> {
    let result = search(
        data,
        &[IN; 4],
        OUT,
        Config {
            architecture,
            objective: Objective::Accuracy,
            max_error: u32::MAX,
        },
    )?;
    assert_eq!(result.refit_rows, data.len());
    let trial = |j: usize| result.trials[j].capacity;
    Ok(result
        .ranked
        .into_iter()
        .filter(|c| trial(c.trial) <= CAP)
        .max_by_key(|c| trial(c.trial))
        .map(|c| c.model))
}

// The raw integer activations divided by SCALE remain dyadic rationals.
// Padding lets a simple sequential decoder handle both architectures.
fn form(f: &Linear, n: usize) -> Value {
    assert!(f.weights.len() <= n);
    let mut w = f.weights.clone();
    w.resize(n, 0);
    json!({"w":w,"b":f.bias as f64 / SCALE as f64})
}

fn slot(next: &mut usize) -> Value {
    let i = *next;
    *next += 1;
    json!(i)
}

fn geometric(tree: &Tree, axes: &[makoto_learn::oblique::Coordinate], next: &mut usize) -> Value {
    match tree {
        Tree::Leaf(_) => slot(next),
        Tree::Split {
            feature,
            threshold,
            left,
            right,
        } => {
            let axis = &axes[*feature];
            let left = geometric(left, axes, next);
            let right = geometric(right, axes, next);
            json!({"a":form(&axis.first,4), "b":axis.second.as_ref().map(|b|form(b,4)),
                 "cut": *threshold as f64 / SCALE as f64,"left":left,"right":right})
        }
    }
}

fn export(model: Option<&Model>, architecture: Architecture) -> Value {
    match model {
        Some(Model::Relu { hidden, .. }) => {
            let units: Vec<_> = hidden
                .iter()
                .enumerate()
                .map(|(i, (h, _))| form(h, i + 4))
                .collect();
            json!({"units":units})
        }
        Some(Model::Deep { layers, .. }) => {
            let units: Vec<_> = layers
                .iter()
                .enumerate()
                .map(|(i, layer)| {
                    assert_eq!(layer.len(), 1);
                    form(&layer[0], i + 4)
                })
                .collect();
            json!({"units":units})
        }
        Some(Model::Geometry { coordinates, tree }) => {
            let mut n = 0;
            let root = geometric(tree, coordinates, &mut n);
            tree_basis(root, n)
        }
        None if architecture == Architecture::Geometry => json!({"tree":null}),
        None => json!({"units":[]}),
        _ => unreachable!("requested only ReLU, Deep and Geometry"),
    }
}

fn tree_basis(root: Value, leaves: usize) -> Value {
    json!({"tree":(leaves>1).then_some(root)})
}

// Least-squares CART. For a fixed parent the gain is proportional to
// (n*left_sum - left_n*total)^2 / (left_n*right_n). Compare as exact
// rational numbers. Counts <=256 and |label|<=2^17 keep products in i128.
fn cart(rows: &[Sample], mut ids: Vec<usize>, depth: usize, next: &mut usize) -> Value {
    let n = ids.len();
    if depth == 0 || n < 2 * MIN_LEAF {
        return slot(next);
    }
    let sum: i128 = ids.iter().map(|&i| rows[i].y as i128).sum();
    let mut best = (0_i128, 1_i128);
    let mut chosen = None;
    for axis in 0..4 {
        ids.sort_unstable_by_key(|&i| (rows[i].x[axis], i));
        let mut left = 0_i128;
        for j in 1..=n - MIN_LEAF {
            left += rows[ids[j - 1]].y as i128;
            let a = rows[ids[j - 1]].x[axis];
            let b = rows[ids[j]].x[axis];
            if j < MIN_LEAF || a == b {
                continue;
            }
            let num = (left * n as i128 - sum * j as i128).pow(2);
            let den = (j * (n - j)) as i128;
            if num * best.1 > best.0 * den {
                best = (num, den);
                chosen = Some((axis, a + b));
            }
        }
    }
    let Some((axis, cut2)) = chosen else {
        return slot(next);
    };
    let (l, r) = ids.into_iter().partition(|&i| 2 * rows[i].x[axis] <= cut2);
    let left = cart(rows, l, depth - 1, next);
    let right = cart(rows, r, depth - 1, next);
    let mut w = [0; 4];
    w[axis] = 1;
    json!({"a":{"w":w,"b":0.0}, "b":null, "cut":cut2 as f64/(2*SCALE) as f64, "left":left,"right":right})
}

fn fit(data: &[[f64; 5]]) -> Result<Value, String> {
    let r = rows(data)?;
    let choose = |a| selected(&r, a).map(|m| export(m.as_ref(), a));
    let relu = choose(Architecture::Relu)?;
    let deep = choose(Architecture::Deep)?;
    let geometry = choose(Architecture::Geometry)?;
    let mut n = 0;
    let root = cart(&r, (0..r.len()).collect(), CAP, &mut n);
    Ok(json!({"relu":relu,"deep":deep,"geometry":geometry,"cart":tree_basis(root,n)}))
}

fn main() -> Result<(), Box<dyn Error>> {
    let inp: Vec<Vec<[f64; 5]>> = serde_json::from_reader(io::stdin().lock())?;
    let batch = inp
        .iter()
        .enumerate()
        .map(|(i, d)| fit(d).map_err(|e| format!("batch {i}: {e}")))
        .collect::<Result<Vec<_>, _>>()?;
    serde_json::to_writer(io::stdout().lock(), &batch)?;
    println!();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<[f64; 5]> {
        (0..256)
            .map(|i| {
                let x = ((i % 16) as f64 - 7.5) / 4.;
                let y = ((i / 16) as f64 - 7.5) / 4.;
                [x, y, (x - y) * 0.25, x * y, 0.7 * (x - y).abs().max(y) - 1.]
            })
            .collect()
    }

    #[test]
    fn finite_bounds_and_half_steps() {
        let mut v = vec![[0.5 / 512., -0.5 / 512., 0., 0., -0.5 / 65536.]; 16];
        let r = rows(&v).unwrap();
        assert_eq!(r[0].x, [1, -1, 0, 0]);
        assert_eq!(r[0].y, -1);
        assert!(rows(&v[1..]).is_err());
        assert!(rows(&[[0.; 5]; 257]).is_err());
        v[6] = [-4., 4., -1., 3., -2.];
        assert!(rows(&v).is_ok());
        for bad in [
            [f64::NAN, 0., 0., 0., 0.],
            [0., 0., 4.001, 0., 0.],
            [0., 0., 0., 0., -2.001],
        ] {
            v[6] = bad;
            assert!(rows(&v).is_err());
        }
    }

    fn eval(rule: &Value, x: &[f64]) -> f64 {
        let w = rule["w"].as_array().unwrap();
        assert_eq!(w.len(), x.len());
        w.iter()
            .zip(x)
            .fold(rule["b"].as_f64().unwrap(), |s, (a, b)| {
                s + a.as_f64().unwrap() * b
            })
    }
    fn route(tree: &Value, x: &[f64]) -> usize {
        if let Some(n) = tree.as_u64() {
            return n as usize;
        }
        let mut score = eval(&tree["a"], x);
        if !tree["b"].is_null() {
            score = score.max(eval(&tree["b"], x));
        }
        let child = if score <= tree["cut"].as_f64().unwrap() {
            "left"
        } else {
            "right"
        };
        route(&tree[child], x)
    }
    fn raw(readout: &Linear, x: &[i64]) -> i64 {
        assert_eq!(x.len(), readout.weights.len());
        readout
            .weights
            .iter()
            .zip(x)
            .fold(readout.bias, |s, (a, b)| s + a * b)
    }

    #[test]
    fn activations_reproduce_makoto_integer_predictions() {
        let r = rows(&fixture()).unwrap();
        for a in [Architecture::Relu, Architecture::Deep] {
            let m = selected(&r, a).unwrap().unwrap();
            let b = export(Some(&m), a);
            let units = b["units"].as_array().unwrap();
            assert!((1..=CAP).contains(&units.len()));
            let extra = [
                vec![2048, -2048, 0, 0],
                vec![-2048, 2048, 1, -1],
                vec![0; 4],
                vec![1; 4],
            ];
            for xi in r.iter().map(|s| &s.x).chain(&extra) {
                let mut x: Vec<_> = xi.iter().map(|&v| v as f64 / SCALE as f64).collect();
                for u in units {
                    x.push(eval(u, &x).max(0.));
                }
                let values: Vec<_> = x.iter().map(|v| (v * SCALE as f64) as i64).collect();
                let result = match &m {
                    Model::Relu {
                        linear,
                        hidden,
                        divisor,
                    } => {
                        for (u, _) in hidden {
                            assert_eq!(u.weights.len(), 4);
                        }
                        let mut total = raw(linear, xi);
                        for ((_, w), v) in hidden.iter().zip(&values[4..]) {
                            total += w * v
                        }
                        total / divisor
                    }
                    Model::Deep {
                        readout, divisor, ..
                    } => raw(readout, &values) / divisor,
                    _ => unreachable!(),
                };
                assert_eq!(result.clamp(OUT.min, OUT.max), m.predict(xi, OUT).unwrap());
            }
        }
    }
    fn leaves(tree: &Tree, y: &mut Vec<i64>) {
        match tree {
            Tree::Leaf(v) => y.push(*v),
            Tree::Split { left, right, .. } => {
                leaves(left, y);
                leaves(right, y);
            }
        }
    }

    #[test]
    fn folded_routes_match_makoto() {
        let r = rows(&fixture()).unwrap();
        let m = selected(&r, Architecture::Geometry).unwrap().unwrap();
        let tree = &export(Some(&m), Architecture::Geometry)["tree"];
        let mut y = vec![];
        if let Model::Geometry { tree, .. } = &m {
            leaves(tree, &mut y);
        }
        assert!((2..=1 << CAP).contains(&y.len()));
        assert!(!tree["b"].is_null());
        for i in (-2048..=2048).step_by(64) {
            for j in (-2048..=2048).step_by(64) {
                let input = [i, j, (i - j) / 4, 0];
                let x = input.map(|v| v as f64 / SCALE as f64);
                assert_eq!(y[route(tree, &x)], m.predict(&input, OUT).unwrap());
            }
        }
    }

    #[test]
    fn cart_respects_ties_minimum_support_and_boundary() {
        let mut v = vec![[0., 0., 0., 0., -2.]; 16];
        v[10..].fill([0., 0., 0., 1., 2.]);
        let out = fit(&v).unwrap();
        let tree = &out["cart"]["tree"];
        assert_eq!(tree["cut"], 0.5);
        assert_eq!(route(tree, &[4., 0., 0., 0.5]), 0);
        assert_eq!(route(tree, &[4., 0., 0., 0.5 + 1. / 512.]), 1);
        v[10] = v[0];
        assert!(fit(&v).unwrap()["cart"]["tree"].is_null());
    }

    #[test]
    fn no_constant_terms_and_replay_is_deterministic() {
        let mut r = fixture();
        assert_eq!(fit(&r).unwrap(), fit(&r).unwrap());
        for row in &mut r {
            row[4] = 0.1;
        }
        assert_eq!(
            fit(&r).unwrap(),
            json!({"cart":{"tree":null},"geometry":{"tree":null},"deep":{"units":[]},"relu":{"units":[]}})
        );
    }
}
