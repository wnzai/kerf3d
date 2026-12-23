pub mod analysis;
pub mod csg;
pub mod error;
pub mod io;
pub mod math;
pub mod mesh;
pub mod presets;
pub mod primitives;
pub mod recipe;

use crate::analysis::{analyze_scene, AnalysisOptions, SceneAnalysis};
use crate::error::Result;
use crate::io::{export_scene, import_scene, ExportFormat};
use crate::mesh::{PartMotion, Scene};
use crate::presets::{list_presets, load_preset_recipe, preset_toml, PresetSummary};
use crate::recipe::Recipe;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Serialized render-ready part payload for WebGL/Three.js and MCP consumers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuiltPartPayload {
    pub id: String,
    pub name: String,
    pub color: String,
    pub material: String,
    pub motion: Option<PartMotion>,
    pub triangle_count: usize,
    pub vertex_count: usize,
    pub bbox_min: [f64; 3],
    pub bbox_max: [f64; 3],
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub indices: Vec<u32>,
    pub orig_vertex_indices: Vec<u32>,
}

/// Complete build result combining render meshes, resolved params, and canonical TOML.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuiltScenePayload {
    pub name: String,
    pub title: String,
    pub description: String,
    pub units: String,
    pub recipe_toml: String,
    pub params_schema: std::collections::BTreeMap<String, recipe::ParamDef>,
    pub resolved_params: HashMap<String, f64>,
    pub bbox_min: [f64; 3],
    pub bbox_max: [f64; 3],
    pub dimensions_mm: [f64; 3],
    pub parts: Vec<BuiltPartPayload>,
}

pub fn build_preset(
    preset_id: &str,
    overrides: &HashMap<String, f64>,
) -> Result<(Recipe, Scene, HashMap<String, f64>)> {
    let recipe = load_preset_recipe(preset_id)?;
    let (scene, resolved) = recipe.evaluate(overrides)?;
    Ok((recipe, scene, resolved))
}

pub fn build_recipe_toml(
    toml_str: &str,
    overrides: &HashMap<String, f64>,
) -> Result<(Recipe, Scene, HashMap<String, f64>)> {
    let recipe = Recipe::from_toml(toml_str)?;
    let (scene, resolved) = recipe.evaluate(overrides)?;
    Ok((recipe, scene, resolved))
}

pub fn scene_to_payload(
    scene: &Scene,
    recipe: Option<&Recipe>,
    recipe_toml: String,
    resolved_params: HashMap<String, f64>,
) -> BuiltScenePayload {
    let aabb = scene.aabb();
    let dims = aabb.size();
    let mut parts = Vec::with_capacity(scene.parts.len());

    for part in &scene.parts {
        let paabb = part.mesh.aabb();
        let (positions, normals, indices) = part.mesh.to_render_buffers(35.0);
        let mut orig_vertex_indices = Vec::with_capacity(part.mesh.triangles.len() * 3);
        for &[a, b, c] in &part.mesh.triangles {
            orig_vertex_indices.push(a);
            orig_vertex_indices.push(b);
            orig_vertex_indices.push(c);
        }
        parts.push(BuiltPartPayload {
            id: part.id.clone(),
            name: part.name.clone(),
            color: part.color.clone(),
            material: part.material.clone(),
            motion: part.motion.clone(),
            triangle_count: part.mesh.triangles.len(),
            vertex_count: part.mesh.vertices.len(),
            bbox_min: paabb.min.to_array(),
            bbox_max: paabb.max.to_array(),
            positions,
            normals,
            indices,
            orig_vertex_indices,
        });
    }

    BuiltScenePayload {
        name: scene.name.clone(),
        title: scene.title.clone(),
        description: scene.description.clone(),
        units: scene.units.clone(),
        recipe_toml,
        params_schema: recipe.map(|r| r.params.clone()).unwrap_or_default(),
        resolved_params,
        bbox_min: aabb.min.to_array(),
        bbox_max: aabb.max.to_array(),
        dimensions_mm: dims.to_array(),
        parts,
    }
}

pub fn presets_list() -> Vec<PresetSummary> {
    list_presets()
}

pub fn preset_source_toml(preset_id: &str) -> Result<&'static str> {
    preset_toml(preset_id)
}

pub fn analyze_built_scene(scene: &Scene, options: &AnalysisOptions) -> SceneAnalysis {
    analyze_scene(scene, options)
}

pub fn export_built_scene(scene: &Scene, format: &str) -> Result<Vec<u8>> {
    let fmt = ExportFormat::from_str_loose(format)?;
    export_scene(scene, fmt)
}

pub fn import_mesh_bytes(filename: &str, bytes: &[u8]) -> Result<Scene> {
    import_scene(filename, bytes)
}

/// Concise system prompt + TOML schema so BYOK LLMs generate valid Kerf3D recipes reliably.
pub fn llm_system_prompt() -> &'static str {
    r##"You are Kerf3D CAD Copilot. Output ONLY valid Kerf3D TOML recipes (no markdown fences unless requested) that compile into watertight, 3D-printable parametric CAD models in millimeters (Z-up, print bed at z = 0).

## Required Top-Level Fields
name = "slug-id"
title = "Human Readable Title"
description = "Concise engineering summary"
units = "mm"
author_note = "Print orientation, infill, and material advice"

## Parameters (`[params.<param_name>]`)
Every tunable dimension MUST be declared with:
  default = <number>, min = <number>, max = <number>, step = <number>, unit = "mm"|"deg"|"count", label = "Label"

## Parts (`[[parts]]`)
Each part has:
  id = "part_id"
  name = "Part Name"
  color = "#RRGGBB"
  material = "pla" | "petg" | "abs" | "asa" | "pa12" | "tpu" | "resin"
  Optional `[parts.motion]`:
    - `{ type = "hinge", pivot = [x, y, z], axis = [ax, ay, az], min_deg = 0.0, max_deg = 110.0 }`
    - `{ type = "spin", pivot = [x, y, z], axis = [0.0, 0.0, 1.0], gear_ratio = 1.0 }`
    - `{ type = "slide", axis = [1.0, 0.0, 0.0], travel_mm = 20.0 }`
  Required `[parts.shape]` node tree (`op = ...`):

## Supported Shape Ops
Numeric fields accept either a float literal or a string expression referencing params (`+`, `-`, `*`, `/`, `min`, `max`, `clamp`, `abs`, `sqrt`, `sin`, `cos`, `tan`, `rad`, `deg`, `pi`).
- Primitives:
  - `box`: `size = [sx, sy, sz]`
  - `rounded_box`: `size = [sx, sy, sz]`, `radius = r`, optional `segments`
  - `hollow_box`: `size = [sx, sy, sz]`, `wall = w`, optional `floor`
  - `cylinder`: `radius = r`, `height = h`, optional `segments`
  - `cone`: `radius_bottom = rb`, `radius_top = rt`, `height = h`, optional `segments`
  - `tube`: `outer_radius = ro`, `inner_radius = ri`, `height = h`, optional `segments`
  - `sphere`: `radius = r`, optional `u_segments`, `v_segments`
  - `torus`: `major_radius = rmaj`, `minor_radius = rmin`
  - `prism`: `sides = n`, `radius = r`, `height = h`
  - `extrude_polygon`: `outer = [[x,y], ...]`, optional `holes = [[[x,y], ...]]`, `height = h`
  - `spur_gear`: `teeth = z`, `module = m`, `height = h`, optional `bore_radius`, `clearance`, `internal`, `outer_ring_radius`, `phase_deg`
  - `rib`: `length = l`, `height = h`, `thickness = t`
  - `l_bracket`: `arm_length`, `arm_height`, `width`, `thickness`, `rib_thickness`
  - `clamp_profile`: `desk_thickness`, `width`, `wall`, `hook_drop`, `hook_depth`
  - `phone_stand_profile`: `phone_width`, `tilt_deg`, `slot_depth`, `cable_notch`, `wall`
  - `cable_comb_profile`: `slots`, `cable_dia`, `desk_thickness`, `wall`
- Transforms (wrap `child` table):
  - `translate`: `offset = [dx, dy, dz]`, `[...child]`
  - `rotate_deg`: `angles = [rx, ry, rz]`, `[...child]`
  - `scale`: `factors = [sx, sy, sz]`, `[...child]`
  - `mirror`: `normal = [nx, ny, nz]`, `[...child]`
- CSG Booleans (wrap `children` array of shape tables):
  - `union`: `children = [...]`
  - `difference`: `children = [base, cut1, ...]`
  - `intersection`: `children = [...]`

## Design Rules for Printability
1. Keep the primary flat base at z = 0 so the part prints stably without tipping.
2. Avoid overhangs steeper than 45 degrees where possible; use chamfers or gussets.
3. For moving print-in-place parts, include a `clearance_mm` parameter (default 0.30-0.40 mm).
4. Overlap unioned sub-solids by 0.2-0.5 mm to guarantee clean watertight CSG seams.
"##
}
