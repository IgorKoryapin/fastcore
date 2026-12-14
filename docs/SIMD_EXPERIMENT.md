# FastCore SIMD experiment

This experiment compares the existing `serde_json` parser with `simd-json` while keeping the resulting DOM type the same: `serde_json::Value`.

## Why two SIMD measurements?

`simd-json` parses from a mutable byte slice and may modify the input while parsing. That can avoid allocations during unescaping, but it affects how a benchmark must be designed.

We measure two different use cases:

1. **`simd_json_parse_with_copy`** — includes allocating and copying immutable source bytes, then parsing. This is the end-to-end choice for callers who need to preserve their input.
2. **`simd_json_parse_mutable_input`** — Criterion prepares a fresh mutable copy outside the timed routine; the measured section covers parsing and constructing the same `serde_json::Value` result. This isolates parser cost when the caller can provide a disposable mutable buffer.

Do not compare the second number with an API that must preserve immutable input without accounting for the copy elsewhere.

## Run

From the repository root, after generating the fixtures:

```bash
python scripts/generate_datasets.py
cargo test --workspace
cargo bench -p fastcore-benchmarks -- json/
```

For a shorter exploratory run:

```bash
cargo bench -p fastcore-benchmarks -- json/ --sample-size 30 --warm-up-time 1 --measurement-time 2
```

Criterion may extend the measurement time for slower cases when the requested sample count cannot fit the time target.

## Hardware dispatch

The default `simd-json` runtime-detection feature selects supported SIMD implementations at runtime where available. On x86 this can use AVX2 or SSE4.2; AArch64 uses NEON. Unsupported machines fall back to a non-SIMD implementation, so record the CPU and runtime details with benchmark results.

Do not disable runtime detection or compile with `-C target-cpu=native` for portable release artifacts. Such results are machine-specific.

## Correctness gate

Unit tests compare SIMD parsing with `serde_json` for Unicode, escaped strings, nested values, booleans, nulls and numeric values, and verify that invalid JSON is rejected. Benchmark comparisons are meaningful only after these checks pass.

## Decision gate

Keep the SIMD path only if it yields a repeatable advantage on relevant datasets after accounting for input-copy costs and the conversion to the target DOM. No speedup is assumed in advance.
