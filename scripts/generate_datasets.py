#!/usr/bin/env python3
"""Generate deterministic JSON fixtures near 10 KB, 1 MB and 10 MB."""
from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "benchmarks" / "datasets"
TARGETS = {"small": 10 * 1024, "medium": 1 * 1024 * 1024, "large": 10 * 1024 * 1024}


def make_record(index: int) -> dict:
    return {
        "id": index,
        "active": index % 2 == 0,
        "score": round((index * 0.61803398875) % 100, 5),
        "name": f"Пользователь {index} — FastCore 🚀",
        "tags": ["json", "benchmark", f"group-{index % 17}"],
        "profile": {
            "country": "Россия" if index % 3 else "日本",
            "nullable": None if index % 5 == 0 else f"value-{index}",
            "flags": [True, False, None],
        },
    }


def build_document(target_bytes: int) -> str:
    # Estimate record count, then adjust in batches. Serializing after every
    # appended record would make generation unnecessarily quadratic.
    count = max(1, target_bytes // 190)
    while True:
        records = [make_record(index) for index in range(count)]
        encoded = json.dumps(
            {"schema_version": 1, "description": "Deterministic FastCore JSON benchmark fixture", "records": records},
            ensure_ascii=False,
            separators=(",", ":"),
        )
        actual = len(encoded.encode("utf-8"))
        if actual >= target_bytes:
            return encoded + "\n"
        count = max(count + 1, int(count * target_bytes / max(actual, 1) * 1.01))


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for name, target in TARGETS.items():
        content = build_document(target)
        path = OUT / f"{name}.json"
        path.write_text(content, encoding="utf-8")
        print(f"{path.relative_to(ROOT)}: {path.stat().st_size:,} bytes")


if __name__ == "__main__":
    main()
