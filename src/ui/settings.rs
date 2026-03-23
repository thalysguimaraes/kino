use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::{app::App, ui::theme::Theme};

pub fn render(frame: &mut Frame<'_>, app: &mut App, area: Rect, theme: &Theme) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(35),
            Constraint::Percentage(35),
            Constraint::Percentage(30),
        ])
        .split(area);

    // Config panel
    let config_lines = vec![
        Line::from(vec![
            Span::styled("Config: ", theme.muted()),
            Span::raw(app.state.paths.config_file.display().to_string()),
        ]),
        Line::from(vec![
            Span::styled("Data: ", theme.muted()),
            Span::raw(app.state.paths.root.display().to_string()),
        ]),
        Line::from(vec![
            Span::styled("Logs: ", theme.muted()),
            Span::raw(app.state.paths.logs_dir.display().to_string()),
        ]),
        Line::from(vec![
            Span::styled("Overwrite: ", theme.muted()),
            Span::raw(format!("{:?}", app.state.config.overwrite_mode)),
        ]),
        Line::from(vec![
            Span::styled("Model: ", theme.muted()),
            Span::raw(&app.state.config.model_id),
        ]),
        Line::from(vec![
            Span::styled("Preview: ", theme.muted()),
            Span::raw(format!("{:?}", app.state.preview_mode)),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(config_lines).block(theme.panel(" Config ", true)),
        chunks[0],
    );

    // System status panel (absorbed from Home)
    let system_lines = vec![
        Line::from(vec![
            Span::styled("FFmpeg: ", theme.muted()),
            Span::raw(
                app.state
                    .system
                    .ffmpeg
                    .version
                    .clone()
                    .unwrap_or_else(|| "missing".into()),
            ),
        ]),
        Line::from(vec![
            Span::styled("  path: ", theme.muted()),
            Span::raw(
                app.state
                    .system
                    .ffmpeg
                    .path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "not found".into()),
            ),
        ]),
        Line::from(vec![
            Span::styled("FFprobe: ", theme.muted()),
            Span::raw(
                app.state
                    .system
                    .ffprobe
                    .version
                    .clone()
                    .unwrap_or_else(|| "missing".into()),
            ),
        ]),
        Line::from(vec![
            Span::styled("  path: ", theme.muted()),
            Span::raw(
                app.state
                    .system
                    .ffprobe
                    .path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "not found".into()),
            ),
        ]),
        Line::from(vec![
            Span::styled("Gemini API: ", theme.muted()),
            if app.state.system.gemini_configured {
                Span::styled("configured", Style::default().fg(theme.success))
            } else {
                Span::styled("not configured", Style::default().fg(theme.warning))
            },
        ]),
    ];
    frame.render_widget(
        Paragraph::new(system_lines).block(theme.panel(" System ", false)),
        chunks[1],
    );

    // Quick stats panel
    let stats_lines = vec![
        Line::from(vec![
            Span::styled("Presets: ", theme.muted()),
            Span::raw(app.state.presets.len().to_string()),
        ]),
        Line::from(vec![
            Span::styled("History: ", theme.muted()),
            Span::raw(app.state.history.len().to_string()),
        ]),
        Line::from(vec![
            Span::styled("Queue: ", theme.muted()),
            Span::raw(app.state.queue.len().to_string()),
        ]),
        Line::from(vec![
            Span::styled("AI sessions: ", theme.muted()),
            Span::raw(app.state.ai_sessions.len().to_string()),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(stats_lines).block(theme.panel(" Stats ", false)),
        chunks[2],
    );
}
