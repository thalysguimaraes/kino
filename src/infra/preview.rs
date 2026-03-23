use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
};

use anyhow::Result;
use image::GenericImageView;
use ratatui_image::picker::{Picker, ProtocolType};

use crate::infra::config::{AppPaths, PreviewPreference};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewMode {
    TerminalGraphics,
    HalfBlocks,
    MetadataOnly,
}

#[derive(Debug, Clone)]
pub struct PreviewState {
    pub source: PathBuf,
    pub cached_path: PathBuf,
    pub width: u32,
    pub height: u32,
}

pub fn detect_preview_mode(preference: PreviewPreference) -> PreviewMode {
    match preference {
        PreviewPreference::MetadataOnly => PreviewMode::MetadataOnly,
        PreviewPreference::HalfBlocks => PreviewMode::HalfBlocks,
        PreviewPreference::Terminal | PreviewPreference::Auto => Picker::from_query_stdio()
            .map(|picker| {
                if matches!(picker.protocol_type(), ProtocolType::Halfblocks) {
                    PreviewMode::HalfBlocks
                } else {
                    PreviewMode::TerminalGraphics
                }
            })
            .unwrap_or(PreviewMode::MetadataOnly),
    }
}

pub fn prepare_preview(path: &Path, paths: &AppPaths) -> Result<PreviewState> {
    let image = image::open(path)?;
    let (width, height) = image.dimensions();
    let cached_path = cache_path_for(path, paths);
    if !cached_path.exists() {
        image.save(&cached_path)?;
    }
    Ok(PreviewState {
        source: path.to_path_buf(),
        cached_path,
        width,
        height,
    })
}

pub fn cache_path_for(path: &Path, paths: &AppPaths) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    paths
        .preview_cache_dir
        .join(format!("{:x}.png", hasher.finish()))
}

pub fn derived_preview_path(prefix: &str, path: &Path, paths: &AppPaths) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    prefix.hash(&mut hasher);
    path.hash(&mut hasher);
    paths
        .preview_cache_dir
        .join(format!("{:x}.png", hasher.finish()))
}
