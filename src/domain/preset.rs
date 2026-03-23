use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub id: Uuid,
    pub preset_version: u32,
    pub name: String,
    pub description: String,
    pub operation_id: String,
    pub values: BTreeMap<String, String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub built_in: bool,
}

impl Preset {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        operation_id: impl Into<String>,
        values: BTreeMap<String, String>,
        built_in: bool,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            preset_version: 1,
            name: name.into(),
            description: description.into(),
            operation_id: operation_id.into(),
            values,
            created_at: now,
            updated_at: now,
            built_in,
        }
    }
}
