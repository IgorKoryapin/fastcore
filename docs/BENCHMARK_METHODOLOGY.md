# Benchmark methodology

## Goal

Establish reproducible baselines before deciding which JSON operations deserve a Rust-backed Python or Node.js API.

## Workloads

- Deterministic UTF-8 JSON fixtures targeting approximately 10 KB, 1 MB and 10 MB.
- Nested objects and arrays; strings, Unicode, integers, floats, booleans and null values.
- Parsing and serialization measured separately.

## Rules

1. Read fixtures and construct parsed values before timed sections.
2. Do not include disk I/O, fixture generation or process startup in operation timings.
3. Run release-mode Rust benchmarks (`cargo bench`).
4. Compare semantic JSON values, not serialized byte strings: key ordering and whitespace may differ.
5. Record OS, CPU, runtime/compiler versions, dependency versions and power/performance mode when publishing results.
6. Run multiple rounds; report median and p95. Use separate process-level runs for peak RSS measurements.
7. Do not compare results from different machines as if they were controlled experiments.

## SIMD parser comparison

The `simd-json` parser requires a mutable byte slice and may modify the buffer while parsing. The Rust suite reports two cases:

- `simd_json_parse_with_copy`: includes allocation and copying from immutable input plus parsing. This is the end-to-end choice when the caller must retain its source bytes.
- `simd_json_parse_mutable_input`: Criterion creates a fresh mutable buffer in the untimed setup closure, while the timed routine measures parsing and conversion into `serde_json::Value`.

Both variants return the same DOM type as the `serde_json` baseline. Do not use the mutable-input result as an end-to-end speedup claim unless the application's data path can genuinely supply a disposable mutable buffer.

Runtime SIMD dispatch depends on CPU support. Record the CPU architecture and do not compare a SIMD-capable host with a fallback host as if they were equivalent. See [SIMD experiment](SIMD_EXPERIMENT.md).

## Interpretation

A Rust core-only win is not sufficient. Before shipping an SDK, measure end-to-end Python/Node binding overhead. A candidate optimization must show a repeatable, meaningful improvement on a documented workload without compromising correctness or usability.
