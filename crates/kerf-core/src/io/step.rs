use crate::mesh::Scene;
use std::fmt::Write;

fn step_escape(s: &str) -> String {
    s.replace('\'', "''")
}

fn fmt_step_num(v: f64) -> String {
    let clean = if v.abs() < 1e-10 { 0.0 } else { v };
    let mut s = format!("{clean:.6}");
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.push('0');
    }
    s
}

/// Exports a valid ISO 10303-21 AP214 ASCII STEP file containing `FACETED_BREP` + `CLOSED_SHELL`
/// solid entities for every part in the scene (millimeter units).
pub fn export_step(scene: &Scene) -> String {
    let mut out = String::with_capacity(16384);
    let safe_name = step_escape(&scene.name);

    // ISO 10303-21 HEADER
    let _ = writeln!(out, "ISO-10303-21;");
    let _ = writeln!(out, "HEADER;");
    let _ = writeln!(
        out,
        "FILE_DESCRIPTION(('Kerf3D Parametric CAD Export - {safe_name}'),'2;1');"
    );
    let _ = writeln!(
        out,
        "FILE_NAME('{safe_name}.step','2026-01-01T00:00:00',('Kerf3D'),('Kerf3D'),'Kerf3D Pure-Rust STEP Exporter','Kerf3D','');"
    );
    let _ = writeln!(
        out,
        "FILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));"
    );
    let _ = writeln!(out, "ENDSEC;");
    let _ = writeln!(out, "DATA;");

    // Standard AP214 product & millimeter unit context (#1..#17)
    let _ = writeln!(out, "#1 = APPLICATION_CONTEXT('automotive design');");
    let _ = writeln!(
        out,
        "#2 = APPLICATION_PROTOCOL_DEFINITION('international standard','automotive_design',2000,#1);"
    );
    let _ = writeln!(out, "#3 = PRODUCT_CONTEXT('',#1,'mechanical');");
    let _ = writeln!(
        out,
        "#4 = PRODUCT('{safe_name}','{safe_name}','',(#3));"
    );
    let _ = writeln!(out, "#5 = PRODUCT_DEFINITION_FORMATION('','',#4);");
    let _ = writeln!(
        out,
        "#6 = PRODUCT_DEFINITION_CONTEXT('part definition',#1,'design');"
    );
    let _ = writeln!(out, "#7 = PRODUCT_DEFINITION('design','',#5,#6);");
    let _ = writeln!(out, "#8 = PRODUCT_DEFINITION_SHAPE('','',#7);");
    let _ = writeln!(
        out,
        "#9 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );"
    );
    let _ = writeln!(
        out,
        "#10 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );"
    );
    let _ = writeln!(
        out,
        "#11 = ( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() );"
    );
    let _ = writeln!(
        out,
        "#12 = UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-05),#9,'distance_accuracy_value','confusion accuracy');"
    );
    let _ = writeln!(
        out,
        "#13 = ( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#12)) GLOBAL_UNIT_ASSIGNED_CONTEXT((#9,#10,#11)) REPRESENTATION_CONTEXT('Context #1','3D Context with UNIT and UNCERTAINTY') );"
    );
    let _ = writeln!(out, "#14 = CARTESIAN_POINT('Origin',(0.0,0.0,0.0));");
    let _ = writeln!(out, "#15 = DIRECTION('Axis',(0.0,0.0,1.0));");
    let _ = writeln!(out, "#16 = DIRECTION('RefDir',(1.0,0.0,0.0));");
    let _ = writeln!(out, "#17 = AXIS2_PLACEMENT_3D('Placement',#14,#15,#16);");

    let mut next_id = 18usize;
    let mut brep_ids = Vec::with_capacity(scene.parts.len());

    for part in &scene.parts {
        let pname = step_escape(&part.name);
        let mesh = &part.mesh;
        if mesh.triangles.is_empty() {
            continue;
        }

        // Emit shared CARTESIAN_POINT entities for this part
        let mut pt_ids = Vec::with_capacity(mesh.vertices.len());
        for &v in &mesh.vertices {
            let id = next_id;
            next_id += 1;
            let _ = writeln!(
                out,
                "#{id} = CARTESIAN_POINT('',({},{},{}));",
                fmt_step_num(v.x),
                fmt_step_num(v.y),
                fmt_step_num(v.z)
            );
            pt_ids.push(id);
        }

        // Emit POLY_LOOP, FACE_OUTER_BOUND, FACE per triangle
        let mut face_ids = Vec::with_capacity(mesh.triangles.len());
        for &[a, b, c] in &mesh.triangles {
            let p0 = pt_ids[a as usize];
            let p1 = pt_ids[b as usize];
            let p2 = pt_ids[c as usize];

            let loop_id = next_id;
            let bound_id = next_id + 1;
            let face_id = next_id + 2;
            next_id += 3;

            let _ = writeln!(out, "#{loop_id} = POLY_LOOP('',(#{p0},#{p1},#{p2}));");
            let _ = writeln!(
                out,
                "#{bound_id} = FACE_OUTER_BOUND('',#{loop_id},.T.);"
            );
            let _ = writeln!(out, "#{face_id} = FACE('',(#{bound_id}));");
            face_ids.push(face_id);
        }

        let shell_id = next_id;
        let brep_id = next_id + 1;
        next_id += 2;

        let face_list: String = face_ids
            .iter()
            .map(|id| format!("#{id}"))
            .collect::<Vec<_>>()
            .join(",");
        let _ = writeln!(out, "#{shell_id} = CLOSED_SHELL('{pname}',({face_list}));");
        let _ = writeln!(out, "#{brep_id} = FACETED_BREP('{pname}',#{shell_id});");
        brep_ids.push(brep_id);
    }

    let rep_id = next_id;
    let sdr_id = next_id + 1;

    let mut rep_items = vec!["#17".to_string()];
    for bid in &brep_ids {
        rep_items.push(format!("#{bid}"));
    }
    let _ = writeln!(
        out,
        "#{rep_id} = FACETED_BREP_SHAPE_REPRESENTATION('{safe_name}',({}),#13);",
        rep_items.join(",")
    );
    let _ = writeln!(
        out,
        "#{sdr_id} = SHAPE_DEFINITION_REPRESENTATION(#8,#{rep_id});"
    );
    let _ = writeln!(out, "ENDSEC;");
    let _ = writeln!(out, "END-ISO-10303-21;");

    out
}
