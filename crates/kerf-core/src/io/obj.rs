use crate::error::{KerfError, Result};
use crate::math::Vec3;
use crate::mesh::{Mesh, Scene, ScenePart};
use std::fmt::Write;

const PALETTE: &[&str] = &[
    "#E06D3B", "#457B9D", "#2A9D8F", "#E9C46A", "#3D5A80", "#F4A261",
];

pub fn export_obj(scene: &Scene) -> String {
    let mut out = String::with_capacity(4096);
    let _ = writeln!(out, "# Kerf3D Wavefront OBJ Export");
    let _ = writeln!(out, "# Scene: {} (units: {})", scene.name, scene.units);

    let mut vert_offset = 1usize;
    for part in &scene.parts {
        let safe_name: String = part
            .id
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
            .collect();
        let _ = writeln!(out, "\no {safe_name}");
        for &v in &part.mesh.vertices {
            let _ = writeln!(out, "v {:.6} {:.6} {:.6}", v.x, v.y, v.z);
        }
        for &[a, b, c] in &part.mesh.triangles {
            let _ = writeln!(
                out,
                "f {} {} {}",
                a as usize + vert_offset,
                b as usize + vert_offset,
                c as usize + vert_offset
            );
        }
        vert_offset += part.mesh.vertices.len();
    }
    out
}

pub fn import_obj(filename: &str, bytes: &[u8]) -> Result<Scene> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| KerfError::Import("OBJ file is not valid UTF-8".into()))?;

    let mut global_verts: Vec<Vec3> = Vec::new();
    let mut groups: Vec<(String, Vec<[usize; 3]>)> = Vec::new();
    let mut current_name = "part_1".to_string();
    let mut current_tris: Vec<[usize; 3]> = Vec::new();

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(tag) = parts.next() else {
            continue;
        };
        match tag {
            "v" => {
                let x: f64 = parts
                    .next()
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| KerfError::Import(format!("invalid OBJ vertex: {line}")))?;
                let y: f64 = parts
                    .next()
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| KerfError::Import(format!("invalid OBJ vertex: {line}")))?;
                let z: f64 = parts
                    .next()
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| KerfError::Import(format!("invalid OBJ vertex: {line}")))?;
                global_verts.push(Vec3::new(x, y, z));
            }
            "o" | "g" => {
                if !current_tris.is_empty() {
                    groups.push((current_name.clone(), std::mem::take(&mut current_tris)));
                }
                let next_name = parts.collect::<Vec<_>>().join("_");
                if !next_name.is_empty() {
                    current_name = next_name;
                }
            }
            "f" => {
                let mut face_indices: Vec<usize> = Vec::new();
                for token in parts {
                    let idx_str = token.split('/').next().unwrap_or("");
                    let raw_idx: isize = idx_str
                        .parse()
                        .map_err(|_| KerfError::Import(format!("invalid OBJ face: {line}")))?;
                    let v_idx = if raw_idx > 0 {
                        (raw_idx - 1) as usize
                    } else if raw_idx < 0 {
                        let resolved = global_verts.len() as isize + raw_idx;
                        if resolved < 0 {
                            return Err(KerfError::Import(format!(
                                "OBJ negative vertex index out of range: {line}"
                            )));
                        }
                        resolved as usize
                    } else {
                        return Err(KerfError::Import("OBJ vertex index 0 is invalid".into()));
                    };
                    if v_idx >= global_verts.len() {
                        return Err(KerfError::Import(format!(
                            "OBJ vertex index {} out of bounds ({})",
                            v_idx + 1,
                            global_verts.len()
                        )));
                    }
                    face_indices.push(v_idx);
                }
                if face_indices.len() >= 3 {
                    for i in 2..face_indices.len() {
                        current_tris.push([face_indices[0], face_indices[i - 1], face_indices[i]]);
                    }
                }
            }
            _ => {}
        }
    }

    if !current_tris.is_empty() {
        groups.push((current_name, current_tris));
    }

    if groups.is_empty() {
        return Err(KerfError::Import("OBJ contains no faces".into()));
    }

    let mut scene_parts = Vec::with_capacity(groups.len());
    for (idx, (gname, tris)) in groups.into_iter().enumerate() {
        let mut mesh = Mesh::new();
        let mut local_map = std::collections::HashMap::<usize, u32>::new();
        for [a, b, c] in tris {
            let mut get_local = |gi: usize| -> u32 {
                if let Some(&li) = local_map.get(&gi) {
                    return li;
                }
                let li = mesh.push_vertex(global_verts[gi]);
                local_map.insert(gi, li);
                li
            };
            let ia = get_local(a);
            let ib = get_local(b);
            let ic = get_local(c);
            mesh.push_triangle(ia, ib, ic);
        }
        mesh.weld_vertices(1e-5);
        mesh.compact_vertices();
        mesh.ensure_outward_normals();

        scene_parts.push(ScenePart {
            id: gname.clone(),
            name: gname,
            color: PALETTE[idx % PALETTE.len()].to_string(),
            material: "pla".to_string(),
            motion: None,
            mesh,
        });
    }

    let stem = std::path::Path::new(filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("imported_obj")
        .to_string();

    Ok(Scene {
        name: stem.clone(),
        title: stem,
        description: format!("Imported from {filename}"),
        units: "mm".to_string(),
        parts: scene_parts,
    })
}
