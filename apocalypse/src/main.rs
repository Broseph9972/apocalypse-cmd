mod app;
mod data;
mod llm;
mod setup;
mod ui;

use crate::app::App;
use crate::data::AppConfig;
use crossterm::cursor::MoveTo;
use crossterm::event::{poll, read, Event};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, Clear, ClearType, EnterAlternateScreen,
    LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use std::process::Command;
use std::time::Duration;

fn main() -> std::io::Result<()> {
    let content = data::Content::load();
    let cfg = AppConfig::load();
    let mut app = App::new(content, cfg);
    app.setup_llm();

    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut app);
    ratatui::restore();
    result
}

fn run(terminal: &mut ratatui::DefaultTerminal, app: &mut App) -> std::io::Result<()> {
    loop {
        run_pending_install(terminal, app)?;
        terminal.draw(|frame| ui::draw(frame, app))?;
        app.pump();
        if app.quit {
            break;
        }
        if poll(Duration::from_millis(80))?
            && let Event::Key(key) = read()?
        {
            app.on_key(key);
        }
    }
    Ok(())
}

/// Leave the alternate screen and raw mode so a child process can use the
/// terminal interactively (sudo prompts, package-manager progress, etc.).
fn suspend_terminal() -> std::io::Result<()> {
    let mut out = std::io::stdout();
    out.execute(LeaveAlternateScreen)?.execute(MoveTo(0, 0))?;
    disable_raw_mode()
}

/// Re-enter the alternate screen and raw mode after an interactive child.
fn resume_terminal() -> std::io::Result<()> {
    enable_raw_mode()?;
    std::io::stdout()
        .execute(EnterAlternateScreen)?
        .execute(Clear(ClearType::All))?;
    Ok(())
}

/// Run an install command in the foreground with the terminal suspended, then
/// hand the result back through the app's normal event path.
fn run_pending_install(terminal: &mut ratatui::DefaultTerminal, app: &mut App) -> std::io::Result<()> {
    let Some(cmd) = app.take_pending_install() else {
        return Ok(());
    };
    let result = (|| -> std::io::Result<bool> {
        suspend_terminal()?;
        let status = Command::new("sh").arg("-c").arg(&cmd).status();
        let resume = resume_terminal();
        match status {
            Ok(s) => {
                resume?;
                Ok(s.success())
            }
            Err(_e) => {
                resume?;
                Ok(false)
            }
        }
    })();
    // Force a full repaint: the alternate screen was just re-entered and the
    // previous buffer would otherwise diff against the blank screen.
    terminal.clear()?;
    let ok = result.unwrap_or(false);
    let msg = if ok {
        "Done.".to_string()
    } else {
        "Install failed. Check the terminal output above.".to_string()
    };
    app.on_install_finished(ok, msg);
    app.pump();
    Ok(())
}
