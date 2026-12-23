use crate::error::{KerfError, Result};
use crate::math::Vec3;
use crate::mesh::{Mesh, Scene, ScenePart};
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use flate2::Compression;
use std::collections::HashMap;
use std::fmt::Write as FmtWrite;
use std::io::{Read, Write};

const CONTENT_TYPES_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml" />
  <Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml" />
</Types>
"#;

const RELS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel" />
</Relationships>
"#;

pub fn export_3mf(scene: &Scene) -> Result<Vec<u8>> {
    let model_xml = build_3dmodel_xml(scene);
    let entries: &[(&str, &[u8])] = &[
        ("[Content_Types].xml", CONTENT_TYPES_XML.as_bytes()),
        ("_rels/.rels", RELS_XML.as_bytes()),
        ("3D/3dmodel.model", model_xml.as_bytes()),
    ];
    write_zip(entries)
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn normalize_hex_color(c: &str) -> String {
    let trimmed = c.trim();
    if trimmed.starts_with('#') && (trimmed.len() == 7 || trimmed.len() == 9) {
        trimmed.to_ascii_uppercase()
    } else {
        "#E06D3B".to_string()
    }
}

fn build_3dmodel_xml(scene: &Scene) -> String {
    let mut xml = String::with_capacity(8192);
    let _ = writeln!(xml, r#"<?xml version="1.0" encoding="UTF-8"?>"#);
    let _ = writeln!(
        xml,
        r#"<model unit="millimeter" xml:lang="en-US" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">"#
    );
    let _ = writeln!(xml, r#"  <metadata name="Application">Kerf3D</metadata>"#);
    let _ = writeln!(
        xml,
        r#"  <metadata name="Title">{}</metadata>"#,
        xml_escape(&scene.title)
    );
    let _ = writeln!(xml, "  <resources>");

    // Base materials palette (id = 1)
    let _ = writeln!(xml, r#"    <basematerials id="1">"#);
    for part in &scene.parts {
        let _ = writeln!(
            xml,
            r#"      <base name="{}" displaycolor="{}" />"#,
            xml_escape(&part.name),
            normalize_hex_color(&part.color)
        );
    }
    let _ = writeln!(xml, "    </basematerials>");

    // Multi-part objects (id = 2, 3, ...)
    for (idx, part) in scene.parts.iter().enumerate() {
        let obj_id = idx + 2;
        let _ = writeln!(
            xml,
            r#"    <object id="{}" name="{}" type="model" pid="1" pindex="{}">"#,
            obj_id,
            xml_escape(&part.name),
            idx
        );
        let _ = writeln!(xml, "      <mesh>");
        let _ = writeln!(xml, "        <vertices>");
        for &v in &part.mesh.vertices {
            let _ = writeln!(
                xml,
                r#"          <vertex x="{:.6}" y="{:.6}" z="{:.6}" />"#,
                v.x, v.y, v.z
            );
        }
        let _ = writeln!(xml, "        </vertices>");
        let _ = writeln!(xml, "        <triangles>");
        for &[a, b, c] in &part.mesh.triangles {
            let _ = writeln!(
                xml,
                r#"          <triangle v1="{a}" v2="{b}" v3="{c}" />"#
            );
        }
        let _ = writeln!(xml, "        </triangles>");
        let _ = writeln!(xml, "      </mesh>");
        let _ = writeln!(xml, "    </object>");
    }

    let _ = writeln!(xml, "  </resources>");
    let _ = writeln!(xml, "  <build>");
    for idx in 0..scene.parts.len() {
        let obj_id = idx + 2;
        let _ = writeln!(xml, r#"    <item objectid="{obj_id}" />"#);
    }
    let _ = writeln!(xml, "  </build>");
    let _ = writeln!(xml, "</model>");
    xml
}

pub fn import_3mf(filename: &str, bytes: &[u8]) -> Result<Scene> {
    let files = read_zip(bytes)?;
    let model_entry = files
        .iter()
        .find(|(name, _)| {
            let low = name.to_ascii_lowercase();
            low == "3d/3dmodel.model" || low.ends_with(".model")
        })
        .ok_or_else(|| KerfError::Import("3MF archive missing 3D/3dmodel.model".into()))?;

    let xml = std::str::from_utf8(&model_entry.1)
        .map_err(|_| KerfError::Import("3MF model XML is not valid UTF-8".into()))?;

    parse_3dmodel_xml(filename, xml)
}

fn parse_3dmodel_xml(filename: &str, xml: &str) -> Result<Scene> {
    let mut unit_scale = 1.0f64;
    let mut base_colors: HashMap<(String, usize), String> = HashMap::new();
    let mut current_basemat_id: Option<String> = None;
    let mut current_basemat_idx = 0usize;

    struct RawObj {
        id: String,
        name: String,
        color: String,
        mesh: Mesh,
    }
    let mut objects: Vec<RawObj> = Vec::new();
    let mut cur_obj: Option<RawObj> = None;
    let mut build_items: Vec<(String, Option<[f64; 12]>)> = Vec::new();

    // Lightweight, dependency-free tag scanner handling standard 3MF XML elements cleanly.
    let mut pos = 0usize;
    let bytes = xml.as_bytes();
    while pos < bytes.len() {
        let Some(lt) = xml[pos..].find('<') else {
            break;
        };
        let start = pos + lt + 1;
        let Some(gt_rel) = xml[start..].find('>') else {
            break;
        };
        let tag_body = xml[start..start + gt_rel].trim();
        pos = start + gt_rel + 1;

        if tag_body.is_empty()
            || tag_body.starts_with('?')
            || tag_body.starts_with('!')
        {
            continue;
        }
        if let Some(stripped) = tag_body.strip_prefix('/') {
            let close_name = stripped.trim();
            if close_name == "object" {
                if let Some(obj) = cur_obj.take() {
                    if !obj.mesh.triangles.is_empty() {
                        objects.push(obj);
                    }
                }
            } else if close_name == "basematerials" {
                current_basemat_id = None;
            }
            continue;
        }

        let self_closing = tag_body.ends_with('/');
        let inner = if self_closing {
            tag_body[..tag_body.len() - 1].trim()
        } else {
            tag_body
        };

        let tag_name = inner
            .split_whitespace()
            .next()
            .unwrap_or("")
            .split(':')
            .next_back()
            .unwrap_or("");
        let attrs = parse_xml_attrs(inner);

        match tag_name {
            "model" => {
                if let Some(u) = attrs.get("unit") {
                    unit_scale = match u.to_ascii_lowercase().as_str() {
                        "micron" => 0.001,
                        "millimeter" => 1.0,
                        "centimeter" => 10.0,
                        "inch" => 25.4,
                        "foot" => 304.8,
                        "meter" => 1000.0,
                        _ => 1.0,
                    };
                }
            }
            "basematerials" => {
                current_basemat_id = attrs.get("id").cloned();
                current_basemat_idx = 0;
            }
            "base" => {
                if let Some(ref bm_id) = current_basemat_id {
                    if let Some(c) = attrs.get("displaycolor") {
                        base_colors.insert((bm_id.clone(), current_basemat_idx), c.clone());
                    }
                    current_basemat_idx += 1;
                }
            }
            "object" => {
                let id = attrs
                    .get("id")
                    .cloned()
                    .unwrap_or_else(|| format!("{}", objects.len() + 1));
                let name = attrs
                    .get("name")
                    .cloned()
                    .unwrap_or_else(|| format!("part_{id}"));
                let color = attrs
                    .get("pid")
                    .and_then(|pid| {
                        let pindex = attrs
                            .get("pindex")
                            .and_then(|s| s.parse::<usize>().ok())
                            .unwrap_or(0);
                        base_colors.get(&(pid.clone(), pindex)).cloned()
                    })
                    .unwrap_or_else(|| "#E06D3B".to_string());
                cur_obj = Some(RawObj {
                    id,
                    name,
                    color,
                    mesh: Mesh::new(),
                });
            }
            "vertex" => {
                if let Some(ref mut obj) = cur_obj {
                    let x = attrs
                        .get("x")
                        .and_then(|s| s.parse::<f64>().ok())
                        .unwrap_or(0.0)
                        * unit_scale;
                    let y = attrs
                        .get("y")
                        .and_then(|s| s.parse::<f64>().ok())
                        .unwrap_or(0.0)
                        * unit_scale;
                    let z = attrs
                        .get("z")
                        .and_then(|s| s.parse::<f64>().ok())
                        .unwrap_or(0.0)
                        * unit_scale;
                    obj.mesh.push_vertex(Vec3::new(x, y, z));
                }
            }
            "triangle" => {
                if let Some(ref mut obj) = cur_obj {
                    if let (Some(v1), Some(v2), Some(v3)) = (
                        attrs.get("v1").and_then(|s| s.parse::<u32>().ok()),
                        attrs.get("v2").and_then(|s| s.parse::<u32>().ok()),
                        attrs.get("v3").and_then(|s| s.parse::<u32>().ok()),
                    ) {
                        obj.mesh.push_triangle(v1, v2, v3);
                    }
                }
            }
            "item" => {
                if let Some(oid) = attrs.get("objectid") {
                    let xform = attrs.get("transform").and_then(|t| {
                        let nums: Vec<f64> = t
                            .split_whitespace()
                            .filter_map(|s| s.parse::<f64>().ok())
                            .collect();
                        if nums.len() == 12 {
                            let mut arr = [0.0; 12];
                            arr.copy_from_slice(&nums);
                            Some(arr)
                        } else {
                            None
                        }
                    });
                    build_items.push((oid.clone(), xform));
                }
            }
            _ => {}
        }
    }

    if objects.is_empty() {
        return Err(KerfError::Import("3MF model contains no mesh objects".into()));
    }

    let obj_map: HashMap<String, &RawObj> = objects.iter().map(|o| (o.id.clone(), o)).collect();
    let mut parts = Vec::new();

    if !build_items.is_empty() {
        for (idx, (oid, xform)) in build_items.iter().enumerate() {
            if let Some(obj) = obj_map.get(oid) {
                let mut mesh = obj.mesh.clone();
                if let Some(m) = xform {
                    // 3MF affine transform: row-vector [x y z 1] * 4x3 matrix
                    for v in &mut mesh.vertices {
                        let nx = v.x * m[0] + v.y * m[3] + v.z * m[6] + m[9] * unit_scale;
                        let ny = v.x * m[1] + v.y * m[4] + v.z * m[7] + m[10] * unit_scale;
                        let nz = v.x * m[2] + v.y * m[5] + v.z * m[8] + m[11] * unit_scale;
                        *v = Vec3::new(nx, ny, nz);
                    }
                }
                mesh.weld_vertices(1e-5);
                mesh.compact_vertices();
                mesh.ensure_outward_normals();
                parts.push(ScenePart {
                    id: format!("part_{}", idx + 1),
                    name: obj.name.clone(),
                    color: obj.color.clone(),
                    material: "pla".to_string(),
                    motion: None,
                    mesh,
                });
            }
        }
    }

    if parts.is_empty() {
        for (idx, obj) in objects.into_iter().enumerate() {
            let mut mesh = obj.mesh;
            mesh.weld_vertices(1e-5);
            mesh.compact_vertices();
            mesh.ensure_outward_normals();
            parts.push(ScenePart {
                id: format!("part_{}", idx + 1),
                name: obj.name,
                color: obj.color,
                material: "pla".to_string(),
                motion: None,
                mesh,
            });
        }
    }

    let stem = std::path::Path::new(filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("imported_3mf")
        .to_string();

    Ok(Scene {
        name: stem.clone(),
        title: stem,
        description: format!("Imported from {filename}"),
        units: "mm".to_string(),
        parts,
    })
}

fn parse_xml_attrs(tag: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let bytes = tag.as_bytes();
    let mut i = 0;
    // Skip tag name
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let k_start = i;
        while i < bytes.len() && bytes[i] != b'=' && !bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let key = &tag[k_start..i];
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b'=') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let quote = bytes[i];
        if quote != b'"' && quote != b'\'' {
            continue;
        }
        i += 1;
        let v_start = i;
        while i < bytes.len() && bytes[i] != quote {
            i += 1;
        }
        let val = &tag[v_start..i];
        if i < bytes.len() {
            i += 1;
        }
        if !key.is_empty() {
            map.insert(key.to_string(), val.to_string());
        }
    }
    map
}

// ============================================================================
// Pure-Rust Standard ZIP Writer & Reader (STORED + DEFLATE, zero C deps)
// ============================================================================

fn write_zip(entries: &[(&str, &[u8])]) -> Result<Vec<u8>> {
    struct CdRecord {
        name: Vec<u8>,
        crc: u32,
        comp_size: u32,
        uncomp_size: u32,
        local_offset: u32,
    }

    let mut out = Vec::new();
    let mut records = Vec::with_capacity(entries.len());

    for &(name, data) in entries {
        let local_offset = out.len() as u32;
        let crc = crc32fast::hash(data);
        let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
        enc.write_all(data)
            .map_err(|e| KerfError::Export(format!("zip deflate failed: {e}")))?;
        let compressed = enc
            .finish()
            .map_err(|e| KerfError::Export(format!("zip deflate finish failed: {e}")))?;

        let name_bytes = name.as_bytes();
        let comp_size = compressed.len() as u32;
        let uncomp_size = data.len() as u32;

        // Local file header
        out.extend_from_slice(&0x04034b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&8u16.to_le_bytes()); // method = DEFLATE
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0x5421u16.to_le_bytes()); // mod date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&comp_size.to_le_bytes());
        out.extend_from_slice(&uncomp_size.to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(&compressed);

        records.push(CdRecord {
            name: name_bytes.to_vec(),
            crc,
            comp_size,
            uncomp_size,
            local_offset,
        });
    }

    let cd_offset = out.len() as u32;
    for rec in &records {
        out.extend_from_slice(&0x02014b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version made by
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&8u16.to_le_bytes()); // method = DEFLATE
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0x5421u16.to_le_bytes());
        out.extend_from_slice(&rec.crc.to_le_bytes());
        out.extend_from_slice(&rec.comp_size.to_le_bytes());
        out.extend_from_slice(&rec.uncomp_size.to_le_bytes());
        out.extend_from_slice(&(rec.name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(&0u16.to_le_bytes()); // comment len
        out.extend_from_slice(&0u16.to_le_bytes()); // disk number
        out.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        out.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        out.extend_from_slice(&rec.local_offset.to_le_bytes());
        out.extend_from_slice(&rec.name);
    }
    let cd_size = (out.len() as u32) - cd_offset;

    // End of Central Directory Record
    out.extend_from_slice(&0x06054b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(records.len() as u16).to_le_bytes());
    out.extend_from_slice(&(records.len() as u16).to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());

    Ok(out)
}

fn read_zip(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>> {
    if bytes.len() < 22 {
        return Err(KerfError::Import("ZIP archive too short".into()));
    }
    // Find EOCD signature 0x06054b50 searching backward from end
    let min_pos = bytes.len().saturating_sub(65557);
    let mut eocd_pos = None;
    for i in (min_pos..=(bytes.len() - 22)).rev() {
        if u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]) == 0x06054b50 {
            eocd_pos = Some(i);
            break;
        }
    }
    let eocd = eocd_pos.ok_or_else(|| KerfError::Import("invalid ZIP: missing EOCD".into()))?;
    let total_entries = u16::from_le_bytes([bytes[eocd + 10], bytes[eocd + 11]]) as usize;
    let cd_offset = u32::from_le_bytes([
        bytes[eocd + 16],
        bytes[eocd + 17],
        bytes[eocd + 18],
        bytes[eocd + 19],
    ]) as usize;

    let mut out = Vec::with_capacity(total_entries);
    let mut pos = cd_offset;

    for _ in 0..total_entries {
        if pos + 46 > bytes.len() {
            return Err(KerfError::Import("ZIP central directory truncated".into()));
        }
        let sig = u32::from_le_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]]);
        if sig != 0x02014b50 {
            return Err(KerfError::Import("invalid ZIP central directory entry".into()));
        }
        let method = u16::from_le_bytes([bytes[pos + 10], bytes[pos + 11]]);
        let expected_crc =
            u32::from_le_bytes([bytes[pos + 16], bytes[pos + 17], bytes[pos + 18], bytes[pos + 19]]);
        let comp_size =
            u32::from_le_bytes([bytes[pos + 20], bytes[pos + 21], bytes[pos + 22], bytes[pos + 23]])
                as usize;
        let name_len = u16::from_le_bytes([bytes[pos + 28], bytes[pos + 29]]) as usize;
        let extra_len = u16::from_le_bytes([bytes[pos + 30], bytes[pos + 31]]) as usize;
        let comment_len = u16::from_le_bytes([bytes[pos + 32], bytes[pos + 33]]) as usize;
        let local_off =
            u32::from_le_bytes([bytes[pos + 42], bytes[pos + 43], bytes[pos + 44], bytes[pos + 45]])
                as usize;

        if pos + 46 + name_len > bytes.len() {
            return Err(KerfError::Import("ZIP filename out of bounds".into()));
        }
        let name = String::from_utf8_lossy(&bytes[pos + 46..pos + 46 + name_len]).to_string();
        pos += 46 + name_len + extra_len + comment_len;

        if local_off + 30 > bytes.len() {
            return Err(KerfError::Import("ZIP local header out of bounds".into()));
        }
        let lsig = u32::from_le_bytes([
            bytes[local_off],
            bytes[local_off + 1],
            bytes[local_off + 2],
            bytes[local_off + 3],
        ]);
        if lsig != 0x04034b50 {
            return Err(KerfError::Import("invalid ZIP local header signature".into()));
        }
        let l_name_len = u16::from_le_bytes([bytes[local_off + 26], bytes[local_off + 27]]) as usize;
        let l_extra_len = u16::from_le_bytes([bytes[local_off + 28], bytes[local_off + 29]]) as usize;
        let data_start = local_off + 30 + l_name_len + l_extra_len;
        if data_start + comp_size > bytes.len() {
            return Err(KerfError::Import("ZIP entry payload truncated".into()));
        }
        let raw_slice = &bytes[data_start..data_start + comp_size];

        let decoded = match method {
            0 => raw_slice.to_vec(),
            8 => {
                let mut dec = DeflateDecoder::new(raw_slice);
                let mut buf = Vec::new();
                dec.read_to_end(&mut buf)
                    .map_err(|e| KerfError::Import(format!("ZIP inflate failed: {e}")))?;
                buf
            }
            _ => {
                return Err(KerfError::Import(format!(
                    "unsupported ZIP compression method {method}"
                )));
            }
        };

        let actual_crc = crc32fast::hash(&decoded);
        if expected_crc != 0 && actual_crc != expected_crc {
            return Err(KerfError::Import(format!(
                "ZIP CRC mismatch on '{name}'"
            )));
        }
        out.push((name, decoded));
    }

    Ok(out)
}
