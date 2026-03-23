use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use base64::Engine;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct UpscaleRequest {
    pub image_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upscale_factor: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overlapping_tiles: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpscaleResponse {
    pub image: FalImage,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FalImage {
    pub url: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub file_size: Option<u64>,
    pub content_type: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpscaleModel {
    AuraSR,
    ESRGAN,
}

impl UpscaleModel {
    pub fn endpoint(&self) -> &'static str {
        match self {
            UpscaleModel::AuraSR => "https://fal.run/fal-ai/aura-sr",
            UpscaleModel::ESRGAN => "https://fal.run/fal-ai/esrgan",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            UpscaleModel::AuraSR => "AuraSR v2 (4x)",
            UpscaleModel::ESRGAN => "Real-ESRGAN",
        }
    }

    pub const ALL: &'static [UpscaleModel] = &[UpscaleModel::AuraSR, UpscaleModel::ESRGAN];
}

#[derive(Debug, Clone)]
pub struct UpscaleResult {
    pub saved_path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub model: String,
}

pub async fn upscale_image(
    api_key: &str,
    source_path: &PathBuf,
    output_path: &PathBuf,
    model: UpscaleModel,
    scale: u32,
) -> Result<UpscaleResult> {
    // Read source image and encode as base64 data URI
    let image_bytes = tokio::fs::read(source_path)
        .await
        .context("failed to read source image")?;

    let mime = mime_guess::from_path(source_path)
        .first_or_octet_stream()
        .to_string();
    let b64 = base64::engine::general_purpose::STANDARD.encode(&image_bytes);
    let data_uri = format!("data:{mime};base64,{b64}");

    // Build request
    let request = match model {
        UpscaleModel::AuraSR => UpscaleRequest {
            image_url: data_uri,
            upscale_factor: Some(4),
            overlapping_tiles: Some(true),
            checkpoint: Some("v2".to_string()),
            scale: None,
            model: None,
            face: None,
        },
        UpscaleModel::ESRGAN => UpscaleRequest {
            image_url: data_uri,
            scale: Some(scale as f32),
            model: Some("RealESRGAN_x4plus".to_string()),
            face: Some(false),
            upscale_factor: None,
            overlapping_tiles: None,
            checkpoint: None,
        },
    };

    let client = reqwest::Client::new();
    let response = client
        .post(model.endpoint())
        .header("Authorization", format!("Key {api_key}"))
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await
        .context("failed to send upscale request to fal.ai")?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        bail!("fal.ai returned {status}: {body}");
    }

    let result: UpscaleResponse = response
        .json()
        .await
        .context("failed to parse fal.ai response")?;

    // Download the upscaled image from the CDN URL
    let image_response = client
        .get(&result.image.url)
        .send()
        .await
        .context("failed to download upscaled image")?;

    let image_bytes = image_response
        .bytes()
        .await
        .context("failed to read upscaled image bytes")?;

    // Save to output path
    if let Some(parent) = output_path.parent() {
        tokio::fs::create_dir_all(parent).await.ok();
    }
    tokio::fs::write(output_path, &image_bytes)
        .await
        .context("failed to save upscaled image")?;

    Ok(UpscaleResult {
        saved_path: output_path.clone(),
        width: result.image.width.unwrap_or(0),
        height: result.image.height.unwrap_or(0),
        model: model.label().to_string(),
    })
}
