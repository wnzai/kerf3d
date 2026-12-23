use thiserror::Error;

#[derive(Debug, Error)]
pub enum KerfError {
    #[error("unknown preset: {0}")]
    UnknownPreset(String),

    #[error("invalid parameter '{name}': {reason}")]
    InvalidParam { name: String, reason: String },

    #[error("recipe parse error: {0}")]
    RecipeParse(String),

    #[error("expression evaluation error in '{expr}': {reason}")]
    ExprEval { expr: String, reason: String },

    #[error("geometry error: {0}")]
    Geometry(String),

    #[error("unsupported format: {0}")]
    UnsupportedFormat(String),

    #[error("import error: {0}")]
    Import(String),

    #[error("export error: {0}")]
    Export(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, KerfError>;
