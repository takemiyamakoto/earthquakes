"""Fresh run of the first training set, every fit and both endpoint weekly ledgers."""

from pathlib import Path
from tempfile import TemporaryDirectory
import shutil
import score_place as score
from score_place import o, m, g
import neighbors as geo


def check(new, old):
    if not new.is_file() or o.digest(new) != o.digest(old):
        raise ValueError(f"Difference in {new.name}")
    print("Identical", new.name, flush=True)


def recheck(tmp):
    score.seal.verify()
    cached = o.TMP
    o.TMP = score.TMP = g.TMP = geo.TMP = tmp
    m.OUT = tmp / "results"
    (m.OUT / "fits").mkdir(parents=True)
    (tmp / "rows").mkdir()
    o.prepare(2014)
    for file in (tmp / "rows").iterdir():
        check(file, cached / "rows" / file.name)
    geo.catalog()
    check(tmp / "origins.npz", cached / "origins.npz")
    for year in (2012, 2014, 2026):
        geo.build(year)
        filename = f"links-{year}.npz"
        check(tmp / filename, cached / filename)
    for h in o.DAYS:
        g.make_training((h, 2012))
        f = g.training_path(h, 2012)
        check(f, cached / f.name)
        for y in o.PHASES["replay"]:
            name = g.training_path(h, y).name
            shutil.copyfile(cached / name, tmp / name)
    for year in range(2014, 2027, 2):
        m.fit(year)
        f = m.modelpath(year)
        check(f, o.OUT / "fits" / f.name)
    for year in (2014, 2026):
        score.run((7, year))
        f = score.path(7, year)
        check(f, cached / f.name)
    print("All scratch comparisons passed")


if __name__ == "__main__":
    with TemporaryDirectory(prefix="check-", dir=o.TMP) as folder:
        recheck(Path(folder))
