"""Daily replacement of folded Outlook with the independent linear-only surface."""

import hashlib
import ctypes
import ctypes.util
from functools import cache
from concurrent.futures import ProcessPoolExecutor
import io
import os
import subprocess

import numpy as np

from attribution import ar, model, HERE, YEARS, info, log_rate, prepare, resample
from refits import matrix, fit, compile_kernel, CACHE


def tag(year, s):
    assert year in ar.BLOCKS and s in (0, 1)
    return CACHE / f"flat-v1-{year}-{s}.npy"


def encode(soon, ref):
    assert np.all(soon > 0) and np.all(np.isfinite(soon))
    assert np.all(ref > 0) and np.all(np.isfinite(ref))
    return np.rint(np.clip(np.log(soon / ref), -3.96, 3.96) * 32).astype("i1")


@cache
def decoder():
    name = ctypes.util.find_library("zstd")
    if name is None:
        return None
    f = ctypes.CDLL(name).ZSTD_decompress
    f.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_char_p, ctypes.c_size_t]
    f.restype = ctypes.c_size_t
    return f


def grids(path, width):
    # Use the installed Zstandard library when available. The fallback
    # is the historical command-line reader. Check the decoded length.
    read = decoder()
    shape = (5, ar.N, width)
    if read is None:
        raw = subprocess.check_output(["zstd", "-dcq", path])
        return np.frombuffer(raw, dtype="<u4").reshape(shape)
    a = np.empty(shape, dtype="<u4")
    raw = path.read_bytes()
    n = read(a.ctypes.data, a.nbytes, raw, len(raw))
    if n != a.nbytes:
        raise ValueError(f"Unexpected grid size in {path.name}")
    return a


def column_metadata(year):
    return CACHE / f"daily-columns-v1-{year}.json"


def extract(year):
    scratch = column_metadata(year)
    if scratch.exists() and not os.environ.get("REFIT_RIDGE"):
        cached = ar.read(scratch)
        assert cached["year"] == year
        for s, key in enumerate(ar.SCENARIOS):
            assert cached[key]["sha256"] == ar.digest(tag(year, s))
        return cached
    days = ar.ledger(1, year)
    rows = [ar.dynamic(1, year, s) for s in (0, 1)]
    columns = [np.empty(len(v), np.int8) for v in rows]
    cursor = [0, 0]
    for j in range(0, len(days), 24):
        chunk = days[j : j + 24]
        a = grids(ar.SHOWCASE / f"world-1-{year}-{j:03d}.zst", len(chunk))
        for s, x in enumerate(rows):
            lower, upper = x["day"].searchsorted([chunk[0]["t"], chunk[-1]["ends"]])
            assert lower == cursor[s]
            cursor[s] = upper
            sub = x[lower:upper]
            d = sub["day"].astype(int) - chunk[0]["t"]
            assert d.min() >= 0 and d.max() < len(chunk)
            arrays = []
            for k in (1, 2):
                bits = np.bitwise_xor.accumulate(a[k, sub["cell"]], axis=1, dtype="<u4")
                ref = bits.view("<f4")[np.arange(len(d)), d]
                arrays.append(encode(sub["mu"], ref))
            np.testing.assert_array_equal(arrays[0], sub["z"][:, 21])
            columns[s][lower:upper] = arrays[1]
    record = dict(year=year)
    for s, key in enumerate(ar.SCENARIOS):
        x = columns[s]
        assert cursor[s] == len(x)
        file = io.BytesIO()
        np.save(file, x, allow_pickle=False)
        ar.exact(tag(year, s), file.getvalue())
        record[key] = dict(
            rows=len(x),
            sha256=hashlib.sha256(file.getvalue()).hexdigest(),
            changed=int(np.count_nonzero(x != rows[s]["z"][:, 21])),
        )
    ar.save(scratch, record)
    print("columns", year, flush=True)
    return record


def history(year, scenario, n):
    read = decoder()
    if read is None:
        return ar.dynamic(1, year, scenario)
    rows = np.empty(n, dtype=ar.DYN)
    raw = ar.path(1, year, scenario).read_bytes()
    size = read(rows.ctypes.data, rows.nbytes, raw, len(raw))
    if size != rows.nbytes:
        raise ValueError((year, scenario, size))
    return rows


def refit(year):
    out = HERE / f"flat/1-{year}.json"
    if out.exists() and not os.environ.get("REFIT_RIDGE"):
        return
    m = info(1, year, "dynamic")
    raw = np.empty((m["rows"], 28), np.int8)
    mu = np.empty(m["rows"], float)
    n = np.empty_like(mu)
    k = 0
    for old in range(2000, year, 2):
        assert ar.ledger(1, old)[-1]["ends"] <= ar.daynum(year)
        for s in (0, 1):
            column = np.load(tag(old, s), allow_pickle=False)
            v = history(old, s, len(column))
            assert int(v["day"].max()) < ar.daynum(year)
            ix = slice(k, k + len(v))
            raw[ix] = v["z"]
            raw[ix, 21] = column
            mu[ix] = 0.5 * v["mu"]
            n[ix] = 0.5 * v["n"]
            k += len(v)
    assert (
        k == m["rows"]
        and abs(mu.sum() - m["expected"]) < 1e-7
        and n.sum() == m["observed"]
    )
    x = raw[:, 21].astype(float) / 32
    mean = float(mu @ x / mu.sum())
    sd = float(np.sqrt(max(float(mu @ (x * x) / mu.sum()) - mean**2, 1e-10)))
    del x
    m["center"][21] = mean
    m["sd"][21] = sd
    z, gram, moments = matrix(raw, mu, n, m, 32)
    del raw
    beta, trace = fit(z, mu, n, gram, moments, [])
    result = dict(
        year=year,
        lastBlock=year - 2,
        trainRows=k,
        center21=mean,
        sd21=sd,
        beta=beta.tolist(),
        trace=trace,
    )
    del z, mu, n
    for s, key in enumerate(ar.SCENARIOS):
        data, mu, n = model.samples(1, year, "dynamic", s)
        data[:, 21] = np.load(tag(year, s), allow_pickle=False).astype(float) / 32
        gain = 0.0
        for ix in model.chunks(len(n)):
            shift = log_rate(model.design(model.standardized(data[ix], m)) @ beta)
            gain += float(n[ix] @ shift - mu[ix] @ np.expm1(shift))
        result[key] = gain
    ar.save(out, result)
    print("flat", year, flush=True)


def report(digests):
    result = {"inputs": digests}
    for phase, years in (("replay", YEARS[:-1]), ("extension", YEARS[-1:])):
        result[phase] = {}
        for key in ar.SCENARIOS:
            data = []
            n = []
            for y in years:
                r = ar.read(HERE / f"fits/1-{y}.json")
                orig = ar.read(ar.OUT / f"gains/1-{y}.json")[key]
                static = orig["fixed"]["ridge"]
                folded = orig["dynamic"]["ridge"] + static
                assert (
                    abs(folded - r["fixed"]["full"][key] - r["dynamic"]["full"][key])
                    < 1e-6
                )
                flat = ar.read(HERE / f"flat/1-{y}.json")[key] + static
                omit = r["dynamic"]["noOutlook"][key] + static
                n.append(r["n"])
                data.append(
                    [folded, flat, omit, folded - flat, flat - omit, folded - omit]
                )
            result[phase][key] = {
                k: resample(v, n)
                for k, v in zip(
                    (
                        "folded",
                        "flat",
                        "omit",
                        "foldedMinusFlat",
                        "flatMinusOmit",
                        "foldedMinusOmit",
                    ),
                    np.array(data).T,
                    strict=True,
                )
            }
    ar.save(HERE / "flat.json", result)
    print("Flat decomposition checked")


if __name__ == "__main__":
    prepare()
    assert ar.digest(HERE / "FLAT.md") == (HERE / "FLAT.sha256").read_text().split()[0]
    compile_kernel()
    with ProcessPoolExecutor(2) as pool:
        fingerprints = list(pool.map(extract, ar.BLOCKS))
        list(pool.map(refit, reversed(YEARS)))
    report(fingerprints)
