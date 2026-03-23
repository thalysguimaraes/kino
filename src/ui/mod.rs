pub mod generate;
pub mod jobs;
pub mod overlay;
pub mod settings;
pub mod theme;
pub mod widgets;
pub mod workspace;

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Tabs},
};

use crate::app::{App, actions::InputMode, router::Screen};
use theme::Theme;

pub fn render(frame: &mut Frame<'_>, app: &mut App) {
    let theme = Theme::default_theme();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(2),
            Constraint::Length(1),
        ])
        .split(frame.area());

    // Tab bar
    let titles = Screen::ALL
        .iter()
        .enumerate()
        .map(|(i, screen)| Line::from(format!(" F{} {} ", i + 1, screen.title())))
        .collect::<Vec<_>>();
    let selected_tab = Screen::ALL
        .iter()
        .position(|screen| *screen == app.state.screen)
        .unwrap_or(0);

    frame.render_widget(
        Tabs::new(titles)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(theme.border))
                    .title(" kino ")
                    .title_style(Style::default().fg(theme.header).add_modifier(Modifier::BOLD)),
            )
            .select(selected_tab)
            .highlight_style(theme.tab_active()),
        chunks[0],
    );

    // Main content
    match app.state.screen {
        Screen::Workspace => workspace::render(frame, app, chunks[1], &theme),
        Screen::Jobs => jobs::render(frame, app, chunks[1], &theme),
        Screen::Generate => generate::render(frame, app, chunks[1], &theme),
        Screen::Settings => settings::render(frame, app, chunks[1], &theme),
    }

    // Status bar
    let notices = if app.state.notices.is_empty() {
        Span::styled("Ready", theme.muted())
    } else {
        Span::raw(
            app.state
                .notices
                .iter()
                .rev()
                .take(2)
                .cloned()
                .collect::<Vec<_>>()
                .join(" | "),
        )
    };
    frame.render_widget(
        Paragraph::new(Line::from(notices)).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.border)),
        ),
        chunks[2],
    );

    // Footer - contextual key hints
    let footer_text = match &app.state.input_mode {
        InputMode::Normal => screen_shortcuts(app, &theme),
        InputMode::Editing { .. } => Line::from(vec![
            Span::styled("Editing: ", Style::default().fg(theme.accent)),
            Span::raw("type "),
            Span::styled("Backspace", Style::default().fg(theme.accent)),
            Span::raw(" delete "),
            Span::styled("Enter", Style::default().fg(theme.accent)),
            Span::raw(" commit "),
            Span::styled("Esc", Style::default().fg(theme.accent)),
            Span::raw(" cancel"),
        ]),
        InputMode::FuzzySearch => Line::from(vec![
            Span::styled("Filter: ", Style::default().fg(theme.accent)),
            Span::raw("type to filter "),
            Span::styled("Enter", Style::default().fg(theme.accent)),
            Span::raw(" select "),
            Span::styled("Esc", Style::default().fg(theme.accent)),
            Span::raw(" cancel"),
        ]),
    };
    frame.render_widget(Paragraph::new(footer_text), chunks[3]);

    // Overlay (drawn last, on top)
    overlay::render(frame, app, frame.area(), &theme);
}

fn screen_shortcuts(app: &App, _theme: &Theme) -> Line<'static> {
    let t = Theme::default_theme();
    match app.state.screen {
        Screen::Workspace => {
            let focus = app.state.focus;
            match focus {
                crate::app::state::FocusPanel::Files => Line::from(vec![
                    Span::styled(" j/k", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" nav ", Style::default().fg(t.muted)),
                    Span::styled("Enter", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" open ", Style::default().fg(t.muted)),
                    Span::styled("Bksp", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" up ", Style::default().fg(t.muted)),
                    Span::styled("/", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" filter ", Style::default().fg(t.muted)),
                    Span::styled(".", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" all files ", Style::default().fg(t.muted)),
                    Span::styled("Tab", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" panel", Style::default().fg(t.muted)),
                ]),
                crate::app::state::FocusPanel::Inspector => Line::from(vec![
                    Span::styled(" r", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" reprobe ", Style::default().fg(t.muted)),
                    Span::styled("u", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" AI upscale ", Style::default().fg(t.muted)),
                    Span::styled("Tab", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" next panel ", Style::default().fg(t.muted)),
                    Span::styled("?", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" help", Style::default().fg(t.muted)),
                ]),
                crate::app::state::FocusPanel::Operation => Line::from(vec![
                    Span::styled(" Left/Right", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" op ", Style::default().fg(t.muted)),
                    Span::styled("j/k", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" field ", Style::default().fg(t.muted)),
                    Span::styled("e", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" edit ", Style::default().fg(t.muted)),
                    Span::styled("p", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" preset ", Style::default().fg(t.muted)),
                    Span::styled("Enter", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" build ", Style::default().fg(t.muted)),
                    Span::styled("Tab", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" next panel", Style::default().fg(t.muted)),
                ]),
                crate::app::state::FocusPanel::Command => Line::from(vec![
                    Span::styled(" r", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" run ", Style::default().fg(t.muted)),
                    Span::styled("a", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" queue ", Style::default().fg(t.muted)),
                    Span::styled("c", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" copy ", Style::default().fg(t.muted)),
                    Span::styled("e", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" expert ", Style::default().fg(t.muted)),
                    Span::styled("b", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" back ", Style::default().fg(t.muted)),
                    Span::styled("Tab", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
                    Span::styled(" next panel", Style::default().fg(t.muted)),
                ]),
            }
        }
        Screen::Jobs => Line::from(vec![
            Span::styled(" c", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" cancel ", Style::default().fg(t.muted)),
            Span::styled("o", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" open output ", Style::default().fg(t.muted)),
            Span::styled("Tab", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" focus ", Style::default().fg(t.muted)),
            Span::styled("q", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" quit", Style::default().fg(t.muted)),
        ]),
        Screen::Generate => Line::from(vec![
            Span::styled(" j/k", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" field ", Style::default().fg(t.muted)),
            Span::styled("e", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" edit ", Style::default().fg(t.muted)),
            Span::styled("r", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" run ", Style::default().fg(t.muted)),
            Span::styled("u", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" use result ", Style::default().fg(t.muted)),
            Span::styled("q", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" quit", Style::default().fg(t.muted)),
        ]),
        Screen::Settings => Line::from(vec![
            Span::styled(" t", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" refresh ", Style::default().fg(t.muted)),
            Span::styled("o", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" overwrite mode ", Style::default().fg(t.muted)),
            Span::styled("q", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" quit", Style::default().fg(t.muted)),
        ]),
    }
}
