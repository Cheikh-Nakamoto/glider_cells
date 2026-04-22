use criterion::{black_box, criterion_group, criterion_main, Criterion};
use gol_core::Grid;

fn bench_gol_step_100(c: &mut Criterion) {
    let mut grid = Grid::new(100, 100);
    c.bench_function("gol_step_100x100", |b| {
        b.iter(|| { grid.step(); black_box(grid.live_count()); })
    });
}

fn bench_gol_step_500(c: &mut Criterion) {
    let mut grid = Grid::new(500, 500);
    c.bench_function("gol_step_500x500", |b| {
        b.iter(|| { grid.step(); black_box(grid.live_count()); })
    });
}

criterion_group!(benches, bench_gol_step_100, bench_gol_step_500);
criterion_main!(benches);
