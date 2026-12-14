#!/usr/bin/env python3
"""Semantic correctness checks for the Python JSON implementations."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
for path in sorted((ROOT / "benchmarks" / "datasets").glob("*.json")):
    source = path.read_text(encoding="utf-8")
    std_value = json.loads(source)
    assert json.loads(json.dumps(std_value, ensure_ascii=False)) == std_value
    try:
        import orjson
    except ImportError:
        pass
    else:
        assert orjson.loads(orjson.dumps(std_value)) == std_value
    print(f"OK {path.name}")
