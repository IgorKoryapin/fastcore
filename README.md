# FastCore

FastCore investigates whether a shared Rust core can accelerate JSON workloads in Python and Node.js.

**Current phase: Benchmark Lab.** No performance claims are made until reproducible measurements exist.

## Requirements
- Rust stable toolchain
- Python 3.10+
- Node.js 20+

## Generate fixtures

```bash
python scripts/generate_datasets.py
```

The generator creates deterministic JSON files near 10 KB, 1 MB and 10 MB. Generated fixtures are intentionally not committed; regenerate them locally or in CI.

## Rust benchmarks

```bash
cargo test --workspace
cargo bench -p fastcore-benchmarks
```

Criterion compares the FastCore `serde_json` wrapper with direct `serde_json` and `simd-json` parsing. The SIMD experiment measures both immutable-input parsing including the copy and mutable-input parsing with buffer setup excluded. See [SIMD experiment](docs/SIMD_EXPERIMENT.md).

## Python benchmarks

```bash
python -m venv .venv
source .venv/bin/activate
python -m pip install -r benchmarks/python/requirements.txt
python benchmarks/python/correctness.py
python benchmarks/python/benchmark.py
```

The Python runner compares stdlib `json` with `orjson` when installed. It writes `results/python.json`.

## Node.js benchmarks

```bash
cd benchmarks/node
npm install
npm run check
npm run bench
cd ../..
```

The Node runner measures native `JSON.parse` and `JSON.stringify`, writing `results/node.json`.

## Report

```bash
python scripts/generate_report.py
```

See [benchmark methodology](docs/BENCHMARK_METHODOLOGY.md). Compare runs only when machine and runtime conditions are controlled.

## Project status

- [x] Initial Rust JSON API and unit tests
- [x] Deterministic fixture generator
- [x] Rust Criterion benchmark suite
- [x] Python stdlib/orjson benchmark baseline
- [x] Node.js native JSON benchmark baseline
- [x] SIMD parser experiment (under evaluation)
- [ ] Binding overhead measurements (PyO3 and NAPI-RS)
- [ ] Automated environment metadata and peak-RSS collection
- [ ] CI benchmark artifact publishing

## License

MIT. See [LICENSE](LICENSE).
