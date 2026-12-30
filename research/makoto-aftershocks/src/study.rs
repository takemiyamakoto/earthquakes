use crate::model::{fit, path, Case, Kind};
use crate::table::{Row, World, FIRST, INPUTS};
use curved_patches::{parallel, rng::Rng};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;

/// Forward blocks for choices, as first and last year scored.
const DEV: [(i32, i32); 4] = [(1998, 2001), (2002, 2005), (2006, 2009), (2010, 2013)];
const LATER: [(i32, i32); 6] = [
    (2014, 2015),
    (2016, 2017),
    (2018, 2019),
    (2020, 2021),
    (2022, 2023),
    (2024, 2026),
];

/// Which rows and inputs a tier reads.
#[derive(Clone, Copy, PartialEq)]
pub enum Tier {
    First,
    Mechanism,
}
impl Tier {
    fn name(self) -> &'static str {
        match self {
            Tier::First => "first report",
            Tier::Mechanism => "with mechanism",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Tier::First => "first",
            Tier::Mechanism => "mechanism",
        }
    }
    fn columns(self) -> Vec<usize> {
        match self {
            Tier::First => (0..FIRST).collect(),
            Tier::Mechanism => (0..INPUTS.len()).collect(),
        }
    }
    fn keep(self, r: &Row) -> bool {
        self == Tier::First || (r.mechanism && r.year <= 2020)
    }
}

pub fn case(r: &Row, columns: &[usize], floor: usize) -> Case {
    Case {
        y: r.count[floor],
        ground: r.ground[floor],
        share: r.share,
        x: columns.iter().map(|&c| r.x[c]).collect(),
    }
}

/// A comparison to score: which inputs, which law, which counts, where from.
#[derive(Clone)]
struct Job {
    columns: Vec<usize>,
    kind: Kind,
    floor: usize,
    split: Split,
}
#[derive(Clone, Copy)]
enum Split {
    /// Fit on parents before the block, score inside it.
    Block(i32, i32),
    /// Fit on every other 45 degree sector of longitude, score inside this one.
    Sector(i32),
}
fn sector(r: &Row) -> i32 {
    ((r.q.lon + 180.).rem_euclid(360.) / 45.) as i32
}
fn run(rows: &[&Row], job: &Job) -> Vec<(usize, f64)> {
    let test = |r: &Row| match job.split {
        Split::Block(a, b) => (a..=b).contains(&r.year),
        Split::Sector(s) => sector(r) == s,
    };
    let train = |r: &Row| match job.split {
        Split::Block(a, _) => crate::table::year(r.q.t + crate::table::DAY) < a,
        Split::Sector(s) => sector(r) != s,
    };
    let cases: Vec<Case> = rows
        .iter()
        .filter(|r| train(r))
        .map(|r| case(r, &job.columns, job.floor))
        .collect();
    let law = fit(&cases, job.kind, 11);
    (0..rows.len())
        .filter(|&i| test(rows[i]))
        .map(|i| (i, law.score(&case(rows[i], &job.columns, job.floor))))
        .collect()
}

pub fn table(root: &Path) {
    let rows = World::read(root).rows();
    println!("{} parents", rows.len());
    for (from, to) in [(1990, 1997), (1998, 2013), (2014, 2026)] {
        let r: Vec<&Row> = rows
            .iter()
            .filter(|r| (from..=to).contains(&r.year))
            .collect();
        let n = r.len() as f64;
        let s = |f: &dyn Fn(&Row) -> f64| r.iter().map(|r| f(r)).sum::<f64>();
        println!(
            "{from}-{to}: {n} parents, {} M4.8+, {} M5+, background {:.0}, none {:.0}%, mechanism {}",
            s(&|r| r.count[0]),
            s(&|r| r.count[1]),
            s(&|r| r.ground[0]),
            100. * s(&|r| f64::from(u8::from(r.count[0] == 0.))) / n,
            s(&|r| f64::from(u8::from(r.mechanism))),
        );
    }
    // Inputs only. Nothing here sets an input beside a count.
    for (i, (name, _)) in INPUTS.iter().enumerate() {
        let mut v: Vec<f64> = rows.iter().filter_map(|r| r.x.get(i).copied()).collect();
        v.sort_by(f64::total_cmp);
        let q = |p: f64| v[(p * (v.len() - 1) as f64) as usize];
        println!(
            "{name:24} {:7.2} {:7.2} {:7.2} {:7.2} {:7.2}",
            q(0.),
            q(0.1),
            q(0.5),
            q(0.9),
            q(1.)
        );
    }
}

const RIDGES: [f64; 4] = [3., 10., 30., 100.];
const ROUNDS: [usize; 6] = [0, 10, 20, 40, 80, 160];
const FOLDS: usize = 8;

/// Each entry is one fit, and the lengths along its path that are scored.
fn choices() -> Vec<(&'static str, Kind, Vec<usize>)> {
    let mut out = vec![("universal", Kind::Universal, vec![0])];
    for name in ["known", "ridge"] {
        out.extend(RIDGES.map(|ridge| (name, Kind::Linear { ridge }, vec![0])));
    }
    let trees = |ridge| Kind::Trees { rounds: 160, ridge };
    out.push(("trees", trees(None), ROUNDS.to_vec()));
    out.extend(RIDGES.map(|r| ("ridge and trees", trees(Some(r)), ROUNDS.to_vec())));
    out.extend(RIDGES.map(|ridge| {
        (
            "makoto",
            Kind::Makoto {
                ridge,
                folds: FOLDS,
            },
            (0..=FOLDS).collect(),
        )
    }));
    out
}
fn shorten(kind: Kind, to: usize) -> Kind {
    match kind {
        Kind::Trees { ridge, .. } => Kind::Trees { rounds: to, ridge },
        Kind::Makoto { ridge, .. } => Kind::Makoto { ridge, folds: to },
        k => k,
    }
}
fn reads(name: &str, tier: Tier) -> Vec<usize> {
    if name == "known" {
        vec![0, 1, 2, 10]
    } else {
        tier.columns()
    }
}

pub fn develop(root: &Path, tier: Tier) {
    let rows = World::read(root).rows();
    let rows: Vec<&Row> = rows
        .iter()
        .filter(|r| r.year <= 2013 && tier.keep(r))
        .collect();
    let fits = choices();
    let jobs: Vec<(usize, (i32, i32))> =
        (0..fits.len()).flat_map(|f| DEV.map(|b| (f, b))).collect();
    // Total score of each length, per fit and block.
    let found = parallel::map(&jobs, |&(f, (from, to))| {
        let (name, kind, lengths) = &fits[f];
        let columns = reads(name, tier);
        let pick = |keep: &dyn Fn(&Row) -> bool| -> Vec<Case> {
            rows.iter()
                .filter(|r| keep(r))
                .map(|r| case(r, &columns, 0))
                .collect()
        };
        let train = pick(&|r| crate::table::year(r.q.t + crate::table::DAY) < from);
        let test = pick(&|r| (from..=to).contains(&r.year));
        let laws = path(&train, *kind, 11);
        let v: Vec<f64> = lengths
            .iter()
            .map(|&l| {
                let law = &laws[l.min(laws.len() - 1)];
                test.iter().map(|c| law.score(c)).sum()
            })
            .collect();
        (v, test.len())
    });
    let n: usize = found[..DEV.len()].iter().map(|f| f.1).sum();
    let base: Vec<f64> = found[..DEV.len()].iter().map(|f| f.0[0]).collect();
    let mut tried: Vec<(&str, Kind, f64, Vec<f64>)> = vec![];
    for (f, (name, kind, lengths)) in fits.iter().enumerate() {
        for (l, &length) in lengths.iter().enumerate() {
            let blocks: Vec<f64> = (0..DEV.len())
                .map(|b| found[f * DEV.len() + b].0[l] - base[b])
                .collect();
            let gain = blocks.iter().sum::<f64>() / n as f64;
            tried.push((name, shorten(*kind, length), gain, blocks));
        }
    }
    println!("{}: {n} parents scored", tier.name());
    let mut picked = serde_json::Map::new();
    for name in [
        "universal",
        "known",
        "ridge",
        "trees",
        "ridge and trees",
        "makoto",
    ] {
        let best = tried
            .iter()
            .filter(|t| t.0 == name)
            .max_by(|a, b| a.2.total_cmp(&b.2))
            .unwrap();
        let blocks: Vec<String> = best.3.iter().map(|b| format!("{b:+.1}")).collect();
        println!(
            "  {name:16} {:+.4}  {}  {:?}",
            best.2,
            blocks.join(" "),
            best.1
        );
        picked.insert(name.into(), json!(best.1));
    }
    let tried: Vec<Value> = tried
        .iter()
        .map(|t| json!({"model": t.0, "kind": t.1, "gain": t.2, "blocks": t.3}))
        .collect();
    write(
        root,
        &format!("dev-{}", tier.key()),
        &json!({"parents": n, "picked": picked, "tried": tried}),
    );
}

fn write(root: &Path, name: &str, v: &Value) {
    let path = root.join(format!("research/makoto-aftershocks/results/{name}.json"));
    std::fs::write(&path, serde_json::to_string_pretty(v).unwrap() + "\n").unwrap();
    println!("wrote {}", path.display());
}

/// Paired gains resampled by 20 degree region and year.
struct Gain {
    mean: f64,
    low: f64,
    high: f64,
    /// Share of resamples at or below zero.
    p: f64,
    n: usize,
    /// Mean without the region-year that helps most.
    without: f64,
}
fn block(r: &Row) -> (i32, i32, i32) {
    (
        ((r.q.lat + 90.) / 20.) as i32,
        ((r.q.lon + 180.).rem_euclid(360.) / 20.) as i32,
        r.year,
    )
}
fn compare(rows: &[&Row], a: &[(usize, f64)], b: &[(usize, f64)]) -> Gain {
    const DRAWS: usize = 4000;
    let mut blocks: BTreeMap<(i32, i32, i32), (f64, f64)> = BTreeMap::new();
    for (a, b) in a.iter().zip(b) {
        assert_eq!(a.0, b.0);
        let s = blocks.entry(block(rows[a.0])).or_default();
        s.0 += a.1 - b.1;
        s.1 += 1.;
    }
    let v: Vec<(f64, f64)> = blocks.into_values().collect();
    let all =
        |v: &mut dyn Iterator<Item = (f64, f64)>| v.fold((0., 0.), |s, x| (s.0 + x.0, s.1 + x.1));
    let whole = all(&mut v.iter().copied());
    let top = v
        .iter()
        .copied()
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap();
    let mut rng = Rng::new(77);
    let mut draws: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let s = all(&mut (0..v.len()).map(|_| v[rng.below(v.len())]));
            s.0 / s.1
        })
        .collect();
    draws.sort_by(f64::total_cmp);
    let under = draws.iter().filter(|d| **d <= 0.).count() as f64;
    Gain {
        mean: whole.0 / whole.1,
        low: draws[DRAWS / 40],
        high: draws[DRAWS - 1 - DRAWS / 40],
        p: (under + 1.) / (DRAWS as f64 + 1.),
        n: a.len(),
        without: (whole.0 - top.0) / (whole.1 - top.1),
    }
}
impl Gain {
    fn json(&self) -> Value {
        json!({"gain": self.mean, "low": self.low, "high": self.high, "p": self.p,
               "parents": self.n, "without_largest": self.without})
    }
    fn text(&self) -> String {
        format!(
            "{:+.4} [{:+.4}, {:+.4}] p {:.4}, without largest {:+.4}",
            self.mean, self.low, self.high, self.p, self.without
        )
    }
}

fn blocks(v: &[(i32, i32)], tier: Tier) -> Vec<Split> {
    v.iter()
        .filter(|b| tier == Tier::First || b.0 <= 2020)
        .map(|b| Split::Block(b.0, b.1))
        .collect()
}

/// The locked laws, read from the file that `lock` wrote.
fn locked(root: &Path, tier: Tier) -> BTreeMap<String, Kind> {
    let text =
        std::fs::read_to_string(root.join("research/makoto-aftershocks/results/choice.json"))
            .unwrap();
    let v: Value = serde_json::from_str(&text).unwrap();
    serde_json::from_value(v[tier.key()].clone()).unwrap()
}

/// Score a set of (inputs, law, counts) over splits, in one parallel map.
fn many(
    rows: &[&Row],
    wanted: &[(Vec<usize>, Kind, usize)],
    splits: &[Split],
) -> Vec<Vec<(usize, f64)>> {
    let jobs: Vec<Job> = wanted
        .iter()
        .flat_map(|(columns, kind, floor)| {
            splits.iter().map(|&split| Job {
                columns: columns.clone(),
                kind: *kind,
                floor: *floor,
                split,
            })
        })
        .collect();
    let found = parallel::map(&jobs, |j| run(rows, j));
    found
        .chunks(splits.len())
        .map(|c| {
            let mut v: Vec<(usize, f64)> = c.concat();
            v.sort_by_key(|v| v.0);
            v
        })
        .collect()
}

/// The models against each other, on years after every choice was made.
pub fn finish(root: &Path, tier: Tier) {
    let rows = World::read(root).rows();
    let rows: Vec<&Row> = rows.iter().filter(|r| tier.keep(r)).collect();
    let kinds = locked(root, tier);
    let names: Vec<&String> = kinds.keys().collect();
    let mut wanted = vec![];
    for floor in [0, 1] {
        for n in &names {
            wanted.push((reads(n, tier), kinds[*n], floor));
        }
    }
    let found = many(&rows, &wanted, &blocks(&LATER, tier));
    let mut out = vec![];
    for (floor, label) in [(0, "M4.8+"), (1, "M5.0+")] {
        let at = |n: &str| {
            let i = names.iter().position(|m| *m == n).unwrap();
            &found[floor * names.len() + i]
        };
        for (a, b) in [
            ("known", "universal"),
            ("ridge", "universal"),
            ("trees", "universal"),
            ("makoto", "universal"),
            ("makoto", "known"),
            ("makoto", "ridge"),
            ("makoto", "trees"),
            ("makoto", "ridge and trees"),
        ] {
            let g = compare(&rows, at(a), at(b));
            println!("{} {label} {a} over {b}: {}", tier.name(), g.text());
            let years: Vec<Value> = LATER
                .iter()
                .filter_map(|&(f, t)| {
                    let pick = |v: &[(usize, f64)]| -> (f64, f64) {
                        v.iter()
                            .filter(|v| (f..=t).contains(&rows[v.0].year))
                            .fold((0., 0.), |s, v| (s.0 + v.1, s.1 + 1.))
                    };
                    let (u, v) = (pick(at(a)), pick(at(b)));
                    (u.1 > 0.).then(|| json!({"from": f, "to": t, "gain": (u.0 - v.0) / u.1}))
                })
                .collect();
            let mut j = g.json();
            j["counts"] = json!(label);
            j["model"] = json!(a);
            j["over"] = json!(b);
            j["blocks"] = json!(years);
            out.push(j);
        }
    }
    write(root, &format!("scores-{}", tier.key()), &json!(out));
}

/// What each group of inputs is worth: refit without it and compare.
pub fn groups(root: &Path, tier: Tier) {
    let rows = World::read(root).rows();
    let rows: Vec<&Row> = rows.iter().filter(|r| tier.keep(r)).collect();
    let kinds = locked(root, tier);
    let mut names: Vec<&str> = vec![];
    for c in tier.columns() {
        if c > 0 && !names.contains(&INPUTS[c].1) {
            names.push(INPUTS[c].1);
        }
    }
    let less = |g: &str| -> Vec<usize> {
        tier.columns()
            .into_iter()
            .filter(|&c| INPUTS[c].1 != g)
            .collect()
    };
    let sectors: Vec<Split> = (0..8).map(Split::Sector).collect();
    let mut out = vec![];
    for (law, kind) in [("makoto", kinds["makoto"]), ("ridge", kinds["ridge"])] {
        let mut views = vec![];
        for (view, splits, floor) in [
            ("development", blocks(&DEV, tier), 0),
            ("later", blocks(&LATER, tier), 0),
            ("later M5.0+", blocks(&LATER, tier), 1),
            ("unseen regions", sectors.clone(), 0),
        ] {
            let mut wanted = vec![(tier.columns(), kind, floor)];
            wanted.extend(names.iter().map(|g| (less(g), kind, floor)));
            views.push((view, many(&rows, &wanted, &splits)));
        }
        for (i, g) in names.iter().enumerate() {
            let mut j = json!({"law": law, "group": g});
            print!("{law:7} {g:10}");
            for (view, found) in &views {
                let c = compare(&rows, &found[0], &found[i + 1]);
                print!(
                    "  {view} {:+.4} [{:+.4}, {:+.4}] p {:.4}",
                    c.mean, c.low, c.high, c.p
                );
                j[*view] = c.json();
            }
            println!();
            out.push(j);
        }
    }
    write(root, &format!("groups-{}", tier.key()), &json!(out));
}

/// Every parent's forecast from a fit to earlier years, for plots and checks,
/// and the law fitted to all of them in units a reader can check.
pub fn export(root: &Path, tier: Tier) {
    let rows = World::read(root).rows();
    let rows: Vec<&Row> = rows.iter().filter(|r| tier.keep(r)).collect();
    let kinds = locked(root, tier);
    let columns = tier.columns();
    let mut splits = blocks(&DEV, tier);
    splits.extend(blocks(&LATER, tier));
    let names = ["universal", "known", "ridge", "trees", "makoto"];
    let jobs: Vec<(usize, Split)> = (0..names.len())
        .flat_map(|n| splits.iter().map(move |&s| (n, s)))
        .collect();
    let found = parallel::map(&jobs, |&(n, split)| {
        let Split::Block(from, to) = split else {
            unreachable!()
        };
        let read = reads(names[n], tier);
        let train: Vec<Case> = rows
            .iter()
            .filter(|r| crate::table::year(r.q.t + crate::table::DAY) < from)
            .map(|r| case(r, &read, 0))
            .collect();
        let law = fit(&train, kinds[names[n]], 11);
        (0..rows.len())
            .filter(|&i| (from..=to).contains(&rows[i].year))
            .map(|i| {
                let c = case(rows[i], &read, 0);
                (i, law.mean(&c), law.score(&c))
            })
            .collect::<Vec<_>>()
    });
    let mut table: BTreeMap<usize, Vec<(f64, f64)>> = BTreeMap::new();
    for part in &found {
        for &(i, m, s) in part {
            table.entry(i).or_default().push((m, s));
        }
    }
    let path = root.join(format!(
        "research/makoto-aftershocks/results/parents-{}.csv",
        tier.key()
    ));
    let mut w = csv::Writer::from_path(&path).unwrap();
    let mut head: Vec<String> = [
        "day",
        "year",
        "latitude",
        "longitude",
        "depth",
        "magnitude",
        "count",
        "count5",
        "background",
        "share",
    ]
    .map(String::from)
    .to_vec();
    head.extend(
        names
            .iter()
            .flat_map(|n| [format!("{n} expected"), format!("{n} score")]),
    );
    head.extend(columns.iter().map(|&c| INPUTS[c].0.to_string()));
    w.write_record(&head).unwrap();
    for (i, v) in &table {
        let r = rows[*i];
        let mut line: Vec<String> = [
            r.q.t,
            f64::from(r.year),
            r.q.lat,
            r.q.lon,
            r.q.z,
            r.q.m,
            r.count[0],
            r.count[1],
            r.ground[0],
            r.share,
        ]
        .iter()
        .map(|v| format!("{v}"))
        .collect();
        line.extend(
            v.iter()
                .flat_map(|v| [format!("{:.5}", v.0), format!("{:.5}", v.1)]),
        );
        line.extend(columns.iter().map(|&c| format!("{:.5}", r.x[c])));
        w.write_record(&line).unwrap();
    }
    w.flush().unwrap();
    println!("wrote {}", path.display());

    // The same law before and after the lock, to see whether its shape repeats.
    let mut laws = vec![];
    for (label, until) in [("through 2013", 2013), ("every year", 2026)] {
        let all: Vec<Case> = rows
            .iter()
            .filter(|r| r.year <= until)
            .map(|r| case(r, &columns, 0))
            .collect();
        let law = fit(&all, kinds["makoto"], 11);
        println!("{label}: spread {:.2}", law.k);
        let slopes: Vec<Value> = columns
            .iter()
            .enumerate()
            .map(|(i, &c)| {
                println!("  {:24} {:+.3} per {:.2}", INPUTS[c].0, law.beta[i + 1], law.scale[i]);
                json!({"input": INPUTS[c].0, "slope": law.beta[i + 1], "mean": law.mid[i], "unit": law.scale[i]})
            })
            .collect();
        let folds: Vec<Value> = law
            .folds
            .iter()
            .zip(&law.beta[columns.len() + 1..])
            .map(|(f, b)| {
                let axes: Vec<(&str, f64)> = f
                    .axes
                    .iter()
                    .map(|a| (INPUTS[columns[a.0]].0, a.1))
                    .collect();
                println!("  fold {b:+.3} x max(0, {axes:?} {:+.3})", f.bias);
                json!({"weight": b, "axes": axes, "bias": f.bias})
            })
            .collect();
        laws.push(json!({"fitted": label, "constant": law.beta[0], "spread": law.k, "slopes": slopes, "folds": folds}));
    }
    write(root, &format!("law-{}", tier.key()), &json!(laws));
}

/// Inputs dealt to the wrong earthquakes must gain nothing, and planted
/// effects of known size must be seen.
pub fn check(root: &Path, tier: Tier) {
    let rows = World::read(root).rows();
    let rows: Vec<Row> = rows.into_iter().filter(|r| tier.keep(r)).collect();
    let kinds = locked(root, tier);
    let splits = blocks(&LATER, tier);
    let columns = tier.columns();
    let base = fit(
        &rows.iter().map(|r| case(r, &[0], 0)).collect::<Vec<_>>(),
        Kind::Universal,
        11,
    );
    let mut out = vec![];
    for (label, size) in [
        ("shuffled", None),
        ("planted 0.1", Some(0.1)),
        ("planted 0.2", Some(0.2)),
    ] {
        let seeds: Vec<u64> = (0..6).collect();
        let found = parallel::map(&seeds, |&seed| {
            let mut rng = Rng::new(900 + seed);
            let mut world = rows.clone();
            // Deal every input but size to another earthquake.
            for i in (1..world.len()).rev() {
                let j = rng.below(i + 1);
                for c in columns.iter().skip(1) {
                    let v = world[i].x[*c];
                    world[i].x[*c] = world[j].x[*c];
                    world[j].x[*c] = v;
                }
            }
            if let Some(size) = size {
                // The effect sits on crust thickness, in standard units.
                let n = world.len() as f64;
                let mid = world.iter().map(|r| r.x[6]).sum::<f64>() / n;
                let sd = (world.iter().map(|r| (r.x[6] - mid).powi(2)).sum::<f64>() / n).sqrt();
                for r in &mut world {
                    let c = case(r, &[0], 0);
                    let m = r.ground[0]
                        + (base.mean(&c) - r.ground[0]) * (size * (r.x[6] - mid) / sd).exp();
                    r.count[0] = crate::model::draw(m, base.k, &mut rng);
                }
            }
            let world: Vec<&Row> = world.iter().collect();
            let less: Vec<usize> = columns.iter().copied().filter(|&c| c != 6).collect();
            let v = many(
                &world,
                &[
                    (columns.clone(), kinds["makoto"], 0),
                    (vec![0], Kind::Universal, 0),
                    (less, kinds["makoto"], 0),
                ],
                &splits,
            );
            (compare(&world, &v[0], &v[1]), compare(&world, &v[0], &v[2]))
        });
        for (a, b) in &found {
            println!(
                "{label}: all inputs {:+.4} [{:+.4}, {:+.4}], crust alone {:+.4} p {:.4}",
                a.mean, a.low, a.high, b.mean, b.p
            );
            out.push(json!({"world": label, "all": a.json(), "crust": b.json()}));
        }
    }
    write(root, &format!("check-{}", tier.key()), &json!(out));
}

/// Could "activity" be an older sequence still running? Repeat the test on
/// zones without any M4.8+ in the year before, in the fit as well as the score.
pub fn quiet(root: &Path) {
    let tier = Tier::First;
    let rows = World::read(root).rows();
    let rows: Vec<&Row> = rows.iter().filter(|r| r.x[9] >= 365f64.ln()).collect();
    let kind = locked(root, tier)["makoto"];
    let less = |g: &str| -> Vec<usize> {
        tier.columns()
            .into_iter()
            .filter(|&c| INPUTS[c].1 != g)
            .collect()
    };
    let wanted = [
        (tier.columns(), kind, 0),
        (vec![0], Kind::Universal, 0),
        (less("activity"), kind, 0),
        (less("record"), kind, 0),
        (less("crust"), kind, 0),
    ];
    let sectors: Vec<Split> = (0..8).map(Split::Sector).collect();
    let mut out = vec![];
    for (view, splits) in [
        ("development", blocks(&DEV, tier)),
        ("later", blocks(&LATER, tier)),
        ("unseen regions", sectors),
    ] {
        let found = many(&rows, &wanted, &splits);
        for (i, name) in ["everything", "activity", "record", "crust"]
            .iter()
            .enumerate()
        {
            let c = compare(&rows, &found[0], &found[i + 1]);
            println!("{view:15} {name:10} n {} {}", c.n, c.text());
            let mut j = c.json();
            j["view"] = json!(view);
            j["group"] = json!(name);
            out.push(j);
        }
    }
    write(root, "quiet", &json!(out));
}

/// Shared excess, its weight and the pairs behind it, by 20 degree region.
type Sums = BTreeMap<(i32, i32), (f64, f64, usize)>;

/// Do places remember? The share of unexplained variation in productivity that
/// two earthquakes have in common, by distance and years between them. The law
/// is fitted to earlier years without the record. Pairs lie a year or more apart.
pub fn memory(root: &Path) {
    let tier = Tier::First;
    let world = World::read(root).rows();
    let kind = locked(root, tier)["makoto"];
    let columns: Vec<usize> = tier
        .columns()
        .into_iter()
        .filter(|&c| INPUTS[c].1 != "record")
        .collect();
    let mut splits = blocks(&DEV, tier);
    splits.extend(blocks(&LATER, tier));
    const FAR: [f64; 9] = [0., 100., 300., 600., 1200., 2500., 5000., 10000., 20038.];
    const LONG: [f64; 5] = [1., 5., 10., 20., 40.];
    let mut out = vec![];
    for silent in [false, true] {
        let rows: Vec<&Row> = world
            .iter()
            .filter(|r| !silent || r.x[9] >= 365f64.ln())
            .collect();
        // Excess, expected own aftershocks and variance, each from a past fit.
        let parts = parallel::map(&splits, |&split| {
            let Split::Block(from, to) = split else {
                unreachable!()
            };
            let train: Vec<Case> = rows
                .iter()
                .filter(|r| crate::table::year(r.q.t + crate::table::DAY) < from)
                .map(|r| case(r, &columns, 0))
                .collect();
            let law = fit(&train, kind, 11);
            let mut found: Vec<_> = rows
                .iter()
                .filter(|r| (from..=to).contains(&r.year) && r.share > 0.)
                .map(|r| {
                    let m = law.mean(&case(r, &columns, 0));
                    let v = m + m * m / law.k;
                    (*r, r.count[0] - m, m - r.ground[0], v, law.k)
                })
                .collect();
            // Take out the block's overall error, or every pair would share it.
            let (over, due) = found.iter().fold((0., 0.), |s, f| {
                (s.0 + f.1 * f.2 / f.3, s.1 + f.2 * f.2 / f.3)
            });
            found.iter_mut().for_each(|f| f.1 -= f.2 * over / due);
            found
        });
        let v = parts.concat();
        let k = v.iter().map(|v| v.4).sum::<f64>() / v.len() as f64;
        // Sums for each view, kept by the later earthquake's region for resampling.
        let mut views: Vec<(String, Sums)> = vec![];
        for w in FAR.windows(2) {
            views.push((format!("{} to {} km", w[0], w[1]), BTreeMap::new()));
        }
        for w in LONG.windows(2) {
            views.push((
                format!("within 300 km, {} to {} years", w[0], w[1]),
                BTreeMap::new(),
            ));
        }
        for i in 0..v.len() {
            for j in 0..i {
                let gap = (v[i].0.q.t - v[j].0.q.t).abs() / 365.25;
                if gap < 1. {
                    continue;
                }
                let (a, b) = (&v[i].0.q, &v[j].0.q);
                if (a.z - b.z).abs() >= 100. {
                    continue;
                }
                let km = crate::table::far((a.lat, a.lon), (b.lat, b.lon));
                let Some(near) = FAR.windows(2).position(|w| km >= w[0] && km < w[1]) else {
                    continue;
                };
                let heft = v[i].2 * v[j].2 / (v[i].3 * v[j].3);
                let add = (v[i].1 * v[j].1 * heft, v[i].2 * v[j].2 * heft);
                let at = (block(v[i].0).0, block(v[i].0).1);
                let mut put = |n: usize| {
                    let s = views[n].1.entry(at).or_default();
                    s.0 += add.0;
                    s.1 += add.1;
                    s.2 += 1;
                };
                put(near);
                if km < 300. {
                    if let Some(l) = LONG.windows(2).position(|w| gap >= w[0] && gap < w[1]) {
                        put(FAR.len() - 1 + l);
                    }
                }
            }
        }
        println!(
            "{} earthquakes, {}",
            v.len(),
            if silent {
                "zones silent for a year"
            } else {
                "every zone"
            }
        );
        for (name, sums) in &views {
            let parts: Vec<(f64, f64)> = sums.values().map(|s| (s.0, s.1)).collect();
            let pairs: usize = sums.values().map(|s| s.2).sum();
            let ratio = |v: &mut dyn Iterator<Item = (f64, f64)>| {
                let s = v.fold((0., 0.), |s, x| (s.0 + x.0, s.1 + x.1));
                k * s.0 / s.1
            };
            let mean = ratio(&mut parts.iter().copied());
            let mut rng = Rng::new(31);
            let mut draws: Vec<f64> = (0..4000)
                .map(|_| ratio(&mut (0..parts.len()).map(|_| parts[rng.below(parts.len())])))
                .collect();
            draws.sort_by(f64::total_cmp);
            println!(
                "  {name:32} {pairs:7} pairs  shared {:+.3} [{:+.3}, {:+.3}]",
                mean, draws[100], draws[3899]
            );
            out.push(
                json!({"silent": silent, "view": name, "pairs": pairs, "shared": mean,
                            "low": draws[100], "high": draws[3899], "regions": parts.len()}),
            );
        }
    }
    write(root, "memory", &json!(out));
}
