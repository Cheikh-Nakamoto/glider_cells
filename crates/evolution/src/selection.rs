use rand::{Rng, SeedableRng};

use crate::individual::Individual;

/// Algorithmes de sélection disponibles
pub enum SelectionAlgorithm {
    Tournament  { k: usize },
    RouletteWheel,
    Elitist     { top_percent: f64 },
    Truncation  { threshold: f64 },
    Niching     { sigma_share: f64 },
}

pub struct SelectionEngine {
    algorithm: SelectionAlgorithm,
    rng:       rand::rngs::SmallRng,
}

impl SelectionEngine {
    pub fn new(algorithm: SelectionAlgorithm, seed: u64) -> Self {
        SelectionEngine {
            algorithm,
            rng: rand::rngs::SmallRng::seed_from_u64(seed),
        }
    }

    pub fn select(
        &mut self,
        population:  &[Individual],
        n_survivors: usize,
    ) -> Vec<Individual> {
        if population.is_empty() { return Vec::new(); }
        let n = n_survivors.min(population.len());

        match &self.algorithm {
            SelectionAlgorithm::Elitist { .. } => {
                let mut sorted = population.to_vec();
                sorted.sort_by(|a, b|
                    b.fitness_score.partial_cmp(&a.fitness_score).unwrap()
                );
                sorted.truncate(n);
                sorted
            }
            SelectionAlgorithm::Tournament { k } => {
                let k = *k;
                (0..n)
                    .map(|_| self.tournament_round(population, k))
                    .collect()
            }
            SelectionAlgorithm::Truncation { threshold } => {
                let threshold = *threshold;
                let mut filtered: Vec<Individual> = population.iter()
                    .filter(|i| i.fitness_score >= threshold)
                    .cloned()
                    .collect();
                filtered.sort_by(|a, b|
                    b.fitness_score.partial_cmp(&a.fitness_score).unwrap()
                );
                filtered.truncate(n);
                filtered
            }
            SelectionAlgorithm::RouletteWheel => {
                self.roulette(population, n)
            }
            SelectionAlgorithm::Niching { sigma_share: _ } => {
                // Simplified niche sharing : same as roulette for now
                self.roulette(population, n)
            }
        }
    }

    fn tournament_round(&mut self, population: &[Individual], k: usize) -> Individual {
        let mut best: Option<&Individual> = None;
        for _ in 0..k {
            let idx = self.rng.gen_range(0..population.len());
            let candidate = &population[idx];
            best = Some(match best {
                None    => candidate,
                Some(b) => if candidate.fitness_score > b.fitness_score { candidate } else { b },
            });
        }
        best.unwrap().clone()
    }

    fn roulette(&mut self, population: &[Individual], n: usize) -> Vec<Individual> {
        let total: f64 = population.iter().map(|i| i.fitness_score.max(0.0)).sum();
        if total == 0.0 {
            return population.iter().take(n).cloned().collect();
        }
        (0..n).map(|_| {
            let mut r = self.rng.gen::<f64>() * total;
            for ind in population {
                r -= ind.fitness_score.max(0.0);
                if r <= 0.0 { return ind.clone(); }
            }
            population.last().unwrap().clone()
        }).collect()
    }
}
