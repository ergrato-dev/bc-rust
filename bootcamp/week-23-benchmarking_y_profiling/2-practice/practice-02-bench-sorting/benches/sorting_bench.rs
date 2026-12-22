use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use practice_02_bench_sorting::{bubble_sort, insertion_sort, mergesort, stdlib_sort};

fn generate_data(n: usize) -> Vec<i64> {
    // Datos pseudoaleatorios reproducibles (lcg simple)
    let mut v = Vec::with_capacity(n);
    let mut x = 12345u64;
    for _ in 0..n {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        v.push((x >> 33) as i64);
    }
    v
}

fn bench_sorting(c: &mut Criterion) {
    let mut group = c.benchmark_group("sorting");

    for size in [100usize, 1_000, 5_000] {
        let data = generate_data(size);

        group.bench_with_input(BenchmarkId::new("bubble_sort", size), &data, |b, d| {
            b.iter(|| {
                let mut v = black_box(d.clone());
                bubble_sort(&mut v);
                v
            });
        });

        group.bench_with_input(BenchmarkId::new("insertion_sort", size), &data, |b, d| {
            b.iter(|| {
                let mut v = black_box(d.clone());
                insertion_sort(&mut v);
                v
            });
        });

        group.bench_with_input(BenchmarkId::new("mergesort", size), &data, |b, d| {
            b.iter(|| {
                let mut v = black_box(d.clone());
                mergesort(&mut v);
                v
            });
        });

        group.bench_with_input(BenchmarkId::new("stdlib", size), &data, |b, d| {
            b.iter(|| {
                let mut v = black_box(d.clone());
                stdlib_sort(&mut v);
                v
            });
        });
    }

    group.finish();
}

criterion_group!(benches, bench_sorting);
criterion_main!(benches);
