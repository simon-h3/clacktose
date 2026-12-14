mod screen;
mod typing;

use crossterm::{
    cursor::{Hide, Show},
    event::{
        self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEventKind,
        KeyModifiers,
    },
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::{
    io::{self, BufWriter, IsTerminal, Write},
    time::{Duration, Instant},
};
use typing::{Test, LIMIT};

struct Terminal;

impl Drop for Terminal {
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

fn run(out: &mut impl Write) -> io::Result<()> {
    let mut test = Test::new();
    loop {
        let now = Instant::now();
        let size = terminal::size()?;
        screen::draw(out, &test, now, size)?;
        if test.running(now) {
            let elapsed = test.elapsed(now);
            let next_second = Duration::from_secs(elapsed.as_secs() + 1);
            if !event::poll(next_second.saturating_sub(test.elapsed(Instant::now())))? {
                continue;
            }
        }
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        if key.code == KeyCode::Esc
            || (key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c'))
        {
            return Ok(());
        }
        let now = Instant::now();
        match key.code {
            KeyCode::Tab => test = Test::new(),
            KeyCode::Enter if test.elapsed(now) == LIMIT => test = Test::new(),
            _ if !screen::fits(size) => continue,
            KeyCode::Backspace => test.backspace(now),
            KeyCode::Char(ch)
                if !ch.is_control() && (key.modifiers - KeyModifiers::SHIFT).is_empty() =>
            {
                test.type_char(ch, now)
            }
            _ => {}
        }
    }
}

fn main() -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other("clack requires an interactive terminal"));
    }
    terminal::enable_raw_mode()?;
    let _terminal = Terminal;
    let mut out = BufWriter::new(io::stdout());
    execute!(out, EnterAlternateScreen, Hide)?;
    if let Err(err) = execute!(out, EnableBracketedPaste) {
        if err.kind() != io::ErrorKind::Unsupported {
            return Err(err);
        }
    }
    run(&mut out)
}
