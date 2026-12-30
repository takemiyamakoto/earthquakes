//! Enumerate every issued cell. A cached factor is reused only when every
//! feature is on the same side of every split in every constituent tree.
use crate::{
    archive::{self, PARTS},
    data::{root, Result},
    engine::{Block, Book, Kernels, Powers, Theta},
    fold::{Crease, Surface},
    frozen::Forests,
    learn::{self, Links, Moment},
    reference::Etas,
    space,
    trial::{self, Setup, Variant},
};
use curved_patches::parallel;
use serde::Deserialize;
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};
pub const CELLS: usize = 130392;
pub const WIDTH: usize = 5;
pub const CHUNK: usize = 24;
#[derive(Deserialize)]
struct Cuts {
    columns: Vec<usize>,
    edges: Vec<Vec<f64>>,
}
struct Index([Vec<f64>; 26]);
impl Index {
    fn new(f: &Forests) -> Self {
        let mut values: [Vec<f64>; 26] = std::array::from_fn(|_| vec![]);
        let groups: &[_] = match f {
            Forests::Own(v) => v,
            Forests::Joint(v) => v,
        };
        for g in groups {
            let all: Vec<Cuts> = serde_json::from_slice(&serde_json::to_vec(g).unwrap()).unwrap();
            for forest in all {
                for (k, edges) in forest.columns.into_iter().zip(forest.edges) {
                    if k < 26 {
                        values[k].extend(edges)
                    }
                }
            }
        }
        for v in &mut values {
            v.sort_by(f64::total_cmp);
            v.dedup();
            assert!(v.len() < 256)
        }
        Self(values)
    }
    fn key(&self, x: &[f64; 26]) -> [u8; 26] {
        std::array::from_fn(|k| self.0[k].partition_point(|a| *a < x[k]) as u8)
    }
}
struct Physics<'a> {
    book: &'a Book,
    b: &'a Block,
    t: Theta,
    k: Kernels,
    q: Powers,
    l: Links,
}
impl<'a> Physics<'a> {
    fn new(book: &'a Book, blocks: &'a [Block], v: &Variant, x: &crate::engine::Vector) -> Self {
        let b = blocks.last().unwrap();
        let t = Theta::new(x);
        let k = Kernels::new(book, &t, 0..b.parents().end);
        let l = Links::new(book, &t, &k, &blocks.iter().collect::<Vec<_>>(), v.honest);
        Self {
            book,
            b,
            t,
            k,
            q: b.powers(book, &t),
            l,
        }
    }
    fn moment(&self, v: &Variant, day: f64) -> Moment {
        Moment::new(self.book, self.b, &self.q, &self.l, &v.form, day)
    }
}
#[derive(Deserialize)]
struct Weights {
    columns: Vec<usize>,
    mean: Vec<f64>,
    deviation: Vec<f64>,
    bias: f64,
    tilt: Vec<f64>,
    creases: Vec<Bend>,
}
#[derive(Deserialize)]
struct Bend {
    axes: Vec<(usize, f64)>,
    bias: f64,
    weight: f64,
}
pub fn parse(value: serde_json::Value) -> Result<Surface> {
    let Weights {
        columns,
        mean,
        deviation,
        bias,
        tilt,
        creases,
    } = serde_json::from_value(value)?;
    Ok(Surface {
        columns,
        mean,
        deviation,
        bias,
        tilt,
        creases: creases
            .into_iter()
            .map(|b| Crease {
                axes: b.axes,
                bias: b.bias,
                weight: b.weight,
            })
            .collect(),
    })
}
pub fn file(h: usize, y: usize, i: usize) -> PathBuf {
    root().join(format!(".cache/showcase/v1/world-{h}-{y}-{i:03}.zst"))
}
fn save(path: &std::path::Path, chunk: &[Vec<[f32; WIDTH]>]) -> Result<()> {
    let temp = path.with_extension("tmp");
    let mut z = Command::new("zstd")
        .args(["-1", "-T1", "-qf", "-o"])
        .arg(&temp)
        .stdin(Stdio::piped())
        .spawn()?;
    let mut stdin = z.stdin.take().unwrap();
    for j in 0..WIDTH {
        let mut bytes = Vec::with_capacity(4 * CELLS * chunk.len());
        for c in 0..CELLS {
            let mut prev = 0;
            for row in chunk {
                let v = row[c][j];
                assert!(v.is_finite() && v > 0.);
                let bits = v.to_bits();
                bytes.extend_from_slice(&(bits ^ prev).to_le_bytes());
                prev = bits;
            }
        }
        stdin.write_all(&bytes)?;
    }
    drop(stdin);
    if !z.wait()?.success() {
        return Err("zstd failed".into());
    }
    fs::rename(temp, path)?;
    Ok(())
}
pub fn load(h: usize, y: usize, i: usize) -> Result<Vec<Vec<[f32; WIDTH]>>> {
    let o = Command::new("zstd")
        .args(["-dcq"])
        .arg(file(h, y, i))
        .output()?;
    let n = o.stdout.len() / (WIDTH * 4 * CELLS);
    if !o.status.success() || n == 0 || n > CHUNK || o.stdout.len() != n * WIDTH * 4 * CELLS {
        return Err("bad block".into());
    }
    let mut out = vec![vec![[0.; WIDTH]; CELLS]; n];
    let mut it = o.stdout.chunks_exact(4);
    for j in 0..WIDTH {
        for c in 0..CELLS {
            let mut prev = 0;
            for row in &mut out {
                prev ^= u32::from_le_bytes(it.next().unwrap().try_into()?);
                row[c][j] = f32::from_bits(prev);
            }
        }
    }
    Ok(out)
}
fn preflight(y: usize) -> Result<()> {
    if !(2000..=2026).contains(&y) || !y.is_multiple_of(2) {
        return Err("outside retrospective schedule".into());
    }
    Ok(())
}
pub fn run(first: usize, last: usize, only: usize) -> Result<()> {
    preflight(first)?;
    preflight(last)?;
    if last > 2012 {
        crate::rolling::selection()?;
    }
    if only != 0 && !archive::DAYS.contains(&only) {
        return Err("unsupported horizon".into());
    }
    for name in [
        "regions-2026-false",
        "proximity-1973-3.95-476450",
        "proximity-1973-4.75-145494",
    ] {
        if !root().join(format!(".cache/soon/{name}-1.json")).is_file() {
            return Err(format!("missing required Soon data {name}").into());
        }
    }
    let clock = std::time::Instant::now();
    let log = |s: &str| eprintln!("{:.1}s {s}", clock.elapsed().as_secs_f64());
    let set = Setup::new(2026, false)?;
    let grid = &set.w.grid;
    assert_eq!(grid.len(), CELLS);
    log("setup");
    let variants = PARTS.map(crate::mix::variant);
    let merged = trial::merged(&set, &variants[1]).unwrap();
    log("catalog");
    let maps = set.maps_for(&variants[1]);
    log("maps");
    let books = [&set.book, &merged];
    let ns = archive::DAYS.map(|h| archive::spots(h).iter().map(Vec::len).collect::<Vec<_>>());
    for y in (first..=last).step_by(2) {
        let b = (y - 1992) / 2;
        let path = root().join(format!(".cache/outlook/windows/{y}"));
        let model: serde_json::Value =
            serde_json::from_slice(&fs::read(path.join("outlook-model.json"))?)?;
        let flat: serde_json::Value = serde_json::from_slice(&fs::read(path.join("flat.json"))?)?;
        let flat = parse(flat["surface"].clone())?;
        let fixed = set.w.maps(set.starts[b]);
        let past = &set.w.all[..set.book.before(set.starts[b])];
        let rate = past.iter().filter(|e| e.mag >= 5.).count() as f64
            / (set.starts[b] - crate::data::year(1990));
        let steady: Vec<f64> = fixed.share.iter().map(|s| s * rate).collect();
        fs::write(
            root().join(format!(".cache/showcase/v1/steady-{y}.json")),
            serde_json::to_vec(&steady)?,
        )?;
        for (ix, h) in archive::DAYS.into_iter().enumerate() {
            if only != 0 && only != h {
                continue;
            }
            let d = h as f64;
            let n = ((set.ends[b] - set.starts[b]) / d).floor() as usize;
            if (0..n).step_by(CHUNK).all(|i| file(h, y, i).exists()) {
                continue;
            }
            let treepath = archive::basefile(h, y);
            if !treepath.exists() {
                return Err(format!("trees needed {y} {h}").into());
            }
            let forests: Vec<Forests> = serde_json::from_slice(&fs::read(treepath)?)?;
            let indices = forests.iter().map(Index::new).collect::<Vec<_>>();
            let hist = &model["horizons"][ix];
            assert_eq!(hist["days"].as_f64(), Some(d));
            let surface = parse(hist["surface"].clone())?;
            let pars: crate::reference::Params =
                serde_json::from_value(hist["parameters"].clone())?;
            let q = Etas::new(&pars);
            let prints = space::Footprints::new(&set.w.book, grid, &q, set.starts[b], set.ends[b]);
            let fits = PARTS.map(|name| archive::seen(name, h, y, ns[ix][b]));
            assert_eq!(fits[1].x, fits[2].x);
            let blocks: [Vec<Block>; 2] = std::array::from_fn(|j| {
                let v = &variants[j];
                let ms = if j == 0 { &set.maps } else { &maps };
                let ids: Vec<_> = (0..=b).collect();
                parallel::map(&ids, |&a| {
                    Block::new(
                        books[j],
                        ms[a].clone(),
                        crate::reference::Span::new(set.starts[a], set.ends[a], d),
                        v.smallest,
                        v.read,
                    )
                })
            });
            let physics: [Physics; 2] = std::array::from_fn(|j| {
                Physics::new(books[j], &blocks[j], &variants[j], &fits[j].vector())
            });
            let raw: Vec<_> = archive::expected(h, y, ns[ix][b]);
            let s = archive::spots(h).swap_remove(b);
            let mut error = [0_f64; 4];
            log(&format!("ready {y} {h}"));
            for start in (0..n).step_by(CHUNK) {
                let path = file(h, y, start);
                if path.exists() {
                    continue;
                }
                let times: Vec<_> = (start..n.min(start + CHUNK))
                    .map(|i| set.starts[b] + i as f64 * d)
                    .collect();
                let moments: Vec<[Moment; 3]> = parallel::map(&times, |&t| {
                    std::array::from_fn(|p| physics[p.min(1)].moment(&variants[p], t))
                });
                let ids: Vec<_> = (0..CELLS).step_by(128).collect();
                let pieces = parallel::map(&ids, |&a| {
                    let to = CELLS.min(a + 128);
                    let mut out = vec![[0_f32; WIDTH]; (to - a) * times.len()];
                    for c in a..to {
                        let mut before = None;
                        for (i, &issue) in times.iter().enumerate() {
                            let r = &mut out[(c - a) * times.len() + i];
                            let at = (c, issue);
                            if i > 0 && set.book.seen(c, issue).next().is_none() && before.is_some()
                            {
                                r[..3].copy_from_slice(&before.unwrap_or([0.; 3]));
                                continue;
                            }
                            let (eta, x) =
                                space::state(&set.w.book, &prints, grid, &fixed, &q, d, at);
                            let folded = eta * surface.log(&x).exp();
                            let plain = if h == 1 {
                                eta * flat.log(&x).exp()
                            } else {
                                eta
                            };
                            let v = [eta as f32, folded as f32, plain as f32];
                            r[..3].copy_from_slice(&v);
                            before = set.book.seen(c, issue).next().is_none().then_some(v);
                        }
                    }
                    for p in 0..3 {
                        let f = &physics[p.min(1)];
                        let pace = fits[p].pace.as_ref();
                        let mut unique = Vec::new();
                        let mut row = Vec::with_capacity(out.len());
                        let mut memo = std::collections::HashMap::new();
                        for c in a..to {
                            for (i, &issue) in times.iter().enumerate() {
                                let v = learn::view(
                                    f.book,
                                    &f.t,
                                    &f.k,
                                    f.b,
                                    &f.l,
                                    &moments[i][p],
                                    true,
                                    c,
                                );
                                let x = learn::features(
                                    f.book,
                                    grid,
                                    &f.k,
                                    f.b,
                                    &f.q,
                                    &v,
                                    pace,
                                    (c, issue),
                                );
                                let k = *memo.entry(indices[p].key(&x)).or_insert_with(|| {
                                    unique.push(x.to_vec());
                                    unique.len() - 1
                                });
                                row.push((k, v.count(pace)));
                            }
                        }
                        let factors = forests[p].factors(&unique, d);
                        for (r, (i, c)) in out.iter_mut().zip(row) {
                            let value = c * factors[i];
                            if p == 0 {
                                r[3] = value as f32
                            } else {
                                r[4] += (0.5 * value) as f32
                            }
                        }
                    }
                    out
                });
                let mut rows = vec![Vec::with_capacity(CELLS); times.len()];
                for piece in pieces {
                    for c in piece.chunks_exact(times.len()) {
                        for (row, &v) in rows.iter_mut().zip(c) {
                            row.push(v)
                        }
                    }
                }
                for (j, u) in s.iter().enumerate() {
                    let i = ((u.issue - set.starts[b]) / d).round() as usize;
                    if i < start || i >= start + times.len() {
                        continue;
                    }
                    let r = rows[i - start][u.cell];
                    for (k, (a, x)) in [r[0], r[1], r[3], r[4]]
                        .into_iter()
                        .zip([u.live, u.folded, raw[j][0], raw[j][1]])
                        .enumerate()
                    {
                        error[k] = error[k].max((a as f64 / x).ln().abs());
                    }
                }
                log(&format!(
                    "{y} {h} {start}/{n} archive max log errors {error:?}"
                ));
                save(&path, &rows)?;
            }
        }
    }
    Ok(())
}
