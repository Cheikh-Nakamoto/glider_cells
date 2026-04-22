use serde::{Deserialize, Serialize};

use crate::individual::Individual;
use gol_core::SimHistory;

/// Configuration des poids de fitness
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FitnessConfig {
    pub weight_survival:   f64,
    pub weight_lifespan:   f64,
    pub weight_offspring:  f64,
    pub weight_territory:  f64,
    pub weight_efficiency: f64,
    pub steps_per_gen:     u64,
}

impl Default for FitnessConfig {
    fn default() -> Self {
        FitnessConfig {
            weight_survival:   0.30,
            weight_lifespan:   0.20,
            weight_offspring:  0.25,
            weight_territory:  0.15,
            weight_efficiency: 0.10,
            steps_per_gen:     100,
        }
    }
}

/// Environnements prédéfinis qui modifient la pression sélective
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Environment {
    CompactSpace,
    ResourceRace,
    HostileZone,
    SpeedRace,
}

impl Environment {
    pub fn from_str(s: &str) -> Self {
        match s {
            "resource_race" => Environment::ResourceRace,
            "hostile_zone"  => Environment::HostileZone,
            "speed_race"    => Environment::SpeedRace,
            _               => Environment::CompactSpace,
        }
    }

    pub fn fitness_modifier(&self, base: f64, cell_count: usize, survival_steps: u64, max_steps: u64) -> f64 {
        let survival_ratio = survival_steps as f64 / max_steps.max(1) as f64;
        match self {
            Environment::CompactSpace => {
                // Pénalité taille : favorise les patterns compacts
                let size_penalty = (cell_count as f64 / 100.0).min(1.0);
                base * (1.0 - 0.3 * size_penalty)
            }
            Environment::ResourceRace => {
                // Favorise la capture de flux (beaucoup de cellules vivantes en fin)
                base * (1.0 + 0.5 * survival_ratio)
            }
            Environment::HostileZone => {
                // Favorise la survie pure sous pression
                survival_ratio * 2.0
            }
            Environment::SpeedRace => {
                // Favorise la vitesse de reproduction
                base * (1.0 + survival_ratio * 0.3)
            }
        }
    }
}

/// Calcule le score de fitness d'un individu d'après l'historique de simulation
pub fn compute_fitness(
    individual:  &Individual,
    environment: &Environment,
    history:     &SimHistory,
    config:      &FitnessConfig,
) -> f64 {
    let survival_steps = history.survival_steps();
    let mean_live      = history.mean_live_count();
    let cell_count     = individual.pattern.cell_count();

    let survival_score   = survival_steps as f64 / config.steps_per_gen.max(1) as f64;
    let lifespan_score   = mean_live / (cell_count.max(1) as f64);
    let offspring_score  = (individual.offspring_count as f64 / 10.0).min(1.0);
    let territory_score  = mean_live / 100.0_f64.min(mean_live + 1.0);
    let efficiency_score = if cell_count > 0 { survival_steps as f64 / cell_count as f64 / 10.0 } else { 0.0 };

    let base = config.weight_survival   * survival_score
             + config.weight_lifespan   * lifespan_score.min(1.0)
             + config.weight_offspring  * offspring_score
             + config.weight_territory  * territory_score.min(1.0)
             + config.weight_efficiency * efficiency_score.min(1.0);

    environment.fitness_modifier(base, cell_count, survival_steps, config.steps_per_gen)
        .clamp(0.0, 1.0)
}
