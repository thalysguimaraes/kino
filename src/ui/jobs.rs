use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, List, ListItem, Paragraph},
};

use crate::{
    app::App,
    domain::job::JobState,
    ui::theme::Theme,
};

pub fn render(frame: &mut Frame<'_>, app: &mut App, area: Rect, theme: &Theme) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(area);

    render_active_panel(frame, app, cols[0], theme);

    let right_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(8), Constraint::Min(0)])
        .split(cols[1]);

    render_queue_panel(frame, app, right_rows[0], theme);
    render_history_panel(frame, app, right_rows[1], theme);
}

fn render_active_panel(frame: &mut Frame<'_>, app: &App, area: Rect, theme: &Theme) {
    let focused = app.state.jobs_focus == crate::app::state::JobsFocus::Active;

    if let Some(job) = &app.state.current_job {
        let block = theme.panel(format!(" Running: {} ", job.operation_label), focused);
        let inner = block.inner(area);
        frame.render_widget(block, area);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(4),
                Constraint::Min(0),
            ])
            .split(inner);

        // Progress gauge
        let percent = app.state.current_progress.percent.unwrap_or(0.0) as u16;
        frame.render_widget(
            Gauge::default()
                .block(Block::default().borders(Borders::NONE))
                .gauge_style(Style::default().fg(theme.accent))
                .percent(percent.min(100))
                .label(format!("{percent}%")),
            chunks[0],
        );

        // Metrics
        let metrics = vec![
            Line::from(vec![
                Span::styled("Frame: ", theme.muted()),
                Span::raw(
                    app.state
                        .current_progress
                        .frame
                        .map(|f| f.to_string())
                        .unwrap_or_else(|| "-".into()),
                ),
                Span::raw("  "),
                Span::styled("FPS: ", theme.muted()),
                Span::raw(
                    app.state
                        .current_progress
                        .fps
                        .map(|f| format!("{f:.1}"))
                        .unwrap_or_else(|| "-".into()),
                ),
                Span::raw("  "),
                Span::styled("ETA: ", theme.muted()),
                Span::raw(
                    app.state
                        .current_progress
                        .eta_seconds
                        .map(|e| format!("{e:.0}s"))
                        .unwrap_or_else(|| "-".into()),
                ),
            ]),
            Line::from(vec![
                Span::styled("Bitrate: ", theme.muted()),
                Span::raw(
                    app.state
                        .current_progress
                        .bitrate
                        .clone()
                        .unwrap_or_else(|| "-".into()),
                ),
                Span::raw("  "),
                Span::styled("Queue: ", theme.muted()),
                Span::raw(app.state.queue.len().to_string()),
            ]),
        ];
        frame.render_widget(Paragraph::new(metrics), chunks[1]);

        // Live logs
        let logs: Vec<Line> = if app.state.current_logs.is_empty() {
            vec![Line::from(Span::styled(
                "Waiting for FFmpeg output...",
                theme.muted(),
            ))]
        } else {
            app.state
                .current_logs
                .iter()
                .rev()
                .take(20)
                .map(|line| Line::from(Span::styled(line.as_str(), theme.muted())))
                .collect()
        };
        let log_block = theme.panel(" Logs ", false);
        let log_inner = log_block.inner(chunks[2]);
        frame.render_widget(log_block, chunks[2]);
        frame.render_widget(Paragraph::new(logs), log_inner);
    } else if let Some(record) = &app.state.last_result {
        // Show latest result when no job is running
        let state_style = match record.state {
            JobState::Succeeded => theme.success(),
            JobState::Failed => theme.error(),
            JobState::Cancelled => theme.warning(),
            _ => Style::default(),
        };
        let block = theme.panel(
            format!(" Last: {} [{}] ", record.operation_label, record.state_label()),
            focused,
        );
        let inner = block.inner(area);
        frame.render_widget(block, area);

        let mut lines = vec![
            Line::from(vec![
                Span::styled("State: ", theme.muted()),
                Span::styled(record.state_label(), state_style),
            ]),
            Line::from(vec![
                Span::styled("Started: ", theme.muted()),
                Span::raw(record.started_at.format("%H:%M:%S").to_string()),
                Span::raw("  "),
                Span::styled("Finished: ", theme.muted()),
                Span::raw(record.finished_at.format("%H:%M:%S").to_string()),
            ]),
            Line::from(record.summary.clone()),
        ];
        for path in &record.output_paths {
            lines.push(Line::from(vec![
                Span::styled("Output: ", theme.muted()),
                Span::raw(path.display().to_string()),
            ]));
        }
        frame.render_widget(Paragraph::new(lines), inner);
    } else {
        let block = theme.panel(" Active Job ", focused);
        let inner = block.inner(area);
        frame.render_widget(block, area);
        frame.render_widget(
            Paragraph::new("No active job. Run an operation from the Workspace.")
                .style(theme.muted()),
            inner,
        );
    }
}

fn render_queue_panel(frame: &mut Frame<'_>, app: &App, area: Rect, theme: &Theme) {
    let focused = app.state.jobs_focus == crate::app::state::JobsFocus::Queue;
    let block = theme.panel(
        format!(" Queue ({}) ", app.state.queue.len()),
        focused,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if app.state.queue.pending.is_empty() {
        frame.render_widget(
            Paragraph::new("Queue is empty").style(theme.muted()),
            inner,
        );
    } else {
        let items: Vec<ListItem> = app
            .state
            .queue
            .pending
            .iter()
            .enumerate()
            .map(|(i, job)| {
                ListItem::new(Line::from(vec![
                    Span::styled(format!("{}. ", i + 1), theme.muted()),
                    Span::raw(&job.operation_label),
                ]))
            })
            .collect();
        frame.render_widget(List::new(items), inner);
    }
}

fn render_history_panel(frame: &mut Frame<'_>, app: &App, area: Rect, theme: &Theme) {
    let focused = app.state.jobs_focus == crate::app::state::JobsFocus::History;
    let block = theme.panel(
        format!(" History ({}) ", app.state.history.len()),
        focused,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if app.state.history.is_empty() {
        frame.render_widget(
            Paragraph::new("No completed jobs yet").style(theme.muted()),
            inner,
        );
    } else {
        let items: Vec<ListItem> = app
            .state
            .history
            .iter()
            .enumerate()
            .take(20)
            .map(|(idx, record)| {
                let state_style = match record.state {
                    JobState::Succeeded => theme.success(),
                    JobState::Failed => theme.error(),
                    JobState::Cancelled => theme.warning(),
                    _ => Style::default(),
                };
                let is_selected = idx == app.state.history_selected;
                let prefix = if is_selected { "> " } else { "  " };
                ListItem::new(Line::from(vec![
                    Span::raw(prefix),
                    Span::raw(&record.operation_label),
                    Span::raw(" "),
                    Span::styled(
                        format!("[{}]", record.state_label()),
                        state_style,
                    ),
                    Span::styled(
                        format!(" {}", record.finished_at.format("%m-%d %H:%M")),
                        theme.muted(),
                    ),
                ]))
            })
            .collect();
        frame.render_widget(List::new(items), inner);
    }
}
