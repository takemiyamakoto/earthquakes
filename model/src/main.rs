mod geometry;
mod plane;
mod surface;
use geometry::{latlon, nearest, split, unit, Frame, Point};
use plane::{median, Plane};
use serde::{Deserialize, Serialize};
use std::{error::Error, fs, path::Path};

const CALIBRATION_START: &str = "2021-01-01";
const TEST_START: &str = "2024-01-01";
const BRANCHES: [usize; 3] = [18, 5, 4];
const MIN_TRAIN: usize = 40;

#[derive(Deserialize)]
struct Record {
    time: String,
    latitude: f64,
    longitude: f64,
    depth: f64,
}

#[derive(Clone)]
struct Event {
    point: Point,
    depth: f64,
}

#[derive(Serialize, Default, Clone, Copy)]
struct Errors {
    n: usize,
    plane: f64,
    curve: f64,
    median: f64,
}

impl Errors {
    fn score(&mut self, truth: f64, estimate: f64, curve: f64, baseline: f64) {
        self.n += 1;
        self.curve += (truth - curve).abs();
        self.plane += (truth - estimate).abs();
        self.median += (truth - baseline).abs();
    }
    fn add(&mut self, other: Errors) {
        self.n += other.n;
        self.plane += other.plane;
        self.curve += other.curve;
        self.median += other.median;
    }
    fn mean(self) -> Self {
        let denom = self.n.max(1) as f64;
        Self {
            n: self.n,
            plane: self.plane / denom,
            curve: self.curve / denom,
            median: self.median / denom,
        }
    }
}

#[derive(Serialize)]
struct Node {
    center: [f64; 2],
    spread: [f64; 3],
    train: usize,
    at_ten: usize,
    plane: Plane,
    surface: surface::Surface,
    without_ten: Option<Plane>,
    curve_without_ten: Option<surface::Coefficients>,
    test: Errors,
    children: Vec<Node>,
}

#[derive(Default, Serialize)]
struct Sensitivity {
    n: usize,
    refit: f64,
    original: f64,
    curve_refit: f64,
    curve_original: f64,
}

#[derive(Default, Serialize)]
struct Level {
    count: usize,
    test: Errors,
    // On the exact same non-10 km test events, compare normal and refitted surfaces.
    sensitivity: Sensitivity,
}

fn build(train: &[&Event], test: &[&Event], levels: &mut [Level]) -> Result<Vec<Node>, String> {
    if levels.is_empty() {
        return Ok(vec![]);
    }
    let k = BRANCHES[BRANCHES.len() - levels.len()];
    let groups = split(train, k, MIN_TRAIN);
    let centers: Vec<_> = groups.iter().map(|g| g.0).collect();
    let mut held = vec![vec![]; centers.len()];
    for &e in test {
        held[nearest(&centers, e.point)].push(e);
    }
    let mut nodes = vec![];
    for ((center, events), later) in groups.into_iter().zip(held) {
        let frame = Frame::new(center);
        let plane = Plane::fit(&frame, &events)?;
        let surface = surface::fit(&frame, &events)?;
        let baseline = median(
            events
                .iter()
                .map(|e| (e.depth * 10.).round() as i64)
                .collect(),
        ) as f64
            / 10.;
        let non_ten: Vec<_> = events.iter().copied().filter(|e| e.depth != 10.).collect();
        let (alt, alt_curve) = if non_ten.len() >= MIN_TRAIN {
            (
                Some(Plane::fit(&frame, &non_ten)?),
                Some(surface::pooled(&frame, &non_ten)?),
            )
        } else {
            (None, None)
        };
        let mut errors = Errors::default();
        for event in &later {
            let xy = frame.xy(event.point);
            let estimate = plane.predict(xy);
            // Score one pooled surface. Choosing the closest of two fits by
            // observed depth would leak the outcome into its own estimate.
            let curve = surface::depth(&surface.pooled, xy).clamp(0., 700.);
            errors.score(event.depth, estimate, curve, baseline);
            if let (Some(other), Some(other_curve)) = (&alt, &alt_curve) {
                if event.depth != 10. {
                    let comparison = &mut levels[0].sensitivity;
                    comparison.n += 1;
                    let refit = surface::depth(other_curve, xy).clamp(0., 700.);
                    comparison.curve_refit += (event.depth - refit).abs();
                    comparison.curve_original += (event.depth - curve).abs();
                    comparison.refit += (event.depth - other.predict(xy)).abs();
                    comparison.original += (event.depth - estimate).abs();
                }
            }
        }
        levels[0].count += 1;
        levels[0].test.add(errors);
        nodes.push(Node {
            center: latlon(center),
            spread: frame.footprint(&events),
            train: events.len(),
            at_ten: events.len() - non_ten.len(),
            plane,
            surface,
            without_ten: alt,
            curve_without_ten: alt_curve,
            test: errors.mean(),
            children: build(&events, &later, &mut levels[1..])?,
        });
    }
    Ok(nodes)
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("data/catalog.meta.json"))?)?;
    let mut reader = csv::Reader::from_path(root.join("data/catalog.csv"))?;
    let (mut train, mut test, mut early) = (vec![], vec![], vec![]);
    for row in reader.deserialize::<Record>() {
        let Record {
            time,
            latitude,
            longitude,
            depth,
        } = row?;
        if !(-90.0..=90.).contains(&latitude)
            || !(-180.0..=180.).contains(&longitude)
            || !(0.0..=700.).contains(&depth)
        {
            return Err("Invalid location or depth".into());
        }
        let event = Event {
            point: unit(latitude, longitude),
            depth,
        };
        if time.as_str() < CALIBRATION_START {
            early.push(event.clone());
        }
        if time.as_str() < TEST_START {
            train.push(event)
        } else {
            test.push(event)
        }
    }
    if early.iter().filter(|event| event.depth != 10.).count() < MIN_TRAIN || test.is_empty() {
        return Err("Need both training and held-out data".into());
    }
    // Freeze a separate fit *before* estimating the occurrence model.
    // These nodes have no test scores, so their test.n is always zero.
    let frozen = build(
        &early.iter().collect::<Vec<_>>(),
        &[],
        &mut <[Level; BRANCHES.len()]>::default(),
    )?;
    let frozen_no_ten = build(
        &early
            .iter()
            .filter(|event| event.depth != 10.)
            .collect::<Vec<_>>(),
        &[],
        &mut <[Level; BRANCHES.len()]>::default(),
    )?;
    let early_model = serde_json::json!({
        "catalog": manifest["sha256"],
        "test_start": CALIBRATION_START,
        "train": early.len(),
        "nodes": frozen,
        "nodes_no_ten": frozen_no_ten,
    });
    println!(
        "Occurrence geometry frozen at {} events through 2020",
        early.len()
    );
    let mut levels: [Level; BRANCHES.len()] = Default::default();
    let nodes = build(
        &train.iter().collect::<Vec<_>>(),
        &test.iter().collect::<Vec<_>>(),
        &mut levels,
    )?;
    let baseline = median(
        train
            .iter()
            .map(|e| (e.depth * 10.).round() as i64)
            .collect(),
    ) as f64
        / 10.;
    let global_mae =
        test.iter().map(|e| (e.depth - baseline).abs()).sum::<f64>() / test.len() as f64;
    println!(
        "Training {} · held out {} · global median MAE {global_mae:.2} km",
        train.len(),
        test.len()
    );
    for level in &mut levels {
        level.test = level.test.mean();
        let n = level.sensitivity.n.max(1) as f64;
        level.sensitivity.curve_refit /= n;
        level.sensitivity.curve_original /= n;
        level.sensitivity.refit /= n;
        level.sensitivity.original /= n;
        assert_eq!(level.test.n, test.len());
        println!(
            "{} groups · depth MAE in km · curved {:.2} · plane {:.2} · median {:.2}",
            level.count, level.test.curve, level.test.plane, level.test.median
        );
        println!(
            "Excluding 10 km · curve {:.2} vs original {:.2} · plane {:.2} vs original {:.2} km (n={})",
            level.sensitivity.curve_refit, level.sensitivity.curve_original,
            level.sensitivity.refit, level.sensitivity.original, level.sensitivity.n
        );
    }
    fs::write(
        root.join("public/data/early.json"),
        serde_json::to_string(&early_model)? + "\n",
    )?;
    let model = serde_json::json!({
        "catalog": manifest["sha256"],
        "test_start": TEST_START,
        "train": train.len(),
        "test": test.len(),
        "global_mae": global_mae,
        "min_train": MIN_TRAIN,
        "branches": BRANCHES,
        "radius_km": geometry::RADIUS,
        "levels": levels,
        "nodes": nodes,
    });
    fs::write(
        root.join("public/data/model.json"),
        serde_json::to_string(&model)? + "\n",
    )?;
    Ok(())
}

#[cfg(test)]
mod tests;
