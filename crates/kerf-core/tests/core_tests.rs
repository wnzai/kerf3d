use kerf_core::analysis::{analyze_scene, material_by_name, simulate_load, AnalysisOptions, MATERIALS};
use kerf_core::csg::{csg_difference, csg_intersection, csg_union};
use kerf_core::io::{export_scene, import_scene, ExportFormat};
use kerf_core::math::{Mat4, Vec2, Vec3};
use kerf_core::mesh::PartMotion;
use kerf_core::presets::PRESET_IDS;
use kerf_core::primitives;
use kerf_core::recipe::Recipe;
use std::collections::{HashMap, HashSet};

#[test]
fn all_six_presets_are_watertight_and_positive_volume() {
    let empty = HashMap::new();
    let opts = AnalysisOptions::default();

    for &id in PRESET_IDS {
        let (recipe, scene, resolved) =
            kerf_core::build_preset(id, &empty).unwrap_or_else(|e| panic!("preset {id} failed: {e}"));
        assert_eq!(recipe.name, id);
        assert!(!resolved.is_empty(), "preset {id} should have params");
        assert!(!scene.parts.is_empty(), "preset {id} should have parts");

        let report = analyze_scene(&scene, &opts);
        for part_audit in &report.parts {
            assert!(
                part_audit.is_watertight,
                "preset '{id}' part '{}' is NOT watertight: boundary={}, non_manifold={}",
                part_audit.id, part_audit.boundary_edges, part_audit.non_manifold_edges
            );
            assert_eq!(
                part_audit.boundary_edges, 0,
                "preset '{id}' part '{}' boundary edges != 0",
                part_audit.id
            );
            assert_eq!(
                part_audit.non_manifold_edges, 0,
                "preset '{id}' part '{}' non-manifold edges != 0",
                part_audit.id
            );
            assert!(
                part_audit.volume_mm3 > 10.0,
                "preset '{id}' part '{}' volume too small: {}",
                part_audit.id,
                part_audit.volume_mm3
            );
        }

        assert!(
            report.combined.is_watertight,
            "preset '{id}' combined mesh is NOT watertight: boundary={}, non_manifold={}",
            report.combined.boundary_edges, report.combined.non_manifold_edges
        );
        assert_eq!(report.combined.boundary_edges, 0);
        assert_eq!(report.combined.non_manifold_edges, 0);
        assert!(report.combined.volume_mm3 > 100.0);
        assert_eq!(
            report.combined.load.vertex_stress.len(),
            report.combined.vertex_count
        );
        assert!(!report.combined.load.limitations.is_empty());
    }
}

#[test]
fn preset_motion_metadata_and_parameter_overrides() {
    let (_, gear_scene, _) = kerf_core::build_preset("planetary-gear", &HashMap::new()).unwrap();
    assert_eq!(gear_scene.parts.len(), 5);
    for p in &gear_scene.parts {
        assert!(
            matches!(p.motion, Some(PartMotion::Spin { .. })),
            "gear part {} missing spin motion",
            p.id
        );
    }

    let mut big_gear_params = HashMap::new();
    big_gear_params.insert("module_mm".to_string(), 3.0);
    big_gear_params.insert("height_mm".to_string(), 18.0);
    let (_, big_gear_scene, _) = kerf_core::build_preset("planetary-gear", &big_gear_params).unwrap();
    assert!(big_gear_scene.combined_mesh().volume() > gear_scene.combined_mesh().volume() * 2.5);

    let (_, box_scene, _) = kerf_core::build_preset("hinge-box", &HashMap::new()).unwrap();
    assert_eq!(box_scene.parts.len(), 3);
    let lid = box_scene.parts.iter().find(|p| p.id == "lid").unwrap();
    assert!(matches!(lid.motion, Some(PartMotion::Hinge { .. })));
}

#[test]
fn all_primitives_and_transforms_are_watertight() {
    let outer = vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(40.0, 0.0),
        Vec2::new(40.0, 30.0),
        Vec2::new(0.0, 30.0),
    ];
    let hole1 = primitives::circle_2d(12.0, 15.0, 4.0, 16, false);
    let hole2 = primitives::circle_2d(28.0, 15.0, 4.0, 16, false);

    let meshes = vec![
        ("box", primitives::box_mesh(20.0, 15.0, 10.0)),
        ("rounded_box", primitives::rounded_box(24.0, 18.0, 12.0, 3.0, 4)),
        ("hollow_box", primitives::hollow_box(40.0, 30.0, 20.0, 3.0, 3.0)),
        ("cylinder", primitives::cylinder(8.0, 20.0, 24)),
        ("cone_frustum", primitives::cone(10.0, 4.0, 16.0, 24)),
        ("cone_pointed", primitives::cone(10.0, 0.0, 16.0, 24)),
        ("tube", primitives::tube(12.0, 6.0, 20.0, 24)),
        ("sphere", primitives::sphere(10.0, 20, 14)),
        ("torus", primitives::torus(16.0, 4.0, 24, 14)),
        ("prism", primitives::prism(6, 10.0, 12.0)),
        (
            "extrude_with_holes",
            primitives::extrude_polygon(&outer, &[hole1, hole2], 8.0).unwrap(),
        ),
        (
            "spur_gear_ext",
            primitives::spur_gear(14, 2.0, 10.0, 20.0, 4.0, 0.3, false, None, 0.0).unwrap(),
        ),
        (
            "spur_gear_int",
            primitives::spur_gear(28, 2.0, 10.0, 20.0, 0.0, 0.3, true, None, 0.0).unwrap(),
        ),
        ("rib", primitives::rib(30.0, 30.0, 5.0).unwrap()),
        (
            "mirrored_box",
            primitives::box_mesh(10.0, 10.0, 10.0).transform(&Mat4::mirror(Vec3::new(1.0, 0.0, 0.0))),
        ),
    ];

    for (name, mesh) in meshes {
        let topo = mesh.topology_stats();
        assert!(
            topo.is_watertight,
            "primitive '{name}' not watertight: boundary={}, non_manifold={}",
            topo.boundary_edges, topo.non_manifold_edges
        );
        assert!(
            mesh.signed_volume() > 0.0,
            "primitive '{name}' should have positive outward signed volume, got {}",
            mesh.signed_volume()
        );
    }
}

#[test]
fn csg_booleans_produce_watertight_expected_volumes() {
    let a = primitives::box_mesh(20.0, 20.0, 20.0); // V = 8000
    let b = primitives::box_mesh(20.0, 20.0, 20.0).translate(10.0, 0.0, 0.0); // Overlap = 10x20x20 = 4000

    let u = csg_union(&a, &b);
    let d = csg_difference(&a, &b);
    let i = csg_intersection(&a, &b);

    for (label, m, expected_vol) in [
        ("union", &u, 12000.0),
        ("difference", &d, 4000.0),
        ("intersection", &i, 4000.0),
    ] {
        let topo = m.topology_stats();
        assert!(
            topo.is_watertight,
            "CSG {label} not watertight: boundary={}, non_manifold={}",
            topo.boundary_edges, topo.non_manifold_edges
        );
        let vol = m.volume();
        assert!(
            (vol - expected_vol).abs() < 25.0,
            "CSG {label} volume mismatch: got {vol:.2}, expected {expected_vol:.2}"
        );
    }

    // Cylinder subtracted from box (drilled block)
    let block = primitives::box_mesh(30.0, 30.0, 12.0); // V = 10800
    let hole = primitives::cylinder(5.0, 20.0, 24); // cutout V = pi * 25 * 12 ~= 942.5
    let drilled = csg_difference(&block, &hole);
    let topo = drilled.topology_stats();
    assert!(
        topo.is_watertight,
        "drilled block not watertight: boundary={}, non_manifold={}",
        topo.boundary_edges, topo.non_manifold_edges
    );
    let expected = 10800.0 - std::f64::consts::PI * 25.0 * 12.0;
    assert!(
        (drilled.volume() - expected).abs() < 60.0,
        "drilled block volume got {:.1}, expected ~{:.1}",
        drilled.volume(),
        expected
    );
}

#[test]
fn overhang_and_stability_analysis_behave_physically() {
    // 1. Flat cube on z=0..20: 0 overhangs, stable
    let cube = primitives::box_mesh(30.0, 30.0, 20.0).translate(0.0, 0.0, 10.0);
    let opts = AnalysisOptions::default();
    let mat = material_by_name("pla");
    let audit = kerf_core::analysis::analyze_mesh("cube", "Cube", &cube, mat, &opts);
    assert!(audit.overhang.overhang_face_indices.is_empty());
    assert!(!audit.overhang.needs_supports);
    assert!(audit.stability.is_stable);
    assert!(audit.stability.stability_margin_mm > 14.0);

    // 2. Inverted-L overhanging shape: clear downward overhang + tips over when cantilevered far
    let pillar = primitives::box_mesh(10.0, 10.0, 30.0).translate(0.0, 0.0, 15.0);
    let overhang_arm = primitives::box_mesh(60.0, 10.0, 10.0).translate(25.0, 0.0, 34.0);
    let unstable_l = csg_union(&pillar, &overhang_arm);
    let audit_l = kerf_core::analysis::analyze_mesh("l", "Overhang L", &unstable_l, mat, &opts);
    assert!(
        audit_l.overhang.overhang_area_mm2 > 400.0,
        "expected large overhang area, got {}",
        audit_l.overhang.overhang_area_mm2
    );
    assert!(audit_l.overhang.needs_supports);
    assert!(
        !audit_l.stability.is_stable,
        "cantilevered top-heavy L should tip over (margin={})",
        audit_l.stability.stability_margin_mm
    );
    assert!(audit_l.stability.stability_margin_mm < 0.0);
}

#[test]
fn structural_load_solver_scales_monotonically_with_load_and_wall_thickness() {
    let mat = material_by_name("petg");

    // 1. Higher load -> higher stress, lower safety factor, higher deflection
    let (_, bracket_scene, _) = kerf_core::build_preset("shelf-bracket", &HashMap::new()).unwrap();
    let mesh = bracket_scene.combined_mesh();

    let low = simulate_load(&mesh, 3.0, "-z", mat);
    let high = simulate_load(&mesh, 12.0, "-z", mat);

    assert!(high.peak_stress_mpa > low.peak_stress_mpa * 3.5);
    assert!(high.safety_factor < low.safety_factor * 0.30);
    assert!(high.est_deflection_mm > low.est_deflection_mm * 3.5);
    assert!(low.vertex_stress.iter().all(|&v| v.is_finite() && (0.0..=1.0).contains(&v)));

    // 2. Thicker flange & gusset rib -> lower stress & higher safety factor at identical load
    let mut thin_params = HashMap::new();
    thin_params.insert("thickness_mm".to_string(), 4.5);
    thin_params.insert("rib_thickness_mm".to_string(), 3.5);
    let (_, thin_scene, _) = kerf_core::build_preset("shelf-bracket", &thin_params).unwrap();

    let mut thick_params = HashMap::new();
    thick_params.insert("thickness_mm".to_string(), 11.0);
    thick_params.insert("rib_thickness_mm".to_string(), 10.0);
    let (_, thick_scene, _) = kerf_core::build_preset("shelf-bracket", &thick_params).unwrap();

    let sim_thin = simulate_load(&thin_scene.combined_mesh(), 10.0, "-z", mat);
    let sim_thick = simulate_load(&thick_scene.combined_mesh(), 10.0, "-z", mat);

    assert!(
        sim_thick.peak_stress_mpa < sim_thin.peak_stress_mpa * 0.75,
        "thicker bracket should reduce stress: thin={:.2} MPa, thick={:.2} MPa",
        sim_thin.peak_stress_mpa,
        sim_thick.peak_stress_mpa
    );
    assert!(
        sim_thick.safety_factor > sim_thin.safety_factor * 1.3,
        "thicker bracket should raise safety factor: thin={:.2}, thick={:.2}",
        sim_thin.safety_factor,
        sim_thick.safety_factor
    );

    // 3. Verify all 7 materials exist in material library
    assert_eq!(MATERIALS.len(), 7);
    for id in ["pla", "petg", "abs", "asa", "pa12", "tpu", "resin"] {
        assert_eq!(material_by_name(id).id, id);
    }
}

#[test]
fn export_and_round_trip_reimport_stl_obj_3mf_and_validate_step() {
    // Use multi-part planetary-gear to test multi-part preservation across OBJ/3MF/STEP
    let (_, gear_scene, _) = kerf_core::build_preset("planetary-gear", &HashMap::new()).unwrap();
    let orig_vol = gear_scene.combined_mesh().volume();
    let orig_tris = gear_scene.combined_mesh().triangles.len();

    // 1. Binary STL round-trip
    let stl_bytes = export_scene(&gear_scene, ExportFormat::Stl).unwrap();
    assert_eq!(stl_bytes.len(), 84 + orig_tris * 50);
    let stl_scene = import_scene("gear.stl", &stl_bytes).unwrap();
    let stl_mesh = stl_scene.combined_mesh();
    assert_eq!(stl_mesh.triangles.len(), orig_tris);
    assert!(stl_mesh.topology_stats().is_watertight);
    assert!((stl_mesh.volume() - orig_vol).abs() / orig_vol < 1e-3);

    // 2. ASCII STL import check
    let ascii_stl = r#"solid tiny_cube
facet normal 0 0 -1
  outer loop
    vertex 0 0 0
    vertex 10 10 0
    vertex 10 0 0
  endloop
endfacet
facet normal 0 0 -1
  outer loop
    vertex 0 0 0
    vertex 0 10 0
    vertex 10 10 0
  endloop
endfacet
facet normal 0 0 1
  outer loop
    vertex 0 0 10
    vertex 10 0 10
    vertex 10 10 10
  endloop
endfacet
facet normal 0 0 1
  outer loop
    vertex 0 0 10
    vertex 10 10 10
    vertex 0 10 10
  endloop
endfacet
facet normal 0 -1 0
  outer loop
    vertex 0 0 0
    vertex 10 0 0
    vertex 10 0 10
  endloop
endfacet
facet normal 0 -1 0
  outer loop
    vertex 0 0 0
    vertex 10 0 10
    vertex 0 0 10
  endloop
endfacet
facet normal 0 1 0
  outer loop
    vertex 0 10 0
    vertex 0 10 10
    vertex 10 10 10
  endloop
endfacet
facet normal 0 1 0
  outer loop
    vertex 0 10 0
    vertex 10 10 10
    vertex 10 10 0
  endloop
endfacet
facet normal -1 0 0
  outer loop
    vertex 0 0 0
    vertex 0 0 10
    vertex 0 10 10
  endloop
endfacet
facet normal -1 0 0
  outer loop
    vertex 0 0 0
    vertex 0 10 10
    vertex 0 10 0
  endloop
endfacet
facet normal 1 0 0
  outer loop
    vertex 10 0 0
    vertex 10 10 0
    vertex 10 10 10
  endloop
endfacet
facet normal 1 0 0
  outer loop
    vertex 10 0 0
    vertex 10 10 10
    vertex 10 0 10
  endloop
endfacet
endsolid tiny_cube
"#;
    let ascii_scene = import_scene("cube.stl", ascii_stl.as_bytes()).unwrap();
    assert!(ascii_scene.combined_mesh().topology_stats().is_watertight);
    assert!((ascii_scene.combined_mesh().volume() - 1000.0).abs() < 1e-2);

    // 3. OBJ round-trip (multi-part)
    let obj_bytes = export_scene(&gear_scene, ExportFormat::Obj).unwrap();
    let obj_scene = import_scene("gear.obj", &obj_bytes).unwrap();
    assert_eq!(obj_scene.parts.len(), 5);
    assert_eq!(obj_scene.combined_mesh().triangles.len(), orig_tris);
    assert!(obj_scene.combined_mesh().topology_stats().is_watertight);
    assert!((obj_scene.combined_mesh().volume() - orig_vol).abs() / orig_vol < 1e-3);

    // 4. 3MF round-trip (multi-part ZIP + XML)
    let mf_bytes = export_scene(&gear_scene, ExportFormat::ThreeMf).unwrap();
    assert_eq!(&mf_bytes[0..4], b"PK\x03\x04");
    let mf_scene = import_scene("gear.3mf", &mf_bytes).unwrap();
    assert_eq!(mf_scene.parts.len(), 5);
    assert_eq!(mf_scene.combined_mesh().triangles.len(), orig_tris);
    assert!(mf_scene.combined_mesh().topology_stats().is_watertight);
    assert!((mf_scene.combined_mesh().volume() - orig_vol).abs() / orig_vol < 1e-3);

    // 5. ISO 10303-21 STEP export syntax & entity graph validation
    let step_bytes = export_scene(&gear_scene, ExportFormat::Step).unwrap();
    let step_str = std::str::from_utf8(&step_bytes).unwrap();
    assert!(step_str.starts_with("ISO-10303-21;"));
    assert!(step_str.contains("HEADER;"));
    assert!(step_str.contains("FILE_SCHEMA(('AUTOMOTIVE_DESIGN"));
    assert!(step_str.contains("DATA;"));
    assert!(step_str.contains("SI_UNIT(.MILLI.,.METRE.)"));
    assert!(step_str.contains("CLOSED_SHELL("));
    assert!(step_str.contains("FACETED_BREP("));
    assert!(step_str.contains("FACETED_BREP_SHAPE_REPRESENTATION("));
    assert!(step_str.contains("SHAPE_DEFINITION_REPRESENTATION("));
    assert!(step_str.trim_end().ends_with("END-ISO-10303-21;"));

    // Verify every referenced #id in DATA section is defined!
    let mut defined_ids: HashSet<usize> = HashSet::new();
    let mut referenced_ids: HashSet<usize> = HashSet::new();
    let data_section = step_str.split("DATA;").nth(1).unwrap();
    for line in data_section.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('#') {
            continue;
        }
        let Some((lhs, rhs)) = trimmed.split_once('=') else {
            continue;
        };
        let def_id: usize = lhs.trim().trim_start_matches('#').parse().unwrap();
        defined_ids.insert(def_id);
        let bytes = rhs.as_bytes();
        let mut idx = 0;
        while idx < bytes.len() {
            if bytes[idx] == b'#' {
                idx += 1;
                let start = idx;
                while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                    idx += 1;
                }
                if idx > start {
                    let ref_id: usize = rhs[start..idx].parse().unwrap();
                    referenced_ids.insert(ref_id);
                }
            } else {
                idx += 1;
            }
        }
    }
    assert!(defined_ids.len() > 100);
    for ref_id in &referenced_ids {
        assert!(
            defined_ids.contains(ref_id),
            "STEP file references undefined entity #{ref_id}"
        );
    }
}

#[test]
fn custom_recipe_json_and_toml_parse_and_evaluate() {
    let toml_src = r##"
name = "custom-plate"
title = "Custom Drilled Plate"
description = "Test recipe"

[params.len]
default = 40.0
min = 20.0
max = 80.0
step = 2.0
unit = "mm"
label = "Length"

[[parts]]
id = "plate"
name = "Plate"
color = "#112233"

[parts.shape]
op = "difference"

[[parts.shape.children]]
op = "box"
size = ["len", 20.0, 6.0]

[[parts.shape.children]]
op = "cylinder"
radius = 4.0
height = 12.0
segments = 20
"##;
    let recipe = Recipe::from_toml(toml_src).unwrap();
    let json = serde_json::to_string(&recipe).unwrap();
    let recipe_from_json = Recipe::from_json(&json).unwrap();
    let (scene, _) = recipe_from_json.evaluate(&HashMap::new()).unwrap();
    let topo = scene.combined_mesh().topology_stats();
    assert!(topo.is_watertight);
    let expected = 40.0 * 20.0 * 6.0 - std::f64::consts::PI * 16.0 * 6.0;
    assert!((scene.combined_mesh().volume() - expected).abs() < 30.0);
}
