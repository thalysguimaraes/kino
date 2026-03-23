use std::{
    collections::{BTreeMap, VecDeque},
    env, fs,
    path::{Path, PathBuf},
};

use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::{
    app::actions::InputMode,
    app::router::Screen,
    domain::{
        ai::AiSessionRecord,
        asset::MediaAsset,
        job::{JobProgress, JobQueue, JobRecord, JobSpec},
        operation::{OperationDefinition, OperationRegistry, OperationValues},
        preset::Preset,
    },
    infra::{
        config::{AppConfig, AppPaths, SystemStatus},
        preview::{PreviewMode, PreviewState},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusPanel {
    Files,
    Inspector,
    Operation,
    Command,
}

impl FocusPanel {
    pub fn next(self) -> Self {
        match self {
            FocusPanel::Files => FocusPanel::Inspector,
            FocusPanel::Inspector => FocusPanel::Operation,
            FocusPanel::Operation => FocusPanel::Command,
            FocusPanel::Command => FocusPanel::Files,
        }
    }

    pub fn previous(self) -> Self {
        match self {
            FocusPanel::Files => FocusPanel::Command,
            FocusPanel::Inspector => FocusPanel::Files,
            FocusPanel::Operation => FocusPanel::Inspector,
            FocusPanel::Command => FocusPanel::Operation,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Overlay {
    None,
    Help { lines: Vec<String> },
}

#[derive(Debug, Clone)]
pub struct BrowserEntry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
}

#[derive(Debug, Clone)]
pub struct BrowserState {
    pub cwd: PathBuf,
    pub entries: Vec<BrowserEntry>,
    pub selected: usize,
    pub scroll_offset: usize,
    pub filter_query: String,
    pub filter_active: bool,
    pub show_hidden: bool,
}

impl BrowserState {
    pub fn load(cwd: PathBuf) -> Result<Self> {
        let mut entries = fs::read_dir(&cwd)?
            .flatten()
            .map(|entry| {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                let is_dir = path.is_dir();
                BrowserEntry { path, name, is_dir }
            })
            .collect::<Vec<_>>();
        entries.sort_by(|left, right| match (left.is_dir, right.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => left.name.to_lowercase().cmp(&right.name.to_lowercase()),
        });
        Ok(Self {
            cwd,
            entries,
            selected: 0,
            scroll_offset: 0,
            filter_query: String::new(),
            filter_active: false,
            show_hidden: false,
        })
    }

    pub fn selected_entry(&self) -> Option<&BrowserEntry> {
        let filtered: Vec<_> = self.visible_entries();
        filtered.get(self.selected).map(|(_, entry)| *entry)
    }

    /// Returns entries filtered by: hidden files, media-only, and search query.
    pub fn visible_entries(&self) -> Vec<(usize, &BrowserEntry)> {
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                if !self.show_hidden {
                    // Hide dotfiles
                    if entry.name.starts_with('.') {
                        return false;
                    }
                    // For files (not dirs), only show media types
                    if !entry.is_dir && !is_media_file(&entry.path) {
                        return false;
                    }
                }
                // Apply search query
                if self.filter_active && !self.filter_query.is_empty() {
                    let query = self.filter_query.to_lowercase();
                    return entry.name.to_lowercase().contains(&query);
                }
                true
            })
            .collect()
    }

    // Keep old name for compatibility
    pub fn filtered_entries(&self) -> Vec<(usize, &BrowserEntry)> {
        self.visible_entries()
    }

    pub fn visible_count(&self) -> usize {
        self.visible_entries().len()
    }

    pub fn ensure_scroll(&mut self, visible_height: usize) {
        if visible_height == 0 {
            return;
        }
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        }
        if self.selected >= self.scroll_offset + visible_height {
            self.scroll_offset = self.selected - visible_height + 1;
        }
    }
}

fn is_media_file(path: &Path) -> bool {
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    let mime_type = mime.type_().as_str();
    matches!(mime_type, "video" | "image" | "audio")
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GenerateForm {
    pub fields: BTreeMap<String, String>,
    pub selected: usize,
}

impl GenerateForm {
    pub fn new() -> Self {
        let mut fields = BTreeMap::new();
        fields.insert("prompt".into(), String::new());
        fields.insert("reference_images".into(), String::new());
        fields.insert("aspect_ratio".into(), "1:1".into());
        fields.insert("image_size".into(), "1K".into());
        fields.insert(
            "output_path".into(),
            format!("generated_{}.png", Utc::now().format("%Y%m%d_%H%M%S")),
        );
        Self {
            fields,
            selected: 0,
        }
    }

    pub fn keys(&self) -> Vec<String> {
        self.fields.keys().cloned().collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobsFocus {
    Active,
    Queue,
    History,
}

impl JobsFocus {
    pub fn next(self) -> Self {
        match self {
            JobsFocus::Active => JobsFocus::Queue,
            JobsFocus::Queue => JobsFocus::History,
            JobsFocus::History => JobsFocus::Active,
        }
    }
}

#[derive(Debug)]
pub struct AppState {
    pub screen: Screen,
    pub focus: FocusPanel,
    pub jobs_focus: JobsFocus,
    pub overlay: Overlay,
    pub paths: AppPaths,
    pub config: AppConfig,
    pub system: SystemStatus,
    pub preview_mode: PreviewMode,
    pub browser: BrowserState,
    pub selected_asset: Option<MediaAsset>,
    pub preview: Option<PreviewState>,
    pub registry: OperationRegistry,
    pub operations: Vec<OperationDefinition>,
    pub operation_index: usize,
    pub operation_values: OperationValues,
    pub operation_field_index: usize,
    pub review_job: Option<JobSpec>,
    pub expert_flags: String,
    pub current_job: Option<JobSpec>,
    pub current_progress: JobProgress,
    pub current_logs: VecDeque<String>,
    pub queue: JobQueue,
    pub history: Vec<JobRecord>,
    pub presets: Vec<Preset>,
    pub ai_sessions: Vec<AiSessionRecord>,
    pub generate: GenerateForm,
    pub last_ai_session: Option<AiSessionRecord>,
    pub last_result: Option<JobRecord>,
    pub input_mode: InputMode,
    pub notices: VecDeque<String>,
    pub should_quit: bool,
    pub viewport: (u16, u16),
    pub history_selected: usize,
}

impl AppState {
    pub fn new(
        paths: AppPaths,
        config: AppConfig,
        system: SystemStatus,
        preview_mode: PreviewMode,
        registry: OperationRegistry,
        history: Vec<JobRecord>,
        mut presets: Vec<Preset>,
        ai_sessions: Vec<AiSessionRecord>,
    ) -> Result<Self> {
        let cwd = env::current_dir()?;
        let browser = BrowserState::load(cwd)?;

        let built_in_presets = built_in_presets();
        for preset in built_in_presets {
            if !presets.iter().any(|existing| existing.name == preset.name) {
                presets.push(preset);
            }
        }

        Ok(Self {
            screen: Screen::Workspace,
            focus: FocusPanel::Files,
            jobs_focus: JobsFocus::Active,
            overlay: Overlay::None,
            paths,
            config,
            system,
            preview_mode,
            browser,
            selected_asset: None,
            preview: None,
            registry,
            operations: Vec::new(),
            operation_index: 0,
            operation_values: BTreeMap::new(),
            operation_field_index: 0,
            review_job: None,
            expert_flags: String::new(),
            current_job: None,
            current_progress: JobProgress::default(),
            current_logs: VecDeque::with_capacity(500),
            queue: JobQueue::default(),
            history,
            presets,
            ai_sessions,
            generate: GenerateForm::new(),
            last_ai_session: None,
            last_result: None,
            input_mode: InputMode::Normal,
            notices: VecDeque::with_capacity(6),
            should_quit: false,
            viewport: (0, 0),
            history_selected: 0,
        })
    }

    pub fn active_operation(&self) -> Option<&OperationDefinition> {
        self.operations.get(self.operation_index)
    }

    pub fn set_asset(&mut self, asset: MediaAsset) {
        self.operations = self.registry.supported_for(&asset);
        self.operation_index = 0;
        self.operation_field_index = 0;
        self.operation_values = self
            .operations
            .first()
            .map(OperationDefinition::defaults)
            .unwrap_or_default();
        self.selected_asset = Some(asset);
        self.review_job = None;
    }

    pub fn select_operation(&mut self, index: usize) {
        self.operation_index = index.min(self.operations.len().saturating_sub(1));
        self.operation_field_index = 0;
        self.operation_values = self
            .active_operation()
            .map(OperationDefinition::defaults)
            .unwrap_or_default();
        self.review_job = None;
    }

    pub fn push_notice(&mut self, message: impl Into<String>) {
        if self.notices.len() >= 6 {
            self.notices.pop_front();
        }
        self.notices.push_back(message.into());
    }
}

fn built_in_presets() -> Vec<Preset> {
    vec![
        Preset::new(
            "MP4 H.264 web export",
            "Default H.264 export preset",
            "convert",
            BTreeMap::from([
                ("target_ext".into(), "mp4".into()),
                ("video_codec".into(), "libx264".into()),
                ("audio_codec".into(), "aac".into()),
                ("output_path".into(), String::new()),
            ]),
            true,
        ),
        Preset::new(
            "HEVC smaller-size export",
            "Use libx265 for smaller exports",
            "convert",
            BTreeMap::from([
                ("target_ext".into(), "mp4".into()),
                ("video_codec".into(), "libx265".into()),
                ("audio_codec".into(), "aac".into()),
                ("output_path".into(), String::new()),
            ]),
            true,
        ),
        Preset::new(
            "Social vertical 9:16 resize",
            "Resize to a 1080x1920 vertical frame",
            "resize",
            BTreeMap::from([
                ("dimensions".into(), "1080x1920".into()),
                ("fit".into(), "true".into()),
                ("output_ext".into(), "mp4".into()),
                ("output_path".into(), String::new()),
            ]),
            true,
        ),
        Preset::new(
            "GIF preview export",
            "Short looping clip for chat/share",
            "gif_webp",
            BTreeMap::from([
                ("start".into(), "00:00:00.0".into()),
                ("duration".into(), "00:00:03.0".into()),
                ("fps".into(), "10".into()),
                ("width".into(), "480".into()),
                ("format".into(), "gif".into()),
                ("output_path".into(), String::new()),
            ]),
            true,
        ),
        Preset::new(
            "Thumbnail extraction",
            "Poster frame capture",
            "thumbnail",
            BTreeMap::from([
                ("timestamp".into(), "00:00:01.0".into()),
                ("output_path".into(), String::new()),
            ]),
            true,
        ),
        Preset::new(
            "PNG/JPEG/WebP conversion",
            "Still image export preset",
            "convert",
            BTreeMap::from([
                ("target_ext".into(), "webp".into()),
                ("video_codec".into(), "copy".into()),
                ("audio_codec".into(), "copy".into()),
                ("output_path".into(), String::new()),
            ]),
            true,
        ),
        Preset::new(
            "Slideshow from images",
            "Directory of images to slideshow video",
            "slideshow",
            BTreeMap::from([
                ("glob_pattern".into(), "*.png".into()),
                ("seconds_per_image".into(), "3".into()),
                ("output_path".into(), "slideshow.mp4".into()),
            ]),
            true,
        ),
        Preset::new(
            "Silent video export",
            "Remove the audio track from a video",
            "remove_audio",
            BTreeMap::from([
                ("output_ext".into(), "mp4".into()),
                ("output_path".into(), String::new()),
            ]),
            true,
        ),
    ]
}
