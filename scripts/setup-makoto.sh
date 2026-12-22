#!/bin/sh
# Cargo's Git backend does not yet handle this SHA-256 repository.
set -eu
cd "$(dirname "$0")/.."
rev=34c6addbe54fd512d2ae5daaf1976ceb3d33be471ddd9072ca2253d37d636da5
dest=.deps/makoto
if [ ! -d "$dest/.git" ]; then
    git init -q --object-format=sha256 "$dest"
    git -C "$dest" remote add origin https://github.com/soramitsu/makoto.git
fi
if ! git -C "$dest" cat-file -e "$rev^{commit}" 2>/dev/null; then
    git -C "$dest" fetch --depth=1 origin "$rev"
fi
git -C "$dest" checkout --quiet --detach "$rev"
git -C "$dest" diff --quiet HEAD -- || { echo "Local edits to $dest. Check them before reproducing the fit." >&2; exit 1; }
