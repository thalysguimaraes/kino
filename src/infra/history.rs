use std::{fs, path::Path};

use anyhow::Result;
use serde::{Serialize, de::DeserializeOwned};

use crate::domain::{ai::AiSessionRecord, job::JobRecord, preset::Preset};
use crate::infra::config::AppPaths;

pub fn load_jobs(paths: &AppPaths) -> Result<Vec<JobRecord>> {
    load_json(&paths.history_file)
}

pub fn save_jobs(paths: &AppPaths, jobs: &[JobRecord]) -> Result<()> {
    save_json(&paths.history_file, jobs)
}

pub fn load_presets(paths: &AppPaths) -> Result<Vec<Preset>> {
    load_json(&paths.presets_file)
}

pub fn save_presets(paths: &AppPaths, presets: &[Preset]) -> Result<()> {
    save_json(&paths.presets_file, presets)
}

pub fn load_ai_sessions(paths: &AppPaths) -> Result<Vec<AiSessionRecord>> {
    load_json(&paths.ai_sessions_file)
}

pub fn save_ai_sessions(paths: &AppPaths, sessions: &[AiSessionRecord]) -> Result<()> {
    save_json(&paths.ai_sessions_file, sessions)
}

fn load_json<T>(path: &Path) -> Result<Vec<T>>
where
    T: DeserializeOwned,
{
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&content)?)
}

fn save_json<T>(path: &Path, value: &[T]) -> Result<()>
where
    T: Serialize,
{
    let content = serde_json::to_string_pretty(value)?;
    fs::write(path, content)?;
    Ok(())
}
