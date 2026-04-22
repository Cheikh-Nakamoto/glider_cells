use wasm_bindgen::prelude::*;

/// Utilitaires exposés à JS pour info et configuration
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[wasm_bindgen]
pub fn available_experiments() -> JsValue {
    let experiments = vec![
        "compact_space",
        "resource_race",
        "hostile_zone",
        "speed_race",
    ];
    serde_wasm_bindgen::to_value(&experiments).unwrap_or(JsValue::NULL)
}
