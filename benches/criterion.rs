use criterion::{Criterion, criterion_group, criterion_main};
use measure_perf::techniques; // Reuse the same module

fn bench(c: &mut Criterion) {
    c.bench_function("technique_a", |b| b.iter(|| techniques::technique_a()));
    c.bench_function("technique_b", |b| b.iter(|| techniques::technique_b()));
}

criterion_group!(benches, bench);
criterion_main!(benches);
