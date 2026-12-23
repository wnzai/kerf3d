use kerf_core::analysis::AnalysisOptions;
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

fn to_js_err(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}

fn parse_params_json(params_json: &str) -> Result<HashMap<String, f64>, JsValue> {
    let trimmed = params_json.trim();
    if trimmed.is_empty() || trimmed == "{}" {
        return Ok(HashMap::new());
    }
    serde_json::from_str::<HashMap<String, f64>>(trimmed)
        .map_err(|e| to_js_err(format!("invalid params_json: {e}")))
}

fn parse_options_json(options_json: &str) -> Result<AnalysisOptions, JsValue> {
    let trimmed = options_json.trim();
    if trimmed.is_empty() || trimmed == "{}" {
        return Ok(AnalysisOptions::default());
    }
    serde_json::from_str::<AnalysisOptions>(trimmed)
        .map_err(|e| to_js_err(format!("invalid options_json: {e}")))
}

#[wasm_bindgen]
pub fn list_presets_json() -> String {
    let list = kerf_core::presets_list();
    serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_string())
}

#[wasm_bindgen]
pub fn build_preset_json(preset_id: &str, params_json: &str) -> Result<String, JsValue> {
    let overrides = parse_params_json(params_json)?;
    let raw_toml = kerf_core::preset_source_toml(preset_id).map_err(to_js_err)?;
    let (recipe, scene, resolved) = kerf_core::build_preset(preset_id, &overrides).map_err(to_js_err)?;
    let payload = kerf_core::scene_to_payload(&scene, Some(&recipe), raw_toml.to_string(), resolved);
    serde_json::to_string(&payload).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn build_recipe_toml_json(toml_str: &str, params_json: &str) -> Result<String, JsValue> {
    let overrides = parse_params_json(params_json)?;
    let (recipe, scene, resolved) =
        kerf_core::build_recipe_toml(toml_str, &overrides).map_err(to_js_err)?;
    let payload =
        kerf_core::scene_to_payload(&scene, Some(&recipe), toml_str.to_string(), resolved);
    serde_json::to_string(&payload).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn import_mesh_bytes_json(filename: &str, bytes: &[u8]) -> Result<String, JsValue> {
    let scene = kerf_core::import_mesh_bytes(filename, bytes).map_err(to_js_err)?;
    let payload = kerf_core::scene_to_payload(&scene, None, String::new(), HashMap::new());
    serde_json::to_string(&payload).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn analyze_recipe_json(
    toml_str: &str,
    params_json: &str,
    options_json: &str,
) -> Result<String, JsValue> {
    let overrides = parse_params_json(params_json)?;
    let opts = parse_options_json(options_json)?;
    let (_recipe, scene, _resolved) =
        kerf_core::build_recipe_toml(toml_str, &overrides).map_err(to_js_err)?;
    let report = kerf_core::analyze_built_scene(&scene, &opts);
    serde_json::to_string(&report).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn analyze_mesh_bytes_json(
    filename: &str,
    bytes: &[u8],
    options_json: &str,
) -> Result<String, JsValue> {
    let opts = parse_options_json(options_json)?;
    let scene = kerf_core::import_mesh_bytes(filename, bytes).map_err(to_js_err)?;
    let report = kerf_core::analyze_built_scene(&scene, &opts);
    serde_json::to_string(&report).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn export_recipe_bytes(
    toml_str: &str,
    params_json: &str,
    format: &str,
) -> Result<Vec<u8>, JsValue> {
    let overrides = parse_params_json(params_json)?;
    let (_recipe, scene, _resolved) =
        kerf_core::build_recipe_toml(toml_str, &overrides).map_err(to_js_err)?;
    kerf_core::export_built_scene(&scene, format).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn export_imported_bytes(
    filename: &str,
    bytes: &[u8],
    format: &str,
) -> Result<Vec<u8>, JsValue> {
    let scene = kerf_core::import_mesh_bytes(filename, bytes).map_err(to_js_err)?;
    kerf_core::export_built_scene(&scene, format).map_err(to_js_err)
}

#[wasm_bindgen]
pub fn llm_system_prompt() -> String {
    kerf_core::llm_system_prompt().to_string()
}
