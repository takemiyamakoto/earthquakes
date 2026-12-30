//! Compare frozen forecasts for the same ordered observations. All hit
//! thresholds use one-based ranks. Positive paired differences favor real.

use curved_patches::rng::Rng;
use serde_json::{json, Value};
use std::collections::HashSet;

const AREAS: [f64; 5] = [0.02, 0.04, 0.05, 0.06, 0.10];
const PRIMARY: usize = 2;
const CONTROLS: [&str; 3] = ["history", "fixed", "summary"];
const SHUFFLES: std::ops::Range<usize> = 4..103;
const BLOCKS: usize = 36 * 72 * 8;
const DRAWS: usize = 2000;
const SEED: u64 = 2024;

#[derive(Clone)]
pub struct Record {
    pub year: i64,
    pub sector: usize,
    pub block: usize,
    pub first: bool,
    pub independent: bool,
    pub regular_depth: bool,
    pub rank: usize,
    pub log: f64,
}

fn validate(names: &[String], data: &[Vec<Record>], cells: usize) {
    assert_eq!(names.len(), data.len());
    assert_eq!(names.iter().collect::<HashSet<_>>().len(), names.len());
    assert_eq!(names[0], "real");
    for (name, control) in names[1..4].iter().zip(CONTROLS) {
        assert_eq!(name, control);
    }
    for (i, name) in names[SHUFFLES].iter().enumerate() {
        assert_eq!(name, &format!("shuffle{:02}", i + 1));
    }
    assert!(!data[0].is_empty(), "No observations to resample");
    for rows in data {
        assert_eq!(rows.len(), data[0].len());
        for (r, a) in rows.iter().zip(&data[0]) {
            assert!(matches!(r.year, 2024 | 2025) && r.block < BLOCKS && r.sector < 6);
            assert!((1..=cells).contains(&r.rank) && r.log.is_finite());
            assert!(
                r.year == a.year
                    && r.sector == a.sector
                    && r.block == a.block
                    && r.first == a.first
                    && r.independent == a.independent
                    && r.regular_depth == a.regular_depth,
                "Unpaired observations"
            );
        }
    }
}

#[derive(Default)]
struct Score {
    hits: [usize; 5],
    mean_log: f64,
}

// The rank p-value counts ties against real and includes real itself.
fn distribution<T: Copy + PartialOrd + Into<Value>>(mut values: Vec<T>, real: T) -> (T, Value) {
    values.sort_by(|a, b| a.partial_cmp(b).expect("Expected finite scores"));
    let n = values.len();
    let median = values[n / 2];
    let beaten = values.iter().filter(|&&x| x < real).count();
    let tied = values.iter().filter(|&&x| x == real).count();
    let [min_value, middle, max_value]: [Value; 3] =
        [values[0], median, values[n - 1]].map(Into::into);
    (
        median,
        json!({
            "min": min_value, "median": middle, "max": max_value,
            "beaten": beaten, "tied": tied, "p": (n + 1 - beaten) as f64 / (n + 1) as f64,
        }),
    )
}

struct Sample {
    events: usize,
    scores: Vec<Score>,
    median: Score,
    shuffle: Value,
}

impl Sample {
    fn new(data: &[Vec<Record>], selected: [usize; 5], keep: impl Fn(&Record) -> bool) -> Self {
        let indices: Vec<_> = data[0]
            .iter()
            .enumerate()
            .filter_map(|(i, r)| keep(r).then_some(i))
            .collect();
        let events = indices.len();
        let scores: Vec<_> = data
            .iter()
            .map(|rows| {
                let mut score = Score::default();
                for &i in &indices {
                    let row = &rows[i];
                    score.mean_log += row.log;
                    for (h, k) in score.hits.iter_mut().zip(selected) {
                        *h += usize::from(row.rank <= k);
                    }
                }
                if events > 0 {
                    score.mean_log /= events as f64;
                }
                score
            })
            .collect();
        let real = &scores[0];
        let shuffled = &scores[SHUFFLES];
        let mut median = Score::default();
        let mut hits = Vec::new();
        for (j, &h) in real.hits.iter().enumerate() {
            let (m, stats) = distribution(shuffled.iter().map(|s| s.hits[j]).collect(), h);
            median.hits[j] = m;
            hits.push(stats);
        }
        let (log, stats) =
            distribution(shuffled.iter().map(|s| s.mean_log).collect(), real.mean_log);
        median.mean_log = log;
        let beaten_both = shuffled
            .iter()
            .filter(|s| s.hits[PRIMARY] < real.hits[PRIMARY] && s.mean_log < real.mean_log)
            .count();
        let shuffle = json!({
            "hits": hits, "meanLog": (events > 0).then_some(stats), "beatenBoth": beaten_both,
        });
        Self {
            events,
            scores,
            median,
            shuffle,
        }
    }

    fn table(&self, names: &[String], pooled: bool) -> Value {
        let mut models = json!({});
        for (i, (name, score)) in names.iter().zip(&self.scores).enumerate() {
            if pooled || !SHUFFLES.contains(&i) {
                models[name] = json!({
                    "hits": score.hits, "meanLog": (self.events > 0).then_some(score.mean_log),
                });
            }
        }
        json!({"events": self.events, "models": models, "shuffle": self.shuffle})
    }

    fn reference(&self, i: usize) -> &Score {
        match i {
            1..=3 => &self.scores[i],
            _ => &self.median,
        }
    }
}

fn comparisons(names: &[String], data: &[Vec<Record>], cells: usize, is_static: bool) -> Value {
    let selected = AREAS.map(|area| (area * cells as f64).ceil() as usize);
    let pooled = Sample::new(data, selected, |_| true);
    let mut out = json!({
        "areas": AREAS, "selected": selected, "pooled": pooled.table(names, true),
        "years": {}, "omitSector": [], "consistency": {},
    });
    let mut required = vec![("pooled".to_owned(), pooled)];
    for year in [2024, 2025] {
        let sample = Sample::new(data, selected, |r| r.year == year);
        out["years"][year.to_string()] = sample.table(names, false);
        required.push((year.to_string(), sample));
    }
    for sector in 0..6 {
        let sample = Sample::new(data, selected, |r| r.sector != sector);
        out["omitSector"]
            .as_array_mut()
            .unwrap()
            .push(sample.table(names, false));
        required.push((format!("omitSector{sector}"), sample));
    }
    let mut add = |label: &str, sample: Sample| {
        out[label] = sample.table(names, false);
        required.push((label.to_owned(), sample));
    };
    add(
        "regularDepth",
        Sample::new(data, selected, |r| r.regular_depth),
    );
    if is_static {
        add("firstPerMonth", Sample::new(data, selected, |r| r.first));
        add(
            "independent",
            Sample::new(data, selected, |r| r.independent),
        );
    }
    let pooled = &required[0].1;
    let real = &pooled.scores[0];
    let shuffled = &pooled.scores[SHUFFLES];
    let hit_wins = shuffled
        .iter()
        .filter(|s| s.hits[PRIMARY] < real.hits[PRIMARY])
        .count();
    let log_wins = shuffled
        .iter()
        .filter(|s| s.mean_log < real.mean_log)
        .count();
    let mut pass = hit_wins >= 95 && log_wins >= 95;
    out["shufflePass"] = json!(pass);
    for (i, name) in ["history", "fixed", "summary", "shuffleMedian"]
        .iter()
        .enumerate()
    {
        let control = i + 1;
        let baseline = pooled.reference(control);
        let area_wins = real
            .hits
            .iter()
            .zip(&baseline.hits)
            .filter(|(a, b)| a > b)
            .count();
        let mut failed = Vec::new();
        for (label, sample) in &required {
            let a = &sample.scores[0];
            let b = sample.reference(control);
            if a.hits[PRIMARY] <= b.hits[PRIMARY] || a.mean_log <= b.mean_log {
                failed.push(label);
            }
        }
        let won = area_wins >= 4 && failed.is_empty();
        out["consistency"][*name] =
            json!({"pooledAreaWins": area_wins, "failed": failed, "pass": won});
        if *name != "summary" {
            pass &= won;
        }
    }
    out["consistentWin"] = json!(pass);
    out
}

#[derive(Default, Clone)]
struct Block {
    n: usize,
    // Alternating changes in hits and log probability, real minus control.
    sums: [f64; 6],
}

fn interval(draws: &mut [f64]) -> [f64; 2] {
    draws.sort_by(f64::total_cmp);
    [0.025, 0.975].map(|q| draws[(q * (draws.len() - 1) as f64).round() as usize])
}

fn paired(data: &[Vec<Record>], primary: usize, nblocks: usize, draws: usize) -> Value {
    let mut blocks = vec![Block::default(); nblocks];
    let mut observed = [0.; 6];
    for (i, r) in data[0].iter().enumerate() {
        let block = &mut blocks[r.block];
        block.n += 1;
        for (j, control) in data[1..4].iter().enumerate() {
            let b = &control[i];
            let hit = (r.rank <= primary) as i32 - (b.rank <= primary) as i32;
            let log = r.log - b.log;
            block.sums[2 * j] += f64::from(hit);
            block.sums[2 * j + 1] += log;
            observed[2 * j] += f64::from(hit);
            observed[2 * j + 1] += log;
        }
    }
    // Resample all blocks including empty ones. Divide by the resampled
    // event count, redrawing only when the whole sample has no observations.
    let mut rng = Rng::new(SEED);
    let mut samples: [Vec<f64>; 6] = std::array::from_fn(|_| Vec::with_capacity(draws));
    while samples[0].len() < draws {
        let mut total = Block::default();
        for _ in 0..nblocks {
            let b = &blocks[rng.below(nblocks)];
            total.n += b.n;
            for (sum, x) in total.sums.iter_mut().zip(&b.sums) {
                *sum += x;
            }
        }
        if total.n > 0 {
            for (sample, sum) in samples.iter_mut().zip(total.sums) {
                sample.push(sum / total.n as f64);
            }
        }
    }
    let n = data[0].len() as f64;
    let mut out = json!({});
    for (i, name) in CONTROLS.iter().enumerate() {
        out[*name] = json!({
            "hitRateDiff": observed[2*i] / n, "logDiff": observed[2*i+1] / n,
            "hitRateInterval": interval(&mut samples[2*i]),
            "logInterval": interval(&mut samples[2*i+1]),
        });
    }
    out
}

pub fn report(names: &[String], data: &[Vec<Record>], cells: usize, is_static: bool) -> Value {
    validate(names, data, cells);
    let mut out = comparisons(names, data, cells, is_static);
    let primary = (AREAS[PRIMARY] * cells as f64).ceil() as usize;
    out["paired"] = paired(data, primary, BLOCKS, DRAWS);
    out["bootstrap"] = json!({
        "draws": DRAWS, "seed": SEED, "blocks": BLOCKS, "degrees": 5, "months": 3,
        "area": AREAS[PRIMARY], "coverage": 0.95,
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (Vec<String>, Vec<Vec<Record>>) {
        let mut names: Vec<String> = ["real", "history", "fixed", "summary"]
            .into_iter()
            .map(String::from)
            .collect();
        names.extend((1..=99).map(|i| format!("shuffle{i:02}")));
        names.push("extra".to_owned());
        let data = (0..names.len())
            .map(|i| {
                // Four shuffles, summary and an extra benchmark tie real.
                let tie = i == 0 || (3..8).contains(&i) || i == 103;
                (0..12)
                    .map(|j| Record {
                        year: if j < 6 { 2024 } else { 2025 },
                        sector: j % 6,
                        block: j,
                        first: j % 2 == 0,
                        independent: j % 2 == 1,
                        regular_depth: j != 0,
                        rank: if tie { 1 } else { 80 },
                        log: if tie { -1. } else { -2. },
                    })
                    .collect()
            })
            .collect();
        (names, data)
    }

    #[test]
    fn conservative_shuffle_ties_and_extra_controls() {
        let (names, mut data) = fixture();
        validate(&names, &data, 101);
        let result = comparisons(&names, &data, 101, true);
        assert_eq!(result["selected"], json!([3, 5, 6, 7, 11]));
        assert_eq!(result["pooled"]["models"].as_object().unwrap().len(), 104);
        assert_eq!(
            result["independent"]["models"].as_object().unwrap().len(),
            5
        );
        assert_eq!(result["omitSector"][5]["events"], 10);
        assert_eq!(result["firstPerMonth"]["events"], 6);
        assert_eq!(result["regularDepth"]["events"], 11);
        let shuffled = &result["pooled"]["shuffle"];
        assert_eq!(
            shuffled["hits"][2],
            json!({
                "min": 0, "median": 0, "max": 12, "beaten": 95, "tied": 4, "p": 0.05,
            })
        );
        assert_eq!(shuffled["meanLog"]["median"], -2.0);
        assert_eq!(shuffled["meanLog"]["p"], 0.05);
        assert_eq!(shuffled["beatenBoth"], 95);
        assert_eq!(result["consistency"]["summary"]["pass"], false);
        assert_eq!(result["consistentWin"], true);
        for r in &mut data[8] {
            r.log = -1.;
        }
        let result = comparisons(&names, &data, 101, true);
        assert_eq!(result["consistency"]["shuffleMedian"]["pass"], true);
        assert_eq!(result["shufflePass"], false);
        assert_eq!(result["consistentWin"], false);
    }

    #[test]
    fn four_strict_area_wins_and_each_sensitivity_are_required() {
        let (names, mut data) = fixture();
        for row in &mut data[2] {
            row.rank = 11;
        }
        assert_eq!(comparisons(&names, &data, 101, true)["consistentWin"], true);
        for row in &mut data[2] {
            row.rank = 7;
        }
        let result = comparisons(&names, &data, 101, true);
        assert_eq!(result["consistency"]["fixed"]["pooledAreaWins"], 3);
        assert_eq!(result["consistentWin"], false);
        for row in &mut data[2] {
            row.rank = 80;
        }
        for row in &mut data[1] {
            if row.independent {
                row.log = -1.;
            }
        }
        let result = comparisons(&names, &data, 101, true);
        assert_eq!(
            result["consistency"]["history"]["failed"],
            json!(["independent"])
        );
        assert_eq!(result["consistentWin"], false);
        let dynamic = comparisons(&names, &data, 101, false);
        assert!(dynamic.get("independent").is_none() && dynamic.get("firstPerMonth").is_none());
        assert_eq!(dynamic["consistentWin"], true);
        for row in &mut data[1] {
            row.log = if row.sector == 3 { -2. } else { -1. };
        }
        let result = comparisons(&names, &data, 101, false);
        assert_eq!(
            result["consistency"]["history"]["failed"],
            json!(["omitSector3"])
        );
        assert_eq!(result["consistentWin"], false);
    }

    #[test]
    fn empty_required_sample_cannot_pass() {
        let (names, mut data) = fixture();
        for row in data.iter_mut().flatten() {
            row.regular_depth = false;
        }
        let result = comparisons(&names, &data, 101, false);
        assert_eq!(result["regularDepth"]["events"], 0);
        assert!(result["regularDepth"]["models"]["real"]["meanLog"].is_null());
        assert!(result["regularDepth"]["shuffle"]["meanLog"].is_null());
        assert_eq!(result["consistentWin"], false);
    }

    #[test]
    fn paired_blocks_weight_events_and_share_draws() {
        let (_, mut data) = fixture();
        for rows in &mut data {
            rows.truncate(3);
            rows[1].block = 0;
        }
        for rows in &mut data[1..=2] {
            rows[2].rank = 1;
            rows[2].log = -1.;
        }
        for i in [0, 3] {
            data[i][2].rank = 80;
            data[i][2].log = -2.;
        }
        // Two positive observations in one block, one negative observation
        // in another, and six entirely empty blocks.
        let result = paired(&data, 6, 8, 2000);
        assert_eq!(result["history"], result["fixed"]);
        assert_eq!(result["history"]["hitRateDiff"], 1. / 3.);
        assert_eq!(result["history"]["logDiff"], 1. / 3.);
        assert_eq!(result["history"]["hitRateInterval"], json!([-1.0, 1.0]));
        assert_eq!(result["history"]["logInterval"], json!([-1.0, 1.0]));
        assert_eq!(result["summary"]["logInterval"], json!([0.0, 0.0]));
    }

    #[test]
    #[should_panic(expected = "Unpaired observations")]
    fn mismatched_sample_rejected() {
        let (names, mut data) = fixture();
        data[1].swap(0, 1);
        validate(&names, &data, 101);
    }
}
