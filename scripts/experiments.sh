#!/bin/sh
# Rerun every published experiment from the committed tables. Fits are cached
# in .cache/worlds, so an interrupted run resumes. Allow a few hours.
set -eu
cd "$(dirname "$0")/.."
cargo build --release --locked --manifest-path research/Cargo.toml
for study in ${*:-depths structures places sequences forecast synthetic antarctica}; do
  research/target/release/atlas "$study"
done
node scripts/diagnose.mjs
