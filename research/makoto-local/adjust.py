"""Apply the sealed transfer to a separate December 2026 base forecast."""

from base64 import b64encode
from datetime import datetime, timezone
from pathlib import Path
import json
import sys
import numpy as np
import localdata as d
import kernel

LOCK = "47bf88a20e4dea73f5bdff5bb4f50e5414fb8cf44016fb15f4f796a062b854e1"


def checked(lock=d.CHOICE):
    if d.sha(lock.read_bytes()) != LOCK or d.READ(lock)["choice"] != "half":
        raise ValueError("Development lock changed")
    for name, digest in d.READ(lock)["digests"].items():
        if d.sha((d.ROOT / name).read_bytes()) != digest:
            raise ValueError(name)


def stamp(value):
    t = datetime.fromisoformat(value.replace("Z", "+00:00"))
    if t.tzinfo != timezone.utc:
        raise ValueError("Expected UTC")
    return t.timestamp() / 86400


def validate(data):
    start, cut, received, issue = map(
        stamp, (data[k] for k in ["since", "cut", "received", "issue"])
    )
    if not (
        start >= d.a.daynum(2026, 11, 15)
        and d.a.daynum(2026, 12, 22) <= issue < d.a.daynum(2027)
        and issue.is_integer()
        and start + 30 <= cut <= received < issue
        and issue - cut <= 0.25
    ):
        raise ValueError("Stale or invalid receipt")
    events = data["events"]
    if not 0 < data["rows"] == len(events) < 20000:
        raise ValueError("Missing or partial reports")
    seen = set()
    src = []
    for iso, lat, lon, m, key in events:
        day = stamp(iso)
        if not (
            key
            and key not in seen
            and start <= day < cut
            and abs(lat) <= 90
            and abs(lon) <= 180
            and 3 <= m < 11
        ):
            raise ValueError("Invalid or duplicate report")
        src.append([day, lat, lon, m])
        seen.add(key)
    return issue, np.array(sorted(src))


def triggers(src, t):
    use = (
        (src[:, 0] >= t - 7) & (src[:, 0] < t) & (src[:, 3] >= 3) & (src[:, 3] <= 3.99)
    )
    return d.neighborhood(src[use])


def adjust(base, near, t, h, hist, model, delayed=False):
    if base.shape != (d.N,) or not np.all(np.isfinite(base) & (base > 0)):
        raise ValueError("Invalid base forecast")
    ix, code = d.encode(d.window(near, t, delayed), t, h, base, hist)
    updated = base.copy()
    if len(ix):
        updated[ix] *= np.exp(0.5 * kernel.predict(model, code)[:, 3])
    if not np.all(np.isfinite(updated) & (updated > 0)):
        raise ValueError("Invalid forecast")
    return ix, updated


def generate(receipt, folder):
    checked()
    data = json.loads(receipt.read_bytes())
    t, reports = validate(data)
    summary = json.loads((folder / "base.json").read_bytes())
    if summary["receipt"] != d.sha(receipt.read_bytes()) or any(
        data[k] != summary[k] for k in ("issue", "cut", "received")
    ):
        raise ValueError("Wrong base vintage")
    for file, digest in summary["hashes"].items():
        if d.sha((d.ROOT / "public/data" / file).read_bytes()) != digest:
            raise ValueError(file)
    model = kernel.model(2026)
    _, hist = d.tape(2026)
    near = triggers(reports, t)
    result = dict(
        source=summary,
        model=d.sha((d.OUT / "fits/2026.json").read_bytes()),
        widths=d.a.WIDTH.tolist(),
        recent=[r[:4] for r in data["events"] if stamp(r[0]) >= t - 7 and r[3] >= 4],
        days={},
    )
    for h in d.DAYS:
        b = (folder / f"base-{h}.f64").read_bytes()
        if d.sha(b) != summary["days"][str(h)]["sha256"]:
            raise ValueError("Base digest")
        base = np.frombuffer(b, dtype="<f8")
        ix, new = adjust(base, near, t, h, hist, model)
        # Float32 is used only for the browser copy.
        blob = base.astype("<f4")
        if not (np.isfinite(blob) & (blob > 0)).all():
            raise ValueError("Storage range")
        q = d.o.c.curves(h, 2026)[0, 0]
        result["days"][str(h)] = dict(
            q=float(q),
            raw=b64encode(blob.tobytes()).decode(),
            cells=ix.tolist(),
            updates=new[ix].tolist(),
            expected=float(new.sum()),
        )
        print(h, len(ix), base.sum(), new.sum(), q)
    return result


if __name__ == "__main__":
    receipt, folder, out = map(Path, sys.argv[1:])
    result = generate(receipt, folder)
    with out.open("x") as f:
        json.dump(result, f, separators=(",", ":"), allow_nan=False)
