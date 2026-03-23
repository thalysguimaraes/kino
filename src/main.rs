mod app;
mod domain;
mod infra;
mod operations;
mod ui;

use std::{
    io::{self, Stdout},
    time::{Duration, Instant},
};

use anyhow::Result;
use app::App;
use clap::Parser;
use crossterm::{
    event::{self, Event, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use tokio::runtime::Runtime;
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

#[derive(Debug, Parser)]
#[command(
    name = "kino",
    version,
    about = "Keyboard-first media studio for the terminal"
)]
struct Cli {
    #[arg(value_name = "PATH")]
    path: Option<std::path::PathBuf>,
}

fn main() -> Result<()> {
    init_tracing();

    let cli = Cli::parse();
    let runtime = Runtime::new()?;
    let mut terminal = TerminalGuard::new()?;
    let mut app = App::bootstrap(runtime.handle().clone(), cli.path)?;

    let tick_rate = Duration::from_millis(120);
    let mut last_tick = Instant::now();

    loop {
        app.drain_worker_messages();

        terminal
            .terminal
            .draw(|frame| ui::render(frame, &mut app))?;
        app.handle_post_draw();

        if last_tick.elapsed() >= tick_rate {
            app.on_tick();
            last_tick = Instant::now();
        }

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or(Duration::from_millis(0));

        if event::poll(timeout)? {
            let event = event::read()?;
            match event {
                Event::Key(key) if key.kind != KeyEventKind::Release => {
                    if app.handle_key(key)? {
                        break;
                    }
                }
                Event::Paste(value) => app.handle_paste(value)?,
                Event::Resize(width, height) => app.handle_resize(width, height),
                _ => {}
            }
        }
    }

    drop(runtime);
    Ok(())
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::registry()
        .with(fmt::layer().with_target(false))
        .with(filter)
        .init();
}

struct TerminalGuard {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl TerminalGuard {
    fn new() -> Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        Ok(Self {
            terminal: Terminal::new(backend)?,
        })
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(self.terminal.backend_mut(), LeaveAlternateScreen);
        let _ = self.terminal.show_cursor();
    }
}
