use serde::{Deserialize, Serialize};

/// Snapshot d'un état de la grille pour analyse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameSnapshot {
    pub step:       u64,
    pub live_count: usize,
}

/// Historique d'une simulation pour calcul de fitness
#[derive(Debug, Default, Clone)]
pub struct SimHistory {
    pub frames: Vec<FrameSnapshot>,
}

impl SimHistory {
    pub fn new() -> Self {
        SimHistory { frames: Vec::new() }
    }

    pub fn record(&mut self, grid: &crate::grid::Grid) {
        self.frames.push(FrameSnapshot {
            step:       self.frames.len() as u64,
            live_count: grid.live_count(),
        });
    }

    /// Nombre moyen de cellules vivantes sur toute la simulation
    pub fn mean_live_count(&self) -> f64 {
        if self.frames.is_empty() { return 0.0; }
        let sum: usize = self.frames.iter().map(|f| f.live_count).sum();
        sum as f64 / self.frames.len() as f64
    }

    /// Survie (frames sans extinction)
    pub fn survival_steps(&self) -> u64 {
        self.frames.iter().filter(|f| f.live_count > 0).count() as u64
    }
}
