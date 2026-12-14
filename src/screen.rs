use crate::{
    brie,
    history::History,
    typing::{Test, LIMIT},
    App, Page,
};
use ratatui::{
    layout::Rect,
    style::{Color, Stylize},
    text::{Line, Span},
    widgets::Block,
    Frame,
};
use std::time::Instant;

const GOLD: Color = Color::Indexed(221);
const CREAM: Color = Color::Indexed(230);
const MUTED: Color = Color::Indexed(246);
const MINT: Color = Color::Indexed(114);
const CORAL: Color = Color::Indexed(203);

pub fn fits(area: Rect) -> bool {
    area.width >= 42 && area.height >= 13
}

fn centre<'a>(f: &mut Frame, y: u16, line: impl Into<Line<'a>>) {
    f.render_widget(line.into().centered(), Rect::new(0, y, f.area().width, 1));
}

fn home(f: &mut Frame, app: &App, now: Instant) {
    let area = f.area();
    let full = area.width >= 58 && area.height >= 22;
    let height = if full { 22 } else { 13 };
    let y = (area.height - height) / 2;
    let angle = app
        .animation
        .map_or(-0.14, |start| -0.14 + (now - start).as_secs_f32() * 0.85);
    brie::draw(f, y, if full { 13 } else { 8 }, angle);
    if full {
        for (i, row) in brie::LOGO.iter().enumerate() {
            let (left, right) = row.split_at(29);
            centre(
                f,
                y + 13 + i as u16,
                Line::from(vec![left.fg(CREAM), right.fg(GOLD)]).bold(),
            );
        }
    } else {
        centre(f, y + 8, "C L A C K T O S E".fg(GOLD).bold());
    }
    let label = match (app.history.warning, app.history.best) {
        (Some(warning), _) => warning.to_owned(),
        (_, Some(wpm)) => format!("Personal best   {wpm:.1} wpm"),
        _ => "60 second typing test".to_owned(),
    };
    centre(f, y + height - 3, label.fg(MUTED));
    centre(
        f,
        y + height - 1,
        Line::from(vec![
            "Enter".fg(GOLD).bold(),
            " start    ".into(),
            "H".fg(GOLD).bold(),
            " history    ".into(),
            "Esc".fg(GOLD).bold(),
            " quit".into(),
        ]),
    );
}

fn lines(text: &str, width: usize) -> impl Iterator<Item = &str> {
    let mut remaining = text;
    std::iter::from_fn(move || {
        if remaining.is_empty() {
            return None;
        }
        let limit = width.min(remaining.len());
        let end = remaining[..limit].rfind(' ').map_or(limit, |i| i + 1);
        let (line, rest) = remaining.split_at(end);
        remaining = rest;
        Some(line)
    })
}

fn typing(f: &mut Frame, test: &Test, now: Instant) {
    let width = (f.area().width - 2).min(72);
    let x = (f.area().width - width) / 2;
    let y = (f.area().height - 13) / 2;
    let elapsed = test.elapsed(now);
    let seconds = LIMIT.as_secs() - elapsed.as_secs();
    let stats = format!(
        "{seconds}s   {:.0} wpm   {:.1}% acc",
        test.wpm(elapsed),
        test.accuracy()
    );
    let header = Rect::new(x, y, width, 1);
    f.render_widget("Clacktose".fg(GOLD).bold(), header);
    f.render_widget(Line::from(stats).right_aligned().bold(), header);
    let filled = (u64::from(width) * seconds / LIMIT.as_secs()) as usize;
    centre(
        f,
        y + 1,
        Line::from(vec![
            "━".repeat(filled).fg(GOLD),
            "─".repeat(width as usize - filled).fg(MUTED),
        ]),
    );

    let cursor = test.marks.len();
    let mut offset = 0;
    let mut previous = 0;
    for line in lines(&test.text, width as usize) {
        if offset + line.len() > cursor {
            break;
        }
        previous = offset;
        offset += line.len();
    }

    let mut index = previous;
    for (row, line) in lines(&test.text[previous..], width as usize)
        .take(3)
        .enumerate()
    {
        for (col, ch) in line.chars().enumerate() {
            let cell = &mut f.buffer_mut()[(x + col as u16, y + 4 + row as u16 * 2)];
            cell.set_char(ch);
            match test.marks.get(index) {
                Some(true) => cell.set_fg(MINT),
                Some(false) => cell
                    .set_fg(CORAL)
                    .set_style(ratatui::style::Style::new().underlined()),
                None if index == cursor => cell
                    .set_fg(GOLD)
                    .set_style(ratatui::style::Style::new().reversed().bold()),
                None => cell,
            };
            index += 1;
        }
    }

    let help = if test.running(now) {
        "Backspace undo   Tab restart   Esc quit"
    } else {
        "Type to start   Tab new text   Esc quit"
    };
    centre(f, y + 12, help.fg(MUTED));
}

fn keyboard(f: &mut Frame, test: &Test, y: u16) {
    centre(f, y, "SWISS CHEESE   /   missed letters".fg(GOLD).bold());
    for (i, row) in ["qwertyuiop", "asdfghjkl", "zxcvbnm"].iter().enumerate() {
        let keys: Vec<Span> = row
            .bytes()
            .map(|letter| {
                let key = test.letter(letter);
                let (mark, colour) = if key.attempts == 0 {
                    (" ", MUTED)
                } else if key.misses == 0 {
                    ("·", MINT)
                } else if key.misses * 10 < key.attempts {
                    ("◦", GOLD)
                } else {
                    ("○", CORAL)
                };
                format!(" {}{} ", letter.to_ascii_uppercase() as char, mark).fg(colour)
            })
            .collect();
        centre(f, y + 1 + i as u16, Line::from(keys));
    }
    centre(
        f,
        y + 4,
        Line::from(vec![
            "· clean".fg(MINT),
            "     ◦ under 10%".fg(GOLD),
            "     ○ 10%+".fg(CORAL),
        ]),
    );
}

fn results(f: &mut Frame, app: &App) {
    let score = app.history.scores.last().unwrap();
    let tall = f.area().height >= 19;
    let height = if tall { 19 } else { 13 };
    let y = (f.area().height - height) / 2;
    let status = if score.record {
        "New personal best"
    } else {
        "Time's up"
    };
    centre(
        f,
        y,
        format!("{}   /   {}", status, score.rank()).fg(GOLD).bold(),
    );
    centre(
        f,
        y + if tall { 2 } else { 1 },
        format!("{:.1} wpm    {:.1}% accuracy", score.wpm, score.accuracy).bold(),
    );
    centre(
        f,
        y + if tall { 4 } else { 2 },
        format!(
            "{} correct characters    {} errors",
            app.test.correct(),
            app.test.mistakes
        )
        .fg(MUTED),
    );
    keyboard(f, &app.test, y + if tall { 7 } else { 4 });
    if let Some(warning) = app.history.warning {
        centre(f, y + height - 3, warning.fg(CORAL));
    } else if let Some(best) = app.history.best {
        centre(
            f,
            y + height - 3,
            format!("Personal best   {best:.1} wpm").fg(MUTED),
        );
    }
    centre(
        f,
        y + height - 1,
        "Enter retry    H history    Esc quit".fg(GOLD),
    );
}

fn history(f: &mut Frame, history: &History, offset: usize) {
    let height = f.area().height.min(23);
    let y = (f.area().height - height) / 2;
    centre(f, y, "C L A C K T O S E   /   HISTORY".fg(GOLD).bold());
    if let Some(best) = history.best {
        centre(
            f,
            y + 2,
            format!("{best:.1} wpm best    * personal record").bold(),
        );
        let wide = f.area().width >= 62;
        for (i, score) in history
            .scores
            .iter()
            .rev()
            .skip(offset)
            .take((height - 7) as usize)
            .enumerate()
        {
            let stamp = score.date.format(if wide {
                "%Y-%m-%d %H:%M"
            } else {
                "%d %b %H:%M"
            });
            let rank = if wide {
                format!("    {:<14}", score.rank())
            } else {
                String::new()
            };
            let tag = if score.record { "*" } else { " " };
            let row = format!(
                "{tag}  {stamp}   {:>5.1} wpm   {:>5.1}%{rank}",
                score.wpm, score.accuracy
            );
            centre(
                f,
                y + 4 + i as u16,
                row.fg(if score.record { GOLD } else { CREAM }),
            );
        }
    } else {
        centre(f, y + height / 2, "Complete a test to set your first best.");
    }
    if let Some(warning) = history.warning {
        centre(f, y + height - 3, warning.fg(CORAL));
    }
    centre(f, y + height - 1, "↑ ↓ scroll     Esc back".fg(MUTED));
}

pub fn draw(f: &mut Frame, app: &App, now: Instant, colour: bool) {
    if !fits(f.area()) {
        f.render_widget("Resize to 42 x 13", f.area());
        return;
    }
    f.render_widget(Block::default().bg(Color::Indexed(235)).fg(CREAM), f.area());
    if let Some(offset) = app.history_offset {
        history(f, &app.history, offset);
    } else {
        match app.page {
            Page::Home => home(f, app, now),
            Page::Typing => typing(f, &app.test, now),
            Page::Results => results(f, app),
        }
    }
    if !colour {
        for cell in &mut f.buffer_mut().content {
            cell.set_fg(Color::Reset).set_bg(Color::Reset);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_results_show_expected_letter_and_rank_without_colour() {
        let mut app = App::new(History::default(), false);
        let now = Instant::now();
        app.page = Page::Typing;
        app.test.text.replace_range(..1, "f");
        app.test.type_char('x', now);
        app.tick(now + LIMIT);
        let backend = ratatui::backend::TestBackend::new(42, 13);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        let frame = terminal
            .draw(|f| draw(f, &app, now + LIMIT, false))
            .unwrap();
        let text: String = frame.buffer.content.iter().map(|c| c.symbol()).collect();
        assert!(text.contains("F○") && text.contains("Babybel"));
        assert!(text.contains("Esc quit"));
    }

    #[test]
    fn wrapping_keeps_the_space_at_the_end_of_each_line() {
        let words = "one two three four five ";
        let rows: Vec<_> = lines(words, 10).collect();
        assert_eq!(rows, ["one two ", "three ", "four five "]);
    }
}
