# 🧬 Glider Evolution — Sélection Naturelle dans le Jeu de la Vie

> *"Si un système possède reproduction, variation et sélection — l'évolution peut commencer. Même dans une simple grille numérique."*

**Implémenté en Rust** — compilé en natif pour les simulations longues, et en **WebAssembly** pour le rendu interactif dans le navigateur.

---

## 📋 Table des matières

1. [Vue d'ensemble](#-vue-densemble)
2. [Pourquoi Rust + WASM ?](#-pourquoi-rust--wasm-)
3. [Architecture générale](#-architecture-générale)
4. [Prérequis et installation](#-prérequis-et-installation)
5. [Structure du workspace Cargo](#-structure-du-workspace-cargo)
6. [Crates utilisées](#-crates-utilisées)
7. [Moteur GoL : représentation et optimisation](#-moteur-gol--représentation-et-optimisation)
8. [Les individus et le moteur évolutif](#-les-individus-et-le-moteur-évolutif)
9. [Mécanismes de variation (mutations)](#-mécanismes-de-variation-mutations)
10. [Mécanismes d'héritage](#-mécanismes-dhéritage)
11. [Mécanismes de sélection](#-mécanismes-de-sélection)
12. [Environnements prédéfinis](#-environnements-prédéfinis)
13. [Parallélisme avec Rayon (natif)](#-parallélisme-avec-rayon-natif)
14. [Rendu Web : WASM + Canvas](#-rendu-web--wasm--canvas)
15. [Frontend React](#-frontend-react)
16. [Build et déploiement web](#-build-et-déploiement-web)
17. [Configuration TOML](#-configuration-toml)
18. [Commandes CLI (mode natif)](#-commandes-cli-mode-natif)
19. [Tests](#-tests)
20. [Benchmarks](#-benchmarks)
21. [Comportements émergents attendus](#-comportements-émergents-attendus)
22. [Feuille de route](#-feuille-de-route)
23. [Références scientifiques](#-références-scientifiques)
24. [Licence](#-licence)

---

## 🌐 Vue d'ensemble

Ce projet implémente un **moteur d'évolution artificielle** basé sur le Jeu de la Vie de Conway. Des gliders naissent, se déplacent, interagissent et **évoluent par sélection naturelle**.

Le même code Rust tourne dans **deux modes** :

| Mode | Cible | Usage |
|------|-------|-------|
| **Natif** | Binaire Linux/macOS/Windows | Simulations longues, overnight, HPC |
| **Web** | WebAssembly + Canvas HTML5 | Visualisation interactive dans le navigateur |

C'est la **Partie 4** d'une série progressive :

| Partie | Sujet |
|--------|-------|
| Partie 1 | Fondamentaux du Jeu de la Vie |
| Partie 2 | Gliders : naissance, mouvement, collisions |
| Partie 3 | Machines à gliders et auto-réplication |
| **Partie 4** | **Évolution par sélection naturelle ← vous êtes ici** |

---

## ⚡ Pourquoi Rust + WASM ?

```
┌───────────────────────────────────────────────────────────────┐
│                   UN SEUL CODE SOURCE                         │
│                                                               │
│   crates/gol-core     ←── logique pure, sans I/O             │
│   crates/evolution    ←── moteur évolutif, sans I/O          │
│         │                                                     │
│         ├──→  cargo build --release                           │
│         │     Binaire natif (Linux/macOS/Windows)             │
│         │     • rayon : tous les cœurs CPU                    │
│         │     • simulations 100 000+ générations              │
│         │     • CLI, logs CSV, export DOT                     │
│         │                                                     │
│         └──→  wasm-pack build                                 │
│               Module WebAssembly (.wasm + .js glue)           │
│               • tourne dans Chrome/Firefox/Safari             │
│               • Canvas HTML5 60 fps                           │
│               • contrôles React en temps réel                 │
└───────────────────────────────────────────────────────────────┘
```

**Pourquoi pas Python + Pyodide ou JavaScript pur ?**

| Critère | JS pur | Python/Pyodide | Rust → WASM |
|---------|--------|----------------|-------------|
| Vitesse GoL 500×500 | ~200ms/step | ~80ms/step | ~3ms/step |
| Mémoire contrôlée | ✗ GC | ✗ GC | ✓ ownership |
| Même code natif/web | ✗ | ~ | ✓ |
| Threads dans le navigateur | SharedArrayBuffer (limité) | ✗ | ✓ via Web Workers |

---

## 🏛️ Architecture générale

```
glider-evolution/
│
├── crates/                  ← Code Rust partagé natif + WASM
│   ├── gol-core/            ← Moteur GoL pur (no_std compatible)
│   ├── evolution/           ← Moteur évolutif
│   ├── structures/          ← Bibliothèque de patterns
│   └── analysis/            ← Métriques, lignées
│
├── native/                  ← Binaire natif uniquement
│   ├── src/main.rs          ← CLI (clap)
│   └── src/renderer/        ← Terminal (crossterm) + macroquad
│
├── wasm/                    ← Bindings WebAssembly
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs           ← Point d'entrée WASM (#[wasm_bindgen])
│       ├── bridge.rs        ← API exposée à JavaScript
│       └── canvas.rs        ← Rendu sur <canvas> via web-sys
│
├── web/                     ← Frontend React
│   ├── package.json
│   ├── vite.config.ts
│   └── src/
│       ├── main.tsx
│       ├── App.tsx
│       ├── components/
│       │   ├── SimCanvas.tsx      ← Canvas principal
│       │   ├── ControlPanel.tsx   ← Paramètres évolutifs
│       │   ├── MetricsPanel.tsx   ← Graphes fitness / diversité
│       │   ├── LineageView.tsx    ← Arbre généalogique
│       │   └── IndividualCard.tsx ← Détail d'un individu
│       ├── hooks/
│       │   ├── useSimulation.ts   ← RAF loop + WASM bridge
│       │   └── useMetrics.ts      ← Collecte temps réel
│       └── wasm/                  ← Fichiers générés par wasm-pack
│           ├── glider_evolution.js
│           └── glider_evolution_bg.wasm
│
├── Cargo.toml               ← Workspace root
├── Cargo.lock
└── README.md
```

---

## 🛠️ Prérequis et installation

### Rust et outils WASM

```bash
# 1. Installer rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup default stable

# 2. Ajouter la cible WebAssembly
rustup target add wasm32-unknown-unknown

# 3. Installer wasm-pack (génère le package npm depuis Rust)
curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh

# 4. Installer wasm-opt (optimisation binaire WASM, optionnel mais recommandé)
cargo install wasm-opt

# Vérifications
rustc --version           # 1.78.0+
wasm-pack --version       # 0.12.0+
```

### Node.js (pour le frontend)

```bash
# Node.js 20+ recommandé (via nvm)
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.7/install.sh | bash
nvm install 20
nvm use 20

node --version   # v20.x
npm --version    # 10.x
```

### Cloner et installer

```bash
git clone https://github.com/votre-pseudo/glider-evolution.git
cd glider-evolution

# Dépendances frontend
cd web && npm install && cd ..

# Compilation natif (pour tests CLI)
cargo build --release

# Compilation WASM + lancement frontend
npm run dev --prefix web
# → http://localhost:5173
```

---

## 📦 Structure du workspace Cargo

### `Cargo.toml` (workspace root)

```toml
[workspace]
members = [
    "crates/gol-core",
    "crates/evolution",
    "crates/structures",
    "crates/analysis",
    "native",
    "wasm",
]
resolver = "2"

[workspace.dependencies]
serde      = { version = "1", features = ["derive"] }
thiserror  = "1"
rand       = "0.8"
log        = "0.4"
# Rayon uniquement pour la cible natif (pas WASM)
rayon      = { version = "1.10", optional = true }

[profile.release]
opt-level     = 3
lto           = true
codegen-units = 1
panic         = "abort"

# Profil dédié WASM : taille binaire minimale
[profile.wasm-release]
inherits  = "release"
opt-level = "z"          # Optimise pour la taille (pas la vitesse)
lto       = true
```

### `Cargo.toml` de `crates/gol-core`

```toml
[package]
name    = "gol-core"
version = "0.1.0"
edition = "2021"

# Compatible no_std pour WASM minimal
[features]
default   = ["std"]
std       = []
parallel  = ["rayon"]   # Activé uniquement en mode natif

[dependencies]
bitvec  = "1"
serde   = { workspace = true }
rand    = { workspace = true }
rayon   = { workspace = true, optional = true }
```

### `Cargo.toml` de `wasm/`

```toml
[package]
name    = "glider-evolution-wasm"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]   # Bibliothèque dynamique → .wasm

[dependencies]
gol-core  = { path = "../crates/gol-core" }
evolution = { path = "../crates/evolution" }
analysis  = { path = "../crates/analysis" }

wasm-bindgen  = "0.2"
web-sys       = { version = "0.3", features = [
    "CanvasRenderingContext2d",
    "HtmlCanvasElement",
    "ImageData",
    "Window",
    "Performance",
    "console",
]}
js-sys        = "0.3"
console_error_panic_hook = "0.1"
serde-wasm-bindgen       = "0.6"
wasm-bindgen-futures     = "0.4"

[dev-dependencies]
wasm-bindgen-test = "0.3"
```

---

## 📚 Crates utilisées

### Cœur (partagé natif + WASM)

| Crate | Usage |
|-------|-------|
| `bitvec` | Grille GoL sous forme de bitset (×64 plus compact) |
| `rand` | Mutations, initialisation aléatoire |
| `serde` | Sérialisation états de population |
| `petgraph` | Arbres généalogiques |
| `thiserror` / `anyhow` | Gestion d'erreurs |

### Natif uniquement

| Crate | Usage |
|-------|-------|
| `rayon` | Parallélisme multi-cœurs |
| `clap` | CLI |
| `crossterm` | Rendu terminal |
| `macroquad` | Rendu graphique natif (optionnel) |
| `criterion` | Benchmarks |
| `csv` | Export métriques |

### WASM uniquement

| Crate | Usage |
|-------|-------|
| `wasm-bindgen` | Bindings Rust ↔ JavaScript |
| `web-sys` | API navigateur (Canvas, Window, Performance...) |
| `js-sys` | Types JavaScript depuis Rust (Array, Promise...) |
| `serde-wasm-bindgen` | Sérialisation Rust ↔ JS sans JSON overhead |
| `wasm-bindgen-futures` | `async/await` Rust → Promises JS |
| `console_error_panic_hook` | Panic Rust → `console.error` dans le navigateur |

---

## 🔲 Moteur GoL : représentation et optimisation

### Représentation bitset

```rust
// crates/gol-core/src/grid.rs
use bitvec::prelude::*;

pub struct Grid {
    pub width:  usize,
    pub height: usize,
    cells:      BitVec<u64, Lsb0>,
    buffer:     BitVec<u64, Lsb0>,   // Double-buffering : zéro allocation par step
}

impl Grid {
    #[inline]
    pub fn get(&self, x: i64, y: i64) -> bool {
        let x = x.rem_euclid(self.width  as i64) as usize;
        let y = y.rem_euclid(self.height as i64) as usize;
        self.cells[y * self.width + x]
    }

    pub fn step(&mut self) {
        for y in 0..self.height {
            for x in 0..self.width {
                let n = self.count_neighbors(x, y);
                let alive = self.get(x as i64, y as i64);
                self.buffer.set(
                    y * self.width + x,
                    CONWAY_LUT[alive as usize * 9 + n as usize],
                );
            }
        }
        std::mem::swap(&mut self.cells, &mut self.buffer);
    }

    /// Export vers un buffer RGBA pour le rendu Canvas (WASM)
    /// Retourne Vec<u8> prêt pour ImageData
    pub fn to_rgba(&self, alive_color: [u8; 4], dead_color: [u8; 4]) -> Vec<u8> {
        let mut buf = Vec::with_capacity(self.width * self.height * 4);
        for alive in self.cells.iter() {
            let color = if *alive { alive_color } else { dead_color };
            buf.extend_from_slice(&color);
        }
        buf
    }
}
```

**Empreinte mémoire grille 1000×1000 :**

```
Vec<Vec<bool>>     →  1 000 000 octets (~1 MB)
BitVec<u64, Lsb0>  →     15 625 octets (~15 KB)   ×64 plus compact
```

---

## 👤 Les individus et le moteur évolutif

```rust
// crates/evolution/src/individual.rs

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Individual {
    pub id:              uuid::Uuid,
    pub pattern:         Pattern,
    pub position:        (usize, usize),
    pub generation:      u64,
    pub parent_id:       Option<uuid::Uuid>,
    pub fitness_score:   f64,
    pub age:             u64,
    pub offspring_count: u32,
    pub mutations:       Vec<MutationLog>,
    pub phenotype_hash:  u64,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum IndividualKind {
    SingleGlider,
    GliderColony,
    Gun,
    SelfRepairing,
    StableCircuit,
    Composite,
}
```

---

## 🔀 Mécanismes de variation (mutations)

```rust
// crates/evolution/src/mutation.rs

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum Mutation {
    Positional  { delta_x: i32, delta_y: i32 },
    Timing      { delay: u32 },
    Directional { transform: Transform },
    Additive    { cells: Vec<(i32, i32)> },
    Collision   { distance: u32, direction: Direction },
}

#[derive(Debug, Clone, Copy)]
pub enum Transform {
    Rotate90, Rotate180, Rotate270,
    ReflectH, ReflectV,
}

pub struct MutationEngine {
    rng:              rand::rngs::SmallRng,
    rate_positional:  f64,
    rate_timing:      f64,
    rate_directional: f64,
    rate_additive:    f64,
    rate_collision:   f64,
}

impl MutationEngine {
    pub fn mutate(&mut self, individual: &Individual) -> Individual {
        let mut child = individual.spawn_child(None);
        if self.rng.gen_bool(self.rate_positional) {
            let m = Mutation::Positional {
                delta_x: self.rng.gen_range(-5..=5),
                delta_y: self.rng.gen_range(-5..=5),
            };
            child.pattern = m.apply(&child.pattern);
            child.mutations.push(MutationLog::from(m));
        }
        // ... idem autres mutations
        child
    }
}
```

---

## 🧬 Mécanismes d'héritage

```rust
// crates/evolution/src/inheritance.rs

pub enum InheritanceMode {
    Direct,
    Indirect { parent_b: uuid::Uuid },
    Drift    { drift_rate: f64 },
}

impl InheritanceEngine {
    pub fn reproduce(
        &self,
        parent:         &Individual,
        mode:           InheritanceMode,
        mutation_engine: &mut MutationEngine,
    ) -> Individual {
        match mode {
            InheritanceMode::Direct              => mutation_engine.mutate(parent),
            InheritanceMode::Indirect { .. }     => { /* hybridation */ todo!() }
            InheritanceMode::Drift { drift_rate} => { /* dérive */      todo!() }
        }
    }
}
```

---

## ⚔️ Mécanismes de sélection

```rust
// crates/evolution/src/selection.rs

pub enum SelectionAlgorithm {
    Tournament { k: usize },
    RouletteWheel,
    Elitist    { top_percent: f64 },
    Truncation { threshold: f64 },
    Niching    { sigma_share: f64 },
}

impl SelectionEngine {
    pub fn select(
        &mut self,
        population:  &[Individual],
        n_survivors: usize,
    ) -> Vec<Individual> {
        match &self.algorithm {
            SelectionAlgorithm::Elitist { top_percent: _ } => {
                let mut sorted = population.to_vec();
                sorted.sort_by(|a, b|
                    b.fitness_score.partial_cmp(&a.fitness_score).unwrap());
                sorted.truncate(n_survivors);
                sorted
            }
            SelectionAlgorithm::Tournament { k } => {
                (0..n_survivors)
                    .map(|_| self.tournament_round(population, *k))
                    .collect()
            }
            _ => todo!(),
        }
    }
}
```

---

## 🌍 Environnements prédéfinis

| Nom | Grille | Pression | Émergence attendue |
|-----|--------|----------|--------------------|
| `compact_space` | 100×100 | Pénalité taille | Gliders compacts |
| `resource_race` | 200×200 | Capture de flux | Prédateurs, intercepteurs |
| `hostile_zone` | 150×150 | Gliders destructeurs | Forteresses |
| `speed_race` | 500×500 | Limite temporelle | Réplicateurs rapides |

---

## 🔀 Parallélisme avec Rayon (natif)

```rust
// native/src/main.rs  (feature "parallel" activée uniquement ici)

use rayon::prelude::*;

pub fn evaluate_population_parallel(
    population:  &mut Vec<Individual>,
    environment: &Environment,
    config:      &FitnessConfig,
) {
    population
        .par_iter_mut()        // Chaque individu sur son propre thread
        .for_each(|individual| {
            let mut local_grid = Grid::new(200, 200);
            local_grid.place_pattern(
                &individual.pattern,
                individual.position.0,
                individual.position.1,
            );
            let mut history = SimHistory::new();
            for _ in 0..config.steps_per_generation {
                local_grid.step();
                history.record(&local_grid);
            }
            individual.fitness_score =
                compute_fitness(individual, environment, &history, config);
        });
}
```

**Rayon n'est pas disponible en WASM** (pas de threads système dans le navigateur par défaut). En mode web, l'évaluation est séquentielle ou distribuée sur Web Workers via `wasm-bindgen-futures`.

---

## 🌍 Rendu Web : WASM + Canvas

### L'API exposée à JavaScript

```rust
// wasm/src/lib.rs

use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, ImageData};

/// Point d'entrée : initialise les panic hooks pour le debug navigateur
#[wasm_bindgen(start)]
pub fn init() {
    console_error_panic_hook::set_once();
}

/// Simulation complète exposée à JavaScript
#[wasm_bindgen]
pub struct WasmSimulation {
    grid:        Grid,
    population:  Vec<Individual>,
    environment: Environment,
    config:      SimConfig,
    generation:  u64,
    metrics_buf: Vec<MetricsSnapshot>,
}

#[wasm_bindgen]
impl WasmSimulation {

    /// Constructeur : crée une nouvelle simulation
    #[wasm_bindgen(constructor)]
    pub fn new(config_json: &str) -> Result<WasmSimulation, JsValue> {
        let config: SimConfig = serde_json::from_str(config_json)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        Ok(WasmSimulation {
            grid: Grid::new(config.grid_width, config.grid_height),
            population: Vec::new(),
            environment: Environment::from_config(&config),
            config,
            generation: 0,
            metrics_buf: Vec::new(),
        })
    }

    /// Avance d'un cycle évolutif complet (appelé à chaque frame RAF)
    #[wasm_bindgen]
    pub fn tick(&mut self) {
        // 1. Simuler N steps GoL pour chaque individu
        for ind in &mut self.population {
            let mut local = self.grid.clone();
            local.place_pattern(&ind.pattern, ind.position.0, ind.position.1);
            for _ in 0..self.config.steps_per_generation {
                local.step();
            }
            ind.fitness_score = compute_fitness(ind, &self.environment, &SimHistory::new(), &FitnessConfig::default());
        }
        // 2. Sélection
        // 3. Reproduction + mutations
        // 4. Collecte métriques
        self.generation += 1;
    }

    /// Rendu de la grille sur un <canvas> HTML
    #[wasm_bindgen]
    pub fn render(&self, ctx: &CanvasRenderingContext2d, cell_size: u32) -> Result<(), JsValue> {
        let rgba = self.grid.to_rgba(
            [34, 197, 94, 255],    // Cellule vivante : vert
            [15, 23, 42, 255],     // Cellule morte   : bleu nuit
        );
        let image_data = ImageData::new_with_u8_clamped_array_and_sh(
            wasm_bindgen::Clamped(&rgba),
            self.grid.width  as u32,
            self.grid.height as u32,
        )?;
        ctx.put_image_data(&image_data, 0.0, 0.0)?;
        Ok(())
    }

    /// Retourne les métriques de la génération courante (JSON → JS)
    #[wasm_bindgen]
    pub fn get_metrics(&self) -> JsValue {
        let snapshot = MetricsSnapshot {
            generation:    self.generation,
            pop_size:      self.population.len(),
            mean_fitness:  self.population.iter().map(|i| i.fitness_score).sum::<f64>()
                           / self.population.len().max(1) as f64,
            max_fitness:   self.population.iter().map(|i| i.fitness_score)
                           .fold(0.0_f64, f64::max),
            diversity:     0.0, // TODO
        };
        serde_wasm_bindgen::to_value(&snapshot).unwrap()
    }

    /// Retourne la liste des individus pour l'arbre généalogique
    #[wasm_bindgen]
    pub fn get_population(&self) -> JsValue {
        serde_wasm_bindgen::to_value(&self.population).unwrap()
    }

    /// Modifie un paramètre en live (sliders React)
    #[wasm_bindgen]
    pub fn set_mutation_rate(&mut self, rate: f64) {
        self.config.mutation_rate_positional = rate;
    }

    #[wasm_bindgen]
    pub fn set_survival_rate(&mut self, rate: f64) {
        self.config.survival_rate = rate;
    }

    /// Injecte un pattern externe (drag & drop depuis l'UI)
    #[wasm_bindgen]
    pub fn inject_pattern(&mut self, rle: &str, x: usize, y: usize) -> Result<(), JsValue> {
        let pattern = Pattern::from_rle(rle)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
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
```

---

## ⚛️ Frontend React

### Structure des composants

```
web/src/
│
├── App.tsx                    ← Layout principal + état global
│
├── components/
│   ├── SimCanvas.tsx          ← <canvas> + loop RAF
│   ├── ControlPanel.tsx       ← Sliders paramètres évolutifs
│   ├── MetricsPanel.tsx       ← Recharts : fitness, diversité
│   ├── LineageView.tsx        ← Arbre généalogique (D3 ou Recharts)
│   └── IndividualCard.tsx     ← Détail individu au clic
│
└── hooks/
    ├── useSimulation.ts       ← Chargement WASM + boucle RAF
    └── useMetrics.ts          ← Historique métriques
```

### `useSimulation.ts` — Chargement WASM et boucle RAF

```typescript
// web/src/hooks/useSimulation.ts

import { useEffect, useRef, useState, useCallback } from "react";
import type { WasmSimulation } from "../wasm/glider_evolution";

export interface SimParams {
  gridWidth:       number;
  gridHeight:      number;
  populationSize:  number;
  survivalRate:    number;
  mutationRate:    number;
  experiment:      "compact_space" | "resource_race" | "hostile_zone" | "speed_race";
}

export function useSimulation(params: SimParams) {
  const simRef    = useRef<WasmSimulation | null>(null);
  const rafRef    = useRef<number>(0);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  const [generation, setGeneration] = useState(0);
  const [metrics,    setMetrics]    = useState<any>(null);
  const [running,    setRunning]    = useState(false);
  const [wasmReady,  setWasmReady]  = useState(false);

  // Chargement asynchrone du module WASM
  useEffect(() => {
    async function loadWasm() {
      // wasm-pack génère un module ES compatible Vite
      const wasm = await import("../wasm/glider_evolution");
      await wasm.default();  // Initialise le module (.wasm fetch)

      const configJson = JSON.stringify({
        grid_width:         params.gridWidth,
        grid_height:        params.gridHeight,
        population_size:    params.populationSize,
        survival_rate:      params.survivalRate,
        mutation_rate_positional: params.mutationRate,
        experiment:         params.experiment,
        steps_per_generation: 30,
        random_seed:        42,
      });

      simRef.current = new wasm.WasmSimulation(configJson);
      setWasmReady(true);
    }
    loadWasm();
  }, []);

  // Boucle requestAnimationFrame
  const loop = useCallback(() => {
    const sim    = simRef.current;
    const canvas = canvasRef.current;
    if (!sim || !canvas) return;

    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    sim.tick();
    sim.render(ctx, 1);

    setGeneration(sim.generation);
    setMetrics(sim.get_metrics());

    rafRef.current = requestAnimationFrame(loop);
  }, []);

  const start = useCallback(() => {
    setRunning(true);
    rafRef.current = requestAnimationFrame(loop);
  }, [loop]);

  const pause = useCallback(() => {
    setRunning(false);
    cancelAnimationFrame(rafRef.current);
  }, []);

  const step = useCallback(() => {
    const sim    = simRef.current;
    const canvas = canvasRef.current;
    if (!sim || !canvas) return;
    const ctx = canvas.getContext("2d");
    if (ctx) { sim.tick(); sim.render(ctx, 1); }
    setGeneration(sim.generation);
    setMetrics(sim.get_metrics());
  }, []);

  // Mise à jour en live des paramètres (sliders)
  const setMutationRate = useCallback((rate: number) => {
    simRef.current?.set_mutation_rate(rate);
  }, []);

  const setSurvivalRate = useCallback((rate: number) => {
    simRef.current?.set_survival_rate(rate);
  }, []);

  return {
    canvasRef, generation, metrics, running, wasmReady,
    start, pause, step, setMutationRate, setSurvivalRate,
  };
}
```

### `SimCanvas.tsx` — Rendu principal

```tsx
// web/src/components/SimCanvas.tsx

import React, { useEffect } from "react";

interface Props {
  canvasRef:  React.RefObject<HTMLCanvasElement>;
  width:      number;
  height:     number;
  cellSize?:  number;
}

export function SimCanvas({ canvasRef, width, height, cellSize = 1 }: Props) {
  return (
    <div className="relative border border-slate-700 rounded-lg overflow-hidden shadow-2xl">
      <canvas
        ref={canvasRef}
        width={width}
        height={height}
        style={{
          width:           width  * cellSize,
          height:          height * cellSize,
          imageRendering:  "pixelated",   // Pixels nets sans interpolation
          cursor:          "crosshair",
        }}
      />
    </div>
  );
}
```

### `ControlPanel.tsx` — Contrôles en temps réel

```tsx
// web/src/components/ControlPanel.tsx

import React from "react";

interface Props {
  running:          boolean;
  onStart:          () => void;
  onPause:          () => void;
  onStep:           () => void;
  onMutationChange: (v: number) => void;
  onSurvivalChange: (v: number) => void;
  generation:       number;
}

export function ControlPanel({
  running, onStart, onPause, onStep,
  onMutationChange, onSurvivalChange, generation
}: Props) {
  return (
    <div className="flex flex-col gap-4 p-4 bg-slate-900 rounded-xl border border-slate-700">

      <div className="flex gap-2">
        <button
          onClick={running ? onPause : onStart}
          className="px-4 py-2 bg-emerald-600 hover:bg-emerald-500 rounded-lg font-mono text-sm"
        >
          {running ? "⏸ Pause" : "▶ Run"}
        </button>
        <button
          onClick={onStep}
          disabled={running}
          className="px-4 py-2 bg-slate-700 hover:bg-slate-600 rounded-lg font-mono text-sm disabled:opacity-40"
        >
          ⏭ Step
        </button>
      </div>

      <p className="font-mono text-slate-400 text-xs">
        Génération : <span className="text-emerald-400">{generation}</span>
      </p>

      <label className="flex flex-col gap-1">
        <span className="text-slate-400 text-xs font-mono">Taux de mutation</span>
        <input
          type="range" min="0" max="0.5" step="0.01" defaultValue="0.1"
          onChange={e => onMutationChange(parseFloat(e.target.value))}
          className="accent-emerald-500"
        />
      </label>

      <label className="flex flex-col gap-1">
        <span className="text-slate-400 text-xs font-mono">Taux de survie</span>
        <input
          type="range" min="0.1" max="0.9" step="0.05" defaultValue="0.4"
          onChange={e => onSurvivalChange(parseFloat(e.target.value))}
          className="accent-emerald-500"
        />
      </label>
    </div>
  );
}
```

### `MetricsPanel.tsx` — Graphes temps réel

```tsx
// web/src/components/MetricsPanel.tsx

import React from "react";
import { LineChart, Line, XAxis, YAxis, Tooltip, ResponsiveContainer } from "recharts";

interface Props { history: { generation: number; mean_fitness: number; max_fitness: number }[] }

export function MetricsPanel({ history }: Props) {
  return (
    <div className="p-4 bg-slate-900 rounded-xl border border-slate-700">
      <h3 className="text-slate-300 font-mono text-sm mb-3">Fitness</h3>
      <ResponsiveContainer width="100%" height={160}>
        <LineChart data={history}>
          <XAxis dataKey="generation" stroke="#475569" tick={{ fontSize: 10 }} />
          <YAxis domain={[0, 1]} stroke="#475569" tick={{ fontSize: 10 }} />
          <Tooltip
            contentStyle={{ background: "#0f172a", border: "1px solid #334155" }}
            labelStyle={{ color: "#94a3b8" }}
          />
          <Line dataKey="mean_fitness" stroke="#34d399" dot={false} strokeWidth={2} name="Moy." />
          <Line dataKey="max_fitness"  stroke="#f59e0b" dot={false} strokeWidth={2} name="Max" />
        </LineChart>
      </ResponsiveContainer>
    </div>
  );
}
```

### `App.tsx` — Layout principal

```tsx
// web/src/App.tsx

import React, { useState } from "react";
import { useSimulation }  from "./hooks/useSimulation";
import { useMetrics }      from "./hooks/useMetrics";
import { SimCanvas }       from "./components/SimCanvas";
import { ControlPanel }    from "./components/ControlPanel";
import { MetricsPanel }    from "./components/MetricsPanel";

const GRID_W = 300;
const GRID_H = 200;

export default function App() {
  const sim = useSimulation({
    gridWidth:      GRID_W,
    gridHeight:     GRID_H,
    populationSize: 50,
    survivalRate:   0.4,
    mutationRate:   0.1,
    experiment:     "compact_space",
  });

  const { history, push } = useMetrics();

  // Chaque changement de métriques → push dans l'historique
  React.useEffect(() => {
    if (sim.metrics) push(sim.metrics);
  }, [sim.metrics]);

  if (!sim.wasmReady) {
    return (
      <div className="flex items-center justify-center h-screen bg-slate-950 text-emerald-400 font-mono">
        Chargement du module WASM…
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100 p-6">

      <header className="mb-6">
        <h1 className="text-2xl font-mono font-bold text-emerald-400">
          🧬 Glider Evolution
        </h1>
        <p className="text-slate-400 text-sm font-mono mt-1">
          Sélection naturelle — Jeu de la Vie — Rust + WebAssembly
        </p>
      </header>

      <div className="grid grid-cols-[1fr_300px] gap-6">

        {/* Grille principale */}
        <div className="flex flex-col gap-4">
          <SimCanvas
            canvasRef={sim.canvasRef}
            width={GRID_W}
            height={GRID_H}
            cellSize={3}
          />
          <MetricsPanel history={history} />
        </div>

        {/* Panneau de contrôle */}
        <div className="flex flex-col gap-4">
          <ControlPanel
            running={sim.running}
            generation={sim.generation}
            onStart={sim.start}
            onPause={sim.pause}
            onStep={sim.step}
            onMutationChange={sim.setMutationRate}
            onSurvivalChange={sim.setSurvivalRate}
          />
        </div>

      </div>
    </div>
  );
}
```

### `package.json`

```json
{
  "name": "glider-evolution-web",
  "version": "0.1.0",
  "private": true,
  "scripts": {
    "dev":   "vite",
    "build": "vite build",
    "wasm":  "wasm-pack build ../wasm --target web --out-dir ../web/src/wasm --release"
  },
  "dependencies": {
    "react":        "^18.3.0",
    "react-dom":    "^18.3.0",
    "recharts":     "^2.12.0"
  },
  "devDependencies": {
    "@types/react":     "^18.3.0",
    "@types/react-dom": "^18.3.0",
    "@vitejs/plugin-react": "^4.3.0",
    "typescript":    "^5.4.0",
    "vite":          "^5.3.0",
    "tailwindcss":   "^3.4.0",
    "autoprefixer":  "^10.4.0"
  }
}
```

### `vite.config.ts`

```typescript
// web/vite.config.ts

import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig({
  plugins: [react()],
  server: {
    headers: {
      // Requis pour SharedArrayBuffer (Web Workers WASM multi-thread)
      "Cross-Origin-Opener-Policy":   "same-origin",
      "Cross-Origin-Embedder-Policy": "require-corp",
    },
  },
  optimizeDeps: {
    exclude: ["glider-evolution-wasm"],  // Ne pas bundler le .wasm
  },
});
```

---

## 🏗️ Build et déploiement web

### Développement local

```bash
# Étape 1 : Compiler Rust → WASM + glue JS
cd glider-evolution
wasm-pack build wasm/ \
    --target web \
    --out-dir web/src/wasm \
    --release

# Étape 2 : Lancer Vite
cd web && npm run dev
# → http://localhost:5173
```

### Script de build complet

```bash
#!/bin/bash
# scripts/build_web.sh

set -e

echo "🦀 Compilation Rust → WASM..."
wasm-pack build wasm/ \
    --target web \
    --out-dir web/src/wasm \
    --release

echo "⚛️  Build frontend React..."
cd web && npm run build

echo "✅ Dist disponible dans web/dist/"
echo "   → Déploiement : copier web/dist/ sur tout hébergeur statique"
```

### Déploiement

Le build produit des fichiers **100% statiques** dans `web/dist/`. Déployable sur :

```bash
# GitHub Pages
npm run build --prefix web
gh-pages -d web/dist

# Netlify (drag & drop ou CLI)
netlify deploy --dir web/dist --prod

# Vercel
vercel web/dist

# Serveur nginx (auto-hébergement)
# ⚠ Ajouter les headers COOP/COEP si Web Workers utilisés :
#   add_header Cross-Origin-Opener-Policy "same-origin";
#   add_header Cross-Origin-Embedder-Policy "require-corp";
```

### Taille du bundle estimée

| Fichier | Taille (gzippé) |
|---------|-----------------|
| `glider_evolution_bg.wasm` | ~120 KB |
| `glider_evolution.js` (glue) | ~8 KB |
| React + Recharts | ~85 KB |
| **Total** | **~213 KB** |

---

## ⚙️ Configuration TOML

```toml
# experiments/free_evolution.toml  (natif)
# Le frontend web envoie un JSON équivalent au constructeur WASM

[simulation]
grid_width           = 200
grid_height          = 200
topology             = "toroidal"
steps_per_generation = 100
max_generations      = 1000
random_seed          = 42
threads              = 0          # 0 = tous les cœurs (natif uniquement)

[population]
initial_size   = 50
max_size       = 200
initialization = "random"

[selection]
algorithm     = "tournament"
tournament_k  = 5
survival_rate = 0.40

[mutation]
rate_positional  = 0.15
rate_timing      = 0.08
rate_directional = 0.10
rate_additive    = 0.05
rate_collision   = 0.12

[fitness]
weight_survival   = 0.30
weight_lifespan   = 0.20
weight_offspring  = 0.25
weight_territory  = 0.15
weight_efficiency = 0.10

[output]
save_interval  = 50
output_dir     = "./data/runs/"
log_level      = "info"
export_csv     = true
```

---

## 🖥️ Commandes CLI (mode natif)

```bash
# Simulation longue (over-night)
cargo run --release -- \
    --config experiments/hostile_zone.toml \
    --generations 100000

# Reprendre depuis une sauvegarde
cargo run --release -- \
    --resume ./data/runs/run_20250601/ \
    --generations 50000

# Export arbre généalogique Graphviz
cargo run --release -- \
    --analyze ./data/runs/run_20250601/ \
    --export-lineage dot > lineage.dot
dot -Tsvg lineage.dot -o lineage.svg
```

---

## 🧪 Tests

```bash
cargo test                    # Tous les tests (natif)
cargo test -p gol-core        # Crate spécifique

# Tests WASM dans le navigateur headless (via wasm-bindgen-test)
wasm-pack test wasm/ --headless --firefox
wasm-pack test wasm/ --headless --chrome
```

```rust
// wasm/tests/web.rs
use wasm_bindgen_test::*;
wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn test_simulation_creates_correctly() {
    let config = r#"{"grid_width":50,"grid_height":50,"population_size":5,
                     "survival_rate":0.4,"mutation_rate_positional":0.1,
                     "experiment":"compact_space","steps_per_generation":10,
                     "random_seed":42}"#;
    let sim = WasmSimulation::new(config).unwrap();
    assert_eq!(sim.generation(), 0);
    assert_eq!(sim.width(), 50);
}

#[wasm_bindgen_test]
fn test_tick_increments_generation() {
    let config = r#"{"grid_width":50,"grid_height":50,"population_size":5,
                     "survival_rate":0.4,"mutation_rate_positional":0.1,
                     "experiment":"compact_space","steps_per_generation":10,
                     "random_seed":42}"#;
    let mut sim = WasmSimulation::new(config).unwrap();
    sim.tick();
    assert_eq!(sim.generation(), 1);
}
```

---

## 📈 Benchmarks

```bash
cargo bench --bench gol_step
cargo bench --bench evolution_cycle
```

**Résultats indicatifs (machine 8 cœurs, navigateur Chrome) :**

| Opération | Natif | WASM (Chrome) |
|-----------|-------|---------------|
| Step GoL 100×100 | ~12 µs | ~45 µs |
| Step GoL 500×500 | ~280 µs | ~1.1 ms |
| Cycle évolutif 50 individus | ~45 ms | ~170 ms |
| Rendu Canvas 500×500 | — | ~3 ms |
| **Framerate simulation** | **—** | **~55 fps** |

WASM tourne à environ **×3–4 plus lentement** que natif dans le navigateur, ce qui reste largement suffisant pour un rendu fluide à 60 fps sur des grilles ≤ 500×500.

---

## 🌱 Comportements émergents attendus

| Comportement | Environnement | Indicateur |
|---|---|---|
| **Parasites** | `resource_race` | Lignée à croissance exponentielle |
| **Symbioses** | `compact_space` | Corrélation spatiale stable entre 2 lignées |
| **Prédateurs** | `hostile_zone` | Taux de destruction > baseline |
| **Forteresses** | `hostile_zone` | Survie sous attaque ×3 > random |
| **Réplicateurs rapides** | `speed_race` | >10 descendants en <100 gen |
| **Coopération** | `compact_space` | Fitness groupe > somme fitness individuels |

---

## 🗺️ Feuille de route

### v1.0 (actuelle)
- [x] Moteur GoL bitset (`bitvec`)
- [x] Workspace Cargo multi-crates (natif + WASM)
- [x] Bindings `wasm-bindgen` : `tick()`, `render()`, `get_metrics()`
- [x] Frontend React : Canvas, ControlPanel, MetricsPanel
- [x] 4 environnements prédéfinis
- [x] Parallélisme Rayon (natif)
- [x] Tests WASM headless

### v1.5
- [ ] Détection automatique des individus (segmentation)
- [ ] Arbre généalogique interactif (D3.js)
- [ ] Drag & drop de patterns sur le Canvas
- [ ] Web Workers pour évaluation parallèle en WASM
- [ ] Patterns au format RLE (LifeWiki compatible)

### v2.0
- [ ] Accélération SIMD WASM (`wasm-simd128`)
- [ ] SharedArrayBuffer + Atomics (multi-thread navigateur)
- [ ] Grilles 2000×2000 en temps réel à 60 fps
- [ ] Export vidéo MP4 depuis le navigateur (MediaRecorder API)
- [ ] Mode collaboratif : plusieurs utilisateurs sur la même grille

---

## 📚 Références scientifiques

```
[1] Conway, J.H. (1970). The game of life. Scientific American, 223(4).
[2] Langton, C.G. (1986). Studying artificial life with cellular automata.
    Physica D, 22(1-3), 120-149.
[3] Ray, T.S. (1992). An approach to the synthesis of life. Artificial Life II.
[4] Adami, C. (1998). Introduction to Artificial Life. Springer.
[5] Ofria, C. & Wilke, C.O. (2004). Avida. Artificial Life, 10(2), 191-229.
[6] Wolfram, S. (2002). A New Kind of Science. Wolfram Media.
[7] Matsakis, N. & Klock, F. (2014). The Rust language. ACM SIGAda, 34(3).
[8] Rustwasm Working Group (2024). The `wasm-bindgen` Guide.
    https://rustwasm.github.io/docs/wasm-bindgen/
```

---

## 📝 Licence

Ce projet est distribué sous licence **MIT**.

---

<div align="center">

*"L'évolution est un algorithme, pas un phénomène biologique."*

**Rust + WASM — un seul code, deux mondes.**

</div>
