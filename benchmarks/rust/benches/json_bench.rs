use criterion::{
    black_box, criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion, Throughput,
};
use fastcore::{parse_json, parse_json_simd, parse_json_simd_in_place, stringify_json};
use serde_json::Value;
use std::{fs, path::PathBuf};

fn dataset_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../datasets")
        .join(name)
}

fn bench_json(c: &mut Criterion) {
    let mut group = c.benchmark_group("json");

    for (label, file) in [
        ("small", "small.json"),
        ("medium", "medium.json"),
        ("large", "large.json"),
    ] {
        let input = fs::read_to_string(dataset_path(file)).unwrap_or_else(|e| {
            panic!("Missing {file}. Run `python scripts/generate_datasets.py` first: {e}")
        });
        let input_bytes = input.as_bytes();
        let byte_count = input_bytes.len() as u64;
        let expected: Value = serde_json::from_slice(input_bytes)
            .expect("generated fixture must be valid JSON");

        group.throughput(Throughput::Bytes(byte_count));

        group.bench_with_input(
            BenchmarkId::new("serde_json_parse", label),
            &input,
            |b, data| b.iter(|| parse_json(black_box(data)).unwrap()),
        );

        group.bench_with_input(
            BenchmarkId::new("serde_json_stringify", label),
            &expected,
            |b, value| b.iter(|| stringify_json(black_box(value)).unwrap()),
        );

        // End-to-end path for immutable input: allocation + copy + SIMD parse.
        group.bench_with_input(
            BenchmarkId::new("simd_json_parse_with_copy", label),
            &input,
            |b, data| {
                b.iter(|| parse_json_simd(black_box(data.as_bytes())).unwrap())
            },
        );

        // Parser-focused path: Criterion creates a fresh mutable buffer in the
        // untimed setup closure; the timed routine measures parse + Value build.
        group.bench_with_input(
            BenchmarkId::new("simd_json_parse_mutable_input", label),
            &input,
            |b, data| {
                b.iter_batched(
                    || data.as_bytes().to_vec(),
                    |mut buffer| {
                        parse_json_simd_in_place(black_box(&mut buffer)).unwrap()
                    },
                    BatchSize::SmallInput,
                )
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_json);
criterion_main!(benches);
