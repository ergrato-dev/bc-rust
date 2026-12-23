use criterion::{Criterion, criterion_group, criterion_main};
use project_optimization::*;
use std::hint::black_box;

fn bench_sum_squares(c: &mut Criterion) {
    let data: Vec<i64> = (0..10_000).collect();

    let mut group = c.benchmark_group("sum_squares");
    group.bench_function("v1", |b| b.iter(|| sum_squares_v1(black_box(&data))));
    // TODO: mide sum_squares_v2
    group.finish();
}

// TODO: escribe bench_join, con 1000 palabras.
//
// TODO: escribe bench_duplicates con varios tamaños (10, 100, 1000 y 10000) y
// BenchmarkId. Usa datos sin repetidos, que es el peor caso. ¿Gana siempre v2?

criterion_group!(benches, bench_sum_squares);
criterion_main!(benches);
