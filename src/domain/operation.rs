use std::{collections::BTreeMap, path::PathBuf};

use crate::domain::{
    asset::{AssetKind, MediaAsset},
    job::{CommandPlan, JobSpec},
};
use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum OperationCategory {
    Inspect,
    Video,
    Image,
    Extract,
    Audio,
    Generate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputSupport {
    AnyFile,
    Video,
    Image,
    Audio,
    Directory,
}

#[derive(Debug, Clone)]
pub enum FieldType {
    Text,
    Path,
    Choice(&'static [&'static str]),
    Boolean,
}

#[derive(Debug, Clone)]
pub struct OperationField {
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub field_type: FieldType,
    pub default_value: &'static str,
}

pub type OperationValues = BTreeMap<String, String>;

#[derive(Debug, Clone)]
pub struct OperationContext {
    pub ffmpeg_bin: PathBuf,
    pub cwd: PathBuf,
    pub asset: MediaAsset,
    pub overwrite_mode: OverwriteMode,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum OverwriteMode {
    Ask,
    AutoRename,
    Overwrite,
    Fail,
}

impl OverwriteMode {
    pub fn flag(self) -> &'static str {
        match self {
            Self::Overwrite => "-y",
            Self::Fail | Self::Ask | Self::AutoRename => "-n",
        }
    }
}

#[derive(Debug, Clone)]
pub struct OperationDefinition {
    pub id: &'static str,
    pub label: &'static str,
    pub category: OperationCategory,
    pub supported_inputs: &'static [InputSupport],
    pub fields: &'static [OperationField],
    pub builder: fn(&OperationContext, &OperationValues) -> Result<CommandPlan>,
}

impl OperationDefinition {
    pub fn supports(&self, asset: &MediaAsset) -> bool {
        self.supported_inputs.iter().any(|support| match support {
            InputSupport::AnyFile => asset.is_file(),
            InputSupport::Video => asset.kind == AssetKind::Video,
            InputSupport::Image => {
                matches!(asset.kind, AssetKind::Image | AssetKind::GeneratedImage)
            }
            InputSupport::Audio => asset.kind == AssetKind::Audio,
            InputSupport::Directory => asset.kind == AssetKind::Directory,
        })
    }

    pub fn defaults(&self) -> OperationValues {
        self.fields
            .iter()
            .map(|field| (field.key.to_string(), field.default_value.to_string()))
            .collect()
    }

    pub fn build_job(
        &self,
        context: &OperationContext,
        values: &OperationValues,
    ) -> Result<JobSpec> {
        let command = (self.builder)(context, values)?;
        let duration_hint = context
            .asset
            .probe
            .as_ref()
            .and_then(|probe| probe.duration_seconds());
        Ok(JobSpec::new(
            self.id,
            self.label,
            vec![context.asset.path.clone()],
            command,
            duration_hint,
        ))
    }
}

#[derive(Debug, Default, Clone)]
pub struct OperationRegistry {
    definitions: Vec<OperationDefinition>,
}

impl OperationRegistry {
    pub fn new(definitions: Vec<OperationDefinition>) -> Self {
        Self { definitions }
    }

    pub fn supported_for(&self, asset: &MediaAsset) -> Vec<OperationDefinition> {
        self.definitions
            .iter()
            .filter(|definition| definition.supports(asset))
            .cloned()
            .collect()
    }
}

pub fn output_path(values: &OperationValues, key: &str, fallback: PathBuf) -> PathBuf {
    values
        .get(key)
        .filter(|value| !value.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or(fallback)
}

pub fn bool_value(values: &OperationValues, key: &str) -> bool {
    values
        .get(key)
        .map(|value| matches!(value.as_str(), "true" | "1" | "yes" | "on"))
        .unwrap_or(false)
}

pub fn required<'a>(values: &'a OperationValues, key: &str) -> Result<&'a str> {
    values
        .get(key)
        .map(String::as_str)
        .filter(|value| !value.trim().is_empty())
        .with_context(|| format!("missing required field: {key}"))
}

pub fn parse_dimensions(value: &str) -> Result<(u32, u32)> {
    let (width, height) = value
        .split_once('x')
        .ok_or_else(|| anyhow!("expected dimensions in WIDTHxHEIGHT form"))?;
    let width = width.parse::<u32>().context("invalid width")?;
    let height = height.parse::<u32>().context("invalid height")?;
    Ok((width, height))
}

pub fn with_common_prefix(context: &OperationContext, args: Vec<String>) -> Vec<String> {
    let mut full = Vec::with_capacity(args.len() + 1);
    full.push(context.overwrite_mode.flag().to_string());
    full.extend(args);
    full
}

pub fn shell_display(program: &PathBuf, args: &[String]) -> String {
    std::iter::once(program.to_string_lossy().to_string())
        .chain(args.iter().map(|arg| shell_escape(arg)))
        .collect::<Vec<_>>()
        .join(" ")
}

fn shell_escape(value: &str) -> String {
    if value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '/' | '.' | '_' | '-' | ':' | '='))
    {
        value.to_string()
    } else {
        format!("'{}'", value.replace('\'', "'\"'\"'"))
    }
}
