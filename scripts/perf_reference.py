"""Generate deterministic inputs and audit release runs from perf-reference.sh."""

import argparse
import hashlib
import json
import math
import platform
import re
import statistics
import subprocess
from pathlib import Path

MIB = 1024**2
# Values are in ms, MiB or multiples of input size, as indicated.
LIMITS = {
    "cold_frame_ms": 150,
    "key_p99_ms": 8,
    "scroll_max_ms": 16,
    "warm_1_ms": 50,
    "warm_100_ms": 1000,
    "extra_100_ratio": 3,
    "ten_tabs_mib": 150,
    "gzip_mib": 40,
}


def command(*args):
    return subprocess.check_output(args, text=True).strip()


def digest(path):
    with path.open("rb") as stream:
        h = hashlib.sha256()
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(chunk)
        return h.hexdigest()


def prepare(out, inputs, binary, stress):
    inputs.mkdir()
    (inputs / "empty.txt").touch()
    for size in (1, 100):
        with (inputs / f"open-{size}.txt").open("wb") as stream:
            block = b"0123456789abcdef" * 3 + b"0123456789abcde\n"
            for _ in range(size):
                stream.write(block * (MIB // len(block)))
    for i in range(10):
        (inputs / f"tab-{i}.txt").write_text(f"tab {i}\n" * 1024)
    for count in (20000, 50000):
        (inputs / f"lines-{count}.txt").write_text(
            "".join(f"line {i}\n" for i in range(count))
        )
    if stress:
        (inputs / "recovery.rs").write_text(
            "".join(f"fn item_{i}() {{}}\n" for i in range(20000))
        )
        project = inputs / "project"
        project.mkdir()
        # A real initial directory scan. The probe must confirm overlap.
        for i in range(4000):
            (project / f"unit_{i}.rs").write_text(
                "".join(f"pub fn f{i}_{j}() {{}}\n" for j in range(500))
            )
    refresh = command(
        "swift",
        "-e",
        "import CoreGraphics; print(CGDisplayCopyDisplayMode(CGMainDisplayID())?.refreshRate ?? 0)",
    )
    metadata = {
        "commit": command("git", "rev-parse", "HEAD"),
        "dirty": bool(
            command("git", "status", "--porcelain", "--untracked-files=normal")
        ),
        "binary_sha256": digest(binary),
        "machine": {
            "cpu": command("sysctl", "-n", "machdep.cpu.brand_string"),
            "model": command("sysctl", "-n", "hw.model"),
            "os": command("sw_vers", "-productVersion"),
            "build": command("sw_vers", "-buildVersion"),
            "arch": platform.machine(),
            "refresh_hz": float(refresh) or None,
        },
        "fixtures": {
            str(p.relative_to(inputs)): {"sha256": digest(p), "bytes": p.stat().st_size}
            for p in sorted(inputs.rglob("*"))
            if p.is_file()
        },
        "stress": stress,
    }
    (out / "manifest.json").write_text(json.dumps(metadata, indent=2) + "\n")


def fields(path):
    return dict(
        line.split("=", 1) for line in path.read_text().splitlines() if "=" in line
    )


def samples(before, after, key, minimum):
    old = json.loads(before[f"{key}_us"])
    new = json.loads(after[f"{key}_us"])
    if len(new) != int(after[f"{key}_n"]) or new[: len(old)] != old:
        raise ValueError(f"{key} probe counters disagree")
    values = new[len(old) :]
    if len(values) < minimum or any(type(v) is not int or v <= 0 for v in values):
        raise ValueError(f"invalid {key} timing series")
    return [v / 1000 for v in values]


def frame_ms(path, kind):
    found = re.findall(
        rf"^Lux: {kind} frame ([0-9.]+) ms$", path.read_text(), re.MULTILINE
    )
    if len(found) != 1 or not 0 < float(found[0]) < math.inf:
        raise ValueError(f"missing or invalid {kind} frame in {path}")
    return float(found[0])


def measurements(run, stress):
    result = {"cold_frame_ms": frame_ms(run / "cold.log", "first")}
    for size in (1, 100):
        result[f"warm_{size}_ms"] = frame_ms(run / f"open-{size}.log", "buffer")
    rss = fields(run / "rss.txt")
    if any(int(rss[k]) <= 0 for k in ("before", "after", "ten", "closed")):
        raise ValueError("invalid RSS")
    result["extra_100_ratio"] = (int(rss["after"]) - int(rss["before"])) / (100 * 1024)
    result["ten_tabs_mib"] = int(rss["ten"]) / 1024
    result["retained_mib"] = int(rss["closed"]) / 1024
    for mode in ["plain", "recovery", "terminal", "index"] if stress else ["plain"]:
        before = fields(run / f"{mode}-before.txt")
        after = fields(run / f"{mode}-after.txt")
        keys = sorted(samples(before, after, "key", 10))
        if before["active_path"] != after["active_path"] or after["dirty"] != "1":
            raise ValueError(f"{mode} did not edit the measured document")
        if mode == "terminal" and int(after["pty_lines"]) <= int(before["pty_lines"]):
            raise ValueError("terminal output did not overlap typing")
        if mode == "index" and before["indexing"] != "1":
            raise ValueError("index finished before the typing workload")
        prefix = "" if mode == "plain" else mode + "_"
        result[prefix + "key_p99_ms"] = keys[(len(keys) - 1) * 99 // 100]
    start, end = [fields(run / f"scroll-{phase}.txt") for phase in ("before", "after")]
    if float(end["scroll_y"]) <= float(start["scroll_y"]):
        raise ValueError("scrolling did not move the document")
    result["scroll_max_ms"] = max(samples(start, end, "frame", 5))
    return result


def summarize(rows):
    if len(rows) < 3 or any(row.keys() != rows[0].keys() for row in rows):
        raise ValueError("need at least three complete, comparable runs")
    stats = {}
    for key in rows[0]:
        values = [row[key] for row in rows]
        if not all(map(math.isfinite, values)):
            raise ValueError(f"non-finite sample in {key}")
        value = max(values) if key == "scroll_max_ms" else statistics.median(values)
        stat = {
            "samples": values,
            "value": value,
            "variance": statistics.variance(values),
        }
        if key in LIMITS:
            limit = LIMITS[key]
            stat["limit"] = limit
            stat["within_budget"] = (
                value <= limit if key == "scroll_max_ms" else value < limit
            )
        stats[key] = stat
    return stats


def evaluate(manifest, stats, calibration):
    """Use only previously approved repeatable rows on the calibrated display."""
    if not calibration:
        return []
    machine = manifest["machine"]
    if (
        machine != calibration["machine"]
        or not machine["cpu"].startswith("Apple M")
        or not machine["refresh_hz"]
        or manifest["dirty"]
    ):
        raise ValueError(
            "gates require a clean build and matching Apple Silicon display profile"
        )
    if not calibration["rows"] or not set(calibration["rows"]).issubset(LIMITS):
        raise ValueError("select at least one known calibrated budget")
    return [key for key in calibration["rows"] if not stats[key]["within_budget"]]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path)
    parser.add_argument("--prepare", type=Path)
    parser.add_argument("--stress", action="store_true")
    parser.add_argument("--calibration", type=Path)
    args = parser.parse_args()
    out = args.out
    if args.prepare:
        prepare(out, args.prepare, Path("target/release/lux"), args.stress)
        return
    manifest = json.loads((out / "manifest.json").read_text())
    rows = [measurements(run, manifest["stress"]) for run in sorted(out.glob("run-*"))]
    stats = summarize(rows)
    size = int((out / "gzip-bytes.txt").read_text())
    if size <= 0:
        raise ValueError("missing compressed binary")
    stats["gzip_mib"] = {
        "value": size / MIB,
        "limit": 40,
        "within_budget": size < 40 * MIB,
    }
    (out / "summary.json").write_text(json.dumps(stats, indent=2) + "\n")
    for key, stat in stats.items():
        status = {True: "pass", False: "miss", None: "observed"}[
            stat.get("within_budget")
        ]
        print(f"{key}: {stat['value']:.3f} ({status})")
    calibration = json.loads(args.calibration.read_text()) if args.calibration else None
    failed = evaluate(manifest, stats, calibration)
    if failed:
        raise SystemExit("missed calibrated budgets: " + ", ".join(failed))


if __name__ == "__main__":
    main()
