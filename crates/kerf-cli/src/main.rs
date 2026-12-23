mod mcp;
mod studio;

use clap::{Parser, Subcommand};
use kerf_core::analysis::AnalysisOptions;
use kerf_core::io::ExportFormat;
use kerf_core::mesh::Scene;
use kerf_core::presets::PRESET_IDS;
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

#[derive(Parser)]
#[command(
    name = "kerf3d",
    version,
    about = "Kerf3D — local-first, pure-Rust parametric 3D modeling, printability audit & CAD export CLI"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List built-in parametric 3D-printable presets
    Presets {
        /// Output JSON instead of a formatted table
        #[arg(long)]
        json: bool,
    },
    /// Build a preset or TOML recipe and export to .3mf, .stl, .step, or .obj
    Build {
        /// Preset ID (e.g. desk-hook) or path to a .toml recipe file
        target: String,
        /// Parameter overrides in key=value form (repeatable)
        #[arg(long = "param", value_name = "KEY=VAL")]
        params: Vec<String>,
        /// Output file path (.3mf, .stl, .step, .obj)
        #[arg(long, short = 'o')]
        out: String,
    },
    /// Inspect geometry, watertightness, overhangs, stability, material cost & structural load
    Inspect {
        /// Preset ID or path to .toml, .stl, .obj, or .3mf file
        target: String,
        /// Parameter overrides in key=value form (for preset or .toml)
        #[arg(long = "param", value_name = "KEY=VAL")]
        params: Vec<String>,
        /// Material ID (pla, petg, abs, asa, pa12, tpu, resin)
        #[arg(long, default_value = "pla")]
        material: String,
        /// Applied structural test load in kg
        #[arg(long, default_value_t = 5.0)]
        load_kg: f64,
        /// Load vector axis (-z, +z, -y, +y, -x, +x)
        #[arg(long, default_value = "-z")]
        load_axis: String,
        /// Overhang angle threshold from vertical in degrees
        #[arg(long, default_value_t = 45.0)]
        overhang_deg: f64,
        /// Output full JSON report
        #[arg(long)]
        json: bool,
    },
    /// Benchmark build latency, audit latency, watertightness, and export sizes across all presets
    Bench {
        /// Number of measured iterations per preset
        #[arg(long, default_value_t = 5)]
        iterations: usize,
        /// Output JSON benchmark report
        #[arg(long)]
        json: bool,
    },
    /// Run stdio JSON-RPC 2.0 Model Context Protocol (MCP) server
    Mcp,
    /// Launch local single-binary Kerf3D Web Studio server
    Studio {
        /// Bind host address
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        /// HTTP port for the local Web Studio server (0 = ephemeral port)
        #[arg(long, default_value_t = 7830)]
        port: u16,
        /// Opt-in flag to open the Studio URL in the default browser
        #[arg(long, default_value_t = false)]
        open: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn parse_param_overrides(raw: &[String]) -> Result<HashMap<String, f64>, String> {
    let mut map = HashMap::new();
    for item in raw {
        let Some((k, v)) = item.split_once('=') else {
            return Err(format!("invalid --param '{item}': expected KEY=VALUE"));
        };
        let val: f64 = v
            .trim()
            .parse()
            .map_err(|_| format!("invalid numeric value for --param '{k}': '{v}'"))?;
        map.insert(k.trim().to_string(), val);
    }
    Ok(map)
}

fn load_scene_target(target: &str, overrides: &HashMap<String, f64>) -> Result<Scene, String> {
    let path = Path::new(target);
    if path.exists() && path.is_file() {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext == "toml" {
            let src = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
            let (_recipe, scene, _resolved) =
                kerf_core::build_recipe_toml(&src, overrides).map_err(|e| e.to_string())?;
            Ok(scene)
        } else {
            let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
            kerf_core::import_mesh_bytes(target, &bytes).map_err(|e| e.to_string())
        }
    } else {
        let (_recipe, scene, _resolved) =
            kerf_core::build_preset(target, overrides).map_err(|e| e.to_string())?;
        Ok(scene)
    }
}

#[derive(Debug, Serialize)]
struct BenchRow {
    preset: String,
    parts: usize,
    triangles: usize,
    watertight: bool,
    boundary_edges: usize,
    non_manifold_edges: usize,
    build_ms: f64,
    audit_ms: f64,
    stl_bytes: usize,
    threemf_bytes: usize,
    step_bytes: usize,
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Commands::Presets { json } => {
            let list = kerf_core::presets_list();
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&list).map_err(|e| e.to_string())?
                );
            } else {
                println!(
                    "{:<16} {:<36} {:>5}  {:>6}  {}",
                    "PRESET", "TITLE", "PARTS", "MOTION", "PARAMETERS"
                );
                println!("{}", "-".repeat(104));
                for p in list {
                    println!(
                        "{:<16} {:<36} {:>5}  {:>6}  {}",
                        p.id,
                        p.title,
                        p.part_count,
                        if p.has_motion { "yes" } else { "no" },
                        p.param_names.join(", ")
                    );
                }
            }
            Ok(())
        }
        Commands::Build {
            target,
            params,
            out,
        } => {
            let overrides = parse_param_overrides(&params)?;
            let fmt = ExportFormat::from_path(&out).map_err(|e| e.to_string())?;
            let t0 = Instant::now();
            let scene = load_scene_target(&target, &overrides)?;
            let bytes = kerf_core::io::export_scene(&scene, fmt).map_err(|e| e.to_string())?;
            if let Some(parent) = Path::new(&out).parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(&out, &bytes).map_err(|e| e.to_string())?;
            let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
            let combined = scene.combined_mesh();
            let topo = combined.topology_stats();
            println!(
                "Built '{}' ({} parts, {} tris, watertight={}) -> {} ({} bytes) in {:.2} ms",
                scene.name,
                scene.parts.len(),
                combined.triangles.len(),
                topo.is_watertight,
                out,
                bytes.len(),
                elapsed_ms
            );
            Ok(())
        }
        Commands::Inspect {
            target,
            params,
            material,
            load_kg,
            load_axis,
            overhang_deg,
            json,
        } => {
            let overrides = parse_param_overrides(&params)?;
            let scene = load_scene_target(&target, &overrides)?;
            let opts = AnalysisOptions {
                material,
                load_kg,
                load_axis,
                overhang_deg,
            };
            let report = kerf_core::analyze_built_scene(&scene, &opts);
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
                );
            } else {
                let c = &report.combined;
                println!("=== Kerf3D Inspection: {} ({}) ===", report.scene_title, report.scene_name);
                println!(
                    "Parts: {} | Triangles: {} | Vertices: {}",
                    report.part_count, c.triangle_count, c.vertex_count
                );
                println!(
                    "Dimensions (mm): {:.2} x {:.2} x {:.2}",
                    c.dimensions_mm[0], c.dimensions_mm[1], c.dimensions_mm[2]
                );
                println!(
                    "Volume: {:.1} mm^3 ({:.2} cm^3) | Surface Area: {:.1} mm^2",
                    c.volume_mm3,
                    c.volume_mm3 * 1e-3,
                    c.surface_area_mm2
                );
                println!(
                    "Watertight: {} | Manifold: {} | Boundary Edges: {} | Non-Manifold: {} | Euler: {}",
                    c.is_watertight,
                    c.is_manifold,
                    c.boundary_edges,
                    c.non_manifold_edges,
                    c.euler_characteristic
                );
                println!(
                    "Overhang (>{:.0} deg): {:.1} mm^2 ({:.1}%) | Needs Supports: {}",
                    c.overhang.threshold_deg,
                    c.overhang.overhang_area_mm2,
                    c.overhang.overhang_ratio_pct,
                    c.overhang.needs_supports
                );
                println!(
                    "Stability: {} | Base Contact: {:.1} mm^2 | Margin: {:.2} mm",
                    if c.stability.is_stable { "STABLE" } else { "UNSTABLE" },
                    c.stability.base_contact_area_mm2,
                    c.stability.stability_margin_mm
                );
                println!(
                    "Material ({}): {:.1} g | {:.2} m filament | ~{:.0} min | ${:.2}",
                    c.material.material_name,
                    c.material.mass_g,
                    c.material.filament_m,
                    c.material.est_print_min,
                    c.material.est_cost_usd
                );
                println!(
                    "Load ({:.1} kg along {}): Peak {:.2} MPa (Yield {:.0} MPa) | SF {:.2} | Deflection {:.2} mm | Verdict: {:?}",
                    c.load.load_kg,
                    c.load.load_axis,
                    c.load.peak_stress_mpa,
                    c.load.yield_mpa,
                    c.load.safety_factor,
                    c.load.est_deflection_mm,
                    c.load.verdict
                );
            }
            Ok(())
        }
        Commands::Bench { iterations, json } => {
            let iters = iterations.max(1);
            let opts = AnalysisOptions::default();
            let empty = HashMap::new();
            let mut rows = Vec::with_capacity(PRESET_IDS.len());

            for &id in PRESET_IDS {
                // Warmup
                let (_r, scene, _p) =
                    kerf_core::build_preset(id, &empty).map_err(|e| e.to_string())?;
                let _ = kerf_core::analyze_built_scene(&scene, &opts);

                let t_build = Instant::now();
                let mut last_scene = scene;
                for _ in 0..iters {
                    let (_r, s, _p) =
                        kerf_core::build_preset(id, &empty).map_err(|e| e.to_string())?;
                    last_scene = s;
                }
                let build_ms = (t_build.elapsed().as_secs_f64() * 1000.0) / iters as f64;

                let t_audit = Instant::now();
                let mut last_report = kerf_core::analyze_built_scene(&last_scene, &opts);
                for _ in 1..iters {
                    last_report = kerf_core::analyze_built_scene(&last_scene, &opts);
                }
                let audit_ms = (t_audit.elapsed().as_secs_f64() * 1000.0) / iters as f64;

                let stl_bytes = kerf_core::export_built_scene(&last_scene, "stl")
                    .map_err(|e| e.to_string())?
                    .len();
                let threemf_bytes = kerf_core::export_built_scene(&last_scene, "3mf")
                    .map_err(|e| e.to_string())?
                    .len();
                let step_bytes = kerf_core::export_built_scene(&last_scene, "step")
                    .map_err(|e| e.to_string())?
                    .len();

                rows.push(BenchRow {
                    preset: id.to_string(),
                    parts: last_scene.parts.len(),
                    triangles: last_report.combined.triangle_count,
                    watertight: last_report.combined.is_watertight,
                    boundary_edges: last_report.combined.boundary_edges,
                    non_manifold_edges: last_report.combined.non_manifold_edges,
                    build_ms,
                    audit_ms,
                    stl_bytes,
                    threemf_bytes,
                    step_bytes,
                });
            }

            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?
                );
            } else {
                println!(
                    "{:<15} {:>5} {:>7} {:>10} {:>9} {:>9} {:>10} {:>10} {:>11}",
                    "PRESET",
                    "PARTS",
                    "TRIS",
                    "WATERTIGHT",
                    "BUILD_MS",
                    "AUDIT_MS",
                    "STL_BYTES",
                    "3MF_BYTES",
                    "STEP_BYTES"
                );
                println!("{}", "-".repeat(96));
                for r in &rows {
                    println!(
                        "{:<15} {:>5} {:>7} {:>10} {:>9.2} {:>9.2} {:>10} {:>10} {:>11}",
                        r.preset,
                        r.parts,
                        r.triangles,
                        if r.watertight { "YES" } else { "NO" },
                        r.build_ms,
                        r.audit_ms,
                        r.stl_bytes,
                        r.threemf_bytes,
                        r.step_bytes
                    );
                }
            }
            Ok(())
        }
        Commands::Mcp => mcp::run_mcp_stdio().map_err(|e| e.to_string()),
        Commands::Studio { host, port, open } => studio::serve_studio(&host, port, open),
    }
}
