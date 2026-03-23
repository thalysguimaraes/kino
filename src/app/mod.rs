pub mod actions;
pub mod router;
pub mod state;

use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
};

use anyhow::{Context, Result, anyhow};
use arboard::Clipboard;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui_image::{picker::Picker, protocol::StatefulProtocol};
use tokio::runtime::Handle;
use tokio_util::sync::CancellationToken;

use crate::{
    app::{
        actions::{AppMessage, InputMode, InputTarget},
        router::{Screen, next, previous},
        state::{AppState, FocusPanel, Overlay},
    },
    domain::{
        ai::AiRequest,
        asset::{AssetKind, MediaAsset},
        job::{JobProgress, JobSpec},
        operation::{OperationContext, OperationRegistry},
    },
    infra::{
        config::{AppConfig, AppPaths, detect_system},
        fal,
        ffmpeg::{self, JobWorkerEvent},
        ffprobe, gemini, history,
        preview::{cache_path_for, derived_preview_path, detect_preview_mode, prepare_preview},
        secrets,
    },
    operations,
};

pub struct App {
    pub state: AppState,
    runtime: Handle,
    worker_tx: Sender<AppMessage>,
    worker_rx: Receiver<AppMessage>,
    running_job: Option<Arc<CancellationToken>>,
    clipboard: Option<Clipboard>,
    picker: Picker,
    pub preview_protocol: Option<StatefulProtocol>,
}

impl App {
    pub fn bootstrap(runtime: Handle, initial_path: Option<PathBuf>) -> Result<Self> {
        let paths = AppPaths::discover()?;
        let config = AppConfig::load(&paths)?;
        let system = detect_system(&config);
        let preview_mode = detect_preview_mode(config.preview_mode);
        let picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
        let registry = OperationRegistry::new(operations::registry());
        let history_records = history::load_jobs(&paths).unwrap_or_default();
        let presets = history::load_presets(&paths).unwrap_or_default();
        let ai_sessions = history::load_ai_sessions(&paths).unwrap_or_default();
        let state = AppState::new(
            paths,
            config,
            system,
            preview_mode,
            registry,
            history_records,
            presets,
            ai_sessions,
        )?;
        let (worker_tx, worker_rx) = mpsc::channel();
        let clipboard = Clipboard::new().ok();
        let mut app = Self {
            state,
            runtime,
            worker_tx,
            worker_rx,
            running_job: None,
            clipboard,
            picker,
            preview_protocol: None,
        };

        if let Some(path) = initial_path {
            app.load_path(path)?;
        }

        Ok(app)
    }

    pub fn drain_worker_messages(&mut self) {
        while let Ok(message) = self.worker_rx.try_recv() {
            self.handle_worker(message);
        }
    }

    pub fn on_tick(&mut self) {
        if self.state.current_job.is_none() && self.running_job.is_none() {
            self.maybe_start_next_job();
        }
    }

    pub fn handle_post_draw(&mut self) {
        if let Some(protocol) = &mut self.preview_protocol {
            if let Some(result) = protocol.last_encoding_result() {
                if let Err(error) = result {
                    self.state
                        .push_notice(format!("Preview render failed: {error}"));
                }
            }
        }
    }

    pub fn handle_resize(&mut self, width: u16, height: u16) {
        self.state.viewport = (width, height);
    }

    pub fn handle_paste(&mut self, value: String) -> Result<()> {
        match &mut self.state.input_mode {
            InputMode::Normal => self.load_path(PathBuf::from(value.trim()))?,
            InputMode::Editing { buffer, .. } => buffer.push_str(&value),
            InputMode::FuzzySearch => self.state.browser.filter_query.push_str(&value),
        }
        Ok(())
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Result<bool> {
        // Overlay takes priority
        if !matches!(self.state.overlay, Overlay::None) {
            match key.code {
                KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('?') => {
                    self.state.overlay = Overlay::None;
                }
                _ => {}
            }
            return Ok(self.state.should_quit);
        }

        // Fuzzy search mode
        if matches!(self.state.input_mode, InputMode::FuzzySearch) {
            self.handle_fuzzy_key(key)?;
            return Ok(self.state.should_quit);
        }

        // Input editing mode
        if matches!(self.state.input_mode, InputMode::Editing { .. }) {
            self.handle_input_key(key)?;
            return Ok(self.state.should_quit);
        }

        // Global keys
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Char('c') => {
                    self.state.should_quit = true;
                    return Ok(true);
                }
                KeyCode::Char('l') => {
                    self.state.screen = next(self.state.screen);
                    return Ok(false);
                }
                KeyCode::Char('h') => {
                    self.state.screen = previous(self.state.screen);
                    return Ok(false);
                }
                _ => {}
            }
        }

        match key.code {
            KeyCode::Char('q') => self.state.should_quit = true,
            KeyCode::F(1) => self.state.screen = Screen::Workspace,
            KeyCode::F(2) => self.state.screen = Screen::Jobs,
            KeyCode::F(3) => self.state.screen = Screen::Generate,
            KeyCode::F(4) => self.state.screen = Screen::Settings,
            KeyCode::Char('?') => self.show_help(),
            _ => self.handle_screen_key(key)?,
        }
        Ok(self.state.should_quit)
    }

    fn handle_screen_key(&mut self, key: KeyEvent) -> Result<()> {
        match self.state.screen {
            Screen::Workspace => self.handle_workspace_key(key),
            Screen::Jobs => self.handle_jobs_key(key),
            Screen::Generate => self.handle_generate_key(key),
            Screen::Settings => self.handle_settings_key(key),
        }
    }

    // ── Workspace ────────────────────────────────────────────────

    fn handle_workspace_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Tab => {
                self.state.focus = self.state.focus.next();
                return Ok(());
            }
            KeyCode::BackTab => {
                self.state.focus = self.state.focus.previous();
                return Ok(());
            }
            _ => {}
        }

        match self.state.focus {
            FocusPanel::Files => self.handle_files_key(key),
            FocusPanel::Inspector => self.handle_inspector_key(key),
            FocusPanel::Operation => self.handle_operation_key(key),
            FocusPanel::Command => self.handle_command_key(key),
        }
    }

    fn handle_files_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                self.state.browser.selected = self.state.browser.selected.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                let max = self.state.browser.visible_count();
                if self.state.browser.selected + 1 < max {
                    self.state.browser.selected += 1;
                }
            }
            KeyCode::Enter => {
                if let Some(entry) = self.state.browser.selected_entry().cloned() {
                    self.load_path(entry.path)?;
                    // Auto-advance to Inspector when file is selected
                    if self.state.selected_asset.is_some() {
                        self.state.focus = FocusPanel::Inspector;
                    }
                }
            }
            KeyCode::Backspace => {
                if let Some(parent) = self.state.browser.cwd.parent() {
                    self.state.browser =
                        crate::app::state::BrowserState::load(parent.to_path_buf())?;
                }
            }
            KeyCode::Char('/') => {
                self.state.browser.filter_active = true;
                self.state.browser.filter_query.clear();
                self.state.browser.selected = 0;
                self.state.input_mode = InputMode::FuzzySearch;
            }
            KeyCode::Char('r') => {
                self.state.browser =
                    crate::app::state::BrowserState::load(self.state.browser.cwd.clone())?;
            }
            KeyCode::Char('.') => {
                // Toggle hidden files
                self.state.browser.show_hidden = !self.state.browser.show_hidden;
                self.state.browser.selected = 0;
                self.state.browser.scroll_offset = 0;
                self.state.push_notice(if self.state.browser.show_hidden {
                    "Showing all files"
                } else {
                    "Hiding dotfiles & non-media"
                });
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_inspector_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Char('r') => {
                if let Some(asset) = self.state.selected_asset.as_ref() {
                    self.spawn_probe(asset.path.clone());
                }
            }
            KeyCode::Char('u') => {
                // AI Upscale (fal.ai)
                self.run_upscale()?;
            }
            KeyCode::Enter => {
                // Advance to operation panel
                if self.state.selected_asset.is_some() {
                    self.state.focus = FocusPanel::Operation;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_operation_key(&mut self, key: KeyEvent) -> Result<()> {
        use crate::domain::operation::FieldType;

        // Get the current field's type for context-aware key handling
        let current_field = self
            .state
            .active_operation()
            .and_then(|op| op.fields.get(self.state.operation_field_index));
        let field_type = current_field.map(|f| &f.field_type);

        match key.code {
            // Left/Right: cycle operation OR cycle Choice value
            KeyCode::Left => {
                if let Some(FieldType::Choice(options)) = field_type {
                    self.cycle_choice_field(current_field.unwrap().key, options, false);
                } else if self.state.operation_index > 0 {
                    self.state.select_operation(self.state.operation_index - 1);
                }
            }
            KeyCode::Right => {
                if let Some(FieldType::Choice(options)) = field_type {
                    self.cycle_choice_field(current_field.unwrap().key, options, true);
                } else if self.state.operation_index + 1 < self.state.operations.len() {
                    self.state.select_operation(self.state.operation_index + 1);
                }
            }
            // h/l: always cycle operations (vim-style)
            KeyCode::Char('h') => {
                if self.state.operation_index > 0 {
                    self.state.select_operation(self.state.operation_index - 1);
                }
            }
            KeyCode::Char('l') => {
                if self.state.operation_index + 1 < self.state.operations.len() {
                    self.state.select_operation(self.state.operation_index + 1);
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.state.operation_field_index =
                    self.state.operation_field_index.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if let Some(operation) = self.state.active_operation() {
                    let max = operation.fields.len().saturating_sub(1);
                    self.state.operation_field_index =
                        (self.state.operation_field_index + 1).min(max);
                }
            }
            KeyCode::Char(' ') => {
                // Space: toggle Boolean, cycle Choice forward
                if let Some(FieldType::Boolean) = field_type {
                    self.toggle_boolean_field(current_field.unwrap().key);
                } else if let Some(FieldType::Choice(options)) = field_type {
                    self.cycle_choice_field(current_field.unwrap().key, options, true);
                }
            }
            KeyCode::Char('e') => {
                if let Some(operation) = self.state.active_operation() {
                    if let Some(field) = operation.fields.get(self.state.operation_field_index) {
                        match &field.field_type {
                            FieldType::Choice(options) => {
                                // e on Choice: cycle forward
                                self.cycle_choice_field(field.key, options, true);
                            }
                            FieldType::Boolean => {
                                self.toggle_boolean_field(field.key);
                            }
                            _ => {
                                let current = self
                                    .state
                                    .operation_values
                                    .get(field.key)
                                    .cloned()
                                    .unwrap_or_default();
                                self.state.input_mode = InputMode::Editing {
                                    target: InputTarget::OperationField(field.key.to_string()),
                                    buffer: current,
                                };
                            }
                        }
                    }
                }
            }
            KeyCode::Char('p') => self.apply_matching_preset(),
            KeyCode::Char('s') => self.save_current_preset()?,
            KeyCode::Char('r') | KeyCode::Enter => {
                self.build_review_job()?;
                // Auto-advance to command panel
                self.state.focus = FocusPanel::Command;
            }
            _ => {}
        }
        Ok(())
    }

    fn cycle_choice_field(&mut self, key: &str, options: &[&str], forward: bool) {
        let current = self
            .state
            .operation_values
            .get(key)
            .map(String::as_str)
            .unwrap_or("");
        let current_idx = options.iter().position(|o| *o == current).unwrap_or(0);
        let next_idx = if forward {
            (current_idx + 1) % options.len()
        } else {
            (current_idx + options.len() - 1) % options.len()
        };
        self.state
            .operation_values
            .insert(key.to_string(), options[next_idx].to_string());
        self.build_review_job().ok();
    }

    fn toggle_boolean_field(&mut self, key: &str) {
        let current = self
            .state
            .operation_values
            .get(key)
            .map(|v| v == "true")
            .unwrap_or(false);
        self.state
            .operation_values
            .insert(key.to_string(), if current { "false" } else { "true" }.to_string());
        self.build_review_job().ok();
    }

    fn handle_command_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Char('c') => self.copy_review_command()?,
            KeyCode::Char('e') => {
                self.state.input_mode = InputMode::Editing {
                    target: InputTarget::ExpertFlags,
                    buffer: self.state.expert_flags.clone(),
                };
            }
            KeyCode::Char('r') => self.enqueue_or_start_review(false)?,
            KeyCode::Char('a') => self.enqueue_or_start_review(true)?,
            KeyCode::Char('b') => self.state.focus = FocusPanel::Operation,
            _ => {}
        }
        Ok(())
    }

    // ── Jobs ─────────────────────────────────────────────────────

    fn handle_jobs_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Tab => {
                self.state.jobs_focus = self.state.jobs_focus.next();
            }
            KeyCode::Char('c') | KeyCode::Char('x') => {
                if let Some(token) = &self.running_job {
                    token.cancel();
                    self.state.push_notice("Cancellation requested");
                }
            }
            KeyCode::Char('o') => {
                if let Some(record) = &self.state.last_result {
                    if let Some(first) = record.output_paths.first() {
                        self.load_path(first.clone())?;
                        self.state.screen = Screen::Workspace;
                    }
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if self.state.jobs_focus == crate::app::state::JobsFocus::History {
                    self.state.history_selected =
                        self.state.history_selected.saturating_sub(1);
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.state.jobs_focus == crate::app::state::JobsFocus::History {
                    let max = self.state.history.len().saturating_sub(1);
                    self.state.history_selected =
                        (self.state.history_selected + 1).min(max);
                }
            }
            KeyCode::Enter => {
                if self.state.jobs_focus == crate::app::state::JobsFocus::History {
                    if let Some(record) = self.state.history.get(self.state.history_selected) {
                        self.state.last_result = Some(record.clone());
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    // ── Generate ─────────────────────────────────────────────────

    fn handle_generate_key(&mut self, key: KeyEvent) -> Result<()> {
        let keys = self.state.generate.keys();
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                self.state.generate.selected = self.state.generate.selected.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.state.generate.selected =
                    (self.state.generate.selected + 1).min(keys.len().saturating_sub(1));
            }
            KeyCode::Char('e') => {
                if let Some(field) = keys.get(self.state.generate.selected) {
                    let current = self
                        .state
                        .generate
                        .fields
                        .get(field)
                        .cloned()
                        .unwrap_or_default();
                    self.state.input_mode = InputMode::Editing {
                        target: InputTarget::GenerateField(field.clone()),
                        buffer: current,
                    };
                }
            }
            KeyCode::Char('r') => self.run_generate_request()?,
            KeyCode::Char('u') => {
                if let Some(session) = &self.state.last_ai_session {
                    self.load_path(session.result.saved_path.clone())?;
                    self.state.screen = Screen::Workspace;
                    self.state.focus = FocusPanel::Operation;
                }
            }
            _ => {}
        }
        Ok(())
    }

    // ── Settings ─────────────────────────────────────────────────

    fn handle_settings_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Char('t') => {
                self.state.system = crate::infra::config::detect_system(&self.state.config);
                self.state.push_notice("System capabilities refreshed");
            }
            KeyCode::Char('o') => {
                self.state.config.overwrite_mode = match self.state.config.overwrite_mode {
                    crate::domain::operation::OverwriteMode::Ask => {
                        crate::domain::operation::OverwriteMode::AutoRename
                    }
                    crate::domain::operation::OverwriteMode::AutoRename => {
                        crate::domain::operation::OverwriteMode::Overwrite
                    }
                    crate::domain::operation::OverwriteMode::Overwrite => {
                        crate::domain::operation::OverwriteMode::Fail
                    }
                    crate::domain::operation::OverwriteMode::Fail => {
                        crate::domain::operation::OverwriteMode::Ask
                    }
                };
                self.state.config.save(&self.state.paths)?;
            }
            _ => {}
        }
        Ok(())
    }

    // ── Input modes ──────────────────────────────────────────────

    fn handle_fuzzy_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Esc => {
                self.state.browser.filter_active = false;
                self.state.browser.filter_query.clear();
                self.state.browser.selected = 0;
                self.state.input_mode = InputMode::Normal;
            }
            KeyCode::Enter => {
                // Select current item and exit filter
                if let Some(entry) = self.state.browser.selected_entry().cloned() {
                    self.state.browser.filter_active = false;
                    self.state.browser.filter_query.clear();
                    self.state.input_mode = InputMode::Normal;
                    self.load_path(entry.path)?;
                    if self.state.selected_asset.is_some() {
                        self.state.focus = FocusPanel::Inspector;
                    }
                } else {
                    self.state.browser.filter_active = false;
                    self.state.browser.filter_query.clear();
                    self.state.browser.selected = 0;
                    self.state.input_mode = InputMode::Normal;
                }
            }
            KeyCode::Backspace => {
                self.state.browser.filter_query.pop();
                self.state.browser.selected = 0;
            }
            KeyCode::Up => {
                self.state.browser.selected = self.state.browser.selected.saturating_sub(1);
            }
            KeyCode::Down => {
                let max = self.state.browser.visible_count();
                if self.state.browser.selected + 1 < max {
                    self.state.browser.selected += 1;
                }
            }
            KeyCode::Char(c) => {
                self.state.browser.filter_query.push(c);
                self.state.browser.selected = 0;
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_input_key(&mut self, key: KeyEvent) -> Result<()> {
        let mut commit = false;
        let mut cancel = false;
        match &mut self.state.input_mode {
            InputMode::Editing { buffer, .. } => match key.code {
                KeyCode::Esc => cancel = true,
                KeyCode::Enter => commit = true,
                KeyCode::Backspace => {
                    buffer.pop();
                }
                KeyCode::Char(character) => buffer.push(character),
                _ => {}
            },
            InputMode::Normal | InputMode::FuzzySearch => {}
        }

        if commit {
            let mode = std::mem::take(&mut self.state.input_mode);
            if let InputMode::Editing { target, buffer } = mode {
                match target {
                    InputTarget::OperationField(key) => {
                        self.state.operation_values.insert(key, buffer);
                        self.build_review_job().ok();
                    }
                    InputTarget::GenerateField(key) => {
                        self.state.generate.fields.insert(key, buffer);
                    }
                    InputTarget::ExpertFlags => {
                        self.state.expert_flags = buffer;
                        self.build_review_job().ok();
                    }
                }
            }
        } else if cancel {
            self.state.input_mode = InputMode::Normal;
        }
        Ok(())
    }

    // ── Help overlay ─────────────────────────────────────────────

    fn show_help(&mut self) {
        let lines = match self.state.screen {
            Screen::Workspace => match self.state.focus {
                FocusPanel::Files => vec![
                    "FILES PANEL".into(),
                    "".into(),
                    "j/k or Up/Down  Navigate files".into(),
                    "Enter           Open file or directory".into(),
                    "Backspace       Go to parent directory".into(),
                    "/               Fuzzy filter files".into(),
                    "r               Refresh directory".into(),
                    "Tab             Move to next panel".into(),
                ],
                FocusPanel::Inspector => vec![
                    "INSPECTOR PANEL".into(),
                    "".into(),
                    "r       Re-probe file metadata".into(),
                    "u       AI upscale image (fal.ai, requires FAL_KEY)".into(),
                    "Enter   Move to Operation panel".into(),
                    "Tab     Move to next panel".into(),
                ],
                FocusPanel::Operation => vec![
                    "OPERATION PANEL".into(),
                    "".into(),
                    "Left/Right   Switch between operations".into(),
                    "j/k          Navigate fields".into(),
                    "e            Edit selected field".into(),
                    "p            Load matching preset".into(),
                    "s            Save current as preset".into(),
                    "Enter/r      Build command and advance".into(),
                    "Tab          Move to next panel".into(),
                ],
                FocusPanel::Command => vec![
                    "COMMAND PANEL".into(),
                    "".into(),
                    "r   Run job immediately".into(),
                    "a   Add to queue".into(),
                    "c   Copy command to clipboard".into(),
                    "e   Edit expert flags".into(),
                    "b   Back to Operation panel".into(),
                    "Tab Move to next panel".into(),
                ],
            },
            Screen::Jobs => vec![
                "JOBS SCREEN".into(),
                "".into(),
                "c/x     Cancel active job".into(),
                "o       Open output in Workspace".into(),
                "j/k     Navigate history".into(),
                "Enter   Load history entry".into(),
                "Tab     Switch focus area".into(),
            ],
            Screen::Generate => vec![
                "GENERATE SCREEN".into(),
                "".into(),
                "j/k   Navigate fields".into(),
                "e     Edit selected field".into(),
                "r     Run Gemini request".into(),
                "u     Use result in Workspace".into(),
            ],
            Screen::Settings => vec![
                "SETTINGS SCREEN".into(),
                "".into(),
                "t   Refresh system checks".into(),
                "o   Cycle overwrite mode".into(),
            ],
        };
        self.state.overlay = Overlay::Help { lines };
    }

    // ── Core operations ──────────────────────────────────────────

    fn load_path(&mut self, path: PathBuf) -> Result<()> {
        let canonical = if path.exists() {
            path.canonicalize().unwrap_or(path)
        } else {
            path
        };

        if canonical.is_dir() {
            self.state.browser = crate::app::state::BrowserState::load(canonical.clone())?;
            // Don't set directory as selected asset — just browse into it.
            // Clear stale state only if no file was previously selected.
            self.state.screen = Screen::Workspace;
            self.state.focus = FocusPanel::Files;
        } else {
            let asset = MediaAsset::from_path(canonical.clone());
            self.state.set_asset(asset);
            self.state.screen = Screen::Workspace;
            self.spawn_probe(canonical.clone());
            if matches!(
                self.state.selected_asset.as_ref().map(|asset| &asset.kind),
                Some(AssetKind::Image | AssetKind::GeneratedImage | AssetKind::Video)
            ) {
                let kind = self
                    .state
                    .selected_asset
                    .as_ref()
                    .map(|asset| asset.kind.clone())
                    .unwrap_or(AssetKind::Unknown);
                self.spawn_preview(canonical, kind);
            }
        }
        Ok(())
    }

    fn spawn_probe(&self, path: PathBuf) {
        if let Some(probe) = ffprobe::load_cached_probe(&path, &self.state.paths) {
            let _ = self.worker_tx.send(AppMessage::ProbeLoaded { path, probe });
            return;
        }
        let ffprobe_bin = self.state.config.ffprobe_bin();
        let Some(ffprobe_bin) = ffprobe_bin else {
            let _ = self.worker_tx.send(AppMessage::ProbeFailed {
                path,
                error: "ffprobe not found".to_string(),
            });
            return;
        };
        let tx = self.worker_tx.clone();
        let paths = self.state.paths.clone();
        self.runtime.spawn(async move {
            match ffprobe::probe_media(&ffprobe_bin, &path, &paths).await {
                Ok(probe) => {
                    let _ = tx.send(AppMessage::ProbeLoaded { path, probe });
                }
                Err(error) => {
                    let _ = tx.send(AppMessage::ProbeFailed {
                        path,
                        error: error.to_string(),
                    });
                }
            }
        });
    }

    fn spawn_preview(&self, path: PathBuf, kind: AssetKind) {
        let tx = self.worker_tx.clone();
        let paths = self.state.paths.clone();
        let path_for_error = path.clone();
        let ffmpeg_bin = self.state.config.ffmpeg_bin();
        self.runtime.spawn(async move {
            let source_for_preview = match kind {
                AssetKind::Video => {
                    let Some(ffmpeg_bin) = ffmpeg_bin else {
                        let _ = tx.send(AppMessage::PreviewFailed {
                            path: path_for_error.clone(),
                            error: "ffmpeg not found for video preview".to_string(),
                        });
                        return;
                    };
                    let preview_frame = derived_preview_path("video_frame", &path, &paths);
                    if !preview_frame.exists() {
                        let output = tokio::process::Command::new(ffmpeg_bin)
                            .arg("-y")
                            .arg("-ss")
                            .arg("00:00:01.0")
                            .arg("-i")
                            .arg(&path)
                            .arg("-frames:v")
                            .arg("1")
                            .arg(&preview_frame)
                            .output()
                            .await;
                        match output {
                            Ok(result) if result.status.success() => {}
                            Ok(result) => {
                                let stderr = String::from_utf8_lossy(&result.stderr);
                                let _ = tx.send(AppMessage::PreviewFailed {
                                    path: path_for_error.clone(),
                                    error: format!(
                                        "FFmpeg preview extraction failed: {}",
                                        stderr.lines().next().unwrap_or("unknown error")
                                    ),
                                });
                                return;
                            }
                            Err(error) => {
                                let _ = tx.send(AppMessage::PreviewFailed {
                                    path: path_for_error.clone(),
                                    error: error.to_string(),
                                });
                                return;
                            }
                        }
                    }
                    preview_frame
                }
                _ => path.clone(),
            };

            match tokio::task::spawn_blocking(move || {
                let target = cache_path_for(&source_for_preview, &paths);
                if source_for_preview != target {
                    prepare_preview(&source_for_preview, &paths)
                } else {
                    prepare_preview(&path, &paths)
                }
            })
            .await
            {
                Ok(Ok(preview)) => {
                    let _ = tx.send(AppMessage::PreviewLoaded { preview });
                }
                Ok(Err(error)) => {
                    let _ = tx.send(AppMessage::PreviewFailed {
                        path: path_for_error.clone(),
                        error: error.to_string(),
                    });
                }
                Err(error) => {
                    let _ = tx.send(AppMessage::PreviewFailed {
                        path: path_for_error,
                        error: error.to_string(),
                    });
                }
            }
        });
    }

    fn build_review_job(&mut self) -> Result<()> {
        let asset = self
            .state
            .selected_asset
            .clone()
            .context("select a file before building a job")?;
        let operation = self
            .state
            .active_operation()
            .cloned()
            .context("no operation available for selected asset")?;
        let ffmpeg_bin = self
            .state
            .config
            .ffmpeg_bin()
            .context("ffmpeg binary not found")?;
        let context = OperationContext {
            ffmpeg_bin,
            cwd: self.state.browser.cwd.clone(),
            asset,
            overwrite_mode: self.state.config.overwrite_mode,
        };
        let mut job = operation.build_job(&context, &self.state.operation_values)?;
        if !self.state.expert_flags.trim().is_empty() {
            let extra = self
                .state
                .expert_flags
                .split_whitespace()
                .map(str::to_string)
                .collect::<Vec<_>>();
            let insert_at = job
                .command
                .args
                .len()
                .saturating_sub(job.output_paths.len());
            for (offset, arg) in extra.iter().enumerate() {
                job.command.args.insert(insert_at + offset, arg.clone());
            }
            job.command.display =
                crate::domain::operation::shell_display(&job.command.program, &job.command.args);
        }
        self.state.review_job = Some(job);
        Ok(())
    }

    fn copy_review_command(&mut self) -> Result<()> {
        let Some(job) = self.state.review_job.as_ref() else {
            return Ok(());
        };
        if let Some(clipboard) = &mut self.clipboard {
            clipboard.set_text(job.command.display.clone())?;
            self.state.push_notice("Command copied to clipboard");
        } else {
            self.state
                .push_notice("Clipboard unavailable on this system");
        }
        Ok(())
    }

    fn enqueue_or_start_review(&mut self, always_queue: bool) -> Result<()> {
        let job = self
            .state
            .review_job
            .clone()
            .context("build a job before running it")?;
        if always_queue || self.state.current_job.is_some() || self.running_job.is_some() {
            self.state.queue.enqueue(job.clone());
            self.state.push_notice("Job added to queue");
            let _ = self.worker_tx.send(AppMessage::JobQueued(job));
        } else {
            self.start_job(job);
        }
        self.state.screen = Screen::Jobs;
        Ok(())
    }

    fn maybe_start_next_job(&mut self) {
        if self.state.current_job.is_none() {
            if let Some(job) = self.state.queue.dequeue() {
                self.start_job(job);
            }
        }
    }

    fn start_job(&mut self, job: JobSpec) {
        let cancellation_token = Arc::new(CancellationToken::new());
        let tx = self.worker_tx.clone();
        let token = cancellation_token.clone();
        let spec = job.clone();
        self.state.current_logs = VecDeque::with_capacity(500);
        self.state.current_progress = JobProgress {
            status: "starting".into(),
            ..JobProgress::default()
        };
        self.state.current_job = Some(job);
        self.running_job = Some(cancellation_token);
        self.runtime.spawn(async move {
            if let Err(error) =
                ffmpeg::run_job(spec, tx.clone_job_worker_sender(), token.as_ref().clone()).await
            {
                let _ = tx.send(AppMessage::GenerateFailed(error.to_string()));
            }
        });
    }

    fn run_generate_request(&mut self) -> Result<()> {
        let api_key = secrets::load_gemini_api_key()
            .or_else(|| std::env::var("GEMINI_API_KEY").ok())
            .context("set GEMINI_API_KEY or configure a keyring entry first")?;
        let prompt = self
            .state
            .generate
            .fields
            .get("prompt")
            .cloned()
            .unwrap_or_default();
        if prompt.trim().is_empty() {
            return Err(anyhow!("prompt is required"));
        }

        let references = self
            .state
            .generate
            .fields
            .get("reference_images")
            .cloned()
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .collect::<Vec<_>>();
        let output_path = PathBuf::from(
            self.state
                .generate
                .fields
                .get("output_path")
                .cloned()
                .unwrap_or_else(|| "generated.png".to_string()),
        );
        let request = AiRequest {
            model: self.state.config.model_id.clone(),
            prompt,
            reference_images: references,
            aspect_ratio: self
                .state
                .generate
                .fields
                .get("aspect_ratio")
                .cloned()
                .unwrap_or_else(|| "1:1".to_string()),
            image_size: self
                .state
                .generate
                .fields
                .get("image_size")
                .cloned()
                .unwrap_or_else(|| "1K".to_string()),
            output_path,
        };
        let tx = self.worker_tx.clone();
        self.runtime.spawn(async move {
            match gemini::generate_image(&api_key, request).await {
                Ok(session) => {
                    let _ = tx.send(AppMessage::GenerateCompleted(session));
                }
                Err(error) => {
                    let _ = tx.send(AppMessage::GenerateFailed(error.to_string()));
                }
            }
        });
        self.state.push_notice("Gemini request submitted");
        Ok(())
    }

    fn run_upscale(&mut self) -> Result<()> {
        let api_key = std::env::var("FAL_KEY")
            .context("set FAL_KEY environment variable for AI upscaling")?;
        let asset = self
            .state
            .selected_asset
            .as_ref()
            .context("select an image file first")?;
        if !matches!(
            asset.kind,
            AssetKind::Image | AssetKind::GeneratedImage
        ) {
            return Err(anyhow!("upscaling is only available for images"));
        }
        let source = asset.path.clone();
        let stem = source
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        let ext = source
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png");
        let output = source
            .parent()
            .unwrap_or(std::path::Path::new("."))
            .join(format!("{stem}_upscaled.{ext}"));

        let model = fal::UpscaleModel::AuraSR;
        let tx = self.worker_tx.clone();
        self.runtime.spawn(async move {
            match fal::upscale_image(&api_key, &source, &output, model, 4).await {
                Ok(result) => {
                    let _ = tx.send(AppMessage::UpscaleCompleted(result));
                }
                Err(error) => {
                    let _ = tx.send(AppMessage::UpscaleFailed(error.to_string()));
                }
            }
        });
        self.state.push_notice("AI upscale submitted (AuraSR v2, 4x)");
        Ok(())
    }

    fn apply_matching_preset(&mut self) {
        let Some(operation) = self.state.active_operation() else {
            return;
        };
        if let Some(preset) = self
            .state
            .presets
            .iter()
            .find(|preset| preset.operation_id == operation.id)
        {
            self.state.operation_values = preset.values.clone();
            self.state
                .push_notice(format!("Loaded preset: {}", preset.name));
        }
    }

    fn save_current_preset(&mut self) -> Result<()> {
        let Some(operation) = self.state.active_operation() else {
            return Ok(());
        };
        let preset = crate::domain::preset::Preset::new(
            format!(
                "{} {}",
                operation.label,
                chrono::Utc::now().format("%H%M%S")
            ),
            "Saved from current form state",
            operation.id,
            self.state.operation_values.clone(),
            false,
        );
        self.state.presets.push(preset);
        history::save_presets(&self.state.paths, &self.state.presets)?;
        self.state.push_notice("Preset saved");
        Ok(())
    }

    fn handle_worker(&mut self, message: AppMessage) {
        match message {
            AppMessage::ProbeLoaded { path, probe } => {
                if let Some(asset) = self.state.selected_asset.clone() {
                    if asset.path == path {
                        self.state
                            .set_asset(MediaAsset::from_path(path).with_probe(probe));
                    }
                }
            }
            AppMessage::ProbeFailed { path, error } => self
                .state
                .push_notice(format!("Probe failed for {}: {error}", path.display())),
            AppMessage::PreviewLoaded { preview } => {
                if self.state.preview_mode != crate::infra::preview::PreviewMode::MetadataOnly {
                    match image::open(&preview.cached_path) {
                        Ok(dynamic_image) => {
                            self.preview_protocol =
                                Some(self.picker.new_resize_protocol(dynamic_image));
                        }
                        Err(error) => {
                            self.state
                                .push_notice(format!("Failed to decode preview image: {error}"));
                            self.preview_protocol = None;
                        }
                    }
                }
                self.state.preview = Some(preview);
            }
            AppMessage::PreviewFailed { path, error } => self
                .state
                .push_notice(format!("Preview failed for {}: {error}", path.display())),
            AppMessage::JobQueued(job) => {
                self.state
                    .push_notice(format!("Queued {}", job.operation_label));
            }
            AppMessage::JobWorker(event) => match event {
                JobWorkerEvent::Progress(progress) => {
                    self.state.current_progress = progress;
                }
                JobWorkerEvent::Log(line) => {
                    if self.state.current_logs.len() >= 500 {
                        self.state.current_logs.pop_front();
                    }
                    self.state.current_logs.push_back(line);
                }
                JobWorkerEvent::Completed(mut record) => {
                    record.logs = self.state.current_logs.iter().cloned().collect();
                    self.running_job = None;
                    self.state.current_job = None;
                    self.state.current_progress = JobProgress::default();
                    self.state.last_result = Some(record.clone());
                    self.state.history.insert(0, record);
                    let _ = history::save_jobs(&self.state.paths, &self.state.history);
                }
            },
            AppMessage::GenerateCompleted(session) => {
                self.state.last_ai_session = Some(session.clone());
                self.state.ai_sessions.insert(0, session.clone());
                let _ = history::save_ai_sessions(&self.state.paths, &self.state.ai_sessions);
                let _ = self.load_path(session.result.saved_path.clone());
                self.state.screen = Screen::Generate;
                self.state.push_notice("Generated image saved locally");
            }
            AppMessage::GenerateFailed(error) => self.state.push_notice(error),
            AppMessage::UpscaleCompleted(result) => {
                self.state.push_notice(format!(
                    "Upscaled to {}x{} via {}",
                    result.width, result.height, result.model
                ));
                let _ = self.load_path(result.saved_path);
            }
            AppMessage::UpscaleFailed(error) => {
                self.state.push_notice(format!("Upscale failed: {error}"));
            }
        }
    }
}

trait AppMessageSenderExt {
    fn clone_job_worker_sender(&self) -> Sender<JobWorkerEvent>;
}

impl AppMessageSenderExt for Sender<AppMessage> {
    fn clone_job_worker_sender(&self) -> Sender<JobWorkerEvent> {
        let bridge = self.clone();
        let (tx, rx) = mpsc::channel::<JobWorkerEvent>();
        std::thread::spawn(move || {
            while let Ok(event) = rx.recv() {
                let _ = bridge.send(AppMessage::JobWorker(event));
            }
        });
        tx
    }
}
