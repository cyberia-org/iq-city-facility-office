use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn services_json(category: &str) -> String {
    facility_core::services_json(category)
}

#[wasm_bindgen]
pub fn checklist_count(ids_csv: &str) -> usize {
    facility_core::checklist_count(ids_csv)
}

#[wasm_bindgen]
pub fn address() -> String {
    facility_core::ADDRESS.to_string()
}

#[wasm_bindgen]
pub fn hours() -> String {
    facility_core::HOURS.to_string()
}
