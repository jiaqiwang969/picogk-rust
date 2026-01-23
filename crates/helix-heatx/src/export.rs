use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportKind {
    Stl,
    Tga,
}

impl ExportKind {
    pub fn extension(self) -> &'static str {
        match self {
            ExportKind::Stl => "stl",
            ExportKind::Tga => "tga",
        }
    }
}

pub fn export_path(output_dir: &Path, kind: ExportKind, stem: &str) -> PathBuf {
    output_dir.join(format!("{stem}.{}", kind.extension()))
}
