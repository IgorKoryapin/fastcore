#!/usr/bin/env python3
"""Compare stdlib json and orjson. Timed sections exclude disk I/O."""
from __future__ import annotations

import argparse
import json
import platform
import statistics
import sys
import time
from pathlib import Path

try:
    import orjson
except ImportError:
    orjson = None

ROOT = Path(__file__).resolve().parents[2]
DATASETS = ROOT / "benchmarks" / "datasets"


def measure(fn, iterations: int, rounds: int) -> dict:
    samples = []
    for _ in range(rounds):
        start = time.perf_counter_ns()
        for _ in range(iterations):
            fn()
        samples.append((time.perf_counter_ns() - start) / iterations)
    median = statistics.median(samples)
    ordered = sorted(samples)
    p95 = ordered[min(len(ordered) - 1, int(0.95 * len(ordered)))]
    return {"median_ns": round(median, 1), "p95_ns": round(p95, 1), "rounds": rounds, "iterations_per_round": iterations}


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--iterations", type=int, default=20)
    parser.add_argument("--rounds", type=int, default=7)
    parser.add_argument("--output", type=Path, default=ROOT / "results" / "python.json")
    args = parser.parse_args()
    results = {
        "runtime": {"language": "python", "version": sys.version, "platform": platform.platform()},
        "benchmarks": [],
    }
    for name in ("small", "medium", "large"):
        raw = (DATASETS / f"{name}.json").read_bytes()
        text = raw.decode("utf-8")
        parsed = json.loads(text)
        cases = [("stdlib", json.loads, lambda obj: json.dumps(obj, ensure_ascii=False, separators=(",", ":")), text, parsed)]
        if orjson:
            cases.append(("orjson", orjson.loads, orjson.dumps, raw, parsed))
        for lib, loads, dumps, source, value in cases:
            parse_result = measure(lambda: loads(source), args.iterations, args.rounds)
            serialize_result = measure(lambda: dumps(value), args.iterations, args.rounds)
            results["benchmarks"].append({
                "dataset": name, "input_bytes": len(raw), "library": lib,
                "parse": parse_result, "serialize": serialize_result,
            })
            print(f"{name:6} {lib:7} parse={parse_result['median_ns'] / 1e6:.3f} ms serialize={serialize_result['median_ns'] / 1e6:.3f} ms")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(results, indent=2), encoding="utf-8")
    print(f"Saved {args.output}")


if __name__ == "__main__":
    main()
