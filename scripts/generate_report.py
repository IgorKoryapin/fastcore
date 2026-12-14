#!/usr/bin/env python3
"""Create a Markdown summary from available benchmark JSON files."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RESULTS = ROOT / "results"
rows = []
for filename in ("python.json", "node.json"):
    path = RESULTS / filename
    if not path.exists():
        continue
    payload = json.loads(path.read_text(encoding="utf-8"))
    for item in payload.get("benchmarks", []):
        if "parse" in item:
            operation = "parse"
            timing = item[operation].get("median_ns")
        else:
            operation = item.get("operation", "unknown")
            timing = item.get("median_ns")
        rows.append((item.get("dataset"), item.get("library", "native"), operation, timing))
lines = ["# FastCore benchmark results", "", "Generated from local result files. Compare only runs from the same machine and runtime setup.", "", "| Dataset | Runtime/library | Operation | Median (ms) |", "|---|---|---|---:|"]
for dataset, library, operation, ns in rows:
    value = f"{ns / 1_000_000:.3f}" if isinstance(ns, (int, float)) else "—"
    lines.append(f"| {dataset} | {library} | {operation} | {value} |")
if not rows:
    lines += ["", "No benchmark results found yet. Run the Python and/or Node.js benchmark commands first."]
( ROOT / "docs" / "PERFORMANCE_REPORT.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
print("Wrote docs/PERFORMANCE_REPORT.md")
