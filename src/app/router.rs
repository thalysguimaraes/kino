#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Workspace,
    Jobs,
    Generate,
    Settings,
}

impl Screen {
    pub const ALL: [Screen; 4] = [
        Screen::Workspace,
        Screen::Jobs,
        Screen::Generate,
        Screen::Settings,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Screen::Workspace => "Workspace",
            Screen::Jobs => "Jobs",
            Screen::Generate => "Generate",
            Screen::Settings => "Settings",
        }
    }
}

pub fn next(current: Screen) -> Screen {
    let index = Screen::ALL
        .iter()
        .position(|screen| *screen == current)
        .unwrap_or(0);
    Screen::ALL[(index + 1) % Screen::ALL.len()]
}

pub fn previous(current: Screen) -> Screen {
    let index = Screen::ALL
        .iter()
        .position(|screen| *screen == current)
        .unwrap_or(0);
    Screen::ALL[(index + Screen::ALL.len() - 1) % Screen::ALL.len()]
}
