"""One-time seal of policy, inputs, dev choices and fitted directions."""

from datetime import datetime, timezone
from pathlib import Path
import subprocess
import sys
import records as r
import policy
import report
import run

PIN = "34c6addbe54fd512d2ae5daaf1976ceb3d33be471ddd9072ca2253d37d636da5"


def state():
    if Path(report.__file__).resolve() != r.HERE / "report.py":
        raise ImportError("Wrong study")
    c = r.c
    if c.digest(r.HERE / "PLAN.md") != (r.HERE / "PLAN.sha256").read_text().split()[0]:
        raise ValueError("Plan changed")
    dep = r.ROOT / ".cache/showcase/v1/pin/.deps/makoto"
    if (
        subprocess.check_output(["git", "-C", dep, "rev-parse", "HEAD"])
        .decode()
        .strip()
        != PIN
    ):
        raise ValueError("Wrong pin")
    if subprocess.check_output(["git", "-C", dep, "status", "--porcelain"]):
        raise ValueError("Pinned source changed")
    files = [
        r.HERE / name
        for name in (
            "PLAN.md",
            "PLAN.sha256",
            "records.py",
            "policy.py",
            "run.py",
            "report.py",
            "lock.py",
            "test_adaptive.py",
        )
    ]
    files.extend(
        r.OLD / name
        for name in (
            "common.py",
            "learn.py",
            "shapes/src/main.rs",
            "shapes/Cargo.lock",
            "shapes/Cargo.toml",
            "SHA256SUMS",
        )
    )
    files.extend(c.OLD / name for name in ("archive.py", "model.py", "SHA256SUMS"))
    files.extend([r.OUT / "dev.json", r.earlier.BINARY])
    for y in (2008, *r.PHASES["dev"]):
        for h in r.H:
            files.extend(r.path(h, y, s) for s in (0, 1))
        if y < 2012:
            files.append(r.CACHE / f"moments-{y}.npz")
        if y >= 2010:
            files.append(policy.modelpath(y))
            for h in r.H:
                files.extend([run.path(h, y), r.previous(h, y)])
    return dict(
        pin=PIN,
        selection=report.select(c.read(r.OUT / "dev.json")),
        sha256={str(p.relative_to(r.ROOT)): c.digest(p) for p in files},
    )


def check():
    if r.c.read(r.LOCK)["state"] != state():
        raise ValueError("Changed development input or selection")


def seal():
    if r.LOCK.exists():
        raise FileExistsError("Already sealed")
    for y in (*r.PHASES["replay"], *r.PHASES["extension"]):
        for h in r.H:
            for path in [
                policy.modelpath(y),
                run.path(h, y),
                r.path(h, y, 0),
                r.path(h, y, 1),
            ]:
                if path.exists():
                    raise FileExistsError("Later forecasts already present")
    r.c.save(r.LOCK, dict(state=state(), utc=datetime.now(timezone.utc).isoformat()))


if __name__ == "__main__":
    if sys.argv[1:] == ["seal"]:
        seal()
    check()
    print(r.c.digest(r.LOCK))
