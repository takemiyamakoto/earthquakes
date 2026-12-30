#!/bin/sh
# Run from the repository root after preparing the historical east inputs.
set -eu
export D="$PWD/.cache/showcase/v1/detection"
S="$PWD/research/showcase/detection"
PY="$PWD/.cache/loading/py/bin/python"
export PYTHONPATH="$D/lib:$PWD:$PWD/.cache/loading/transfer/lib"
export MPLCONFIGDIR="$D/mpl" MPL_IGNORE_SYSTEM_FONTS=1 PYTHONDONTWRITEBYTECODE=1
export OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1 OMP_NUM_THREADS=1 CUTDE_USE_BACKEND=cpp
mkdir -p "$D"
case "${1:-}" in
    --fetch)
        "$PY" -m pip install --no-deps --target "$D/lib" -r "$S/requirements.txt"
        "$PY" "$S/archive.py" --fetch
        "$PY" "$S/availability.py" --fetch
        ;;
    "") ;;
    *) echo "Usage: sh research/showcase/detection/replay.sh [--fetch]" >&2; exit 2 ;;
esac
"$PY" scripts/loading_east.py > "$D/east.json"
cmp research/loading/east-results.json "$D/east.json"
"$PY" "$S/archive.py"
"$PY" "$S/availability.py"
"$PY" "$S/test_detection.py"
"$PY" "$S/labels.py"
"$PY" "$S/run_waveforms.py"
"$PY" "$S/lag.py" "$@"
"$PY" "$S/verify.py"
