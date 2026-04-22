pub mod individual;
pub mod mutation;
pub mod inheritance;
pub mod selection;
pub mod fitness;

pub use individual::{Individual, IndividualKind, MutationLog};
pub use mutation::{MutationEngine, Mutation, Transform};
pub use inheritance::{InheritanceEngine, InheritanceMode};
pub use selection::{SelectionEngine, SelectionAlgorithm};
pub use fitness::{FitnessConfig, Environment, compute_fitness};
