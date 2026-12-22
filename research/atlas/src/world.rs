//! A global mixture of patches, seeded by the project's spherical hierarchy.
use crate::{data::Quake, geometry, Event};
use curved_patches::{
    mixture::{self, Config, Mixture},
    parallel,
    patch::{Limits, Patch, Shape},
    V3,
};

const BRANCHES: [usize; 3] = [18, 5, 4];
const MIN_GROUP: usize = 40;

pub fn config(shape: Shape) -> Config {
    Config {
        shape,
        limits: Limits {
            sigma: 3.,
            spread: 6.,
            ridge: 10.,
            rows: 512,
        },
        max_patches: 6,
        min_count: 14.,
        restarts: 3,
        rounds: 60,
        seed: 20_261_222,
    }
}

/// Nested groups as index lists, by level. Uses epicenters only.
pub fn hierarchy(events: &[Quake]) -> [Vec<Vec<usize>>; 3] {
    let rows: Vec<Event> = events
        .iter()
        .map(|e| Event {
            point: e.unit,
            depth: e.depth,
        })
        .collect();
    let base = rows.as_ptr() as usize;
    let index = |e: &Event| (std::ptr::from_ref(e) as usize - base) / std::mem::size_of::<Event>();
    let mut levels: [Vec<Vec<usize>>; 3] = Default::default();
    let mut current: Vec<Vec<usize>> = vec![(0..rows.len()).collect()];
    for (level, k) in BRANCHES.into_iter().enumerate() {
        let mut next = vec![];
        for group in &current {
            let refs: Vec<&Event> = group.iter().map(|&i| &rows[i]).collect();
            for (_, members) in geometry::split(&refs, k, MIN_GROUP) {
                next.push(members.into_iter().map(index).collect());
            }
        }
        levels[level].clone_from(&next);
        current = next;
    }
    levels
}

pub fn combine(events: usize, parts: Vec<(usize, Mixture)>) -> Mixture {
    let mut all = Mixture::default();
    for (n, mut m) in parts {
        let share = n as f64 / events as f64;
        for p in m.patches.iter_mut().chain(&mut m.background) {
            p.weight *= share;
        }
        all.patches.extend(m.patches);
        all.background.extend(m.background);
    }
    all
}

fn seed(events: &[Quake], groups: &[Vec<usize>], cfg: &Config) -> Mixture {
    let parts = parallel::map(groups, |g| {
        let points: Vec<V3> = g.iter().map(|&i| events[i].at).collect();
        (
            g.len(),
            mixture::select(&points, None, cfg, None).expect("nonempty group"),
        )
    });
    combine(events.len(), parts)
}

pub struct Worlds {
    pub blob: Mixture,
    pub flat: Mixture,
    /// Starts from `flat`, so the two differ only by bending.
    pub curved: Mixture,
    /// As `curved`, with bending shrunk toward regional surfaces.
    pub guided: Mixture,
    pub regional: Mixture,
}

/// Fit every ablation on events that callers have already filtered.
pub fn build(events: &[Quake]) -> Worlds {
    let points: Vec<V3> = events.iter().map(|e| e.at).collect();
    let [_, regions, locals] = hierarchy(events);
    let grow = |groups: &[Vec<usize>], shape| {
        let cfg = config(shape);
        let mut m = seed(events, groups, &cfg);
        m.refine(&points, None, &cfg, None);
        m
    };
    let blob = grow(&locals, Shape::Blob);
    let flat = grow(&locals, Shape::Flat);
    let bend = |from: &Mixture, parents: Option<&Mixture>| {
        let mut m = from.clone();
        m.refine(&points, None, &config(Shape::Curved), parents);
        m
    };
    let curved = bend(&flat, None);
    let regional = bend(&grow(&regions, Shape::Flat), None);
    let guided = bend(&flat, Some(&regional));
    Worlds {
        blob,
        flat,
        curved,
        guided,
        regional,
    }
}

/// Local curved sheets and their regional counterparts, for rolling refits.
/// Results are cached under .cache/worlds, keyed by the exact input and
/// configuration but not by the fitting code. Delete the folder after changing
/// how patches are fitted.
pub fn pair(events: &[Quake]) -> (Mixture, Mixture) {
    use std::hash::{Hash, Hasher};
    // DefaultHasher::new uses fixed keys, so names are stable across runs.
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!("{:?}{BRANCHES:?}{MIN_GROUP}", config(Shape::Curved)).hash(&mut h);
    for e in events {
        [e.time, e.lat, e.lon, e.depth]
            .map(f64::to_bits)
            .hash(&mut h);
    }
    let folder = crate::data::root().join(".cache/worlds");
    let path = folder.join(format!("{:016x}.json", h.finish()));
    if let Some(found) = std::fs::read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
    {
        return found;
    }
    let out = grow_pair(events);
    let text = serde_json::to_vec(&out).expect("finite mixture");
    // Another process may be reading, so write aside and rename.
    let aside = path.with_extension(std::process::id().to_string());
    if std::fs::create_dir_all(&folder)
        .and_then(|()| std::fs::write(&aside, text))
        .and_then(|()| std::fs::rename(&aside, &path))
        .is_err()
    {
        eprintln!("could not cache {}", path.display());
    }
    out
}

fn grow_pair(events: &[Quake]) -> (Mixture, Mixture) {
    let points: Vec<V3> = events.iter().map(|e| e.at).collect();
    let [_, regions, locals] = hierarchy(events);
    let grow = |groups: &[Vec<usize>]| {
        let cfg = config(Shape::Flat);
        let mut m = seed(events, groups, &cfg);
        m.refine(&points, None, &cfg, None);
        m.refine(&points, None, &config(Shape::Curved), None);
        m
    };
    (grow(&locals), grow(&regions))
}

/// Patches thin and well supported enough to be read as sheets.
pub fn sheetlike(p: &Patch) -> bool {
    p.n >= 30. && p.sigma < 0.4 * p.spread[1]
}
