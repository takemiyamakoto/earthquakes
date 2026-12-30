"""Require unchanged training records and code before running the later policy."""

from datetime import datetime, timezone
import subprocess
import sys
import trail as t
import score_path as score
import sequence_report as sr
import learner as l

PIN = "34c6addbe54fd512d2ae5daaf1976ceb3d33be471ddd9072ca2253d37d636da5"


def state():
    for name in ("PLAN", "COVERAGE"):
        if (
            t.c.digest(t.HERE / f"{name}.md")
            != (t.HERE / f"{name}.sha256").read_text().split()[0]
        ):
            raise ValueError(name + " changed")
    dep = t.ROOT / ".cache/showcase/v1/pin/.deps/makoto"
    if (
        subprocess.check_output(["git", "-C", dep, "rev-parse", "HEAD"])
        .decode()
        .strip()
        != PIN
    ):
        raise ValueError("Changed source")
    if subprocess.check_output(["git", "-C", dep, "status", "--porcelain"]):
        raise ValueError("Modified dependency")
    files = [
        t.HERE / k
        for k in (
            "PLAN.md",
            "PLAN.sha256",
            "COVERAGE.md",
            "COVERAGE.sha256",
            "trail.py",
            "learner.py",
            "score_path.py",
            "sequence_report.py",
            "seal_sequence.py",
            "test_sequence.py",
        )
    ]
    files.extend(
        [
            l.BINARY,
            t.FIRST / "SHA256SUMS",
            t.r.HERE / "SHA256SUMS",
            t.o.OLD / "SHA256SUMS",
            t.c.OLD / "SHA256SUMS",
            t.OUT / "dev.json",
            l.path(2010),
            l.modelpath(2012),
        ]
    )
    for h in t.DAYS:
        files.extend([score.path(h, 2012), sr.adaptive(h, 2012), score.prior(h, 2012)])
        files.extend(t.path(h, y, s) for y in (2010, 2012) for s in range(2))
    return dict(
        pin=PIN,
        selection=sr.selection(),
        sha256={str(f.relative_to(t.ROOT)): t.c.digest(f) for f in files},
    )


def check():
    if t.c.read(t.LOCK)["state"] != state():
        raise ValueError("Development lock changed")


def seal():
    if t.LOCK.exists():
        raise FileExistsError("Already sealed")
    for y in (*t.PHASES["replay"], *t.PHASES["extension"]):
        for h in t.DAYS:
            for path in (
                l.modelpath(y),
                l.path(y),
                t.path(h, y, 0),
                t.path(h, y, 1),
                score.path(h, y),
            ):
                if path.exists():
                    raise FileExistsError("Later records already present")
    t.c.save(t.LOCK, dict(state=state(), utc=datetime.now(timezone.utc).isoformat()))


if __name__ == "__main__":
    if sys.argv[1:] == ["seal"]:
        seal()
    check()
    print(t.c.digest(t.LOCK))
