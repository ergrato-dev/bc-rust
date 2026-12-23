use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};
use practice_02_bench_sorting::*;

fn bench_random(c: &mut Criterion) {
    let mut group = c.benchmark_group("random");
    // Menos muestras: la burbuja con 5000 elementos es lenta
    group.sample_size(20);

    for size in [100, 1_000, 5_000] {
        let data = random_data(size);

        // iter_batched_ref prepara una copia para cada iteración y no mide
        // ese tiempo. Sin la copia, solo la primera ordenaría algo.
        group.bench_with_input(BenchmarkId::new("bubble", size), &data, |b, data| {
            b.iter_batched_ref(|| data.clone(), |v| bubble_sort(v), BatchSize::SmallInput);
        });

        // TODO: mide también insertion_sort, merge_sort y std_sort
    }

    group.finish();
}

// TODO: escribe bench_almost_sorted, con los datos de almost_sorted(5_000), y
// añádela a criterion_group!. ¿Cambia el orden de los algoritmos?
criterion_group!(benches, bench_random);
criterion_main!(benches);
