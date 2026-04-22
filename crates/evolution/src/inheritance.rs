use uuid::Uuid;

use crate::individual::Individual;
use crate::mutation::MutationEngine;

/// Mode d'héritage entre individus
pub enum InheritanceMode {
    Direct,
    Indirect { parent_b: Uuid },
    Drift    { drift_rate: f64 },
}

pub struct InheritanceEngine;

impl InheritanceEngine {
    pub fn new() -> Self {
        InheritanceEngine
    }

    pub fn reproduce(
        &self,
        parent:          &Individual,
        mode:            InheritanceMode,
        mutation_engine: &mut MutationEngine,
        population:      &[Individual],
    ) -> Individual {
        match mode {
            InheritanceMode::Direct => mutation_engine.mutate(parent),
            InheritanceMode::Indirect { parent_b } => {
                // Hybridation : mélange les cellules des deux parents
                if let Some(pb) = population.iter().find(|i| i.id == parent_b) {
                    let mut cells = parent.pattern.cells.clone();
                    // Prend la moitié des cellules du parent B
                    let half = pb.pattern.cells.len() / 2;
                    cells.extend_from_slice(&pb.pattern.cells[..half]);
                    cells.dedup();
                    let mixed = gol_core::Pattern::new(cells);
                    let mut child = parent.spawn_child(Some(parent_b));
                    child.pattern = mixed;
                    mutation_engine.mutate(&child)
                } else {
                    mutation_engine.mutate(parent)
                }
            }
            InheritanceMode::Drift { drift_rate } => {
                // Dérive génétique : mutations plus fortes
                let saved = mutation_engine.rate_positional;
                mutation_engine.rate_positional = (saved + drift_rate).min(1.0);
                let child = mutation_engine.mutate(parent);
                mutation_engine.rate_positional = saved;
                child
            }
        }
    }
}

impl Default for InheritanceEngine {
    fn default() -> Self { Self::new() }
}
