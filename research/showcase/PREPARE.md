# Historical replay inputs

## Verify an existing archive

Run from the project root with Python 3.11 or newer.

```sh
python3 research/showcase/prereqs.py --check
```

The offline check covers **879 inputs, 6,298,187,606 bytes**. It verifies the
byte length and SHA-256 of the file that each lookup would open. A missing
or changed input fails the check. The checker never fetches data, runs a
forecast or traverses the archive. `--write` created the original
[inputs.json](inputs.json) once. It refuses to overwrite it.

The inventory covers the historical data and cached computations consumed
by `archive.rs`, `census.rs`, `forcing.rs` and `inputs.rs`. The separate
selection lock covers code and the inventory. Trees, census chunks, ledgers,
training rows and rules produced by this study are downstream outputs.
Begin with an empty showcase cache except for the pinned dependency and
relief file when rebuilding those outputs. Existing chunks can be reused
without inspecting their upstream dependencies.

| Inputs | Used for |
| --- | --- |
| Three ComCat CSVs, small and old tables | History, labels and background before 2026-12-22 UTC |
| Two Global CMT catalogs, ETOPO5, Slab2 | Lagged receiver geometry, static elevation mask and descriptive subgroup |
| Outlook proximity, 14 geometry mixtures, 14 pairs of historical model files | The unmodified ETAS and folded surfaces, plus the flat daily control |
| Soon regional map and two old-record proximity tables | Sequence and background inputs |
| 3 draws, 144 historical fit tables, 84 dense draw and live tables, 532 forest outputs, 28 joint trials, 28 dense joint inputs, 2 joint outputs, 3 published sheets | Historical sampled comparisons and tree reconstruction |

The geometry keys come from `atlas/src/world.rs::pair` on the unpinned-depth
prefix at each even year from 2000 through 2026. For each row the upstream
Rust key includes origin time, latitude, longitude and reported depth, plus
the configuration. The proximity key in `outlook/src/study.rs` uses the entire
fixed table with magnitude in place of depth. These identifiers locate
cache entries. SHA-256 verifies their bytes independently. Rust's default
hasher, numerical libraries and floating-point reductions can vary across
toolchains. This run used 64-bit ARM macOS and Rust 1.95.0.

The archive uses Soon's `trial::old` lookup. In this run, 48 early Next fit
and forest files also existed as hard links in Soon. The manifest records the
path opened. On a clean rebuild the checker accepts those same bytes through
the Next fallback. A differing shadow file in Soon fails verification.
Symbolic links in data paths are refused.

## Start from a clean independent copy

For an exact replay, restore the pinned files from a permitted historical
archive to their relative paths and check them before using the showcase.
The public repository omits these large caches. The commands below give a
second route to regenerate them from historical source snapshots. The cache
builders were type-checked. The verification above used the retained inputs.
A complete second rebuild from network sources has not been demonstrated.

Use a **separate fresh checkout** of the same revision with no previous
`.cache`, no local changes and no symlinks to another working tree. All the
remaining commands belong in that checkout. Use Git with SHA-256 support,
Rust 1.94 or later, Python 3.11 or later and `zstd`. Allow substantially more
disk space than the input size for training intermediates and the census.
Keep the frozen experiments and their result files intact. No command below
requires reserved records, the live feed or a freeze operation.

### Recover the observed data

The checkout supplies `data/history.csv`, `data/catalog.csv`,
`data/confirm-2026.csv`, `data/reference/slab2.csv` and the three published
`research/soon/results/{1,7,30}.json` sheets. Leave these fixed.

```sh
set -eu
test ! -e .cache
sh scripts/setup-makoto.sh
sh research/showcase/setup.sh
python3 scripts/sources.py comcat_full gcmt
python3 scripts/small.py
python3 scripts/small.py --verify
python3 research/showcase/receivers.py --fetch
python3 research/showcase/receivers.py
python3 - <<'PY'
import hashlib, json, pathlib, urllib.request
ref = json.loads(pathlib.Path("research/showcase/relief.json").read_text())
dst = pathlib.Path(".cache/showcase/v1/ETOPO5.DAT")
with urllib.request.urlopen(ref["url"], timeout=180) as response:
    data = response.read(ref["bytes"] + 1)
if len(data) != ref["bytes"] or hashlib.sha256(data).hexdigest() != ref["sha256"]:
    raise SystemExit("ETOPO5 source differs")
with dst.open("xb") as f:
    f.write(data)
PY
```

The first fetch provides 2015–2025 M4+ source rows that `small.py` also
requires. The latter downloads the earlier and 2026 supplements and
1973–1989 background, removes duplicate IDs and excludes invalid depths.
The two fetch scripts can reserialize `data/sources.json` in this clean
copy. Check against the original source ledger. If USGS has revised a
response, stop and recover the recorded snapshot via an authorized
archive. Do not accept new digests for this run. With the original raw
files in `.cache/sources`, `python3 scripts/small.py --derive` rebuilds
the two CSVs without fetching.

Keep the Standard CMT sources local. Their provenance and citation terms
are in [data/sources.json](../../data/sources.json) and the [monthly
manifest](gcmt-months.json). The second NDK concatenates January 2021
through December 2025. The relief file is the [1993 NGDC ETOPO5
grid](relief.json). Its use as a water mask is approximate. The catalogs
contain corrected reports. Their presence here gives no evidence of when
an individual report was first available.

### Regenerate historical caches without executing a frozen study

The ordinary Outlook `past` entry point includes a write to a frozen flat
comparison. The Next and Soon `final` commands target earlier result sheets.
Avoid those commands. This self-contained preparation step instead builds
three independent crates in new directories. It copies the upstream module
declarations, replaces the entry points in those copies and calls only
historical cache routines. The required training starts in 1996. Joint
30-day trees need the 1- and 7-day records first.

```sh
python3 - <<'PY'
from pathlib import Path
import shutil

outlook = r"""
fn main() -> data::Result<()> {
    let w = study::World::new()?;
    let starts: Vec<i64> = (1996..=2026).step_by(2).collect();
    let times: Vec<_> = starts.iter().copied().map(data::year).collect();
    let maps: Vec<_> = times.iter().map(|&s| w.maps(s)).collect();
    let mut folded = vec![vec![]; starts.len()];
    let home = data::root().join(".cache/outlook/windows");
    for days in study::HORIZONS {
        let blocks: Vec<_> = times.windows(2).enumerate().map(|(i, t)| {
            study::block(&w, &maps[i], t[0], t[1], days)
        }).collect();
        for b in 2..starts.len() {
            let fit = |k| study::train(&blocks[..b], k, &|s| s.rows.iter().collect());
            folded[b].push((w.etas(times[b], days), Some(fit(1))));
            if days == 1. {
                let folder = home.join(starts[b].to_string());
                std::fs::create_dir_all(&folder)?;
                let n = w.book.events.partition_point(|e| e.time < times[b]);
                let flat = serde_json::json!({
                    "trained_through": format!("{}-01-01T00:00:00.000Z", starts[b]),
                    "events": n, "days": days, "surface": fit(0)
                });
                std::fs::write(folder.join("flat.json"), serde_json::to_string(&flat)? + "\n")?;
            }
        }
    }
    for b in 2..starts.len() {
        let y = starts[b];
        let n = w.book.events.partition_point(|e| e.time < times[b]);
        publish::publish(&home.join(y.to_string()), &format!("{y}-01-01T00:00:00.000Z"),
                         &w.book.events[..n], &maps[b], &folded[b])?;
    }
    Ok(())
}
"""

# Expose only the cache builder inside the private Next trial module.
next_cache = r"""
pub fn cache_history() -> Result<()> {
    let set = Setup::new(2026, false)?;
    let v = variants().into_iter().find(|v| v.name == CHOSEN.0).unwrap();
    let way = WAYS.into_iter().find(|w| w.0 == CHOSEN.1).unwrap();
    for days in [1., 7., 30.] {
        let spots = kept(&format!("spots-{days}-2026"), || set.spots(days, 6).unwrap());
        let seen = look(&set, &spots, &v, days, TRAINED);
        let _ = surfaces(v.name, days, &spots, &seen, &[way]);
    }
    Ok(())
}
"""
soon = r"""
fn main() -> data::Result<()> {
    for days in [1., 7., 30.] {
        let set = trial::Setup::new(2026, false)?;
        let spots = trial::old(&format!("spots-{days}-2026")).ok_or("missing Next rows")?;
        let b = mix::Bench::new(set, spots, days, 2026, true);
        let _ = b.design(held::design(days)?)?;
        let _ = dense::live(&b.set, (&b.spots, &b.cells), days)?;
        let _ = b.published();
    }
    Ok(())
}
"""

entry = {"outlook": outlook,
         "next": "fn main() -> data::Result<()> { trial::cache_history() }\n",
         "soon": soon}
for name, main in entry.items():
    src = Path("research") / name
    dst = Path("research") / ("cache-" + name)
    dst.mkdir()
    for f in ["Cargo.toml", "Cargo.lock"]:
        shutil.copyfile(src / f, dst / f)
    shutil.copytree(src / "src", dst / "src")
    file = dst / "src/main.rs"
    head, sep, _ = file.read_text().partition("fn main()")
    if not sep:
        raise SystemExit("upstream entry point changed")
    file.write_text("#![allow(dead_code)]\n" + head + main)
    if name == "next":
        with (dst / "src/trial.rs").open("a") as f:
            f.write(next_cache)
PY
export ATLAS_THREADS=4
for stage in outlook next soon
do
    cargo run --release --locked --manifest-path "research/cache-$stage/Cargo.toml"
done
python3 research/showcase/prereqs.py --check
```

The three source copies retain the upstream manifests, lockfiles and
relative import layout. Each has a separate Cargo workspace. Cargo embeds
its manifest directory in the executable, so compile in the independent
checkout. Copying an existing binary can silently point it back to the
original workspace.

The original caches accumulated across runs. Old cache keys sometimes use
only row counts or input coordinates. Serialization order and rounding at
a tree split can change subsequent outputs. If a fresh build differs, keep
it separate, report the failing files and verify archive scores before
drawing conclusions. Agreement on a published score alone cannot certify
byte-level reproduction.
