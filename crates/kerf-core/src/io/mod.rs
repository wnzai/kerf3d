pub mod obj;
pub mod step;
pub mod stl;
pub mod threemf;

use crate::error::{KerfError, Result};
use crate::mesh::Scene;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Stl,
    Obj,
    ThreeMf,
    Step,
}

impl ExportFormat {
    pub fn from_str_loose(s: &str) -> Result<Self> {
        let ext = s.trim().trim_start_matches('.').to_ascii_lowercase();
        match ext.as_str() {
            "stl" => Ok(Self::Stl),
            "obj" => Ok(Self::Obj),
            "3mf" => Ok(Self::ThreeMf),
            "step" | "stp" => Ok(Self::Step),
            _ => Err(KerfError::UnsupportedFormat(s.to_string())),
        }
    }

    pub fn from_path(path: &str) -> Result<Self> {
        let ext = std::path::Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        Self::from_str_loose(ext)
    }
}

pub fn export_scene(scene: &Scene, format: ExportFormat) -> Result<Vec<u8>> {
    match format {
        ExportFormat::Stl => Ok(stl::export_binary_stl(scene)),
        ExportFormat::Obj => Ok(obj::export_obj(scene).into_bytes()),
        ExportFormat::ThreeMf => threemf::export_3mf(scene),
        ExportFormat::Step => Ok(step::export_step(scene).into_bytes()),
    }
}

pub fn import_scene(filename: &str, bytes: &[u8]) -> Result<Scene> {
    let ext = std::path::Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    match ext.as_str() {
        "stl" => stl::import_stl(filename, bytes),
        "obj" => obj::import_obj(filename, bytes),
        "3mf" => threemf::import_3mf(filename, bytes),
        _ => {
            // Auto-detect by magic bytes
            if bytes.len() >= 4 && &bytes[0..4] == b"PK\x03\x04" {
                threemf::import_3mf(filename, bytes)
            } else {
                Err(KerfError::UnsupportedFormat(filename.to_string()))
            }
        }
    }
}
