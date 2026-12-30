#!/bin/sh
# Recompute all numeric outputs with no network and compare to the archived study.
# Use --write for an explicit regeneration of these exploratory outputs only.
set -eu
cd "$(dirname "$0")/../../.."
export PYTHONPATH="$PWD/.cache/loading/transfer/lib:$PWD" CUTDE_USE_BACKEND=cpp
export OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1 OMP_NUM_THREADS=1
python="$PWD/.cache/loading/py/bin/python"
scratch="$PWD/.cache/showcase/v1/ocean"
cd research/showcase/ocean
case "${1-}" in
  --write) export OCEAN_VERIFY=0 ;;
  "") export OCEAN_VERIFY=1 ;;
  *) echo "Usage: replay.sh [--write]" >&2; exit 2 ;;
esac
"$python" shared.py
"$python" records.py
if [ "${OCEAN_SERIAL:-0}" = 1 ]; then
  "$python" -c 'import volume; [volume.job((i,j)) for i in (2,6) for j in ("slab","fine","crust","double")]'
else
  "$python" volume.py
fi
"$python" transfer.py
"$python" inventory.py
"$python" plot.py
"$python" -m unittest test_ocean
if [ "$OCEAN_VERIFY" = 1 ]; then
  for name in gauge-results.json stress-results.json inventory.json ocean.svg; do
    cmp "results/$name" "$scratch/replay/$name"
  done
  echo "All four ocean result files reproduced byte for byte"
fi
