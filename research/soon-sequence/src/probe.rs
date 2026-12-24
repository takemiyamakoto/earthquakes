//! Two looks at what sequences say, neither of which fits anything.
//!
//! `shares` asks how many aftershocks followed for each one due, by what an
//! earthquake had shown before. `residue` asks what the finished design in
//! docs/next.md still misses, by the same summaries. Both read 2000-2013 only.
use crate::engine::{Book, Kernels, Trait};
use crate::learn::{Form, Kin, Late, Moment, ALONE};
use crate::reference::MEMORY;
use crate::trial::{begin, places, variants, Setup, Sight, Spot, Variant, ALL, TESTED};
use curved_patches::parallel;

/// The plain model, whose records these are.
fn plain() -> Variant {
    let v = variants().into_iter().find(|v| v.name == "again");
    v.expect("a variant")
}
fn late(l: Late) -> Form {
    Form {
        kin: None,
        late: [Some((l, 1.)), None],
    }
}
fn kin(k: Kin) -> Form {
    Form {
        kin: Some(k),
        ..ALONE
    }
}
/// The one record that each form above reads.
fn record(m: &Moment, forms: &[Form], n: usize, at: usize) -> [f64; 2] {
    let of = match n.checked_sub(1) {
        None => m.own[at],
        Some(n) if forms[n].kin.is_some() => m.more[n].0[at],
        Some(n) => m.more[n].1[0][at],
    };
    of.map(f64::from)
}

/// Aftershocks that followed against those due, for every earthquake at every
/// issue of 2000-2013, by what it had shown.
pub fn shares(set: &Setup, spots: &[Vec<Spot>], days: f64) {
    let v = plain();
    let blocks = set.blocks(days, ALL, Trait::Place);
    let last = blocks.len() - 1;
    let start = begin(set, &blocks, &v, days, last, spots[last].len());
    let s = Sight::new(set, &blocks, &v, last, &start);
    let list = [
        ("day", late(Late::Days(1.))),
        ("week", late(Late::Days(7.))),
        ("month", late(Late::Days(30.))),
        ("clan day", late(Late::Clan(1.))),
        ("clan week", late(Late::Clan(7.))),
        ("kin at birth", kin(Kin::Birth)),
        ("kin now", kin(Kin::Parents)),
    ];
    let forms = list.map(|l| l.1);
    let mut names = vec!["all"];
    names.extend(list.map(|l| l.0));
    let mut jobs = vec![];
    for b in TESTED..blocks.len() {
        let span = blocks[b].span;
        let n = ((span.end - span.start) / days).round() as usize;
        jobs.extend((0..n).map(|k| (b, span.start + k as f64 * days)));
    }
    let natal: Vec<_> = (0..blocks.len())
        .map(|b| s.links.natal(&set.book, &blocks[b], &s.powers[b]))
        .collect();
    let owed = [0.003, 0.01, 0.03, 0.1, 0.3, 1., 3., 10.];
    let born = [1e-9, 0.03, 0.1, 0.3, 0.6, 1., 2., 4., 8., 16.];
    // For each table: owed by born, then due and got.
    let found = parallel::map(&jobs, |&(b, issue)| {
        let (book, q) = (&set.book, &s.powers[b]);
        let m = Moment::new(book, &blocks[b], q, &s.links, &natal[b], issue, &forms);
        let mut sums = vec![[[0_f64; 2]; 11 * 9]; names.len()];
        for (at, &due) in m.due.iter().enumerate().filter(|d| *d.1 > 0.) {
            let i = m.first + at;
            let got = s.links.born(i, issue + days) - s.links.born(i, issue);
            for (n, t) in sums.iter_mut().enumerate() {
                let [o, w] = record(&m, &forms, n, at);
                let row = owed.partition_point(|c| *c < w);
                let to = &mut t[11 * row + born.partition_point(|c| *c < o)];
                *to = [to[0] + due, to[1] + got];
            }
        }
        sums
    });
    for (n, name) in names.iter().enumerate() {
        println!("{name}: rows by expected {owed:?}, columns by recorded {born:?}");
        for r in 0..9 {
            let cells: Vec<String> = (0..11)
                .map(|c| {
                    let [due, got] = found.iter().fold([0.; 2], |a, f| {
                        let v = f[n][11 * r + c];
                        [a[0] + v[0], a[1] + v[1]]
                    });
                    if due < 3. {
                        "        -".into()
                    } else {
                        format!("{:4.2}/{due:<4.0}", got / due)
                    }
                })
                .collect();
            println!("  {}", cells.join(" "));
        }
    }
}

/// Summaries of what the sources of a cell have shown. First the mean log of
/// recorded over expected, weighted by what each source sends, for its own
/// record and for each form. Then the same from records pooled over sources.
fn records(book: &Book, k: &Kernels, m: &Moment, forms: &[Form], cell: usize) -> Vec<f64> {
    const H: f64 = 0.6;
    let n = 1 + forms.len();
    let (mut mean, mut all) = (vec![0.; n], 1e-12);
    let mut pool = vec![[0.; 3]; n];
    for &(i, slot) in book.seen(cell, m.issue - MEMORY, m.issue) {
        let (part, at) = (k.part(slot), i as usize - m.first);
        if part <= 0. || m.due[at] <= 0. {
            continue;
        }
        let due = m.due[at] * part;
        all += due;
        for j in 0..n {
            let [o, w] = record(m, forms, j, at);
            mean[j] += due * ((1. + o) / (1. + H * w)).ln();
            pool[j][0] += part * o;
            pool[j][1] += part * H * w;
            pool[j][2] += part * part * H * w;
        }
    }
    let pooled = pool.into_iter().map(|[o, w, s]| {
        // The weight of a typical source turns sums back into counts.
        let unit = (s / w.max(1e-12)).max(1e-12);
        ((1. + o / unit) / (1. + w / unit)).ln()
    });
    mean.into_iter().map(|v| v / all).chain(pooled).collect()
}

/// What the finished design in docs/next.md still misses. Bins the spots by a
/// summary of what sequences have shown, and corrects each window by the
/// recorded over expected of earlier windows in the same bin. A summary that
/// earns nothing here can add nothing to the design on its own.
pub fn residue(set: &Setup, spots: &[Vec<Spot>], goal: &[Vec<f64>], days: f64) {
    let v = plain();
    let blocks = set.blocks(days, ALL, Trait::Place);
    let list = [
        ("day", late(Late::Days(1.))),
        ("week", late(Late::Days(7.))),
        ("month", late(Late::Days(30.))),
        ("quarter", late(Late::Days(91.))),
        ("clan day", late(Late::Clan(1.))),
        ("clan week", late(Late::Clan(7.))),
        ("clan month", late(Late::Clan(30.))),
        ("clan", kin(Kin::Clan)),
        ("kin at birth", kin(Kin::Birth)),
        ("kin now", kin(Kin::Parents)),
    ];
    let forms = list.map(|l| l.1);
    // For each window and spot, the summaries.
    let seen: Vec<Vec<Vec<f64>>> = (TESTED..blocks.len())
        .map(|b| {
            let start = begin(set, &blocks, &v, days, b, spots[b].len());
            let s = Sight::new(set, &blocks, &v, b, &start);
            let of = |c: usize, m: &Moment| records(&set.book, &s.k, m, &forms, c);
            s.moments(b, &forms, &places(&spots[b]), of)
        })
        .collect();
    let mut names = vec!["own".to_string()];
    names.extend(list.iter().map(|l| l.0.to_string()));
    let names: Vec<String> = ["mean", "pooled"]
        .iter()
        .flat_map(|k| names.iter().map(move |n| format!("{n}, {k}")))
        .collect();
    const BINS: usize = 12;
    for (n, name) in names.iter().enumerate() {
        // Edges that split the expected events of all windows evenly.
        let mut all: Vec<(f64, f64)> = vec![];
        for (w, x) in seen.iter().enumerate() {
            let of = spots[w + TESTED].iter().zip(x).zip(&goal[w]);
            all.extend(of.map(|((s, x), g)| (x[n], s.mass * g)));
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let total: f64 = all.iter().map(|v| v.1).sum();
        let (mut sum, mut edges) = (0., vec![]);
        for (x, m) in &all {
            sum += m;
            if sum > total * (edges.len() + 1) as f64 / BINS as f64 && edges.len() < BINS - 1 {
                edges.push(*x);
            }
        }
        edges.dedup();
        let mut past = [[0.; 2]; BINS];
        let (mut gain, mut each) = ([0.; 2], vec![]);
        for (w, x) in seen.iter().enumerate() {
            let mut now = [[0.; 2]; BINS];
            for ((s, x), g) in spots[w + TESTED].iter().zip(x).zip(&goal[w]) {
                let k = edges.partition_point(|e| *e < x[n]);
                if s.event.is_some() {
                    now[k][0] += 1.;
                } else {
                    now[k][1] += s.mass * g;
                }
            }
            // Only the pattern counts here, not the overall level.
            let level = |t: &[[f64; 2]; BINS]| {
                let s = t.iter().fold([0.; 2], |a, v| [a[0] + v[0], a[1] + v[1]]);
                s[0] / s[1].max(1e-9)
            };
            if w > 1 {
                let l = level(&past);
                let turn = past.map(|v| ((v[0] + 100.) / (v[1] * l + 100.)).ln());
                let got: f64 = (0..BINS).map(|k| now[k][0] * turn[k]).sum();
                let more: f64 = (0..BINS).map(|k| now[k][1] * turn[k].exp_m1()).sum();
                let events: f64 = now.iter().map(|v| v[0]).sum();
                gain[0] += got - more;
                gain[1] += events;
                each.push(format!("{:+.4}", (got - more) / events));
            }
            for (p, v) in past.iter_mut().zip(now) {
                *p = [p[0] + v[0], p[1] + v[1]];
            }
        }
        let ratio: Vec<String> = past[..=edges.len()]
            .iter()
            .map(|v| format!("{:.2}", v[0] / v[1]))
            .collect();
        println!(
            "  {name:22} {:+.4}  by window {}  recorded/expected {}",
            gain[0] / gain[1],
            each.join(" "),
            ratio.join(" ")
        );
    }
}
