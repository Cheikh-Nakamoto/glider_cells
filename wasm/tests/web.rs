use wasm_bindgen_test::*;
wasm_bindgen_test_configure!(run_in_browser);

use glider_evolution_wasm::WasmSimulation;

fn make_config(grid_w: usize, grid_h: usize, pop: usize) -> String {
    format!(
        r#"{{"grid_width":{grid_w},"grid_height":{grid_h},"population_size":{pop},"survival_rate":0.4,"mutation_rate_positional":0.1,"experiment":"compact_space","steps_per_generation":10,"random_seed":42}}"#
    )
}

#[wasm_bindgen_test]
fn test_simulation_creates_correctly() {
    let sim = WasmSimulation::new(&make_config(50, 50, 5)).unwrap();
    assert_eq!(sim.generation(), 0);
    assert_eq!(sim.width(), 50);
    assert_eq!(sim.height(), 50);
}

#[wasm_bindgen_test]
fn test_tick_increments_generation() {
    let mut sim = WasmSimulation::new(&make_config(50, 50, 5)).unwrap();
    sim.tick();
    assert_eq!(sim.generation(), 1);
}

#[wasm_bindgen_test]
fn test_metrics_not_null() {
    let sim = WasmSimulation::new(&make_config(50, 50, 5)).unwrap();
    let metrics = sim.get_metrics();
    assert!(!metrics.is_null());
}
