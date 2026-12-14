use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use fastcore::{parse_json, stringify_json};
use std::{fs, path::PathBuf};

fn dataset_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../datasets").join(name)
}

fn bench_json(c: &mut Criterion) {
    let mut group = c.benchmark_group("json");
    for (label, file) in [("small", "small.json"), ("medium", "medium.json"), ("large", "large.json")] {
        let input = fs::read_to_string(dataset_path(file)).unwrap_or_else(|e| {
            panic!("Missing {file}. Run `python scripts/generate_datasets.py` first: {e}")
        });
        let bytes = input.len() as u64;
        let value = parse_json(&input).expect("generated fixture must be valid JSON");
        group.throughput(Throughput::Bytes(bytes));
        group.bench_with_input(BenchmarkId::new("parse", label), &input, |b, data| {
            b.iter(|| parse_json(black_box(data)).unwrap())
        });
        group.bench_with_input(BenchmarkId::new("stringify", label), &value, |b, data| {
            b.iter(|| stringify_json(black_box(data)).unwrap())
        });
        group.bench_with_input(BenchmarkId::new("serde_parse", label), &input, |b, data| {
            b.iter(|| serde_json::from_str::<serde_json::Value>(black_box(data)).unwrap())
        });
        group.bench_with_input(BenchmarkId::new("serde_stringify", label), &value, |b, data| {
            b.iter(|| serde_json::to_string(black_box(data)).unwrap())
        });
    }
    group.finish();
}

criterion_group!(benches, bench_json);
criterion_main!(benches);
