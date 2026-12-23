use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use practice_04_simd_intro::*;
use std::hint::black_box;

const LEN: usize = 10_000;

fn bench_sum(c: &mut Criterion) {
    let values: Vec<f32> = (0..LEN).map(|i| i as f32 * 0.001).collect();

    let mut group = c.benchmark_group("sum");
    // Con Throughput, Criterion muestra también elementos por segundo
    group.throughput(Throughput::Elements(LEN as u64));
    group.bench_function("simple", |b| b.iter(|| sum_simple(black_box(&values))));
    // TODO: mide sum_lanes
    group.finish();
}

// TODO: escribe bench_dot, que compare dot_lanes con la versión de una línea:
// a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>()
criterion_group!(benches, bench_sum);
criterion_main!(benches);
