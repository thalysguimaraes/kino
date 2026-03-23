use std::{collections::VecDeque, path::PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandPlan {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub display: String,
    pub output_paths: Vec<PathBuf>,
    pub reencode: bool,
    pub estimated_dimensions: Option<(u32, u32)>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobSpec {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub operation_id: String,
    pub operation_label: String,
    pub input_paths: Vec<PathBuf>,
    pub output_paths: Vec<PathBuf>,
    pub command: CommandPlan,
    pub duration_hint: Option<f64>,
}

impl JobSpec {
    pub fn new(
        operation_id: impl Into<String>,
        operation_label: impl Into<String>,
        input_paths: Vec<PathBuf>,
        command: CommandPlan,
        duration_hint: Option<f64>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            created_at: Utc::now(),
            operation_id: operation_id.into(),
            operation_label: operation_label.into(),
            input_paths,
            output_paths: command.output_paths.clone(),
            command,
            duration_hint,
        }
    }
}

impl JobRecord {
    pub fn state_label(&self) -> &'static str {
        match self.state {
            JobState::Pending => "pending",
            JobState::Running => "running",
            JobState::Succeeded => "succeeded",
            JobState::Failed => "failed",
            JobState::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JobProgress {
    pub percent: Option<f64>,
    pub frame: Option<u64>,
    pub fps: Option<f64>,
    pub bitrate: Option<String>,
    pub output_size_bytes: Option<u64>,
    pub elapsed_seconds: Option<f64>,
    pub eta_seconds: Option<f64>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum JobState {
    Pending,
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRecord {
    pub id: Uuid,
    pub operation_label: String,
    pub command: String,
    pub started_at: DateTime<Utc>,
    pub finished_at: DateTime<Utc>,
    pub state: JobState,
    pub input_paths: Vec<PathBuf>,
    pub output_paths: Vec<PathBuf>,
    pub summary: String,
    pub logs: Vec<String>,
}

#[derive(Debug, Default)]
pub struct JobQueue {
    pub pending: VecDeque<JobSpec>,
}

impl JobQueue {
    pub fn enqueue(&mut self, job: JobSpec) {
        self.pending.push_back(job);
    }

    pub fn dequeue(&mut self) -> Option<JobSpec> {
        self.pending.pop_front()
    }

    pub fn len(&self) -> usize {
        self.pending.len()
    }
}
