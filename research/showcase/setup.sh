#!/bin/sh
# Run the project's own pin check in isolation, even with a modified development checkout.
set -eu
cd "$(dirname "$0")/../.."
dir=.cache/showcase/v1/pin
mkdir -p "$dir/scripts" "$dir/.deps"
cp scripts/setup-makoto.sh "$dir/scripts/"
if test -d .deps/makoto/.git && ! test -d "$dir/.deps/makoto/.git"; then
  git clone --quiet --no-checkout --local .deps/makoto "$dir/.deps/makoto"
  git -C "$dir/.deps/makoto" remote set-url origin https://github.com/soramitsu/makoto.git
fi
sh "$dir/scripts/setup-makoto.sh"
git -C "$dir/.deps/makoto" rev-parse HEAD
# Point the original patches sources at that same pin.
mkdir -p "$dir/research/patches"
sed 's/"patches", "atlas"/"patches"/' research/Cargo.toml > "$dir/research/Cargo.toml"
cp research/patches/Cargo.toml "$dir/research/patches/"
test -L "$dir/research/patches/src" || ln -s "$PWD/research/patches/src" "$dir/research/patches/src"
