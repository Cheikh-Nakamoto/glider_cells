use gol_core::Pattern;
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::individual::{Individual, MutationLog};

/// Transformations géométriques applicables aux patterns
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Transform {
    Rotate90,
    Rotate180,
    Rotate270,
    ReflectH,
    ReflectV,
}

impl Transform {
    pub fn apply(&self, cells: &[(i32, i32)]) -> Vec<(i32, i32)> {
        cells.iter().map(|&(x, y)| match self {
            Transform::Rotate90   => (-y, x),
            Transform::Rotate180  => (-x, -y),
            Transform::Rotate270  => (y, -x),
            Transform::ReflectH   => (-x, y),
            Transform::ReflectV   => (x, -y),
        }).collect()
    }
}

/// Direction pour les mutations de collision
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Direction { North, South, East, West }

/// Types de mutations disponibles
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Mutation {
    Positional  { delta_x: i32, delta_y: i32 },
    Timing      { delay: u32 },
    Directional { transform: Transform },
    Additive    { cells: Vec<(i32, i32)> },
    Collision   { distance: u32, direction: Direction },
}

impl Mutation {
    pub fn apply(&self, pattern: &Pattern) -> Pattern {
        let mut cells = pattern.cells.clone();
        match self {
            Mutation::Positional { delta_x, delta_y } => {
                cells = cells.iter().map(|&(x, y)| (x + delta_x, y + delta_y)).collect();
            }
            Mutation::Directional { transform } => {
                cells = transform.apply(&cells);
            }
            Mutation::Additive { cells: extra } => {
                cells.extend_from_slice(extra);
                cells.dedup();
            }
            Mutation::Timing { .. } | Mutation::Collision { .. } => {
                // Ces mutations affectent le comportement, pas le pattern directement
            }
        }
        Pattern::new(cells)
    }
}

/// Moteur de mutation paramétrable
pub struct MutationEngine {
    rng:              rand::rngs::SmallRng,
    pub rate_positional:  f64,
    pub rate_timing:      f64,
    pub rate_directional: f64,
    pub rate_additive:    f64,
    pub rate_collision:   f64,
}

impl MutationEngine {
    pub fn new(seed: u64) -> Self {
        MutationEngine {
            rng:              rand::rngs::SmallRng::seed_from_u64(seed),
            rate_positional:  0.15,
            rate_timing:      0.08,
            rate_directional: 0.10,
            rate_additive:    0.05,
            rate_collision:   0.12,
        }
    }

    pub fn mutate(&mut self, individual: &Individual) -> Individual {
        let mut child = individual.spawn_child(None);

        if self.rng.gen_bool(self.rate_positional) {
            let m = Mutation::Positional {
                delta_x: self.rng.gen_range(-5..=5),
                delta_y: self.rng.gen_range(-5..=5),
            };
            child.pattern = m.apply(&child.pattern);
            child.mutations.push(MutationLog {
                kind: "positional".into(),
                description: format!("{:?}", m),
            });
        }

        if self.rng.gen_bool(self.rate_directional) {
            let transforms = [
                Transform::Rotate90, Transform::Rotate180,
                Transform::Rotate270, Transform::ReflectH, Transform::ReflectV,
            ];
            let t = transforms[self.rng.gen_range(0..transforms.len())];
            let m = Mutation::Directional { transform: t };
            child.pattern = m.apply(&child.pattern);
            child.mutations.push(MutationLog {
                kind: "directional".into(),
                description: format!("{:?}", t),
            });
        }

        if self.rng.gen_bool(self.rate_additive) && !child.pattern.cells.is_empty() {
            let base = child.pattern.cells[self.rng.gen_range(0..child.pattern.cells.len())];
            let extra = vec![(base.0 + self.rng.gen_range(-2i32..=2), base.1 + self.rng.gen_range(-2i32..=2))];
            let m = Mutation::Additive { cells: extra };
            child.pattern = m.apply(&child.pattern);
            child.mutations.push(MutationLog {
                kind: "additive".into(),
                description: "cell added".into(),
            });
        }

        child
    }
}
