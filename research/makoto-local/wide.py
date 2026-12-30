"""Create the optional worldwide weekly map archive, without refitting."""

from pathlib import Path
import sys
import hashlib
import base64
import json
import zlib
import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "weekly"))
import export_weekly as ex  # noqa:E402


def export():
    ex.seal_sequence.check()
    widths = ex.t.a.WIDTH
    encoders = [zlib.compressobj(4, wbits=31) for _ in widths]
    data = [bytearray() for _ in widths]
    with ex.immutable_tapes():
        for k in range(50):
            x = np.zeros((35, ex.t.N), dtype="<f4")
            for i in (0, 1):
                f = ex.ex.frame(k, 7, i)
                cells = f["cells"]
                x[0] = f["observed"]
                assert np.all(x[0] == f["observed"])
                m = f["forecasts"]
                block = x[1 + 17 * i : 18 + 17 * i]
                for j, model in enumerate(ex.METHODS):
                    val = m[model]
                    if j >= 3:
                        fallback = m[ex.BASE] if j < 7 else m["oldMakoto"]
                        block[j, cells] = val[cells]
                        unchanged = np.ones(len(val), dtype=bool)
                        unchanged[cells] = False
                        if not np.array_equal(val[unchanged], fallback[unchanged]):
                            raise ValueError("Fallback")
                    elif not (i == 1 and j == 0):
                        block[j] = val
                block[9:, cells] = ex.signed_counts(
                    m[ex.TARGET][cells], m[ex.BASE][cells], f["terms"]
                ).T
                for j, model in enumerate(ex.METHODS):
                    values = x[1] if j == 0 else block[j]
                    if j >= 3:
                        values = np.where(values == 0, block[1 if j < 7 else 2], values)
                    np.testing.assert_allclose(values, m[model], rtol=6.1e-8, atol=0)
            for r, (start, w) in enumerate(zip(ex.t.a.START, widths, strict=True)):
                data[r].extend(encoders[r].compress(x[:, start : start + w].tobytes()))
            if k % 5 == 0:
                print("Verified all cells", k + 1, flush=True)
    for r, encoder in enumerate(encoders):
        data[r].extend(encoder.flush())
    return [base64.b64encode(b).decode() for b in data]


def save(data, dest):
    with dest.open("x") as f:
        json.dump(data, f, separators=(",", ":"))
    print(dest, dest.stat().st_size, hashlib.sha256(dest.read_bytes()).hexdigest())


if __name__ == "__main__":
    save(export(), Path(sys.argv[1]))
