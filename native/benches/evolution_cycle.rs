use criterion::{black_box, criterion_group, criterion_main, Criterion};
use evolution::{compute_fitness, Environment, FitnessConfig, Individual, MutationEngine};
use gol_core::{Grid, SimHistory};
use structures;

fn bench_evolution_cycle(c: &mut Criterion) {
    let base = structures::glider();
    let mut population: Vec<Individual> = (0..50)
        .map(|i| Individual::new(base.clone(), (i * 4, 10), 0))
        .collect();
    let env    = Environment::CompactSpace;
    let config = FitnessConfig::default();

    c.bench_function("evolution_cycle_50_individuals", |b| {
        b.iter(|| {
            for ind in population.iter_mut() {
                let mut grid    = Grid::new(200, 200);
                let mut history = SimHistory::new();
                grid.place_pattern(&ind.pattern, ind.position.0, ind.position.1);
                for _ in 0..config.steps_per_gen {
                    grid.step();
                    history.record(&grid);
                }
                ind.fitness_score = compute_fitness(ind, &env, &history, &config);
                black_box(ind.fitness_score);
            }
        })
    });
}

criterion_group!(benches, bench_evolution_cycle);
criterion_main!(benches);
