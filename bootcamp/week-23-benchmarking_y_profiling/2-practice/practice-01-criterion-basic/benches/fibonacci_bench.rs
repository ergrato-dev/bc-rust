use criterion::{Criterion, criterion_group, criterion_main};
use practice_01_criterion_basic::fib_recursive;
use std::hint::black_box;

fn bench_fibonacci(c: &mut Criterion) {
    let mut group = c.benchmark_group("fibonacci");

    group.bench_function("recursive_20", |b| {
        b.iter(|| fib_recursive(black_box(20)));
    });

    // TODO: mide fib_iterative con 20 y con 90. Después quita black_box de una
    // de ellas y compara: ¿qué ha pasado con el tiempo?

    group.finish();
}

criterion_group!(benches, bench_fibonacci);
criterion_main!(benches);
