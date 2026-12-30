"""Generate Markdown tables and reconcile the compact numerical record offline."""

from pathlib import Path
import hashlib
import json
import itertools

HERE = Path(__file__).resolve().parent
OUT = HERE / "results"
PERIODS = {
    "replay": "2014–25",
    "extension": "2026 through December 21",
    "dev": "2004–13 development",
}
PREVIOUS = ("earlierRidge", "earlierCART", "earlierMix")
NAMES = {
    "Soon": "Soon",
    "ridge": "Matched ridge",
    "cart": "Matched CART",
    "earlierRidge": "Prior ridge",
    "earlierCART": "Prior CART",
    "earlierMix": "Prior mix",
    "noDaily": "No daily inputs",
    "mix": "Makoto mix",
}
SCENARIOS = ("revised", "delayed")


def load(name):
    return json.loads((OUT / f"{name}.json").read_bytes())


def quantile(v, p):
    x = sorted(v)
    j = (len(x) - 1) * p
    low = int(j)
    return x[low] + (j - low) * (x[min(len(x) - 1, low + 1)] - x[low])


def check():
    lock = load("choice")
    assert (
        hashlib.sha256((HERE / "PLAN.md").read_bytes()).hexdigest()
        == (HERE / "PLAN.sha256").read_text().split()[0]
    )
    mode = lock["choice"]
    dev = load("dev")
    minimum = {
        m: min(g["gains"][m + "_mix"] for h in dev.values() for g in h.values())
        for m in ("local", "global")
    }
    assert minimum == lock["minimum"]
    assert max(minimum, key=minimum.get) == mode
    assert all(r["sameMoments"] for r in load("verification"))
    tests = 0
    for phase in PERIODS:
        for horizon, cases in load(phase).items():
            for scenario, b in cases.items():
                assert b["maxTotalError"] < 1e-8
                for key in ("byWindow", "byYear"):
                    groups = list(b[key].values())
                    assert sum(r["events"] for r in groups) == b["events"]
                    for name, rate in b["gains"].items():
                        value = (
                            sum(r["events"] * r["gains"][name] for r in groups)
                            / b["events"]
                        )
                        assert abs(rate - value) < 1e-9
                rows = list(b["byWindow"].values())
                for m in ("local", "global"):
                    for k, v in b["normalizations"][m]["contrasts"].items():
                        ref = k if k == "Soon" or k in PREVIOUS else m + "_" + k
                        gain = b["gains"][m + "_mix"] - b["gains"][ref]
                        assert abs(gain - v["gain"]) < 1e-10
                        if len(rows) == 1:
                            assert v["windows"] is None
                            continue
                        # Independent exhaustive aggregation with Python scalars.
                        lifted = [
                            r["events"] * (r["gains"][m + "_mix"] - r["gains"][ref])
                            for r in rows
                        ]
                        obs = [r["events"] for r in rows]
                        sample = [
                            sum(map(lifted.__getitem__, ix))
                            / sum(map(obs.__getitem__, ix))
                            for ix in itertools.product(
                                range(len(rows)), repeat=len(rows)
                            )
                        ]
                        ends = [quantile(sample, p) for p in (0.025, 0.975)]
                        assert (
                            max(
                                abs(x - y)
                                for x, y in zip(ends, v["windows"], strict=True)
                            )
                            < 1e-9
                        )
                        tests += 1
    print("Whole-window intervals matched", tests)


def interval(r):
    return "—" if r is None else f"[{r[0]:+.6f}, {r[1]:+.6f}]"


def generate():
    mode = load("choice")["choice"]
    lines = [
        "# The complete scale comparison",
        "",
        "[Explanation](../README.md) · [Method](../METHODS.md) · [Choice](choice.json) · [Decision](decision.json)",
        "",
        f"The selected policy uses **{mode}** conservation. All gains are nats per recorded M5+ event. Higher is better. Development determined only the normalization. The two reporting columns reuse the same outcomes.",
        "",
    ]
    for phase, title in PERIODS.items():
        lines.extend([f"## [{title}]({phase}.json)", ""])
        for h, cases in load(phase).items():
            k = cases["revised"]
            lines.extend(
                [
                    f"### {h} days",
                    "",
                    f"{k['events']:,} recorded. Every new forecast shares Soon’s expected {k['expected']:,.2f} events. Soon’s count log score was {k['scoreSoon']:.3f}.",
                    "",
                    "| Model | Revised vs Soon | Delayed vs Soon |",
                    "| --- | ---: | ---: |",
                ]
            )
            for key, val in k["gains"].items():
                if key == "Soon":
                    continue
                if key in PREVIOUS:
                    name = NAMES[key]
                else:
                    tag, method = key.split("_")
                    name = (
                        tag.title()
                        + " "
                        + NAMES[method]
                        .lower()
                        .replace("cart", "CART")
                        .replace("makoto", "Makoto")
                    )
                    if key == mode + "_mix":
                        name = f"**{name}**"
                lines.append(
                    f"| {name} | {val:+.6f} | {cases['delayed']['gains'][key]:+.6f} |"
                )
            if k["geometryBLocal"] is not None:
                lines.append(
                    f"| Earlier geometry-b-local | {k['geometryBLocal']:+.6f} | — |"
                )
            lines.append("")
            for scenario, b in cases.items():
                lines.extend(
                    [
                        f"#### {scenario.title()} reports",
                        "",
                        f"The selected mix scored {b['scoreSoon'] + b['events'] * b['gains'][mode + '_mix']:.3f}. Each row subtracts the reference from the mix. Ranges resample region-quarters or entire fitting windows. The last column counts positive fitting windows.",
                        "",
                        "| Reference | Gain | Region-quarter 95% | Window 95% | Wins |",
                        "| --- | ---: | ---: | ---: | ---: |",
                    ]
                )
                for name, v in b["normalizations"][mode]["contrasts"].items():
                    lines.append(
                        f"| {NAMES[name]} | {v['gain']:+.6f} | {interval(v['region'])} | {interval(v['windows'])} | {v['windowsWon']}/{len(b['byWindow'])} |"
                    )
                lines.append("")
    return "\n".join(lines)


if __name__ == "__main__":
    check()
    txt = generate()
    output = OUT / "summary.md"
    if output.exists():
        if output.read_text() != txt:
            raise ValueError("Different summary")
    else:
        with output.open("x") as stream:
            stream.write(txt)
