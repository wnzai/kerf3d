use crate::error::{KerfError, Result};
use crate::math::Vec3;
use crate::mesh::{Mesh, Scene, ScenePart};

pub fn export_binary_stl(scene: &Scene) -> Vec<u8> {
    let mesh = scene.combined_mesh();
    let tri_count = mesh.triangles.len();
    let mut out = Vec::with_capacity(84 + tri_count * 50);

    // 80-byte header
    let mut header = [0u8; 80];
    let title = format!("Kerf3D Binary STL - {}", scene.name);
    let tb = title.as_bytes();
    let n = tb.len().min(80);
    header[..n].copy_from_slice(&tb[..n]);
    out.extend_from_slice(&header);

    out.extend_from_slice(&(tri_count as u32).to_le_bytes());

    for &tri in &mesh.triangles {
        let normal = mesh.triangle_normal(tri);
        write_f32_vec(&mut out, normal);
        for &vi in &tri {
            write_f32_vec(&mut out, mesh.vertices[vi as usize]);
        }
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    out
}

#[inline]
fn write_f32_vec(out: &mut Vec<u8>, v: Vec3) {
    out.extend_from_slice(&(v.x as f32).to_le_bytes());
    out.extend_from_slice(&(v.y as f32).to_le_bytes());
    out.extend_from_slice(&(v.z as f32).to_le_bytes());
}

/// Imports either Binary or ASCII STL into a watertight-welded `Scene`.
pub fn import_stl(filename: &str, bytes: &[u8]) -> Result<Scene> {
    if bytes.is_empty() {
        return Err(KerfError::Import("empty STL buffer".into()));
    }

    // Detect binary vs ASCII STL reliably:
    // Binary STL has exact size = 84 + 50 * tri_count (and tri_count > 0).
    let is_binary = if bytes.len() >= 84 {
        let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
        let expected = 84usize.saturating_add(count.saturating_mul(50));
        count > 0 && bytes.len() == expected
    } else {
        false
    };

    let mut mesh = if is_binary {
        parse_binary_stl(bytes)?
    } else {
        // Try ASCII first; if that fails and buffer is >= 84 bytes, try binary fallback
        match parse_ascii_stl(bytes) {
            Ok(m) => m,
            Err(ascii_err) => {
                if bytes.len() >= 84 {
                    parse_binary_stl(bytes).map_err(|_| ascii_err)?
                } else {
                    return Err(ascii_err);
                }
            }
        }
    };

    mesh.weld_vertices(1e-5);
    mesh.compact_vertices();
    mesh.ensure_outward_normals();

    let stem = std::path::Path::new(filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("imported_stl")
        .to_string();

    Ok(Scene {
        name: stem.clone(),
        title: stem.clone(),
        description: format!("Imported from {filename}"),
        units: "mm".to_string(),
        parts: vec![ScenePart {
            id: "part_1".to_string(),
            name: stem,
            color: "#D9822B".to_string(),
            material: "pla".to_string(),
            motion: None,
            mesh,
        }],
    })
}

fn parse_binary_stl(bytes: &[u8]) -> Result<Mesh> {
    if bytes.len() < 84 {
        return Err(KerfError::Import("binary STL shorter than 84 bytes".into()));
    }
    let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
    let expected = 84usize
        .checked_add(count.checked_mul(50).ok_or_else(|| {
            KerfError::Import("binary STL triangle count overflow".into())
        })?)
        .ok_or_else(|| KerfError::Import("binary STL size overflow".into()))?;
    if bytes.len() < expected {
        return Err(KerfError::Import(format!(
            "binary STL truncated: expected {expected} bytes for {count} triangles, got {}",
            bytes.len()
        )));
    }

    let mut mesh = Mesh::with_capacity(count * 3, count);
    let mut off = 84;
    for _ in 0..count {
        // Skip 12-byte facet normal
        off += 12;
        let v0 = read_f32_vec(&bytes[off..off + 12]);
        off += 12;
        let v1 = read_f32_vec(&bytes[off..off + 12]);
        off += 12;
        let v2 = read_f32_vec(&bytes[off..off + 12]);
        off += 12;
        // Skip 2-byte attribute count
        off += 2;

        let i0 = mesh.push_vertex(v0);
        let i1 = mesh.push_vertex(v1);
        let i2 = mesh.push_vertex(v2);
        mesh.push_triangle(i0, i1, i2);
    }
    Ok(mesh)
}

#[inline]
fn read_f32_vec(b: &[u8]) -> Vec3 {
    let x = f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64;
    let y = f32::from_le_bytes([b[4], b[5], b[6], b[7]]) as f64;
    let z = f32::from_le_bytes([b[8], b[9], b[10], b[11]]) as f64;
    Vec3::new(x, y, z)
}

fn parse_ascii_stl(bytes: &[u8]) -> Result<Mesh> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| KerfError::Import("ASCII STL is not valid UTF-8".into()))?;
    let mut mesh = Mesh::new();
    let mut tri_verts = Vec::with_capacity(3);

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if let Some(rest) = line
            .strip_prefix("vertex")
            .or_else(|| line.strip_prefix("VERTEX"))
        {
            let mut nums = rest.split_whitespace();
            let x: f64 = nums
                .next()
                .and_then(|s| s.parse().ok())
                .ok_or_else(|| KerfError::Import(format!("invalid ASCII STL vertex: {line}")))?;
            let y: f64 = nums
                .next()
                .and_then(|s| s.parse().ok())
                .ok_or_else(|| KerfError::Import(format!("invalid ASCII STL vertex: {line}")))?;
            let z: f64 = nums
                .next()
                .and_then(|s| s.parse().ok())
                .ok_or_else(|| KerfError::Import(format!("invalid ASCII STL vertex: {line}")))?;
            tri_verts.push(Vec3::new(x, y, z));
            if tri_verts.len() == 3 {
                let i0 = mesh.push_vertex(tri_verts[0]);
                let i1 = mesh.push_vertex(tri_verts[1]);
                let i2 = mesh.push_vertex(tri_verts[2]);
                mesh.push_triangle(i0, i1, i2);
                tri_verts.clear();
            }
        }
    }

    if mesh.triangles.is_empty() {
        return Err(KerfError::Import("no triangles found in ASCII STL".into()));
    }
    Ok(mesh)
}
