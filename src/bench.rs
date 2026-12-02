use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

fn criterion_benchmark(c: &mut Criterion) {
    let inp = black_box(aoc::INPUT);
    let bench_name = format!("Day {}{}", aoc::DAY, aoc::PART);
    let mut group = c.benchmark_group("aoc");
    group.throughput(criterion::Throughput::Bytes(inp.len() as u64));
    group.bench_function(&bench_name, |b| b.iter(|| aoc::run(inp)));
    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
