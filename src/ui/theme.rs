use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders},
};

/// Catppuccin Mocha-inspired semantic color palette for the TUI.
pub struct Theme {
    pub accent: Color,
    #[allow(dead_code)]
    pub accent_dim: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub muted: Color,
    pub fg: Color,
    pub border: Color,
    pub border_focus: Color,
    pub selection_bg: Color,
    pub header: Color,
}

impl Theme {
    pub fn default_theme() -> Self {
        Self {
            accent: Color::Blue,
            accent_dim: Color::DarkGray,
            success: Color::Green,
            warning: Color::Yellow,
            error: Color::Red,
            muted: Color::DarkGray,
            fg: Color::White,
            border: Color::DarkGray,
            border_focus: Color::LightBlue,
            selection_bg: Color::DarkGray,
            header: Color::Cyan,
        }
    }

    pub fn panel<'a>(&self, title: impl Into<String>, focused: bool) -> Block<'a> {
        let border_color = if focused {
            self.border_focus
        } else {
            self.border
        };
        let title_style = if focused {
            Style::default().fg(self.border_focus).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(self.fg)
        };
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border_color))
            .title(title.into())
            .title_style(title_style)
    }

    pub fn highlight(&self) -> Style {
        Style::default()
            .fg(self.accent)
            .add_modifier(Modifier::BOLD)
    }

    pub fn selected(&self) -> Style {
        Style::default()
            .bg(self.selection_bg)
            .fg(self.fg)
            .add_modifier(Modifier::BOLD)
    }

    pub fn muted(&self) -> Style {
        Style::default().fg(self.muted)
    }

    pub fn success(&self) -> Style {
        Style::default().fg(self.success)
    }

    pub fn warning(&self) -> Style {
        Style::default().fg(self.warning)
    }

    pub fn error(&self) -> Style {
        Style::default().fg(self.error)
    }

    #[allow(dead_code)]
    pub fn header(&self) -> Style {
        Style::default()
            .fg(self.header)
            .add_modifier(Modifier::BOLD)
    }

    pub fn tab_active(&self) -> Style {
        Style::default()
            .fg(self.accent)
            .add_modifier(Modifier::BOLD)
    }

    #[allow(dead_code)]
    pub fn keyhint<'a>(&self, key: &'a str, label: &'a str) -> Line<'a> {
        Line::from(vec![
            Span::styled(
                format!("[{key}]"),
                Style::default().fg(self.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!(" {label}"), Style::default().fg(self.muted)),
        ])
    }

    #[allow(dead_code)]
    pub fn keyhint_span<'a>(&self, key: &'a str, label: &'a str) -> Vec<Span<'a>> {
        vec![
            Span::styled(
                format!(" {key}"),
                Style::default().fg(self.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!(" {label} "), Style::default().fg(self.muted)),
        ]
    }

    pub fn breadcrumb_step<'a>(&self, label: &'a str, completed: bool, active: bool) -> Span<'a> {
        if active {
            Span::styled(
                label,
                Style::default().fg(self.accent).add_modifier(Modifier::BOLD),
            )
        } else if completed {
            Span::styled(label, Style::default().fg(self.success))
        } else {
            Span::styled(label, Style::default().fg(self.muted))
        }
    }
}
