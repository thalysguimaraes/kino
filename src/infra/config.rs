use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use which::which;

use crate::domain::operation::OverwriteMode;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub ffmpeg_path: Option<PathBuf>,
    pub ffprobe_path: Option<PathBuf>,
    pub overwrite_mode: OverwriteMode,
    pub output_dir: Option<PathBuf>,
    pub preview_mode: PreviewPreference,
    pub model_id: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            ffmpeg_path: None,
            ffprobe_path: None,
            overwrite_mode: OverwriteMode::Ask,
            output_dir: None,
            preview_mode: PreviewPreference::Auto,
            model_id: "gemini-3-pro-image-preview".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PreviewPreference {
    Auto,
    Terminal,
    HalfBlocks,
    MetadataOnly,
}

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub root: PathBuf,
    pub config_file: PathBuf,
    pub history_file: PathBuf,
    pub presets_file: PathBuf,
    pub ai_sessions_file: PathBuf,
    pub probe_cache_dir: PathBuf,
    pub preview_cache_dir: PathBuf,
    pub logs_dir: PathBuf,
}

impl AppPaths {
    pub fn discover() -> Result<Self> {
        let dirs = ProjectDirs::from("dev", "thalys", "kino")
            .context("unable to resolve standard OS directories")?;
        let config_dir = dirs.config_dir();
        let data_dir = dirs.data_dir();
        let cache_dir = dirs.cache_dir();

        fs::create_dir_all(config_dir)?;
        fs::create_dir_all(data_dir)?;
        fs::create_dir_all(cache_dir)?;

        let probe_cache_dir = cache_dir.join("probe");
        let preview_cache_dir = cache_dir.join("preview");
        let logs_dir = data_dir.join("logs");

        fs::create_dir_all(&probe_cache_dir)?;
        fs::create_dir_all(&preview_cache_dir)?;
        fs::create_dir_all(&logs_dir)?;

        Ok(Self {
            root: data_dir.to_path_buf(),
            config_file: config_dir.join("config.json"),
            history_file: data_dir.join("history.json"),
            presets_file: data_dir.join("presets.json"),
            ai_sessions_file: data_dir.join("ai_sessions.json"),
            probe_cache_dir,
            preview_cache_dir,
            logs_dir,
        })
    }
}

#[derive(Debug, Clone)]
pub struct BinaryStatus {
    pub path: Option<PathBuf>,
    pub version: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SystemStatus {
    pub ffmpeg: BinaryStatus,
    pub ffprobe: BinaryStatus,
    pub gemini_configured: bool,
}

impl AppConfig {
    pub fn load(paths: &AppPaths) -> Result<Self> {
        if !paths.config_file.exists() {
            return Ok(Self::default());
        }
        let content = fs::read_to_string(&paths.config_file)?;
        Ok(serde_json::from_str(&content)?)
    }

    pub fn save(&self, paths: &AppPaths) -> Result<()> {
        let content = serde_json::to_string_pretty(self)?;
        fs::write(&paths.config_file, content)?;
        Ok(())
    }

    pub fn ffmpeg_bin(&self) -> Option<PathBuf> {
        self.ffmpeg_path.clone().or_else(|| which("ffmpeg").ok())
    }

    pub fn ffprobe_bin(&self) -> Option<PathBuf> {
        self.ffprobe_path.clone().or_else(|| which("ffprobe").ok())
    }
}

pub fn detect_system(config: &AppConfig) -> SystemStatus {
    SystemStatus {
        ffmpeg: binary_status(config.ffmpeg_bin().as_deref()),
        ffprobe: binary_status(config.ffprobe_bin().as_deref()),
        gemini_configured: std::env::var("GEMINI_API_KEY").is_ok(),
    }
}

fn binary_status(path: Option<&Path>) -> BinaryStatus {
    if let Some(path) = path {
        let version = Command::new(path)
            .arg("-version")
            .output()
            .ok()
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .and_then(|stdout| stdout.lines().next().map(str::to_string));
        BinaryStatus {
            path: Some(path.to_path_buf()),
            version,
        }
    } else {
        BinaryStatus {
            path: None,
            version: None,
        }
    }
}
