use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;
use serde::{Deserialize, Serialize};

use gol_core::{Grid, Pattern, SimHistory};
use evolution::{
    compute_fitness, Environment, FitnessConfig, Individual,
    InheritanceEngine, InheritanceMode, MutationEngine,
    SelectionAlgorithm, SelectionEngine,
};
use analysis::MetricsSnapshot;

mod bridge;
mod canvas;
pub use bridge::*;
pub use canvas::CanvasRenderer;

/// Point d'entrée : initialise les panic hooks pour le debug navigateur
#[wasm_bindgen(start)]
pub fn init() {
    console_error_panic_hook::set_once();
}

/// Configuration de simulation envoyée depuis JavaScript
#[derive(Debug, Deserialize, Serialize)]
pub struct SimConfig {
    pub grid_width:              usize,
    pub grid_height:             usize,
    pub population_size:         usize,
    pub survival_rate:           f64,
    pub mutation_rate_positional: f64,
    pub experiment:              String,
    pub steps_per_generation:    u64,
    pub random_seed:             u64,
}

/// Simulation complète exposée à JavaScript
#[wasm_bindgen]
pub struct WasmSimulation {
    grid:             Grid,
    population:       Vec<Individual>,
    environment:      Environment,
    config:           SimConfig,
    fitness_config:   FitnessConfig,
    generation:       u64,
    mutation_engine:  MutationEngine,
    inheritance_engine: InheritanceEngine,
    selection_engine: SelectionEngine,
}

#[wasm_bindgen]
impl WasmSimulation {

    /// Constructeur : crée une nouvelle simulation depuis un JSON de config
    #[wasm_bindgen(constructor)]
    pub fn new(config_json: &str) -> Result<WasmSimulation, JsValue> {
        let config: SimConfig = serde_json::from_str(config_json)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        let env = Environment::from_str(&config.experiment);
        let fitness_config = FitnessConfig {
            steps_per_gen: config.steps_per_generation,
            ..Default::default()
        };

        let mut mutation_engine = MutationEngine::new(config.random_seed);
        mutation_engine.rate_positional = config.mutation_rate_positional;

        let selection_engine = SelectionEngine::new(
            SelectionAlgorithm::Tournament { k: 5 },
            config.random_seed,
        );

        // Population initiale : gliders aléatoirement placés
        use rand::{Rng, SeedableRng};
        let mut rng = rand::rngs::SmallRng::seed_from_u64(config.random_seed);
        let base = structures::glider();
        let population: Vec<Individual> = (0..config.population_size)
            .map(|_| {
                let x = rng.gen_range(0..config.grid_width);
                let y = rng.gen_range(0..config.grid_height);
                Individual::new(base.clone(), (x, y), 0)
            })
            .collect();

        Ok(WasmSimulation {
            grid: Grid::new(config.grid_width, config.grid_height),
            population,
            environment: env,
            fitness_config,
            config,
            generation: 0,
            mutation_engine,
            inheritance_engine: InheritanceEngine::new(),
            selection_engine,
        })
    }

    /// Avance d'un cycle évolutif complet (appelé à chaque frame RAF)
    #[wasm_bindgen]
    pub fn tick(&mut self) {
        let w = self.config.grid_width;
        let h = self.config.grid_height;
        let steps = self.config.steps_per_generation;
        let env = &self.environment;
        let fc  = &self.fitness_config;

        // 1. Évaluation séquentielle (WASM n'a pas Rayon)
        for ind in self.population.iter_mut() {
            let mut local   = Grid::new(w, h);
            let mut history = SimHistory::new();
            local.place_pattern(&ind.pattern, ind.position.0, ind.position.1);
            for _ in 0..steps {
                local.step();
                history.record(&local);
            }
            ind.fitness_score = compute_fitness(ind, env, &history, fc);
        }

        // 2. Sélection
        let n_survivors = ((self.config.population_size as f64) * self.config.survival_rate) as usize;
        let survivors = self.selection_engine.select(&self.population, n_survivors);

        // 3. Reproduction + mutations
        let needed = self.config.population_size.saturating_sub(survivors.len());
        let mut offspring: Vec<Individual> = (0..needed)
            .map(|i| {
                let parent = &survivors[i % survivors.len()];
                self.inheritance_engine.reproduce(
                    parent,
                    InheritanceMode::Direct,
                    &mut self.mutation_engine,
                    &survivors,
                )
            })
            .collect();

        self.population = survivors;
        self.population.append(&mut offspring);
        self.generation += 1;

        // 4. Renderer la grille globale (premier individu)
        if let Some(first) = self.population.first() {
            self.grid.clear();
            self.grid.place_pattern(&first.pattern, first.position.0, first.position.1);
        }
    }

    /// Rendu de la grille sur un <canvas> HTML
    #[wasm_bindgen]
    pub fn render(&self, ctx: &CanvasRenderingContext2d, _cell_size: u32) -> Result<(), JsValue> {
        let renderer = CanvasRenderer::new();
        renderer.draw(&self.grid, ctx)
    }

    /// Retourne les métriques de la génération courante (JSON → JS)
    #[wasm_bindgen]
    pub fn get_metrics(&self) -> JsValue {
        let snapshot = MetricsSnapshot::from_population(self.generation, &self.population);
        serde_wasm_bindgen::to_value(&snapshot).unwrap_or(JsValue::NULL)
    }

    /// Retourne la liste des individus pour l'arbre généalogique
    #[wasm_bindgen]
    pub fn get_population(&self) -> JsValue {
        serde_wasm_bindgen::to_value(&self.population).unwrap_or(JsValue::NULL)
    }

    /// Modifie le taux de mutation en live
    #[wasm_bindgen]
    pub fn set_mutation_rate(&mut self, rate: f64) {
        self.mutation_engine.rate_positional = rate;
    }

    /// Modifie le taux de survie en live
    #[wasm_bindgen]
    pub fn set_survival_rate(&mut self, rate: f64) {
        self.config.survival_rate = rate;
    }

    /// Injecte un pattern externe (drag & drop depuis l'UI)
    #[wasm_bindgen]
    pub fn inject_pattern(&mut self, rle: &str, x: usize, y: usize) -> Result<(), JsValue> {
        let pattern = Pattern::from_rle(rle)
            .map_err(|e| JsValue::from_str(&e))?;
        self.grid.place_pattern(&pattern, x, y);
        Ok(())
    }

    #[wasm_bindgen(getter)]
    pub fn generation(&self) -> u64 { self.generation }

    #[wasm_bindgen(getter)]
    pub fn width(&self) -> usize { self.grid.width }

    #[wasm_bindgen(getter)]
    pub fn height(&self) -> usize { self.grid.height }
}
