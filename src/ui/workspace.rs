use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{List, ListItem, Paragraph},
};
use ratatui_image::StatefulImage;

use crate::{
    app::{App, actions::InputMode, state::FocusPanel},
    ui::theme::Theme,
};

pub fn render(frame: &mut Frame<'_>, app: &mut App, area: Rect, theme: &Theme) {
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(0)])
        .split(area);

    render_breadcrumb(frame, app, main_chunks[0], theme);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(50),
        ])
        .split(main_chunks[1]);

    let left_col = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(65), Constraint::Percentage(35)])
        .split(cols[0]);

    let right_col = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(cols[2]);

    render_files_panel(frame, app, left_col[0], theme);
    render_preview_panel(frame, app, left_col[1], theme);
    render_inspector_panel(frame, app, cols[1], theme);
    render_operation_panel(frame, app, right_col[0], theme);
    render_command_panel(frame, app, right_col[1], theme);
}

fn render_breadcrumb(frame: &mut Frame<'_>, app: &App, area: Rect, theme: &Theme) {
    let has_file = app.state.selected_asset.is_some();
    let has_probe = app
        .state
        .selected_asset
        .as_ref()
        .and_then(|a| a.probe.as_ref())
        .is_some();
    let has_operation = app.state.active_operation().is_some() && has_file;
    let has_command = app.state.review_job.is_some();

    let focus = app.state.focus;

    let steps: Vec<Span> = vec![
        Span::raw(" "),
        theme.breadcrumb_step(
            "Select File",
            has_file,
            focus == FocusPanel::Files,
        ),
        Span::styled(" > ", Style::default().fg(theme.muted)),
        theme.breadcrumb_step(
            "Inspect",
            has_probe,
            focus == FocusPanel::Inspector,
        ),
        Span::styled(" > ", Style::default().fg(theme.muted)),
        theme.breadcrumb_step(
            "Configure",
            has_operation && !app.state.operation_values.is_empty(),
            focus == FocusPanel::Operation,
        ),
        Span::styled(" > ", Style::default().fg(theme.muted)),
        theme.breadcrumb_step(
            "Run",
            has_command,
            focus == FocusPanel::Command,
        ),
    ];

    frame.render_widget(Paragraph::new(Line::from(steps)), area);
}

fn render_files_panel(frame: &mut Frame<'_>, app: &mut App, area: Rect, theme: &Theme) {
    let focused = app.state.focus == FocusPanel::Files;
    let block = theme.panel(
        format!(" Files  {}", app.state.browser.cwd.display()),
        focused,
    );

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let filter_active = app.state.browser.filter_active;
    let inner_chunks = if filter_active {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(1)])
            .split(inner)
    } else {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0)])
            .split(inner)
    };

    let visible_height = inner_chunks[0].height as usize;
    app.state.browser.ensure_scroll(visible_height);

    let filtered = app.state.browser.visible_entries();
    let total = filtered.len();
    let offset = app.state.browser.scroll_offset;

    let items: Vec<ListItem> = filtered
        .iter()
        .enumerate()
        .skip(offset)
        .take(visible_height)
        .map(|(display_idx, (_, entry))| {
            let name = if entry.is_dir {
                format!("{}/", entry.name)
            } else {
                entry.name.clone()
            };
            let is_selected = display_idx == app.state.browser.selected;
            if is_selected {
                ListItem::new(Line::from(vec![
                    Span::styled("> ", theme.highlight()),
                    Span::styled(name, theme.selected()),
                ]))
            } else {
                let style = if entry.is_dir {
                    Style::default().fg(theme.accent)
                } else {
                    Style::default()
                };
                ListItem::new(Line::from(vec![
                    Span::raw("  "),
                    Span::styled(name, style),
                ]))
            }
        })
        .collect();

    let list = List::new(items);
    frame.render_widget(list, inner_chunks[0]);

    // Scroll indicator when list overflows
    if total > visible_height {
        let indicator = format!(" {}/{}", app.state.browser.selected + 1, total);
        let indicator_area = Rect {
            x: inner_chunks[0].right().saturating_sub(indicator.len() as u16 + 1),
            y: inner_chunks[0].y,
            width: indicator.len() as u16 + 1,
            height: 1,
        };
        frame.render_widget(
            Paragraph::new(Span::styled(indicator, theme.muted())),
            indicator_area,
        );
    }

    if filter_active {
        let filter_line = Line::from(vec![
            Span::styled("/ ", theme.highlight()),
            Span::raw(&app.state.browser.filter_query),
            Span::styled("_", Style::default().add_modifier(Modifier::SLOW_BLINK)),
        ]);
        frame.render_widget(Paragraph::new(filter_line), inner_chunks[1]);
    }
}

fn render_preview_panel(frame: &mut Frame<'_>, app: &mut App, area: Rect, theme: &Theme) {
    let block = theme.panel(" Preview ", false);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if let Some(protocol) = &mut app.preview_protocol {
        frame.render_stateful_widget(StatefulImage::default(), inner, protocol);
    } else if let Some(preview) = &app.state.preview {
        // Preview data loaded but protocol failed (e.g. unsupported terminal)
        let lines = vec![
            Line::from(Span::styled(
                format!("{}x{}", preview.width, preview.height),
                Style::default().fg(theme.fg),
            )),
            Line::from(Span::styled(
                preview.source.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
                theme.muted(),
            )),
        ];
        frame.render_widget(Paragraph::new(lines), inner);
    } else {
        let msg = if app.state.selected_asset.is_some() {
            "Loading preview..."
        } else {
            "Select a file"
        };
        frame.render_widget(
            Paragraph::new(msg).style(theme.muted()),
            inner,
        );
    }
}

fn render_inspector_panel(frame: &mut Frame<'_>, app: &App, area: Rect, theme: &Theme) {
    let focused = app.state.focus == FocusPanel::Inspector;
    let block = theme.panel(" Metadata ", focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if let Some(asset) = &app.state.selected_asset {
        let mut lines = vec![
            Line::from(vec![
                Span::styled("File: ", Style::default().fg(theme.muted)),
                Span::raw(asset.file_name()),
            ]),
            Line::from(vec![
                Span::styled("Kind: ", Style::default().fg(theme.muted)),
                Span::raw(format!("{:?}", asset.kind)),
            ]),
        ];

        if let Some(probe) = &asset.probe {
            let rows = probe.summary_rows();
            for (field, value) in rows {
                lines.push(Line::from(vec![
                    Span::styled(format!("{field}: "), Style::default().fg(theme.muted)),
                    Span::raw(value),
                ]));
            }
        } else {
            lines.push(Line::from(Span::styled(
                "Probing...",
                theme.muted(),
            )));
        }

        frame.render_widget(Paragraph::new(lines), inner);
    } else {
        frame.render_widget(
            Paragraph::new("Select a file to inspect").style(theme.muted()),
            inner,
        );
    }
}

fn render_operation_panel(frame: &mut Frame<'_>, app: &App, area: Rect, theme: &Theme) {
    let focused = app.state.focus == FocusPanel::Operation;
    let block = theme.panel(" Operation ", focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if app.state.operations.is_empty() {
        frame.render_widget(
            Paragraph::new("Select a file to see available operations").style(theme.muted()),
            inner,
        );
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(inner);

    // Operation list
    let ops: Vec<ListItem> = app
        .state
        .operations
        .iter()
        .enumerate()
        .map(|(index, operation)| {
            let is_selected = index == app.state.operation_index;
            if is_selected {
                ListItem::new(Line::from(vec![
                    Span::styled("> ", theme.highlight()),
                    Span::styled(
                        operation.label,
                        theme.selected(),
                    ),
                ]))
            } else {
                ListItem::new(Line::from(vec![
                    Span::raw("  "),
                    Span::raw(operation.label),
                ]))
            }
        })
        .collect();
    frame.render_widget(List::new(ops), chunks[0]);

    // Fields
    let field_items: Vec<ListItem> = app
        .state
        .active_operation()
        .map(|operation| {
            operation
                .fields
                .iter()
                .enumerate()
                .map(|(index, field)| {
                    use crate::domain::operation::FieldType;

                    let value = app
                        .state
                        .operation_values
                        .get(field.key)
                        .cloned()
                        .unwrap_or_default();
                    let is_selected = index == app.state.operation_field_index;

                    // Format value based on field type
                    let display_value = if let InputMode::Editing {
                        target: crate::app::actions::InputTarget::OperationField(ref key),
                        ref buffer,
                    } = app.state.input_mode
                    {
                        if key == field.key {
                            format!("{}_", buffer)
                        } else {
                            format_field_value(&field.field_type, &value, is_selected)
                        }
                    } else {
                        format_field_value(&field.field_type, &value, is_selected)
                    };

                    if is_selected {
                        ListItem::new(Line::from(vec![
                            Span::styled("> ", theme.highlight()),
                            Span::styled(
                                format!("{}: ", field.label),
                                Style::default().fg(theme.accent),
                            ),
                            Span::styled(display_value, theme.selected()),
                        ]))
                    } else {
                        ListItem::new(Line::from(vec![
                            Span::raw("  "),
                            Span::styled(
                                format!("{}: ", field.label),
                                theme.muted(),
                            ),
                            Span::raw(display_value),
                        ]))
                    }
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    frame.render_widget(List::new(field_items), chunks[1]);
}

fn render_command_panel(frame: &mut Frame<'_>, app: &App, area: Rect, theme: &Theme) {
    let focused = app.state.focus == FocusPanel::Command;
    let block = theme.panel(" Command ", focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if let Some(job) = &app.state.review_job {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(3), Constraint::Length(3)])
            .split(inner);

        let mut lines = vec![
            Line::from(vec![
                Span::styled("Op: ", theme.muted()),
                Span::raw(&job.operation_label),
                Span::raw("  "),
                Span::styled(
                    if job.command.reencode { "re-encode" } else { "stream copy" },
                    if job.command.reencode {
                        Style::default().fg(theme.warning)
                    } else {
                        Style::default().fg(theme.success)
                    },
                ),
            ]),
            Line::from(""),
        ];

        // Command display - word wrap by splitting on spaces
        let cmd = &job.command.display;
        lines.push(Line::from(Span::styled(
            cmd.as_str(),
            Style::default().fg(theme.fg),
        )));

        if !job.command.warnings.is_empty() {
            lines.push(Line::from(""));
            for warning in &job.command.warnings {
                lines.push(Line::from(Span::styled(
                    format!("! {warning}"),
                    theme.warning(),
                )));
            }
        }

        frame.render_widget(Paragraph::new(lines).wrap(ratatui::widgets::Wrap { trim: false }), chunks[0]);

        // Action hints
        let hints = Line::from(vec![
            Span::styled(" r", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" run ", theme.muted()),
            Span::styled("a", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" queue ", theme.muted()),
            Span::styled("c", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" copy ", theme.muted()),
            Span::styled("e", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" expert flags", theme.muted()),
        ]);
        frame.render_widget(Paragraph::new(hints), chunks[1]);
    } else {
        let msg = if app.state.selected_asset.is_some() {
            "Configure an operation and press Enter to build the command"
        } else {
            "Select a file, then configure an operation"
        };
        frame.render_widget(
            Paragraph::new(msg).style(theme.muted()),
            inner,
        );
    }
}

fn format_field_value(
    field_type: &crate::domain::operation::FieldType,
    value: &str,
    is_selected: bool,
) -> String {
    use crate::domain::operation::FieldType;
    match field_type {
        FieldType::Choice(_) => {
            if is_selected {
                format!("< {value} >")
            } else {
                value.to_string()
            }
        }
        FieldType::Boolean => {
            if value == "true" {
                "[x]".to_string()
            } else {
                "[ ]".to_string()
            }
        }
        _ => value.to_string(),
    }
}
