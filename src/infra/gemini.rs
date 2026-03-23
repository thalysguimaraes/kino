use std::fs;

use anyhow::{Context, Result, bail};
use base64::{Engine as _, engine::general_purpose};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::ai::{AiRequest, AiResult, AiSessionRecord};

const API_BASE: &str = "https://generativelanguage.googleapis.com/v1beta";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct GenerateContentRequest {
    contents: Vec<Content>,
    generation_config: GenerationConfig,
}

#[derive(Debug, Serialize)]
struct Content {
    parts: Vec<Part>,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
enum Part {
    Text { text: String },
    InlineData { inline_data: InlineData },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct InlineData {
    mime_type: String,
    data: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct GenerationConfig {
    image_config: ImageConfig,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ImageConfig {
    aspect_ratio: String,
    image_size: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GenerateContentResponse {
    candidates: Vec<Candidate>,
}

#[derive(Debug, Deserialize)]
struct Candidate {
    content: CandidateContent,
}

#[derive(Debug, Deserialize)]
struct CandidateContent {
    parts: Vec<ResponsePart>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResponsePart {
    text: Option<String>,
    inline_data: Option<ResponseInlineData>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResponseInlineData {
    mime_type: String,
    data: String,
}

pub async fn generate_image(api_key: &str, request: AiRequest) -> Result<AiSessionRecord> {
    let client = Client::new();
    let endpoint = format!("{API_BASE}/models/{}:generateContent", request.model);

    let mut parts = vec![Part::Text {
        text: request.prompt.clone(),
    }];

    for reference in &request.reference_images {
        let bytes = fs::read(reference)
            .with_context(|| format!("failed to read reference image {}", reference.display()))?;
        let mime_type = mime_guess::from_path(reference)
            .first_or_octet_stream()
            .essence_str()
            .to_string();
        parts.push(Part::InlineData {
            inline_data: InlineData {
                mime_type,
                data: general_purpose::STANDARD.encode(bytes),
            },
        });
    }

    let body = GenerateContentRequest {
        contents: vec![Content { parts }],
        generation_config: GenerationConfig {
            image_config: ImageConfig {
                aspect_ratio: request.aspect_ratio.clone(),
                image_size: request.image_size.clone(),
            },
        },
    };

    let response = client
        .post(endpoint)
        .header("x-goog-api-key", api_key)
        .json(&body)
        .send()
        .await
        .context("failed to reach Gemini API")?
        .error_for_status()
        .context("Gemini API returned an error")?;

    let raw_value: Value = response.json().await?;
    let parsed: GenerateContentResponse = serde_json::from_value(raw_value.clone())?;
    let Some(candidate) = parsed.candidates.first() else {
        bail!("Gemini response did not include a candidate");
    };

    let text = candidate
        .content
        .parts
        .iter()
        .find_map(|part| part.text.clone());
    let image_part = candidate
        .content
        .parts
        .iter()
        .find_map(|part| part.inline_data.as_ref())
        .context("Gemini response did not include an image payload")?;

    let bytes = general_purpose::STANDARD
        .decode(&image_part.data)
        .context("failed to decode Gemini image payload")?;

    if let Some(parent) = request.output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&request.output_path, bytes)?;

    let result = AiResult {
        saved_path: request.output_path.clone(),
        text,
        mime_type: image_part.mime_type.clone(),
        raw_response: raw_value,
    };

    Ok(AiSessionRecord::new(request, result))
}
