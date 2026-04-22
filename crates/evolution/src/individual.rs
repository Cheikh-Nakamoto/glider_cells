use gol_core::Pattern;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Type d'individu selon son comportement observé
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum IndividualKind {
    SingleGlider,
    GliderColony,
    Gun,
    SelfRepairing,
    StableCircuit,
    Composite,
}

/// Log d'une mutation appliquée
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MutationLog {
    pub kind:        String,
    pub description: String,
}

/// Un individu dans la population évolutive
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Individual {
    pub id:              Uuid,
    pub pattern:         Pattern,
    pub position:        (usize, usize),
    pub generation:      u64,
    pub parent_id:       Option<Uuid>,
    pub fitness_score:   f64,
    pub age:             u64,
    pub offspring_count: u32,
    pub mutations:       Vec<MutationLog>,
    pub phenotype_hash:  u64,
    pub kind:            IndividualKind,
}

impl Individual {
    pub fn new(pattern: Pattern, position: (usize, usize), generation: u64) -> Self {
        let hash = Self::hash_pattern(&pattern);
        Individual {
            id:              Uuid::new_v4(),
            pattern,
            position,
            generation,
            parent_id:       None,
            fitness_score:   0.0,
            age:             0,
            offspring_count: 0,
            mutations:       Vec::new(),
            phenotype_hash:  hash,
            kind:            IndividualKind::SingleGlider,
        }
    }

    /// Crée un enfant dérivé de cet individu
    pub fn spawn_child(&self, _parent_b: Option<Uuid>) -> Individual {
        Individual {
            id:              Uuid::new_v4(),
            pattern:         self.pattern.clone(),
            position:        self.position,
            generation:      self.generation + 1,
            parent_id:       Some(self.id),
            fitness_score:   0.0,
            age:             0,
            offspring_count: 0,
            mutations:       Vec::new(),
            phenotype_hash:  self.phenotype_hash,
            kind:            self.kind.clone(),
        }
    }

    fn hash_pattern(pattern: &Pattern) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        for cell in &pattern.cells {
            cell.hash(&mut hasher);
        }
        hasher.finish()
    }
}
