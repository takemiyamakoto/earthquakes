#!/bin/sh
# Run from any directory. Write only to a new local staging area.
set -eu
cd "$(dirname "$0")"
here=$PWD
root=$(cd ../../.. && pwd)
py="$root/.cache/loading/py/bin/python"
cache="$root/.cache/showcase/v1/tides"
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
export PYTHONPATH="$root/.cache/loading/transfer/lib:$root" CUTDE_USE_BACKEND=cpp
shasum -a 256 -c PLAN.sha256
mode=${1:-full}
case "$mode" in
    test) exec "$py" -m unittest -v test_tides ;;
    quick|full|originals) ;;
    *) echo "Expected test, quick, full or originals" >&2; exit 1 ;;
esac
mkdir -p "$cache"
TIDES_SCRATCH=$(mktemp -d "$cache/replay.XXXXXXXX")
export TIDES_SCRATCH
echo "Staging under $TIDES_SCRATCH"
mkdir "$TIDES_SCRATCH/results"
if [ "$mode" = originals ] || [ "$mode" = full ]; then
    cd "$root"
    for study in opposition m4 seven downdip east; do
        echo "Replaying historical $study"
        "$py" "scripts/loading_$study.py" > "$TIDES_SCRATCH/$study.json"
        cmp "$TIDES_SCRATCH/$study.json" "research/loading/$study-results.json"
    done
    "$py" -m unittest scripts.test_loading_opposition scripts.test_loading_m4 \
        scripts.test_loading_seven scripts.test_loading_downdip scripts.test_loading_east
    if [ "$mode" = originals ]; then exit 0; fi
fi
cd "$here"
for study in panel circular exposure selection recalibrate quality intensity view; do
    echo "Computing $study"
    "$py" -u "$study.py"
done
for path in results/*.json viewer.html sensitivity.svg; do
    cmp "$path" "$TIDES_SCRATCH/$path"
done
"$py" -m unittest -v test_tides
echo "All results and both figures match"
