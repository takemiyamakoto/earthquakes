"""Record or verify the pre-replay choice."""

import sys
from datetime import datetime, timezone
import origins as o
import allocation as g
import neighbors as geo
import learn_place as model

LOCK = o.OUT / "choice.json"
CORE = (
    "PLAN.md",
    "PLAN.sha256",
    "SETTINGS.md",
    "origins.py",
    "allocation.py",
    "neighbors.py",
    "learn_place.py",
    "seal.py",
    "search/src/main.rs",
    "search/Cargo.toml",
    "search/Cargo.lock",
    "test_model.py",
    "results/fits/2014.json",
)


def state():
    if o.digest(o.HERE / "PLAN.md") != (o.HERE / "PLAN.sha256").read_text().split()[0]:
        raise ValueError("Plan changed")
    files = [o.HERE / p for p in CORE] + [
        o.SIX / "SHA256SUMS",
        o.SIX / "sequence/results/choice.json",
        model.ENGINE,
        *geo.FILES,
        geo.SMALL,
        o.TMP / "origins.npz",
        o.TMP / "links-2012.npz",
    ]
    files.extend(g.training_path(h, 2012) for h in o.DAYS)
    return dict(
        selected="makoto",
        training=[2012, 2013],
        methods=list(model.METHODS),
        digests={str(p.relative_to(o.ROOT)): o.digest(p) for p in files},
    )


def verify():
    saved = o.read(LOCK)
    if saved["state"] != state():
        raise ValueError("Training or model changed")
    print("Verified lock", saved["utc"], o.digest(LOCK), flush=True)


if __name__ == "__main__":
    if sys.argv[1] == "record":
        if (
            LOCK.exists()
            or (o.OUT / "replay.json").exists()
            or model.modelpath(2016).exists()
            or any(o.TMP.glob("placement-*.npz"))
        ):
            raise ValueError("One-time record only")
        o.save(LOCK, dict(utc=datetime.now(timezone.utc).isoformat(), state=state()))
    verify()
