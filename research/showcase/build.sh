#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
cargo build --locked --release --manifest-path research/showcase/Cargo.toml -j 5
