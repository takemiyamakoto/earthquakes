//! Boosted regression trees on the likelihood that the folded surface uses:
//! each row adds `hit * ln r - mass * r`. Trees can bend anywhere and in any
//! combination, so they show whether folds miss structure worth having.
use crate::fold::Row;
use curved_patches::rng::Rng;

const BINS: usize = 48;

/// How trees are grown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub depth: usize,
    pub rate: f64,
    /// Fewest expected events in a leaf.
    pub least: f64,
    pub ridge: f64,
    pub most: usize,
}
/// The design in docs/next.md.
pub const PLAIN: Shape = Shape {
    depth: 4,
    rate: 0.05,
    least: 25.,
    ridge: 20.,
    most: 400,
};

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(into = "Plain", from = "Plain")]
struct Node {
    column: usize,
    /// Rows with a bin at or below this go to the first child.
    cut: u8,
    child: usize,
    value: f64,
}
/// Saved as plain lists, because forests hold tens of thousands of nodes.
type Plain = (usize, u8, usize, f64);
impl From<Plain> for Node {
    fn from((column, cut, child, value): Plain) -> Self {
        Self {
            column,
            cut,
            child,
            value,
        }
    }
}
impl From<Node> for Plain {
    fn from(n: Node) -> Self {
        (n.column, n.cut, n.child, n.value)
    }
}
type Tree = Vec<Node>;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Forest {
    columns: Vec<usize>,
    edges: Vec<Vec<f64>>,
    bias: f64,
    trees: Vec<Tree>,
}

fn walk(tree: &Tree, bin: impl Fn(usize) -> u8) -> f64 {
    let mut at = 0;
    while tree[at].child != 0 {
        at = tree[at].child + usize::from(bin(tree[at].column) > tree[at].cut);
    }
    tree[at].value
}

impl Forest {
    pub fn log(&self, x: &[f64]) -> f64 {
        let bins: Vec<u8> = self
            .columns
            .iter()
            .zip(&self.edges)
            .map(|(&c, e)| e.partition_point(|v| *v < x[c]) as u8)
            .collect();
        let sum: f64 = self.trees.iter().map(|t| walk(t, |c| bins[c])).sum();
        (self.bias + sum).clamp(-3., 3.)
    }
    /// `log` for many places at once, given their bins column by column. Node
    /// after node, every place that has come to it moves on to one of its
    /// children. That takes a few steps for sixteen places at a time.
    fn logs(&self, places: usize, bins: &[Vec<u8>]) -> Vec<f64> {
        let mut sum = vec![0.; places];
        let mut at = vec![0_u8; places];
        for t in &self.trees {
            assert!(t.len() <= usize::from(u8::MAX));
            at.fill(0);
            // Children come after their parent.
            for (i, n) in t.iter().enumerate().filter(|v| v.1.child != 0) {
                let (here, child) = (i as u8, n.child as u8);
                for (at, bin) in at.iter_mut().zip(&bins[n.column]) {
                    let next = child + u8::from(*bin > n.cut);
                    *at = if *at == here { next } else { *at };
                }
            }
            for (s, at) in sum.iter_mut().zip(&at) {
                *s += t[usize::from(*at)].value;
            }
        }
        sum.iter().map(|s| (self.bias + s).clamp(-3., 3.)).collect()
    }
    fn bins(&self, x: &[Vec<f64>]) -> Vec<Vec<u8>> {
        let each = self.columns.iter().zip(&self.edges);
        each.map(|(&c, e)| {
            let bin = |x: &Vec<f64>| e.partition_point(|v| *v < x[c]) as u8;
            x.iter().map(bin).collect()
        })
        .collect()
    }
}

struct Table<'a> {
    rows: &'a [&'a Row],
    width: usize,
    /// Bins, one row after another, so that one pass over a row fills every
    /// histogram.
    bins: Vec<u8>,
}
impl Table<'_> {
    fn row(&self, i: usize) -> &[u8] {
        &self.bins[i * self.width..(i + 1) * self.width]
    }
}

fn table<'a>(rows: &'a [&'a Row], columns: &[usize], edges: &[Vec<f64>]) -> Table<'a> {
    let bins = rows
        .iter()
        .flat_map(|r| {
            let of = columns.iter().zip(edges);
            of.map(|(&c, e)| e.partition_point(|v| *v < r.x[c]) as u8)
        })
        .collect();
    Table {
        rows,
        width: columns.len(),
        bins,
    }
}

type Sums = Vec<[[f64; 2]; BINS]>;
/// Residuals and curvature of some rows by bin, for every column.
fn sums(t: &Table, slope: &[[f64; 2]], ids: &[u32]) -> Sums {
    let mut out = vec![[[0.; 2]; BINS]; t.width];
    for &i in ids {
        let [g, h] = slope[i as usize];
        for (o, &b) in out.iter_mut().zip(t.row(i as usize)) {
            let s = &mut o[b as usize];
            s[0] += g;
            s[1] += h;
        }
    }
    out
}

/// One tree on the current residuals. Each tree sees 60% of the rows, or of
/// the groups when rows belong to some.
fn grow(t: &Table, groups: &[u32], shape: &Shape, eta: &[f64], rng: &mut Rng) -> Tree {
    let n = t.rows.len();
    let ids: Vec<u32> = if groups.is_empty() {
        (0..n as u32).filter(|_| rng.unit() < 0.6).collect()
    } else {
        let most = groups.iter().max().map_or(0, |g| *g as usize + 1);
        let keep: Vec<bool> = (0..most).map(|_| rng.unit() < 0.6).collect();
        (0..n as u32)
            .filter(|&i| keep[groups[i as usize] as usize])
            .collect()
    };
    let slope: Vec<[f64; 2]> = t
        .rows
        .iter()
        .zip(eta)
        .map(|(r, e)| {
            let m = r.mass * e.exp();
            [r.hit - m, m]
        })
        .collect();
    let columns: Vec<usize> = (0..t.width).filter(|_| rng.unit() < 0.7).collect();
    let blank = Node {
        column: 0,
        cut: 0,
        child: 0,
        value: 0.,
    };
    let mut tree = vec![blank];
    let first = sums(t, &slope, &ids);
    let mut open = vec![(0, ids, first)];
    for depth in 0..=shape.depth {
        let mut next = vec![];
        for (at, ids, all) in open {
            let (g, h) = all[0]
                .iter()
                .fold((0., 0.), |a, s| (a.0 + s[0], a.1 + s[1]));
            tree[at].value = shape.rate * g / (h + shape.ridge);
            if depth == shape.depth {
                continue;
            }
            let score = |g: f64, h: f64| g * g / (h + shape.ridge);
            let mut best = (2., 0, 0_u8);
            for &c in &columns {
                let (mut a, mut b) = (0., 0.);
                for (cut, s) in all[c].iter().enumerate() {
                    a += s[0];
                    b += s[1];
                    if b < shape.least || h - b < shape.least {
                        continue;
                    }
                    let gain = score(a, b) + score(g - a, h - b) - score(g, h);
                    if gain > best.0 {
                        best = (gain, c, cut as u8);
                    }
                }
            }
            if best.0 <= 2. {
                continue;
            }
            let (_, column, cut) = best;
            let child = tree.len();
            tree[at] = Node {
                column,
                cut,
                child,
                value: 0.,
            };
            tree.extend([blank, blank]);
            let (a, b): (Vec<u32>, Vec<u32>) = ids
                .into_iter()
                .partition(|&i| t.row(i as usize)[column] <= cut);
            // Sum the smaller child and take it from the parent for the other.
            let less = sums(t, &slope, if a.len() < b.len() { &a } else { &b });
            let mut more = all;
            for (m, l) in more.iter_mut().flatten().zip(less.iter().flatten()) {
                m[0] -= l[0];
                m[1] -= l[1];
            }
            let (x, y) = if a.len() < b.len() {
                (less, more)
            } else {
                (more, less)
            };
            next.push((child, a, x));
            next.push((child + 1, b, y));
        }
        open = next;
    }
    tree
}

fn boost(
    rows: &[&Row],
    groups: &[u32],
    check: Option<&[&Row]>,
    columns: &[usize],
    shape: &Shape,
    seed: u64,
) -> (Forest, usize) {
    let edges: Vec<Vec<f64>> = columns
        .iter()
        .map(|&c| {
            let mut v: Vec<f64> = rows
                .iter()
                .step_by(1 + rows.len() / 50_000)
                .map(|r| r.x[c])
                .collect();
            v.sort_by(f64::total_cmp);
            let mut e: Vec<f64> = (1..BINS).map(|k| v[k * (v.len() - 1) / BINS]).collect();
            e.dedup();
            e
        })
        .collect();
    let t = table(rows, columns, &edges);
    let (hit, mass) = rows
        .iter()
        .fold((0., 0.), |a, r| (a.0 + r.hit, a.1 + r.mass));
    let bias = (hit / mass).ln();
    let mut out = Forest {
        columns: columns.to_vec(),
        edges,
        bias,
        trees: vec![],
    };
    let mut eta = vec![bias; rows.len()];
    let other = check.map(|c| table(c, columns, &out.edges));
    let mut held = vec![bias; check.map_or(0, <[&Row]>::len)];
    let mut rng = Rng::new(seed);
    let judge = |c: &[&Row], e: &[f64]| crate::fold::likelihood(c, e);
    let mut best = (check.map_or(0., |c| judge(c, &held)), 0);
    for n in 1..=shape.most {
        let tree = grow(&t, groups, shape, &eta, &mut rng);
        for (i, e) in eta.iter_mut().enumerate() {
            *e += walk(&tree, |c| t.row(i)[c]);
        }
        if let (Some(c), Some(o)) = (check, &other) {
            for (i, e) in held.iter_mut().enumerate() {
                *e += walk(&tree, |c| o.row(i)[c]);
            }
            let v = judge(c, &held);
            if v > best.0 {
                best = (v, n);
            }
            if n > best.1 + 60 {
                break;
            }
        }
        out.trees.push(tree);
    }
    (out, best.1)
}

/// The later rows in `check` decide how many trees to grow, then join the fit.
pub fn fit(train: &[&Row], check: &[&Row], columns: &[usize], seed: u64) -> Forest {
    let most = boost(train, &[], Some(check), columns, &PLAIN, seed).1;
    let all: Vec<&Row> = train.iter().chain(check).copied().collect();
    boost(
        &all,
        &[],
        None,
        columns,
        &Shape { most, ..PLAIN },
        again(seed),
    )
    .0
}
/// The seed of the refit that follows a search for the number of trees.
fn again(seed: u64) -> u64 {
    seed ^ 0x5bd1
}

/// The log corrections of one forest for some rows after every `step` trees,
/// starting with none.
pub fn stages(
    (train, groups): (&[&Row], &[u32]),
    columns: &[usize],
    shape: &Shape,
    seed: u64,
    step: usize,
    read: &[&Row],
) -> Vec<Vec<f64>> {
    let f = boost(train, groups, None, columns, shape, again(seed)).0;
    let t = table(read, columns, &f.edges);
    let mut eta = vec![f.bias; read.len()];
    let held = |eta: &[f64]| eta.iter().map(|e| e.clamp(-3., 3.)).collect();
    let mut out: Vec<Vec<f64>> = vec![held(&eta)];
    for (n, tree) in f.trees.iter().enumerate() {
        for (i, e) in eta.iter_mut().enumerate() {
            *e += walk(tree, |c| t.row(i)[c]);
        }
        if (n + 1) % step == 0 {
            out.push(held(&eta));
        }
    }
    out
}

/// Several forests grown from different random draws, averaged in the log.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Grove(Vec<Forest>);
impl Grove {
    pub fn fit(train: &[&Row], check: &[&Row], columns: &[usize], seed: u64, n: u64) -> Self {
        let seeds: Vec<u64> = (0..n).map(|k| seed + 7919 * k).collect();
        Self(curved_patches::parallel::map(&seeds, |&s| {
            fit(train, check, columns, s)
        }))
    }
    /// The same with the number of trees, `shape.most`, already chosen. Trials
    /// read `stages` instead. A model to publish needs the forests themselves.
    pub fn grow(
        rows: &[&Row],
        groups: &[u32],
        columns: &[usize],
        shape: &Shape,
        seed: u64,
        n: u64,
    ) -> Self {
        let seeds: Vec<u64> = (0..n).map(|k| again(seed + 7919 * k)).collect();
        Self(curved_patches::parallel::map(&seeds, |&s| {
            boost(rows, groups, None, columns, shape, s).0
        }))
    }
    pub fn log(&self, x: &[f64]) -> f64 {
        self.0.iter().map(|f| f.log(x)).sum::<f64>() / self.0.len() as f64
    }
    /// `log` for many places at once.
    pub fn logs(&self, x: &[Vec<f64>]) -> Vec<f64> {
        let mut sum = vec![0.; x.len()];
        let mut last: Option<(&Forest, Vec<Vec<u8>>)> = None;
        for f in &self.0 {
            // Forests grown on the same rows share their bins.
            let same = |v: &(&Forest, _)| v.0.columns == f.columns && v.0.edges == f.edges;
            let bins = last.take().filter(same);
            let bins = bins.map_or_else(|| f.bins(x), |v| v.1);
            let logs = f.logs(x.len(), &bins);
            sum.iter_mut().zip(logs).for_each(|(a, v)| *a += v);
            last = Some((f, bins));
        }
        sum.iter().map(|s| s / self.0.len() as f64).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(n: usize, seed: u64, truth: impl Fn(&[f64]) -> f64) -> Vec<Row> {
        let mut rng = Rng::new(seed);
        let mut out = vec![];
        for _ in 0..n {
            let x: Vec<f64> = (0..6).map(|_| rng.normal()).collect();
            let r = truth(&x);
            // Each point stands for one tenth of an expected event.
            let hit = f64::from(u8::from(rng.unit() < 0.1 * r));
            out.push(Row { x, hit, mass: 0.1 });
        }
        out
    }
    fn gain(f: &Forest, rows: &[Row], base: f64) -> f64 {
        let hits: f64 = rows.iter().map(|r| r.hit).sum();
        rows.iter()
            .map(|r| {
                let l = f.log(&r.x);
                r.hit * (l - base) - r.mass * (l.exp() - base.exp())
            })
            .sum::<f64>()
            / hits
    }

    #[test]
    fn trees_find_a_corner_and_ignore_noise() {
        let truth = |x: &[f64]| if x[0] > 0.5 && x[3] < 0. { 3. } else { 0.7 };
        let [a, b, c] = [(60_000, 1), (20_000, 2), (40_000, 3)].map(|(n, s)| world(n, s, truth));
        let refs = |v: &'static [Row]| v.iter().collect::<Vec<_>>();
        let leak = |v: Vec<Row>| -> &'static [Row] { Box::leak(v.into_boxed_slice()) };
        let columns: Vec<usize> = (0..6).collect();
        let base = |c: &[Row]| {
            (c.iter().map(|r| r.hit).sum::<f64>() / c.iter().map(|r| r.mass).sum::<f64>()).ln()
        };
        let f = fit(&refs(leak(a)), &refs(leak(b)), &columns, 1);
        let g = gain(&f, &c, base(&c));
        assert!(g > 0.12, "{g}");
        let [a, b, c] = [(60_000, 4), (20_000, 5), (40_000, 6)].map(|(n, s)| world(n, s, |_| 1.));
        let f = fit(&refs(leak(a)), &refs(leak(b)), &columns, 1);
        let g = gain(&f, &c, base(&c));
        assert!(g > -0.01 && g < 0.01, "{g}");
    }

    #[test]
    fn stages_match_forests_grown_to_the_same_size() {
        let truth = |x: &[f64]| if x[1] > 0. { 2. } else { 0.5 };
        let (a, b) = (world(20_000, 7, truth), world(500, 8, truth));
        let (a, b): (Vec<&Row>, Vec<&Row>) = (a.iter().collect(), b.iter().collect());
        let columns: Vec<usize> = (0..6).collect();
        let shape = Shape { most: 30, ..PLAIN };
        let groups: Vec<u32> = (0..a.len() as u32).map(|i| i / 50).collect();
        for groups in [vec![], groups] {
            let read = stages((&a, &groups), &columns, &shape, 5, 10, &b);
            assert_eq!(read.len(), 4);
            for (most, read) in [(10, &read[1]), (30, &read[3])] {
                let of = Shape { most, ..PLAIN };
                let g = Grove::grow(&a, &groups, &columns, &of, 5, 1);
                let many: Vec<Vec<f64>> = b.iter().map(|r| r.x.clone()).collect();
                for ((r, v), all) in b.iter().zip(read).zip(g.logs(&many)) {
                    assert!((g.log(&r.x) - v).abs() < 1e-12);
                    assert_eq!(g.log(&r.x), all);
                }
            }
        }
    }
}
