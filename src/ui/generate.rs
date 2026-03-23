use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{List, ListItem, Paragraph},
};

use crate::{app::App, ui::theme::Theme};

pub fn render(frame: &mut Frame<'_>, app: &mut App, area: Rect, theme: &Theme) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(area);

    let keys = app.state.generate.keys();
    let items: Vec<ListItem> = keys
        .iter()
        .enumerate()
        .map(|(index, key)| {
            let value = app
                .state
                .generate
                .fields
                .get(key)
                .cloned()
                .unwrap_or_default();
            let is_selected = index == app.state.generate.selected;

            if is_selected {
                ListItem::new(Line::from(vec![
                    Span::styled("> ", theme.highlight()),
                    Span::styled(format!("{key}: "), Style::default().fg(theme.accent)),
                    Span::styled(value, theme.selected()),
                ]))
            } else {
                ListItem::new(Line::from(vec![
                    Span::raw("  "),
                    Span::styled(format!("{key}: "), theme.muted()),
                    Span::raw(value),
                ]))
            }
        })
        .collect();
    frame.render_widget(
        List::new(items).block(theme.panel(" Gemini Image Generation ", true)),
        chunks[0],
    );

    let right_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Min(0)])
        .split(chunks[1]);

    let status = if let Some(session) = &app.state.last_ai_session {
        vec![
            Line::from(vec![
                Span::styled("Saved: ", theme.muted()),
                Span::raw(session.result.saved_path.display().to_string()),
            ]),
            Line::from(vec![
                Span::styled("Model: ", theme.muted()),
                Span::raw(&session.request.model),
            ]),
            Line::from(vec![
                Span::styled("References: ", theme.muted()),
                Span::raw(session.request.reference_images.len().to_string()),
            ]),
        ]
    } else {
        vec![
            Line::from(Span::styled(
                "AI actions use your own API key.",
                theme.muted(),
            )),
            Line::from(Span::styled(
                "Prompt and reference images are sent to Google Gemini.",
                theme.muted(),
            )),
        ]
    };
    frame.render_widget(
        Paragraph::new(status).block(theme.panel(" Status ", false)),
        right_chunks[0],
    );

    let preview = if let Some(session) = &app.state.last_ai_session {
        vec![
            Line::from(vec![
                Span::styled("Saved: ", theme.muted()),
                Span::raw(session.result.saved_path.display().to_string()),
            ]),
            Line::from(vec![
                Span::styled("Mime: ", theme.muted()),
                Span::raw(&session.result.mime_type),
            ]),
            Line::from(
                session
                    .result
                    .text
                    .clone()
                    .unwrap_or_else(|| "No textual response".into()),
            ),
        ]
    } else {
        vec![Line::from(Span::styled(
            "Run a request to save and preview an image here.",
            theme.muted(),
        ))]
    };
    frame.render_widget(
        Paragraph::new(preview).block(theme.panel(" Response / Preview ", false)),
        right_chunks[1],
    );
}
