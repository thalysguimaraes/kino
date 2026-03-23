use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiRequest {
    pub model: String,
    pub prompt: String,
    pub reference_images: Vec<PathBuf>,
    pub aspect_ratio: String,
    pub image_size: String,
    pub output_path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiResult {
    pub saved_path: PathBuf,
    pub text: Option<String>,
    pub mime_type: String,
    pub raw_response: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSessionRecord {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub request: AiRequest,
    pub result: AiResult,
}

impl AiSessionRecord {
    pub fn new(request: AiRequest, result: AiResult) -> Self {
        Self {
            id: Uuid::new_v4(),
            created_at: Utc::now(),
            request,
            result,
        }
    }
}
