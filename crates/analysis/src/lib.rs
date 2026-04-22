use evolution::Individual;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Snapshot de métriques pour une génération
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsSnapshot {
    pub generation:   u64,
    pub pop_size:     usize,
    pub mean_fitness: f64,
    pub max_fitness:  f64,
    pub min_fitness:  f64,
    pub diversity:    f64,
}

impl MetricsSnapshot {
    pub fn from_population(generation: u64, population: &[Individual]) -> Self {
        let n = population.len();
        if n == 0 {
            return MetricsSnapshot {
                generation,
                pop_size:     0,
                mean_fitness: 0.0,
                max_fitness:  0.0,
                min_fitness:  0.0,
                diversity:    0.0,
            };
        }

        let scores: Vec<f64> = population.iter().map(|i| i.fitness_score).collect();
        let mean = scores.iter().sum::<f64>() / n as f64;
        let max  = scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let min  = scores.iter().cloned().fold(f64::INFINITY, f64::min);

        // Diversité : proportion de phénotypes uniques
        let unique_hashes: std::collections::HashSet<u64> =
            population.iter().map(|i| i.phenotype_hash).collect();
        let diversity = unique_hashes.len() as f64 / n as f64;

        MetricsSnapshot { generation, pop_size: n, mean_fitness: mean, max_fitness: max, min_fitness: min, diversity }
    }
}

/// Nœud de l'arbre généalogique
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineageNode {
    pub id:        Uuid,
    pub parent_id: Option<Uuid>,
    pub generation: u64,
    pub fitness:   f64,
}

impl LineageNode {
    pub fn from_individual(ind: &Individual) -> Self {
        LineageNode {
            id:         ind.id,
            parent_id:  ind.parent_id,
            generation: ind.generation,
            fitness:    ind.fitness_score,
        }
    }
}
