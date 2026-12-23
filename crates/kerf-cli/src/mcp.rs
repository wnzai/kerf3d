use kerf_core::analysis::AnalysisOptions;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, Write};

const PROTOCOL_VERSION: &str = "2024-11-05";

pub fn run_mcp_stdio() -> std::io::Result<()> {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();

    for line_res in stdin.lock().lines() {
        let line = line_res?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("Parse error: {e}") }
                });
                writeln!(out, "{err}")?;
                out.flush()?;
                continue;
            }
        };

        if let Some(resp) = handle_rpc_request(&req) {
            writeln!(out, "{resp}")?;
            out.flush()?;
        }
    }
    Ok(())
}

pub fn handle_rpc_request(req: &Value) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");

    // Notifications (no id) require no response
    if method == "notifications/initialized" || id.is_none() {
        return None;
    }
    let id_val = id.unwrap_or(Value::Null);

    match method {
        "initialize" => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": {
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {
                    "tools": { "listChanged": false }
                },
                "serverInfo": {
                    "name": "kerf3d",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }
        })),
        "ping" => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": {}
        })),
        "tools/list" => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": {
                "tools": tool_definitions()
            }
        })),
        "tools/call" => {
            let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
            let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));

            match call_tool(tool_name, &args) {
                Ok(text) => Some(json!({
                    "jsonrpc": "2.0",
                    "id": id_val,
                    "result": {
                        "content": [{ "type": "text", "text": text }],
                        "isError": false
                    }
                })),
                Err(err_msg) => Some(json!({
                    "jsonrpc": "2.0",
                    "id": id_val,
                    "result": {
                        "content": [{ "type": "text", "text": err_msg }],
                        "isError": true
                    }
                })),
            }
        }
        _ => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "error": {
                "code": -32601,
                "message": format!("Method not found: {method}")
            }
        })),
    }
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "list_presets",
            "description": "List all built-in parametric 3D-printable Kerf3D presets with their tunable parameters.",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "build_model",
            "description": "Build a parametric 3D model from a built-in preset ID or Kerf3D TOML recipe string and return geometry stats, dimensions, part list, and resolved parameters.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "preset": { "type": "string", "description": "Built-in preset ID (e.g. desk-hook, shelf-bracket)" },
                    "recipe_toml": { "type": "string", "description": "Custom Kerf3D TOML recipe string" },
                    "params": {
                        "type": "object",
                        "description": "Optional numeric parameter overrides",
                        "additionalProperties": { "type": "number" }
                    }
                }
            }
        },
        {
            "name": "inspect_model",
            "description": "Run deterministic printability, watertightness, overhang, stability, material cost, and structural load audit on a preset or TOML recipe.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "preset": { "type": "string" },
                    "recipe_toml": { "type": "string" },
                    "params": {
                        "type": "object",
                        "additionalProperties": { "type": "number" }
                    },
                    "material": { "type": "string", "default": "pla" },
                    "load_kg": { "type": "number", "default": 5.0 },
                    "load_axis": { "type": "string", "default": "-z" },
                    "overhang_deg": { "type": "number", "default": 45.0 }
                }
            }
        },
        {
            "name": "export_model",
            "description": "Build and export a preset or TOML recipe to binary STL, OBJ, 3MF, or ISO 10303-21 STEP format on disk.",
            "inputSchema": {
                "type": "object",
                "required": ["format"],
                "properties": {
                    "preset": { "type": "string" },
                    "recipe_toml": { "type": "string" },
                    "params": {
                        "type": "object",
                        "additionalProperties": { "type": "number" }
                    },
                    "format": { "type": "string", "enum": ["stl", "3mf", "step", "obj"] },
                    "out_path": { "type": "string", "description": "Optional destination file path to write the exported bytes" }
                }
            }
        }
    ])
}

fn parse_params_map(args: &Value) -> HashMap<String, f64> {
    let mut map = HashMap::new();
    if let Some(obj) = args.get("params").and_then(|v| v.as_object()) {
        for (k, v) in obj {
            if let Some(n) = v.as_f64() {
                map.insert(k.clone(), n);
            }
        }
    }
    map
}

fn resolve_scene_from_args(
    args: &Value,
) -> Result<(kerf_core::mesh::Scene, HashMap<String, f64>), String> {
    let overrides = parse_params_map(args);
    if let Some(toml_str) = args.get("recipe_toml").and_then(|v| v.as_str()) {
        let (_recipe, scene, resolved) =
            kerf_core::build_recipe_toml(toml_str, &overrides).map_err(|e| e.to_string())?;
        Ok((scene, resolved))
    } else if let Some(preset) = args.get("preset").and_then(|v| v.as_str()) {
        let (_recipe, scene, resolved) =
            kerf_core::build_preset(preset, &overrides).map_err(|e| e.to_string())?;
        Ok((scene, resolved))
    } else {
        Err("either 'preset' or 'recipe_toml' must be provided".to_string())
    }
}

fn call_tool(name: &str, args: &Value) -> Result<String, String> {
    match name {
        "list_presets" => {
            let presets = kerf_core::presets_list();
            serde_json::to_string_pretty(&presets).map_err(|e| e.to_string())
        }
        "build_model" => {
            let (scene, resolved) = resolve_scene_from_args(args)?;
            let aabb = scene.aabb();
            let dims = aabb.size();
            let parts: Vec<Value> = scene
                .parts
                .iter()
                .map(|p| {
                    let topo = p.mesh.topology_stats();
                    json!({
                        "id": p.id,
                        "name": p.name,
                        "color": p.color,
                        "material": p.material,
                        "motion": p.motion,
                        "triangle_count": p.mesh.triangles.len(),
                        "vertex_count": p.mesh.vertices.len(),
                        "volume_mm3": p.mesh.volume(),
                        "is_watertight": topo.is_watertight,
                        "boundary_edges": topo.boundary_edges,
                        "non_manifold_edges": topo.non_manifold_edges,
                    })
                })
                .collect();
            let resp = json!({
                "name": scene.name,
                "title": scene.title,
                "units": scene.units,
                "dimensions_mm": dims.to_array(),
                "resolved_params": resolved,
                "parts": parts,
            });
            serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
        }
        "inspect_model" => {
            let (scene, _resolved) = resolve_scene_from_args(args)?;
            let opts = AnalysisOptions {
                material: args
                    .get("material")
                    .and_then(|v| v.as_str())
                    .unwrap_or("pla")
                    .to_string(),
                load_kg: args
                    .get("load_kg")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(5.0),
                load_axis: args
                    .get("load_axis")
                    .and_then(|v| v.as_str())
                    .unwrap_or("-z")
                    .to_string(),
                overhang_deg: args
                    .get("overhang_deg")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(45.0),
            };
            let mut report = kerf_core::analyze_built_scene(&scene, &opts);
            // Omit huge per-vertex stress arrays in compact MCP text output
            report.combined.load.vertex_stress.clear();
            report.combined.overhang.overhang_face_indices.clear();
            for p in &mut report.parts {
                p.load.vertex_stress.clear();
                p.overhang.overhang_face_indices.clear();
            }
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
        }
        "export_model" => {
            let (scene, resolved) = resolve_scene_from_args(args)?;
            let format = args
                .get("format")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "missing required 'format' argument".to_string())?;
            let bytes =
                kerf_core::export_built_scene(&scene, format).map_err(|e| e.to_string())?;

            let written_path = if let Some(out_path) = args.get("out_path").and_then(|v| v.as_str())
            {
                if let Some(parent) = std::path::Path::new(out_path).parent() {
                    if !parent.as_os_str().is_empty() {
                        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                    }
                }
                std::fs::write(out_path, &bytes).map_err(|e| e.to_string())?;
                Some(out_path.to_string())
            } else {
                None
            };

            let resp = json!({
                "name": scene.name,
                "format": format,
                "bytes": bytes.len(),
                "part_count": scene.parts.len(),
                "out_path": written_path,
                "resolved_params": resolved,
            });
            serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
        }
        other => Err(format!("unknown tool: {other}")),
    }
}
