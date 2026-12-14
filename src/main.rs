mod brie;
mod history;
mod screen;
mod typing;

use crossterm::{
    cursor::Show,
    event::{
        self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEvent, KeyEventKind,
        KeyModifiers,
    },
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use history::History;
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{
    env,
    io::{self, BufWriter, IsTerminal},
    time::{Duration, Instant},
};
use typing::{Test, LIMIT};

struct RestoreTerminal;

impl Drop for RestoreTerminal {
    fn drop(&mut self) {
        let _ = execute!(
            io::stdout(),
            DisableBracketedPaste,
            Show,
            LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
    }
}

#[derive(PartialEq)]
enum Page {
    Home,
    Typing,
    Results,
}

struct App {
    page: Page,
    test: Test,
    history: History,
    history_offset: Option<usize>,
    animation: Option<Instant>,
}

impl App {
    fn new(history: History, animate: bool) -> Self {
        Self {
            page: Page::Home,
            test: Test::new(),
            history,
            history_offset: None,
            animation: animate.then(Instant::now),
        }
    }

    fn tick(&mut self, now: Instant) {
        if self.page == Page::Typing && self.test.elapsed(now) == LIMIT {
            self.history.finish(&self.test);
            self.page = Page::Results;
        }
    }

    fn timeout(&self, now: Instant) -> Option<Duration> {
        if self.history_offset.is_some() {
            return None;
        }
        match self.page {
            Page::Home if self.animation.is_some() => Some(Duration::from_millis(42)),
            Page::Typing if self.test.running(now) => {
                let elapsed = self.test.elapsed(now);
                Some(Duration::from_secs(elapsed.as_secs() + 1) - elapsed)
            }
            _ => None,
        }
    }

    fn key(&mut self, key: KeyEvent, now: Instant, fits: bool) -> bool {
        if key.kind == KeyEventKind::Release {
            return true;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return false;
        }
        if let Some(offset) = &mut self.history_offset {
            match key.code {
                KeyCode::Esc | KeyCode::Char('h' | 'H') | KeyCode::Enter => {
                    self.history_offset = None
                }
                KeyCode::Down => {
                    *offset = (*offset + 1).min(self.history.scores.len().saturating_sub(1))
                }
                KeyCode::Up => *offset = offset.saturating_sub(1),
                _ => {}
            }
            return true;
        }
        match key.code {
            KeyCode::Esc => return false,
            KeyCode::Char('h' | 'H') if self.page != Page::Typing => self.history_offset = Some(0),
            _ if !fits => {}
            KeyCode::Enter if self.page != Page::Typing => {
                if self.page == Page::Results {
                    self.test = Test::new();
                }
                self.page = Page::Typing;
            }
            KeyCode::Tab if self.page != Page::Home => {
                self.test = Test::new();
                self.page = Page::Typing;
            }
            _ if self.page != Page::Typing => {}
            KeyCode::Backspace => self.test.backspace(now),
            KeyCode::Char(ch)
                if !ch.is_control() && (key.modifiers - KeyModifiers::SHIFT).is_empty() =>
            {
                self.test.type_char(ch, now);
            }
            _ => {}
        }
        true
    }
}

fn run(mut app: App) -> io::Result<()> {
    terminal::enable_raw_mode()?;
    let _restore = RestoreTerminal;
    let mut out = BufWriter::new(io::stdout());
    execute!(out, EnterAlternateScreen)?;
    if let Err(err) = execute!(out, EnableBracketedPaste) {
        if err.kind() != io::ErrorKind::Unsupported {
            return Err(err);
        }
    }
    let mut terminal = Terminal::new(CrosstermBackend::new(out))?;
    let colour = env::var_os("NO_COLOR").is_none();
    loop {
        let now = Instant::now();
        app.tick(now);
        let frame = terminal.draw(|f| screen::draw(f, &app, now, colour))?;
        let fits = screen::fits(frame.area);
        if let Some(wait) = app.timeout(now) {
            if !event::poll(wait.saturating_sub(now.elapsed()))? {
                continue;
            }
        }
        if let Event::Key(key) = event::read()? {
            let now = Instant::now();
            let was_typing = app.page == Page::Typing;
            app.tick(now);
            if was_typing && app.page == Page::Results {
                continue;
            }
            if !app.key(key, now, fits) {
                return Ok(());
            }
        }
    }
}

fn main() -> io::Result<()> {
    let mut animate = true;
    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--lactose-free" => animate = false,
            "-h" | "--help" => {
                println!("clacktose [--lactose-free]\n\nTake a 60 second typing test. Use --lactose-free for a still Brie.");
                return Ok(());
            }
            _ => {
                return Err(io::Error::other(format!(
                    "Unknown argument {arg}. Try --help"
                )))
            }
        }
    }
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other(
            "clacktose requires an interactive terminal",
        ));
    }
    let path = dirs::data_local_dir().map(|dir| dir.join("clacktose/history.tsv"));
    run(App::new(History::load(path), animate))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_home_history_and_retries_do_not_record_extra_tests() {
        let mut app = App::new(History::default(), false);
        let start = Instant::now();
        let press = |app: &mut App, code| app.key(KeyEvent::from(code), start, true);
        assert_eq!(app.timeout(start), None);
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Char('h'));
        press(&mut app, KeyCode::Tab);
        app.tick(start + LIMIT);
        assert!(app.history.scores.is_empty());
        press(&mut app, KeyCode::Char('h'));
        app.tick(start + LIMIT);
        press(&mut app, KeyCode::Char('h'));
        assert_eq!(app.history_offset, Some(0));
        app.tick(start + LIMIT);
        press(&mut app, KeyCode::Esc);
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.history.scores.len(), 1);
        assert!(app.test.marks.is_empty());
    }
}
