use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use serde_json::Value;
use tokio::process::Command;

use crate::{
    domain::probe::{ProbeData, RawProbeOutput},
    infra::config::AppPaths,
};

pub async fn probe_media(ffprobe_bin: &Path, path: &Path, paths: &AppPaths) -> Result<ProbeData> {
    let cache_path = cache_path_for(path, paths);
    let output = Command::new(ffprobe_bin)
        .arg("-v")
        .arg("quiet")
        .arg("-print_format")
        .arg("json")
        .arg("-show_format")
        .arg("-show_streams")
        .arg(path)
        .output()
        .await
        .with_context(|| format!("failed to launch ffprobe for {}", path.display()))?;

    anyhow::ensure!(
        output.status.success(),
        "ffprobe failed for {}",
        path.display()
    );

    fs::write(&cache_path, &output.stdout)?;
    let raw_json: Value = serde_json::from_slice(&output.stdout)?;
    let parsed: RawProbeOutput = serde_json::from_slice(&output.stdout)?;
    Ok(ProbeData::from((parsed, raw_json)))
}

pub fn load_cached_probe(path: &Path, paths: &AppPaths) -> Option<ProbeData> {
    let cache_path = cache_path_for(path, paths);
    let content = fs::read(cache_path).ok()?;
    let raw_json: Value = serde_json::from_slice(&content).ok()?;
    let parsed: RawProbeOutput = serde_json::from_slice(&content).ok()?;
    Some(ProbeData::from((parsed, raw_json)))
}

fn cache_path_for(path: &Path, paths: &AppPaths) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    if let Ok(metadata) = path.metadata() {
        metadata.len().hash(&mut hasher);
        if let Ok(modified) = metadata.modified() {
            if let Ok(elapsed) = modified.elapsed() {
                elapsed.as_secs().hash(&mut hasher);
            }
        }
    }
    paths
        .probe_cache_dir
        .join(format!("{:x}.json", hasher.finish()))
}
