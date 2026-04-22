use clap::Parser;
use evolution::{
    compute_fitness, Environment, FitnessConfig, Individual,
    InheritanceEngine, InheritanceMode, MutationEngine,
    SelectionAlgorithm, SelectionEngine,
};
use gol_core::{Grid, SimHistory};
use rand::{Rng, SeedableRng};
use structures;

#[cfg(feature = "parallel")]
use rayon::prelude::*;

/// Glider Evolution — Sélection naturelle dans le Jeu de la Vie
#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// Largeur de la grille
    #[arg(long, default_value_t = 200)]
    width: usize,

    /// Hauteur de la grille
    #[arg(long, default_value_t = 200)]
    height: usize,

    /// Taille initiale de la population
    #[arg(long, default_value_t = 50)]
    population: usize,

    /// Nombre de générations
    #[arg(long, short = 'g', default_value_t = 1000)]
    generations: u64,

    /// Environnement : compact_space | resource_race | hostile_zone | speed_race
    #[arg(long, default_value = "compact_space")]
    environment: String,

    /// Taux de survie (0.0–1.0)
    #[arg(long, default_value_t = 0.4)]
    survival_rate: f64,

    /// Graine aléatoire
    #[arg(long, default_value_t = 42)]
    seed: u64,

    /// Steps GoL par génération
    #[arg(long, default_value_t = 100)]
    steps: u64,
}

fn main() {
    env_logger::init();
    let args = Args::parse();

    println!("🧬 Glider Evolution — mode natif");
    println!("   Grille      : {}×{}", args.width, args.height);
    println!("   Population  : {}", args.population);
    println!("   Générations : {}", args.generations);
    println!("   Env         : {}", args.environment);
    println!();

    let mut rng = rand::rngs::SmallRng::seed_from_u64(args.seed);
    let env     = Environment::from_str(&args.environment);
    let config  = FitnessConfig {
        steps_per_gen: args.steps,
        ..Default::default()
    };

    // Initialisation de la population avec le glider classique
    let base_pattern = structures::glider();
    let mut population: Vec<Individual> = (0..args.population)
        .map(|_| {
            let x = rng.gen_range(0..args.width);
            let y = rng.gen_range(0..args.height);
            Individual::new(base_pattern.clone(), (x, y), 0)
        })
        .collect();

    let mut mutation_engine  = MutationEngine::new(args.seed);
    let inheritance_engine   = InheritanceEngine::new();
    let n_survivors          = ((args.population as f64) * args.survival_rate) as usize;
    let mut selection_engine = SelectionEngine::new(
        SelectionAlgorithm::Tournament { k: 5 },
        args.seed,
    );

    println!("{:>10} {:>12} {:>12} {:>12}", "Génération", "Fitness max", "Fitness moy", "Pop.");
    println!("{}", "─".repeat(50));

    for gen in 0..args.generations {
        // ── Évaluation (parallèle si feature "parallel") ──────────────────
        evaluate_population(&mut population, &env, &config, args.width, args.height);

        // ── Stats ──────────────────────────────────────────────────────────
        let max_fit  = population.iter().map(|i| i.fitness_score).fold(0.0_f64, f64::max);
        let mean_fit = population.iter().map(|i| i.fitness_score).sum::<f64>()
                       / population.len().max(1) as f64;

        if gen % 50 == 0 || gen == args.generations - 1 {
            println!("{:>10} {:>12.4} {:>12.4} {:>12}",
                gen, max_fit, mean_fit, population.len());
        }

        // ── Sélection ──────────────────────────────────────────────────────
        let survivors = selection_engine.select(&population, n_survivors);

        // ── Reproduction ──────────────────────────────────────────────────
        let needed = args.population.saturating_sub(survivors.len());
        let mut offspring: Vec<Individual> = (0..needed)
            .map(|i| {
                let parent = &survivors[i % survivors.len()];
                inheritance_engine.reproduce(parent, InheritanceMode::Direct, &mut mutation_engine, &survivors)
            })
            .collect();

        population = survivors;
        population.append(&mut offspring);
    }

    println!("\n✅ Simulation terminée !");
}

fn evaluate_population(
    population:  &mut Vec<Individual>,
    environment: &Environment,
    config:      &FitnessConfig,
    width:       usize,
    height:      usize,
) {
    #[cfg(feature = "parallel")]
    {
        population.par_iter_mut().for_each(|individual| {
            evaluate_individual(individual, environment, config, width, height);
        });
    }
    #[cfg(not(feature = "parallel"))]
    {
        for individual in population.iter_mut() {
            evaluate_individual(individual, environment, config, width, height);
        }
    }
}

fn evaluate_individual(
    individual:  &mut Individual,
    environment: &Environment,
    config:      &FitnessConfig,
    width:       usize,
    height:      usize,
) {
    let mut grid    = Grid::new(width, height);
    let mut history = SimHistory::new();
    grid.place_pattern(&individual.pattern, individual.position.0, individual.position.1);
    for _ in 0..config.steps_per_gen {
        grid.step();
        history.record(&grid);
    }
    individual.fitness_score = compute_fitness(individual, environment, &history, config);
}
