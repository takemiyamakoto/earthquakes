//! Compare frozen forecasts for the same ordered observations. All hit
//! thresholds use one-based ranks. Positive paired differences favor real.

use curved_patches::rng::Rng;
use serde_json::{json, Value};
use std::collections::HashSet;

const AREAS: [f64; 5] = [0.02, 0.04, 0.05, 0.06, 0.10];
const PRIMARY: usize = 2;
const CONTROLS: [&str; 3] = ["history", "fixed", "summary"];
const SHUFFLES: std::ops::Range<usize> = 4..1003;
const REQUIRED: usize = 950;
const POOLED: usize = 0;
const YEARS: usize = 1;
const OMIT_SECTOR: usize = YEARS + 2;
const REGULAR: usize = OMIT_SECTOR + 6;
const FIRST: usize = REGULAR + 1;
const INDEPENDENT: usize = FIRST + 1;
const SAMPLES: usize = INDEPENDENT + 1;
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

#[derive(Clone, Copy, Default)]
struct Score {
    events: usize,
    hits: [usize; 5],
    mean_log: f64,
}

impl Score {
    fn add(&mut self, hits: [usize; 5], log: f64) {
        self.events += 1;
        for (sum, hit) in self.hits.iter_mut().zip(hits) {
            *sum += hit;
        }
        self.mean_log += log;
    }
}

// Read each model's observations only once. Accumulate omissions directly in
// observation order so equal samples remain tied even after a sector is removed.
fn collect(
    names: &[String],
    data: &[Vec<Record>],
    cells: usize,
    is_static: bool,
    selected: [usize; 5],
) -> (Vec<[Score; SAMPLES]>, Vec<[f64; 2]>) {
    assert_eq!(names.len(), data.len());
    assert_eq!(names.iter().collect::<HashSet<_>>().len(), names.len());
    assert_eq!(names[0], "real");
    for (name, control) in names[1..4].iter().zip(CONTROLS) {
        assert_eq!(name, control);
    }
    for (i, name) in names[SHUFFLES].iter().enumerate() {
        assert_eq!(name, &format!("shuffle{:03}", i + 1));
    }
    assert!(!data[0].is_empty(), "No observations to resample");
    let mut results = Vec::with_capacity(data.len());
    let mut delta = vec![[0.; 2]; data[0].len()];
    for (m, rows) in data.iter().enumerate() {
        let mut scores = [Score::default(); SAMPLES];
        let shuffle = SHUFFLES.contains(&m);
        assert_eq!(rows.len(), data[0].len());
        for (i, (r, a)) in rows.iter().zip(&data[0]).enumerate() {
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
            let hits = selected.map(|k| usize::from(r.rank <= k));
            scores[POOLED].add(hits, r.log);
            scores[YEARS + (r.year - 2024) as usize].add(hits, r.log);
            for (sector, score) in scores[OMIT_SECTOR..REGULAR].iter_mut().enumerate() {
                if sector != r.sector {
                    score.add(hits, r.log);
                }
            }
            if r.regular_depth {
                scores[REGULAR].add(hits, r.log);
            }
            if is_static && r.first {
                scores[FIRST].add(hits, r.log);
            }
            if is_static && r.independent {
                scores[INDEPENDENT].add(hits, r.log);
            }
            if shuffle {
                // Average paired differences, never the probabilities. Identical
                // forecasts contribute exactly zero even for very small values.
                delta[i][0] +=
                    usize::from(a.rank <= selected[PRIMARY]) as f64 - hits[PRIMARY] as f64;
                delta[i][1] += a.log - r.log;
            }
        }
        for score in &mut scores {
            if score.events > 0 {
                score.mean_log /= score.events as f64;
            }
        }
        results.push(scores);
    }
    for d in delta.iter_mut().flatten() {
        *d /= SHUFFLES.len() as f64;
    }
    (results, delta)
}

// The rank p-value counts ties against real and includes real itself.
fn distribution<T: Copy + PartialOrd + Into<Value>>(
    mut values: Vec<T>,
    real: T,
    mean: f64,
) -> (T, Value) {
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
            "mean": mean, "min": min_value, "median": middle, "max": max_value,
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
    fn new(totals: &[[Score; SAMPLES]], slot: usize) -> Self {
        let scores: Vec<_> = totals.iter().map(|row| row[slot]).collect();
        let real = &scores[0];
        let events = real.events;
        let shuffled = &scores[SHUFFLES];
        let n = shuffled.len();
        let mut median = Score::default();
        let mut hits = Vec::new();
        let mut beaten_both = [0; 5];
        for (j, &h) in real.hits.iter().enumerate() {
            let values: Vec<_> = shuffled.iter().map(|s| s.hits[j]).collect();
            let mean = values.iter().sum::<usize>() as f64 / n as f64;
            let (m, stats) = distribution(values, h, mean);
            median.hits[j] = m;
            hits.push(stats);
            beaten_both[j] = shuffled
                .iter()
                .filter(|s| s.hits[j] < h && s.mean_log < real.mean_log)
                .count();
        }
        let values: Vec<_> = shuffled.iter().map(|s| s.mean_log).collect();
        let mean = values.iter().sum::<f64>() / n as f64;
        let (log, stats) = distribution(values, real.mean_log, mean);
        median.mean_log = log;
        let shuffle = json!({
            "count": n, "hits": hits, "meanLog": (events > 0).then_some(stats),
            "beatenBoth": beaten_both[PRIMARY], "beatenBothByArea": beaten_both,
            "all999": beaten_both[PRIMARY] == n,
        });
        Self {
            events,
            scores,
            median,
            shuffle,
        }
    }

    fn table(&self, names: &[String], include_shuffles: bool) -> Value {
        let mut models = json!({});
        for (i, (name, score)) in names.iter().zip(&self.scores).enumerate() {
            if include_shuffles || !SHUFFLES.contains(&i) {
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

fn summarize(
    names: &[String],
    data: &[Vec<Record>],
    cells: usize,
    is_static: bool,
) -> (Value, Vec<[f64; 2]>) {
    let selected = AREAS.map(|area| (area * cells as f64).ceil() as usize);
    let (totals, delta) = collect(names, data, cells, is_static, selected);
    let pooled = Sample::new(&totals, POOLED);
    let mut out = json!({
        "areas": AREAS, "selected": selected, "pooled": pooled.table(names, true),
        "years": {}, "omitSector": [], "consistency": {},
    });
    let mut required = vec![("pooled".to_owned(), pooled)];
    for (j, year) in [2024, 2025].iter().enumerate() {
        let sample = Sample::new(&totals, YEARS + j);
        out["years"][year.to_string()] = sample.table(names, true);
        required.push((year.to_string(), sample));
    }
    for sector in 0..6 {
        let sample = Sample::new(&totals, OMIT_SECTOR + sector);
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
    add("regularDepth", Sample::new(&totals, REGULAR));
    if is_static {
        add("firstPerMonth", Sample::new(&totals, FIRST));
        add("independent", Sample::new(&totals, INDEPENDENT));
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
    let mut pass = hit_wins >= REQUIRED && log_wins >= REQUIRED;
    out["all999"] = json!(hit_wins == SHUFFLES.len() && log_wins == SHUFFLES.len());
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
    (out, delta)
}

#[derive(Default, Clone)]
struct Block {
    n: usize,
    // Alternating changes in hits and log probability, real minus control.
    sums: [f64; 8],
}

fn interval(draws: &mut [f64]) -> [f64; 2] {
    draws.sort_by(f64::total_cmp);
    [0.025, 0.975].map(|q| draws[(q * (draws.len() - 1) as f64).round() as usize])
}

fn paired(
    data: &[Vec<Record>],
    delta: &[[f64; 2]],
    primary: usize,
    nblocks: usize,
    draws: usize,
) -> Value {
    let mut blocks = vec![Block::default(); nblocks];
    let mut observed = [0.; 8];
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
        for (j, value) in delta[i].iter().enumerate() {
            block.sums[6 + j] += value;
            observed[6 + j] += value;
        }
    }
    // Resample all blocks including empty ones. Divide by the resampled
    // event count, redrawing only when the whole sample has no observations.
    let mut rng = Rng::new(SEED);
    let mut samples: [Vec<f64>; 8] = std::array::from_fn(|_| Vec::with_capacity(draws));
    while samples[0].len() < draws {
        let mut total = Block::default();
        for _ in 0..nblocks {
            let b = &blocks[rng.below(nblocks)];
            if b.n == 0 {
                continue;
            }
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
    for (i, name) in CONTROLS.into_iter().chain(["shuffleMean"]).enumerate() {
        out[name] = json!({
            "hitRateDiff": observed[2*i] / n, "logDiff": observed[2*i+1] / n,
            "hitRateInterval": interval(&mut samples[2*i]),
            "logInterval": interval(&mut samples[2*i+1]),
        });
    }
    out
}

pub fn report(names: &[String], data: &[Vec<Record>], cells: usize, is_static: bool) -> Value {
    let (mut out, delta) = summarize(names, data, cells, is_static);
    let primary = (AREAS[PRIMARY] * cells as f64).ceil() as usize;
    out["paired"] = paired(data, &delta, primary, BLOCKS, DRAWS);
    out["bootstrap"] = json!({
        "draws": DRAWS, "seed": SEED, "blocks": BLOCKS, "degrees": 5, "months": 3,
        "area": AREAS[PRIMARY], "coverage": 0.95,
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comparisons(names: &[String], data: &[Vec<Record>], cells: usize, is_static: bool) -> Value {
        summarize(names, data, cells, is_static).0
    }

    fn fixture() -> (Vec<String>, Vec<Vec<Record>>) {
        let mut names: Vec<String> = ["real", "history", "fixed", "summary"]
            .into_iter()
            .map(String::from)
            .collect();
        names.extend((1..=999).map(|i| format!("shuffle{i:03}")));
        names.push("extra".to_owned());
        let data = (0..names.len())
            .map(|i| {
                // Forty-nine shuffles, summary and an extra benchmark tie real.
                let tie = i == 0 || (3..53).contains(&i) || i == 1003;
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
        let result = comparisons(&names, &data, 101, true);
        assert_eq!(result["selected"], json!([3, 5, 6, 7, 11]));
        assert_eq!(result["pooled"]["models"].as_object().unwrap().len(), 1004);
        assert_eq!(
            result["years"]["2024"]["models"]["shuffle999"]["hits"],
            json!([0, 0, 0, 0, 0])
        );
        assert_eq!(
            result["years"]["2025"]["models"]["real"]["hits"],
            json!([6, 6, 6, 6, 6])
        );
        assert_eq!(
            result["years"]["2025"]["models"]["shuffle001"]["meanLog"],
            -1.0
        );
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
                "mean": 588. / 999., "min": 0, "median": 0, "max": 12, "beaten": 950, "tied": 49, "p": 0.05,
            })
        );
        assert_eq!(shuffled["meanLog"]["median"], -2.0);
        assert_eq!(shuffled["meanLog"]["p"], 0.05);
        assert_eq!(shuffled["beatenBoth"], 950);
        assert_eq!(result["all999"], false);
        assert_eq!(result["consistency"]["summary"]["pass"], false);
        assert_eq!(result["consistentWin"], true);
        for r in &mut data[53] {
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
    fn literal_sweep_is_stricter_than_the_threshold_and_ties_count_against_real() {
        let (names, mut data) = fixture();
        for rows in &mut data[SHUFFLES] {
            for r in rows {
                r.rank = 80;
                r.log = -2.;
            }
        }
        let result = comparisons(&names, &data, 101, false);
        let shuffled = &result["pooled"]["shuffle"];
        assert_eq!(result["all999"], true);
        assert_eq!(shuffled["all999"], true);
        assert_eq!(shuffled["meanLog"]["p"], 0.001);
        assert_eq!(
            shuffled["beatenBothByArea"],
            json!([999, 999, 999, 999, 999])
        );
        for rows in &mut data[4..53] {
            for r in rows {
                r.rank = 1;
            }
        }
        for rows in &mut data[53..102] {
            for r in rows {
                r.log = -1.;
            }
        }
        let result = comparisons(&names, &data, 101, false);
        assert_eq!(result["pooled"]["shuffle"]["beatenBoth"], 901);
        assert_eq!(result["all999"], false);
        assert_eq!(result["shufflePass"], true);
        assert_eq!(result["consistentWin"], true);
        for r in &mut data[102] {
            r.rank = 1;
        }
        assert_eq!(comparisons(&names, &data, 101, false)["shufflePass"], false);
    }

    #[test]
    fn paired_shuffle_is_the_eventwise_mean_of_scores() {
        let (names, data) = fixture();
        let (_, delta) = summarize(&names, &data, 101, true);
        let change = 950. / 999.;
        assert!(delta.iter().all(|d| *d == [change, change]));
        let result = paired(&data, &delta, 6, 16, 2000);
        for metric in ["hitRateDiff", "logDiff"] {
            assert!((result["shuffleMean"][metric].as_f64().unwrap() - change).abs() < 1e-12);
        }
        for metric in ["hitRateInterval", "logInterval"] {
            for bound in result["shuffleMean"][metric].as_array().unwrap() {
                assert!((bound.as_f64().unwrap() - change).abs() < 1e-12);
            }
        }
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
        let (names, mut data) = fixture();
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
        let (_, delta) = summarize(&names, &data, 101, true);
        let result = paired(&data, &delta, 6, 8, 2000);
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
        summarize(&names, &data, 101, false);
    }
}
