use std::path::PathBuf;

use crate::{
    domain::{ai::AiSessionRecord, job::JobSpec, probe::ProbeData},
    infra::{fal::UpscaleResult, ffmpeg::JobWorkerEvent, preview::PreviewState},
};

#[derive(Debug)]
pub enum AppMessage {
    ProbeLoaded { path: PathBuf, probe: ProbeData },
    ProbeFailed { path: PathBuf, error: String },
    PreviewLoaded { preview: PreviewState },
    PreviewFailed { path: PathBuf, error: String },
    JobQueued(JobSpec),
    JobWorker(JobWorkerEvent),
    GenerateCompleted(AiSessionRecord),
    GenerateFailed(String),
    UpscaleCompleted(UpscaleResult),
    UpscaleFailed(String),
}

#[derive(Debug, Clone)]
pub enum InputTarget {
    OperationField(String),
    GenerateField(String),
    ExpertFlags,
}

#[derive(Debug, Clone, Default)]
pub enum InputMode {
    #[default]
    Normal,
    Editing {
        target: InputTarget,
        buffer: String,
    },
    FuzzySearch,
}
