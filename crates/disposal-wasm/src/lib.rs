use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn modules_json(category: &str, query: &str) -> String {
    disposal_core::modules_json(category, query)
}

#[wasm_bindgen]
pub fn checklist_summary_json(ids_csv: &str) -> String {
    disposal_core::checklist_summary_json(ids_csv)
}

#[wasm_bindgen]
pub fn categories_json() -> String {
    disposal_core::categories_json()
}

#[wasm_bindgen]
pub fn viewport_tier(width: u32) -> String {
    disposal_core::viewport_tier(width).to_string()
}

#[wasm_bindgen]
pub fn listing_meta_json() -> String {
    disposal_core::listing_meta_json()
}

#[wasm_bindgen]
pub fn maps_url() -> String {
    disposal_core::MAPS_URL.to_string()
}
