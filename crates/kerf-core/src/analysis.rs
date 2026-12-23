use crate::math::{Vec2, Vec3};
use crate::mesh::{Mesh, Scene, TopologyStats};
use crate::primitives::polygon_signed_area;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct MaterialSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub density_g_cm3: f64,
    pub yield_mpa: f64,
    pub youngs_modulus_gpa: f64,
    pub cost_usd_per_kg: f64,
}

pub const MATERIALS: &[MaterialSpec] = &[
    MaterialSpec {
        id: "pla",
        name: "PLA",
        density_g_cm3: 1.24,
        yield_mpa: 50.0,
        youngs_modulus_gpa: 3.2,
        cost_usd_per_kg: 22.0,
    },
    MaterialSpec {
        id: "petg",
        name: "PETG",
        density_g_cm3: 1.27,
        yield_mpa: 45.0,
        youngs_modulus_gpa: 2.1,
        cost_usd_per_kg: 26.0,
    },
    MaterialSpec {
        id: "abs",
        name: "ABS",
        density_g_cm3: 1.04,
        yield_mpa: 40.0,
        youngs_modulus_gpa: 2.2,
        cost_usd_per_kg: 24.0,
    },
    MaterialSpec {
        id: "asa",
        name: "ASA",
        density_g_cm3: 1.07,
        yield_mpa: 42.0,
        youngs_modulus_gpa: 2.1,
        cost_usd_per_kg: 32.0,
    },
    MaterialSpec {
        id: "pa12",
        name: "PA12 Nylon",
        density_g_cm3: 1.01,
        yield_mpa: 48.0,
        youngs_modulus_gpa: 1.8,
        cost_usd_per_kg: 78.0,
    },
    MaterialSpec {
        id: "tpu",
        name: "TPU 95A",
        density_g_cm3: 1.21,
        yield_mpa: 26.0,
        youngs_modulus_gpa: 0.06,
        cost_usd_per_kg: 36.0,
    },
    MaterialSpec {
        id: "resin",
        name: "Tough SLA Resin",
        density_g_cm3: 1.18,
        yield_mpa: 55.0,
        youngs_modulus_gpa: 2.4,
        cost_usd_per_kg: 48.0,
    },
];

pub fn material_by_name(name: &str) -> MaterialSpec {
    let key = name.trim().to_ascii_lowercase();
    MATERIALS
        .iter()
        .find(|m| m.id == key)
        .copied()
        .unwrap_or(MATERIALS[0])
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisOptions {
    #[serde(default = "default_material_name")]
    pub material: String,
    #[serde(default = "default_load_kg")]
    pub load_kg: f64,
    #[serde(default = "default_load_axis")]
    pub load_axis: String,
    #[serde(default = "default_overhang_deg")]
    pub overhang_deg: f64,
}

fn default_material_name() -> String {
    "pla".to_string()
}
fn default_load_kg() -> f64 {
    5.0
}
fn default_load_axis() -> String {
    "-z".to_string()
}
fn default_overhang_deg() -> f64 {
    45.0
}

impl Default for AnalysisOptions {
    fn default() -> Self {
        Self {
            material: default_material_name(),
            load_kg: default_load_kg(),
            load_axis: default_load_axis(),
            overhang_deg: default_overhang_deg(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverhangReport {
    pub threshold_deg: f64,
    pub overhang_face_indices: Vec<u32>,
    pub overhang_area_mm2: f64,
    pub overhang_ratio_pct: f64,
    pub needs_supports: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StabilityReport {
    pub base_contact_area_mm2: f64,
    pub footprint_hull_xy: Vec<[f64; 2]>,
    pub stability_margin_mm: f64,
    pub is_stable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialEstimate {
    pub material_id: String,
    pub material_name: String,
    pub density_g_cm3: f64,
    pub yield_mpa: f64,
    pub youngs_modulus_gpa: f64,
    pub mass_g: f64,
    pub filament_m: f64,
    pub est_print_min: f64,
    pub est_cost_usd: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum LoadVerdict {
    Pass,
    Warn,
    Fail,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SliceMetric {
    pub station_mm: f64,
    pub area_mm2: f64,
    pub second_moment_mm4: f64,
    pub bending_moment_n_mm: f64,
    pub von_mises_mpa: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadSimulation {
    pub load_kg: f64,
    pub load_n: f64,
    pub load_axis: String,
    pub span_axis: String,
    pub span_mm: f64,
    pub material_id: String,
    pub peak_stress_mpa: f64,
    pub yield_mpa: f64,
    pub safety_factor: f64,
    pub est_deflection_mm: f64,
    pub verdict: LoadVerdict,
    pub vertex_stress: Vec<f32>,
    pub slices: Vec<SliceMetric>,
    pub limitations: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeshAudit {
    pub id: String,
    pub name: String,
    pub triangle_count: usize,
    pub vertex_count: usize,
    pub bbox_min: [f64; 3],
    pub bbox_max: [f64; 3],
    pub dimensions_mm: [f64; 3],
    pub volume_mm3: f64,
    pub surface_area_mm2: f64,
    pub center_of_mass_mm: [f64; 3],
    pub boundary_edges: usize,
    pub non_manifold_edges: usize,
    pub euler_characteristic: i64,
    pub is_watertight: bool,
    pub is_manifold: bool,
    pub overhang: OverhangReport,
    pub stability: StabilityReport,
    pub material: MaterialEstimate,
    pub load: LoadSimulation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneAnalysis {
    pub scene_name: String,
    pub scene_title: String,
    pub part_count: usize,
    pub parts: Vec<MeshAudit>,
    pub combined: MeshAudit,
}

pub fn analyze_scene(scene: &Scene, options: &AnalysisOptions) -> SceneAnalysis {
    let mat = material_by_name(&options.material);
    let mut part_audits = Vec::with_capacity(scene.parts.len());

    for part in &scene.parts {
        let part_mat = if options.material.is_empty() {
            material_by_name(&part.material)
        } else {
            mat
        };
        part_audits.push(analyze_mesh(
            &part.id,
            &part.name,
            &part.mesh,
            part_mat,
            options,
        ));
    }

    let combined_mesh = scene.combined_mesh();
    let combined = analyze_mesh("combined", &scene.title, &combined_mesh, mat, options);

    SceneAnalysis {
        scene_name: scene.name.clone(),
        scene_title: scene.title.clone(),
        part_count: scene.parts.len(),
        parts: part_audits,
        combined,
    }
}

pub fn analyze_mesh(
    id: &str,
    name: &str,
    mesh: &Mesh,
    mat: MaterialSpec,
    options: &AnalysisOptions,
) -> MeshAudit {
    let aabb = mesh.aabb();
    let dims = aabb.size();
    let volume_mm3 = mesh.volume();
    let surface_area_mm2 = mesh.surface_area();
    let com = mesh.center_of_mass();
    let topo: TopologyStats = mesh.topology_stats();

    let overhang = analyze_overhangs(mesh, aabb.min.z, surface_area_mm2, options.overhang_deg);
    let stability = analyze_stability(mesh, aabb.min.z, com);
    let material = estimate_material(volume_mm3, surface_area_mm2, dims.z, mat);
    let load = simulate_load(mesh, options.load_kg, &options.load_axis, mat);

    MeshAudit {
        id: id.to_string(),
        name: name.to_string(),
        triangle_count: mesh.triangles.len(),
        vertex_count: mesh.vertices.len(),
        bbox_min: aabb.min.to_array(),
        bbox_max: aabb.max.to_array(),
        dimensions_mm: dims.to_array(),
        volume_mm3,
        surface_area_mm2,
        center_of_mass_mm: com.to_array(),
        boundary_edges: topo.boundary_edges,
        non_manifold_edges: topo.non_manifold_edges,
        euler_characteristic: topo.euler_characteristic,
        is_watertight: topo.is_watertight,
        is_manifold: topo.is_manifold,
        overhang,
        stability,
        material,
        load,
    }
}

pub fn analyze_overhangs(
    mesh: &Mesh,
    min_z: f64,
    total_area: f64,
    threshold_deg: f64,
) -> OverhangReport {
    let deg = threshold_deg.clamp(5.0, 85.0);
    // Overhang angle measured from vertical: vertical=0 deg (nz=0), ceiling=90 deg (nz=-1).
    let nz_limit = -(deg.to_radians().sin());
    let bed_tol = min_z + 0.35;

    let mut indices = Vec::new();
    let mut overhang_area = 0.0;

    for (fi, &tri) in mesh.triangles.iter().enumerate() {
        let a = mesh.vertices[tri[0] as usize];
        let b = mesh.vertices[tri[1] as usize];
        let c = mesh.vertices[tri[2] as usize];
        let max_v_z = a.z.max(b.z).max(c.z);
        if max_v_z <= bed_tol {
            // Resting on build plate
            continue;
        }
        let cross = (b - a).cross(c - a);
        let len = cross.length();
        if len < 1e-10 {
            continue;
        }
        let nz = cross.z / len;
        if nz < nz_limit - 1e-4 {
            indices.push(fi as u32);
            overhang_area += 0.5 * len;
        }
    }

    let ratio_pct = if total_area > 1e-6 {
        (overhang_area / total_area) * 100.0
    } else {
        0.0
    };
    let needs_supports = overhang_area > 25.0 || ratio_pct > 2.5;

    OverhangReport {
        threshold_deg: deg,
        overhang_face_indices: indices,
        overhang_area_mm2: overhang_area,
        overhang_ratio_pct: ratio_pct,
        needs_supports,
    }
}

pub fn analyze_stability(mesh: &Mesh, min_z: f64, com: Vec3) -> StabilityReport {
    let z_cut = min_z + 0.35;
    let mut base_pts: Vec<Vec2> = mesh
        .vertices
        .iter()
        .filter(|v| v.z <= z_cut)
        .map(|v| Vec2::new(v.x, v.y))
        .collect();

    // Compute exact bed-contact face area from downward faces resting on z <= z_cut
    let mut contact_area = 0.0;
    for &tri in &mesh.triangles {
        let a = mesh.vertices[tri[0] as usize];
        let b = mesh.vertices[tri[1] as usize];
        let c = mesh.vertices[tri[2] as usize];
        if a.z <= z_cut && b.z <= z_cut && c.z <= z_cut {
            let n = (b - a).cross(c - a);
            if n.z < 0.0 {
                contact_area += 0.5 * n.length();
            }
        }
    }

    let hull = convex_hull_2d(&mut base_pts);
    if contact_area < 1e-6 && hull.len() >= 3 {
        contact_area = polygon_signed_area(&hull).abs();
    }

    let com_xy = Vec2::new(com.x, com.y);
    let margin = if hull.len() >= 3 {
        let mut min_signed = f64::INFINITY;
        for i in 0..hull.len() {
            let a = hull[i];
            let b = hull[(i + 1) % hull.len()];
            let edge = b - a;
            let elen = edge.length();
            if elen > 1e-9 {
                let d = edge.cross(com_xy - a) / elen;
                if d < min_signed {
                    min_signed = d;
                }
            }
        }
        min_signed
    } else {
        -1.0
    };

    StabilityReport {
        base_contact_area_mm2: contact_area,
        footprint_hull_xy: hull.iter().map(|p| [p.x, p.y]).collect(),
        stability_margin_mm: margin,
        is_stable: hull.len() >= 3 && margin >= 0.0 && contact_area > 1.0,
    }
}

/// Andrew's monotone chain 2D convex hull (CCW).
fn convex_hull_2d(pts: &mut [Vec2]) -> Vec<Vec2> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    pts.sort_by(|a, b| a.x.total_cmp(&b.x).then_with(|| a.y.total_cmp(&b.y)));

    let mut dedup: Vec<Vec2> = Vec::with_capacity(pts.len());
    for &p in pts.iter() {
        if let Some(&last) = dedup.last() {
            if last.dist(p) < 1e-6 {
                continue;
            }
        }
        dedup.push(p);
    }
    if dedup.len() < 3 {
        return dedup;
    }

    let mut lower: Vec<Vec2> = Vec::new();
    for &p in &dedup {
        while lower.len() >= 2 {
            let a = lower[lower.len() - 2];
            let b = lower[lower.len() - 1];
            if (b - a).cross(p - a) <= 1e-9 {
                lower.pop();
            } else {
                break;
            }
        }
        lower.push(p);
    }

    let mut upper: Vec<Vec2> = Vec::new();
    for &p in dedup.iter().rev() {
        while upper.len() >= 2 {
            let a = upper[upper.len() - 2];
            let b = upper[upper.len() - 1];
            if (b - a).cross(p - a) <= 1e-9 {
                upper.pop();
            } else {
                break;
            }
        }
        upper.push(p);
    }

    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

fn estimate_material(
    volume_mm3: f64,
    surface_area_mm2: f64,
    height_mm: f64,
    mat: MaterialSpec,
) -> MaterialEstimate {
    let vol_cm3 = volume_mm3 * 1e-3;
    let mass_g = vol_cm3 * mat.density_g_cm3;
    // 1.75 mm filament cross-section area = pi * (0.875)^2 mm^2
    let filament_area_mm2 = PI * 0.875 * 0.875;
    let filament_m = (volume_mm3 / filament_area_mm2) / 1000.0;

    // Practical FDM time model: ~8.5 mm^3/s volumetric extrusion + perimeter/travel + layer change
    let extrusion_sec = volume_mm3 / 8.5;
    let perimeter_sec = surface_area_mm2 / 14.0;
    let layers = (height_mm / 0.2).max(1.0);
    let layer_sec = layers * 1.2;
    let est_print_min = (extrusion_sec + perimeter_sec * 0.25 + layer_sec) / 60.0;
    let est_cost_usd = (mass_g / 1000.0) * mat.cost_usd_per_kg;

    MaterialEstimate {
        material_id: mat.id.to_string(),
        material_name: mat.name.to_string(),
        density_g_cm3: mat.density_g_cm3,
        yield_mpa: mat.yield_mpa,
        youngs_modulus_gpa: mat.youngs_modulus_gpa,
        mass_g,
        filament_m,
        est_print_min,
        est_cost_usd,
    }
}

fn parse_axis(axis: &str) -> (Vec3, &'static str) {
    match axis.trim().to_ascii_lowercase().as_str() {
        "+x" | "x" => (Vec3::new(1.0, 0.0, 0.0), "+x"),
        "-x" => (Vec3::new(-1.0, 0.0, 0.0), "-x"),
        "+y" | "y" => (Vec3::new(0.0, 1.0, 0.0), "+y"),
        "-y" => (Vec3::new(0.0, -1.0, 0.0), "-y"),
        "+z" | "z" => (Vec3::new(0.0, 0.0, 1.0), "+z"),
        _ => (Vec3::new(0.0, 0.0, -1.0), "-z"),
    }
}

#[derive(Debug, Clone, Copy)]
struct SliceSection {
    s: f64,
    area: f64,
    cv: f64,
    i_bend: f64,
    c_max: f64,
}

/// Computes exact cross-section properties at plane `span · p = s` using Green's theorem on
/// oriented mesh-plane intersection segments.
fn slice_cross_section(
    mesh: &Mesh,
    span_axis: Vec3,
    width_axis: Vec3,
    load_axis: Vec3,
    s: f64,
) -> Option<SliceSection> {
    let mut area2 = 0.0;
    let mut sv6 = 0.0;
    let mut iv12 = 0.0;
    let mut v_min = f64::INFINITY;
    let mut v_max = f64::NEG_INFINITY;
    let mut seg_count = 0usize;

    for &[i0, i1, i2] in &mesh.triangles {
        let p = [
            mesh.vertices[i0 as usize],
            mesh.vertices[i1 as usize],
            mesh.vertices[i2 as usize],
        ];
        let d = [
            p[0].dot(span_axis) - s,
            p[1].dot(span_axis) - s,
            p[2].dot(span_axis) - s,
        ];

        // Collect intersections along edges crossing d = 0
        let mut pts = [Vec3::ZERO; 2];
        let mut cnt = 0usize;
        for e in 0..3 {
            let j = (e + 1) % 3;
            let da = d[e];
            let db = d[j];
            if (da < 0.0 && db >= 0.0) || (da >= 0.0 && db < 0.0) {
                let denom = db - da;
                if denom.abs() > 1e-12 && cnt < 2 {
                    let t = (-da / denom).clamp(0.0, 1.0);
                    pts[cnt] = p[e].lerp(p[j], t);
                    cnt += 1;
                }
            }
        }
        if cnt != 2 {
            continue;
        }

        let n = (p[1] - p[0]).cross(p[2] - p[0]);
        if n.length_sq() < 1e-14 {
            continue;
        }
        // Desired CCW boundary tangent in (width_axis, load_axis) plane keeps interior on left:
        // t_dir = span_axis x outward_normal
        let desired_dir = span_axis.cross(n);
        let seg_vec = pts[1] - pts[0];
        let (q0, q1) = if seg_vec.dot(desired_dir) >= 0.0 {
            (pts[0], pts[1])
        } else {
            (pts[1], pts[0])
        };

        let u0 = q0.dot(width_axis);
        let v0 = q0.dot(load_axis);
        let u1 = q1.dot(width_axis);
        let v1 = q1.dot(load_axis);

        let cross = u0 * v1 - u1 * v0;
        area2 += cross;
        sv6 += (v0 + v1) * cross;
        iv12 += (v0 * v0 + v0 * v1 + v1 * v1) * cross;
        v_min = v_min.min(v0).min(v1);
        v_max = v_max.max(v0).max(v1);
        seg_count += 1;
    }

    if seg_count < 3 {
        return None;
    }
    let area = (area2 * 0.5).abs();
    if area < 1e-4 {
        return None;
    }
    let sign = if area2 >= 0.0 { 1.0 } else { -1.0 };
    let cv = (sign * sv6) / (6.0 * area);
    let i_origin = (sign * iv12) / 12.0;
    let i_bend = (i_origin - area * cv * cv).max(1e-4);
    let c_max = (v_max - cv).abs().max((v_min - cv).abs()).max(1e-3);

    Some(SliceSection {
        s,
        area,
        cv,
        i_bend,
        c_max,
    })
}

/// Analytical cantilevered beam & cross-section structural load solver.
pub fn simulate_load(
    mesh: &Mesh,
    load_kg: f64,
    axis_str: &str,
    mat: MaterialSpec,
) -> LoadSimulation {
    let (load_dir, load_label) = parse_axis(axis_str);
    let load_kg = load_kg.max(0.0);
    let load_n = load_kg * 9.80665;
    let limitations = "Analytical Euler-Bernoulli beam & Green's-theorem cross-section model assuming isotropic homogeneous material and cantilevered tip load; does not capture FDM layer-line anisotropy, infill porosity, fastener stress concentrations, or nonlinear plastic yielding.".to_string();

    if mesh.vertices.is_empty() || mesh.triangles.is_empty() {
        return LoadSimulation {
            load_kg,
            load_n,
            load_axis: load_label.to_string(),
            span_axis: "x".to_string(),
            span_mm: 0.0,
            material_id: mat.id.to_string(),
            peak_stress_mpa: 0.0,
            yield_mpa: mat.yield_mpa,
            safety_factor: 999.0,
            est_deflection_mm: 0.0,
            verdict: LoadVerdict::Pass,
            vertex_stress: vec![],
            slices: vec![],
            limitations,
        };
    }

    let aabb = mesh.aabb();
    let dims = aabb.size();

    // Pick primary structural span axis orthogonal to load_dir (longest transverse dimension)
    let (span_axis, span_label) = if load_dir.x.abs() > 0.5 {
        if dims.y >= dims.z {
            (Vec3::new(0.0, 1.0, 0.0), "y")
        } else {
            (Vec3::new(0.0, 0.0, 1.0), "z")
        }
    } else if load_dir.y.abs() > 0.5 {
        if dims.x >= dims.z {
            (Vec3::new(1.0, 0.0, 0.0), "x")
        } else {
            (Vec3::new(0.0, 0.0, 1.0), "z")
        }
    } else if dims.x >= dims.y {
        (Vec3::new(1.0, 0.0, 0.0), "x")
    } else {
        (Vec3::new(0.0, 1.0, 0.0), "y")
    };

    let width_axis = span_axis.cross(load_dir).normalize_or_zero();

    let mut s_min = f64::INFINITY;
    let mut s_max = f64::NEG_INFINITY;
    for &v in &mesh.vertices {
        let s = v.dot(span_axis);
        s_min = s_min.min(s);
        s_max = s_max.max(s);
    }
    let span_mm = (s_max - s_min).max(1.0);

    // Slice mesh across structural span
    let n_slices = 28usize;
    let mut raw_sections = Vec::with_capacity(n_slices);
    for i in 0..n_slices {
        let frac = 0.04 + 0.92 * (i as f64) / ((n_slices - 1) as f64);
        let s = s_min + frac * span_mm;
        if let Some(sec) = slice_cross_section(mesh, span_axis, width_axis, load_dir, s) {
            raw_sections.push(sec);
        }
    }

    if raw_sections.is_empty() {
        // Fallback rectangular approximation from bounding box
        let w = dims.dot(Vec3::new(
            width_axis.x.abs(),
            width_axis.y.abs(),
            width_axis.z.abs(),
        )).max(1.0);
        let h = dims.dot(Vec3::new(
            load_dir.x.abs(),
            load_dir.y.abs(),
            load_dir.z.abs(),
        )).max(1.0);
        let a = w * h;
        let ib = w * h * h * h / 12.0;
        let cv = mesh.aabb().center().dot(load_dir);
        for i in 0..n_slices {
            let frac = 0.04 + 0.92 * (i as f64) / ((n_slices - 1) as f64);
            raw_sections.push(SliceSection {
                s: s_min + frac * span_mm,
                area: a,
                cv,
                i_bend: ib,
                c_max: h * 0.5,
            });
        }
    }

    // Decide fixed support end vs loaded free tip: larger average area quarter is the mount/root
    let q = (raw_sections.len() / 4).max(1);
    let left_avg_area: f64 = raw_sections[..q].iter().map(|c| c.area).sum::<f64>() / q as f64;
    let right_avg_area: f64 =
        raw_sections[raw_sections.len() - q..].iter().map(|c| c.area).sum::<f64>() / q as f64;
    let tip_at_max = left_avg_area >= right_avg_area * 0.95;
    let s_tip = if tip_at_max { s_max } else { s_min };

    // Median area filter to ignore degenerate needle tips at extreme ends
    let mut areas_sorted: Vec<f64> = raw_sections.iter().map(|c| c.area).collect();
    areas_sorted.sort_by(|a, b| a.total_cmp(b));
    let median_area = areas_sorted[areas_sorted.len() / 2].max(1.0);
    let min_valid_area = median_area * 0.08;

    let mut slices = Vec::with_capacity(raw_sections.len());
    let mut peak_stress_mpa = 0.0f64;

    // Integrate deflection via virtual work: delta = integral M(s) * lever(s) / (E * I(s)) ds
    let e_mpa = (mat.youngs_modulus_gpa * 1000.0).max(10.0);
    let mut deflection_mm = 0.0f64;
    let mut prev_s: Option<f64> = None;
    let mut prev_integrand = 0.0f64;

    // Store per-slice stress components for vertex heatmap interpolation
    let mut slice_stress_data: Vec<(f64, f64, f64, f64, f64)> = Vec::with_capacity(raw_sections.len());

    for sec in &raw_sections {
        let lever = (s_tip - sec.s).abs();
        let moment = load_n * lever;
        let eff_area = sec.area.max(min_valid_area);
        let eff_i = if sec.area >= min_valid_area {
            sec.i_bend
        } else {
            sec.i_bend.max(min_valid_area * sec.c_max * sec.c_max * 0.25)
        };
        let sigma_b = if eff_i > 1e-6 {
            (moment * sec.c_max) / eff_i
        } else {
            0.0
        };
        let tau = 1.5 * load_n / eff_area;
        let sigma_ax = load_n / eff_area;
        let vm = (sigma_b * sigma_b + 3.0 * tau * tau).sqrt().max(sigma_ax);

        if sec.area >= min_valid_area && vm > peak_stress_mpa {
            peak_stress_mpa = vm;
        }

        let integrand = (moment * lever) / (e_mpa * eff_i.max(1e-3));
        if let Some(ps) = prev_s {
            let ds = (sec.s - ps).abs();
            deflection_mm += 0.5 * (prev_integrand + integrand) * ds;
        }
        prev_s = Some(sec.s);
        prev_integrand = integrand;

        slice_stress_data.push((sec.s, sec.cv, sec.c_max, sigma_b, tau));
        slices.push(SliceMetric {
            station_mm: sec.s,
            area_mm2: sec.area,
            second_moment_mm4: sec.i_bend,
            bending_moment_n_mm: moment,
            von_mises_mpa: vm,
        });
    }

    let safety_factor = if peak_stress_mpa > 1e-6 {
        mat.yield_mpa / peak_stress_mpa
    } else {
        999.0
    };
    let verdict = if safety_factor >= 2.0 {
        LoadVerdict::Pass
    } else if safety_factor >= 1.2 {
        LoadVerdict::Warn
    } else {
        LoadVerdict::Fail
    };

    // Per-vertex normalized stress heatmap [0.0..1.0]
    let norm_denom = peak_stress_mpa.max(1e-6);
    let mut vertex_stress = Vec::with_capacity(mesh.vertices.len());
    for &v in &mesh.vertices {
        let s = v.dot(span_axis);
        let vc = v.dot(load_dir);
        let (cv, c_max, sb, tau) = interpolate_slice(&slice_stress_data, s);
        let fiber_frac = ((vc - cv).abs() / c_max.max(1e-3)).clamp(0.0, 1.0);
        let local_sb = sb * fiber_frac;
        let local_vm = (local_sb * local_sb + 3.0 * tau * tau).sqrt();
        let norm = (local_vm / norm_denom).clamp(0.0, 1.0) as f32;
        vertex_stress.push(norm);
    }

    LoadSimulation {
        load_kg,
        load_n,
        load_axis: load_label.to_string(),
        span_axis: span_label.to_string(),
        span_mm,
        material_id: mat.id.to_string(),
        peak_stress_mpa,
        yield_mpa: mat.yield_mpa,
        safety_factor,
        est_deflection_mm: deflection_mm,
        verdict,
        vertex_stress,
        slices,
        limitations,
    }
}

fn interpolate_slice(data: &[(f64, f64, f64, f64, f64)], s: f64) -> (f64, f64, f64, f64) {
    if data.is_empty() {
        return (0.0, 1.0, 0.0, 0.0);
    }
    if s <= data[0].0 {
        let d = data[0];
        return (d.1, d.2, d.3, d.4);
    }
    let last = data[data.len() - 1];
    if s >= last.0 {
        return (last.1, last.2, last.3, last.4);
    }
    for w in data.windows(2) {
        let a = w[0];
        let b = w[1];
        if s >= a.0 && s <= b.0 {
            let t = if (b.0 - a.0).abs() > 1e-9 {
                (s - a.0) / (b.0 - a.0)
            } else {
                0.0
            };
            return (
                a.1 + (b.1 - a.1) * t,
                a.2 + (b.2 - a.2) * t,
                a.3 + (b.3 - a.3) * t,
                a.4 + (b.4 - a.4) * t,
            );
        }
    }
    (last.1, last.2, last.3, last.4)
}
