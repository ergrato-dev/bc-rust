use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use project_optimization::{
    concatenate_v1, concatenate_v2, max_v1, max_v2, sum_squares_v1, sum_squares_v2,
};

fn bench_max(c: &mut Criterion) {
    let mut group = c.benchmark_group("maximo");
    let data: Vec<i64> = (0..100_000).collect();

    group.bench_with_input(BenchmarkId::new("v1_loop", "100k"), &data, |b, d| {
        b.iter(|| max_v1(black_box(d)));
    });
    group.bench_with_input(BenchmarkId::new("v2_iterator", "100k"), &data, |b, d| {
        b.iter(|| max_v2(black_box(d)));
    });
    group.finish();
}

fn bench_sum_squares(c: &mut Criterion) {
    let mut group = c.benchmark_group("suma_cuadrados");
    let data: Vec<i64> = (0..10_000).collect();

    group.bench_with_input(BenchmarkId::new("v1_collect", "10k"), &data, |b, d| {
        b.iter(|| sum_squares_v1(black_box(d)));
    });
    group.bench_with_input(BenchmarkId::new("v2_noalloc", "10k"), &data, |b, d| {
        b.iter(|| sum_squares_v2(black_box(d)));
    });
    group.finish();
}

fn bench_concatenate(c: &mut Criterion) {
    let mut group = c.benchmark_group("concatenar");
    let words: Vec<String> = (0..500).map(|i| format!("palabra{i} ")).collect();
    let refs: Vec<&str> = words.iter().map(|s| s.as_str()).collect();

    group.bench_with_input(BenchmarkId::new("v1_plus", "500"), &refs, |b, r| {
        b.iter(|| concatenate_v1(black_box(r)));
    });
    group.bench_with_input(BenchmarkId::new("v2_capacity", "500"), &refs, |b, r| {
        b.iter(|| concatenate_v2(black_box(r)));
    });
    group.finish();
}

criterion_group!(benches, bench_max, bench_sum_squares, bench_concatenate);
criterion_main!(benches);
