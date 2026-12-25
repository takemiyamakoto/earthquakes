//! The files that src/first-week.ts reads.
//!
//! `first-week.bin` holds the maps and the earthquakes still remembered.
//! `first-week-<days>.bin` holds what each of them had shown by the cut and the
//! forests. `first-week.json` says how to read both. Numbers are rounded to 16
//! bits between known limits, which changes a forecast by far less than one part
//! in a hundred. scripts/check-first-week.mjs measures by how much.
use crate::data::{self, timestamp, Quake, Result};
use crate::engine::{place, Block, Book, Kernels, Maps, Powers, Theta, LESS};
use crate::frozen::{self, Forests, Frozen};
use crate::gap::EARLY;
use crate::learn::{Links, Small, Whose, ALONE};
use crate::reference::{Span, MEMORY};
use crate::study::World;
use crate::trial::{merged, Setup, Variant, LEVEL};
use curved_patches::parallel;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;

pub const HORIZONS: [u32; 3] = [1, 7, 30];
/// Fits that this design leaves at zero. The browser does not know them.
const UNUSED: [usize; 5] = [8, 9, 11, 16, 17];
/// Longest gap in the record, in days. Earthquakes that old at the edge of
/// memory may have been hidden by a large one that is forgotten.
const EDGE: f64 = 20.;

/// Numbers as 16 bits between their limits.
struct Packed {
    limits: [f64; 2],
    bytes: Vec<u8>,
}
fn pack(v: &[f64]) -> Packed {
    let low = v.iter().copied().fold(f64::INFINITY, f64::min);
    let high = v.iter().copied().fold(low + 1e-9, f64::max);
    let code = |x: &f64| ((x - low) / (high - low) * 65535.).round() as u16;
    Packed {
        limits: [low, high],
        bytes: v.iter().flat_map(|x| code(x).to_le_bytes()).collect(),
    }
}
/// The same in logarithms, which start at the smallest amount that matters.
fn pack_log(v: &[f64], least: f64) -> Packed {
    pack(&v.iter().map(|x| x.max(least).ln()).collect::<Vec<_>>())
}

/// How much of an earthquake goes to parents that are stored, when it is shared
/// out by rate among the background and all earlier ones as in learn.rs. The
/// browser knows the stored ones and splits this among them.
fn known_share(
    book: &Book,
    t: &Theta,
    k: &Kernels,
    (b, q, pulse): (&Block, &Powers, &[Vec<f32>]),
    stored: &[bool],
    j: usize,
) -> f64 {
    let (e, cell) = (&book.events[j], book.cells[j]);
    let (mut sum, mut known) = (t.quiet(&b.maps, cell), 0.);
    for &(i, slot) in book.seen(cell, e.time) {
        let i = i as usize;
        if i >= j {
            continue;
        }
        let at = place(e.time - book.events[i].time);
        let table = &pulse[book.class[i] as usize];
        let (n, z) = (at as usize, f64::from(at.fract()));
        let now = f64::from(table[n]) * (1. - z) + f64::from(table[n + 1]) * z;
        let rate = q.own(i) * now * k.part(slot);
        sum += rate;
        known += if stored[i] { rate } else { 0. };
    }
    known / sum
}

/// Trees as three bytes a node: its first child, then the column and cut that
/// lead there, or no child and the leaf's value in 16 bits.
fn plant(forests: &Forests, bytes: &mut Vec<u8>) -> Result<Value> {
    let all = match forests {
        Forests::Own(sets) => json!(sets),
        Forests::Joint(pair) => json!(pair),
    };
    let groves: Vec<Vec<Value>> = serde_json::from_value(all)?;
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let number = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    // A leaf is a node without a child.
    let nodes = |f: &Value| -> Vec<Vec<Vec<f64>>> {
        let node = |n: &Value| list(n).iter().map(number).collect();
        let tree = |t: &Value| list(t).iter().map(node).collect();
        list(&f["trees"]).iter().map(tree).collect()
    };
    let every = groves.iter().flatten().flat_map(nodes).flatten();
    let most = every
        .filter(|n| n[2] == 0.)
        .map(|n| n[3].abs())
        .fold(1e-9, f64::max);
    let step = most / 32767.;
    let mut out = vec![];
    for g in &groves {
        let mut forests = vec![];
        for f in g {
            if (&f["columns"], &f["edges"]) != (&g[0]["columns"], &g[0]["edges"]) {
                return Err("forests of one set must share their bins".into());
            }
            let trees = nodes(f);
            let mut sizes = vec![];
            for t in &trees {
                if t.len() > 31 {
                    return Err("a tree is more than four deep".into());
                }
                sizes.push(t.len());
                for n in t {
                    if n[2] == 0. {
                        let [a, b] = ((n[3] / step).round() as i16).to_le_bytes();
                        bytes.extend([0, a, b]);
                    } else {
                        bytes.extend([n[2] as u8, n[0] as u8, n[1] as u8]);
                    }
                }
            }
            forests.push(json!({"bias": f["bias"], "trees": trees.len(), "nodes": sizes.iter().sum::<usize>()}));
        }
        out.push(json!({"columns": g[0]["columns"], "edges": g[0]["edges"], "forests": forests}));
    }
    let averaged = if matches!(forests, Forests::Own(_)) {
        "counts"
    } else {
        "logs"
    };
    Ok(json!({"averaged": averaged, "step": step, "sets": out}))
}

/// Which records a part of the design learns from. The browser knows two.
fn recent(v: &Variant) -> Result<bool> {
    if v.form == ALONE {
        return Ok(false);
    }
    let late = v
        .form
        .late
        .map(|l| l.map(|l| (l.whose, l.days, l.shape, l.small)));
    let known = [
        (Whose::Own, 30., 0.01, Small::Weigh),
        (Whose::Clan, 7., 1., Small::Weigh),
    ];
    if v.form.small != Small::Weigh || late != known.map(Some) {
        return Err("the browser does not know what this design learns from".into());
    }
    Ok(true)
}

fn maps(m: &Maps) -> (Vec<[f64; 2]>, Vec<u8>) {
    let n = m.depth.len() as f64;
    // Forests read backgrounds in this form, and the rates follow from it.
    let quiet = m
        .quiet
        .iter()
        .map(|q| q.iter().map(|v| (v * n + 1e-3).ln()).collect());
    let rest = [&m.depth, &m.cluster, &m.region].map(|v| v.clone());
    let all: Vec<Packed> = quiet.chain(rest).map(|v: Vec<f64>| pack(&v)).collect();
    (
        all.iter().map(|p| p.limits).collect(),
        all.into_iter().flat_map(|p| p.bytes).collect(),
    )
}

/// Time in tenths of a second from `base`, place in ten-thousandths of a degree
/// and magnitude in hundredths, column by column.
fn events(list: &[&Quake], base: f64) -> Vec<u8> {
    let mut out: Vec<u8> = vec![];
    out.extend(
        list.iter()
            .flat_map(|e| (((e.time - base) * 864_000.).round() as u32).to_le_bytes()),
    );
    for of in [|e: &Quake| e.lat, |e: &Quake| e.lon] {
        out.extend(
            list.iter()
                .flat_map(|e| ((of(e) * 1e4).round() as i32).to_le_bytes()),
        );
    }
    out.extend(
        list.iter()
            .flat_map(|e| ((e.mag * 100.).round() as u16).to_le_bytes()),
    );
    out
}

/// The maps of earlier windows, which take most of the time. They follow from
/// the frozen folder alone, so they are kept under its name.
fn kept(
    folder: &Path,
    cells: usize,
    make: impl FnOnce() -> Vec<Arc<Maps>>,
) -> Result<Vec<Arc<Maps>>> {
    let name = folder.strip_prefix(data::root())?.to_string_lossy();
    let path = data::root().join(".cache/first-week");
    let path = path.join(name.replace(['/', '.'], "-") + "-maps.bin");
    if let Ok(bytes) = std::fs::read(&path) {
        let number = |b: &[u8]| b.try_into().map(f64::from_le_bytes).unwrap_or(f64::NAN);
        let all: Vec<f64> = bytes.chunks_exact(8).map(number).collect();
        let maps = all.chunks_exact(7 * cells).map(|m| {
            let of = |k: usize| m[k * cells..(k + 1) * cells].to_vec();
            Arc::new(Maps {
                quiet: [of(0), of(1), of(2), of(3)],
                depth: of(4),
                cluster: of(5),
                region: of(6),
            })
        });
        return Ok(maps.collect());
    }
    let maps = make();
    let mut bytes = vec![];
    for m in &maps {
        let rest = [&m.depth, &m.cluster, &m.region];
        let all = m.quiet.iter().chain(rest).flatten();
        bytes.extend(all.flat_map(|v| v.to_le_bytes()));
    }
    std::fs::create_dir_all(path.parent().ok_or("no folder")?)?;
    std::fs::write(&path, bytes)?;
    Ok(maps)
}

pub fn run(args: &[String]) -> Result<()> {
    let clock = std::time::Instant::now();
    let note = |s: &str| eprintln!("{:6.1} s  {s}", clock.elapsed().as_secs_f64());
    let [folder, cut, out, rest @ ..] = args else {
        return Err("usage: first-week <folder> <cut> <out> [<end> <issues>]".into());
    };
    let root = data::root();
    let (folder, out) = (root.join(folder), root.join(out));
    let day = |s: &str| timestamp(&format!("{s}T00:00:00.000Z")).ok_or("bad date");
    let cut = day(cut)?;
    let of = |days: &u32| -> Result<Frozen> {
        Ok(serde_json::from_slice(&std::fs::read(
            folder.join(format!("{days}.json")),
        )?)?)
    };
    let all: Vec<Frozen> = HORIZONS.iter().map(of).collect::<Result<_>>()?;
    let first = &all[0];
    if all
        .iter()
        .any(|f| f.through != first.through || f.windows != first.windows || f.early != first.early)
    {
        return Err("the time windows were not frozen together".into());
    }
    if cut > first.through {
        return Err("the cut must lie within the record".into());
    }
    let names: Vec<&str> = first.parts.iter().map(|p| p.variant.as_str()).collect();
    let list = frozen::variants(&names)?;
    let v = &list[0];
    if (v.law, v.zones, v.delay, v.honest.gaps, v.honest.record) != (EARLY, true, 0., true, true) {
        return Err("the browser does not know this design".into());
    }
    let read = |name: &str| data::read(&folder.join(name).to_string_lossy());
    let set = Setup::given(
        World::new()?,
        [read("small.csv")?, read("old.csv")?],
        &first.windows,
        first.through,
        first.early,
    )?;
    let other = merged(&set, v);
    let (book, grid) = (other.as_ref().unwrap_or(&set.book), &set.w.grid);
    let past = kept(&folder, grid.len(), || set.maps_for(v))?;
    let now = Arc::new(frozen::unpack(
        &std::fs::read(folder.join("maps.bin"))?,
        grid.len(),
    )?);
    note("read");
    std::fs::create_dir_all(&out)?;

    let known = book.before(first.through);
    let living: Vec<usize> = (0..known)
        .filter(|&i| {
            let e = &book.events[i];
            e.time
                >= cut
                    - if e.mag < LESS {
                        book.fade
                    } else {
                        MEMORY + EDGE
                    }
        })
        .collect();
    let mut stored = vec![false; book.events.len()];
    living.iter().for_each(|&i| stored[i] = true);
    let before = living.partition_point(|&i| book.events[i].time < cut);
    let base = (cut - MEMORY - EDGE).floor();
    let list_of: Vec<&Quake> = living.iter().map(|&i| &book.events[i]).collect();
    let (ranges, mut bytes) = maps(&now);
    bytes.extend(events(&list_of, base));
    // How well small earthquakes were recorded there. The browser works this out
    // for later ones.
    let ratio: Vec<f64> = living[..before]
        .iter()
        .map(|&i| f64::from(book.record[i][0]))
        .collect();
    let ratio = pack(&ratio);
    bytes.extend(ratio.bytes);
    std::fs::write(out.join("first-week.bin"), &bytes)?;

    let mut horizons = vec![];
    for f in &all {
        if f.parts
            .iter()
            .any(|p| p.x != f.parts[0].x || UNUSED.iter().any(|&k| p.x[k] != 0.))
        {
            return Err("the browser does not know these fits".into());
        }
        let ids: Vec<usize> = (0..f.windows.len()).collect();
        let blocks: Vec<Block> = parallel::map(&ids, |&i| {
            let next = f.windows.get(i + 1).copied().unwrap_or(f.through);
            Block::new(
                book,
                past[i].clone(),
                Span::new(f.windows[i], next, f.days),
                v.smallest,
                v.read,
            )
        });
        let every: Vec<&Block> = blocks.iter().collect();
        let t = Theta::new(&f.parts[0].x);
        let k = Kernels::new(book, &t, 0..known);
        let links = Links::new(book, &t, &k, &every, v.honest);
        let born = links.born(0..known, f64::NEG_INFINITY, cut);
        let powers: Vec<Powers> = blocks.iter().map(|b| b.powers(book, &t)).collect();
        let pulse = powers[0].pulse();
        let shares = parallel::map(&living[..before], |&j| {
            let time = book.events[j].time;
            let n = blocks.partition_point(|b| b.span.start <= time).max(1) - 1;
            let window = (&blocks[n], &powers[n], &pulse[..]);
            known_share(book, &t, &k, window, &stored, j)
        });
        let large: Vec<f64> = living[..before].iter().map(|&i| born[i][0]).collect();
        let small: Vec<f64> = living[..before].iter().map(|&i| born[i][1]).collect();
        let shown = [
            pack(&shares),
            pack_log(&large, 1e-4),
            pack_log(&small, 1e-4),
        ];
        let limits = [0, 1, 2].map(|k| shown[k].limits);
        let mut bytes: Vec<u8> = shown.into_iter().flat_map(|p| p.bytes).collect();
        let mut parts = vec![];
        for (p, v) in f.parts.iter().zip(&list) {
            let forests = plant(&p.forests, &mut bytes)?;
            parts.push(json!({"recent": recent(v)?, "pace": p.pace, "forests": forests}));
        }
        std::fs::write(out.join(format!("first-week-{}.bin", f.days)), &bytes)?;
        // What the forecasts of the year before the end of the record were off by.
        let year = f
            .ledger
            .iter()
            .filter(|l| l[0] > f.through - LEVEL.days && l[0] <= f.through + 1e-9);
        let [got, due] = year.fold([0.; 2], |s, l| [s[0] + l[1], s[1] + l[2]]);
        let level = (LEVEL.prior + got) / (LEVEL.prior + due);
        horizons.push(json!({"days": f.days, "x": f.parts[0].x, "level": level, "shown": limits, "parts": parts}));
        note(&format!("wrote {} days, level {level}", f.days));
    }
    let law = json!({"size": 0.5, "a": 1.05, "b": 1.19, "width": 0.35, "thin": 2.2, "usual": 4.15});
    let about = json!({
        "bands": crate::places::BANDS, "base": base, "cut": cut, "through": first.through,
        "fade": book.fade, "floor": book.loud.floor, "law": law, "events": [before, living.len()],
        "maps": ranges, "ratio": ratio.limits, "horizons": horizons,
    });
    std::fs::write(out.join("first-week.json"), about.to_string() + "\n")?;
    println!(
        "{} earthquakes, {} of them before the cut",
        living.len(),
        before
    );

    if let [end, issues] = rest {
        let (end, issues) = (day(end)?, root.join(issues));
        std::fs::create_dir_all(&issues)?;
        for f in &all {
            // The frozen code cuts the past into whole time windows. Whatever
            // struck between the last of them and the first issue gets no
            // credit for offspring there. A first issue where whole windows
            // fit leaves no such rest, and the browser has none either.
            let last = f.windows.last().copied().unwrap_or(f.through);
            let start = f.through - (f.through - last).rem_euclid(f.days);
            let n = ((end - start) / f.days).floor().max(1.);
            let span = (start, start + n * f.days, 0.);
            let issued = frozen::issue(book, grid, &past, &now, f, span)?;
            let level = frozen::factors(&f.ledger, &issued, LEVEL);
            let [physics, with] = &issued.counts[0];
            // Before the level: with forests, then the physics alone.
            let rows = (0..n as usize).flat_map(|i| [&with[i], &physics[i]]);
            let bytes: Vec<u8> = rows.flatten().flat_map(|v| v.to_le_bytes()).collect();
            std::fs::write(issues.join(format!("{}.bin", f.days)), bytes)?;
            let about = json!({"days": f.days, "cells": grid.len(), "starts": issued.starts, "level": level, "ledger": issued.ledger});
            std::fs::write(
                issues.join(format!("{}.json", f.days)),
                about.to_string() + "\n",
            )?;
            note(&format!("issued {} days", f.days));
        }
    }
    Ok(())
}
