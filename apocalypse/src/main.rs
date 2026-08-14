mod app;
mod data;
mod llm;
mod setup;
mod ui;

use crate::app::App;
use crate::data::AppConfig;
use crossterm::event::{poll, read, Event};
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
