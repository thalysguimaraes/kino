use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::probe::ProbeData;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AssetKind {
    Directory,
    Video,
    Image,
    Audio,
    Unknown,
    GeneratedImage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaAsset {
    pub id: Uuid,
    pub path: PathBuf,
    pub kind: AssetKind,
    pub probe: Option<ProbeData>,
}

impl MediaAsset {
    pub fn from_path(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let kind = infer_asset_kind(&path);
        Self {
            id: Uuid::new_v4(),
            path,
            kind,
            probe: None,
        }
    }

    pub fn with_probe(mut self, probe: ProbeData) -> Self {
        self.kind = probe.primary_kind();
        self.probe = Some(probe);
        self
    }

    pub fn file_name(&self) -> String {
        self.path
            .file_name()
            .and_then(|name| name.to_str())
            .map(ToString::to_string)
            .unwrap_or_else(|| self.path.to_string_lossy().to_string())
    }

    pub fn is_file(&self) -> bool {
        self.kind != AssetKind::Directory
    }
}

fn infer_asset_kind(path: &Path) -> AssetKind {
    if path.is_dir() {
        return AssetKind::Directory;
    }

    let mime = mime_guess::from_path(path).first_or_octet_stream();
    let mime_type = mime.type_().as_str();
    let subtype = mime.subtype().as_str();

    if mime_type == "video" {
        AssetKind::Video
    } else if mime_type == "image" {
        AssetKind::Image
    } else if mime_type == "audio" {
        AssetKind::Audio
    } else if matches!(subtype, "gif" | "webp" | "png" | "jpeg" | "jpg") {
        AssetKind::Image
    } else {
        AssetKind::Unknown
    }
}
