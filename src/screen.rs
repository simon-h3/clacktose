use crate::{
    brie,
    history::History,
    typing::{lines, Test, PAGE_ROWS},
    App, Page,
};
use ratatui::{
    layout::Rect,
    style::{Color, Style, Stylize},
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
        _ => "Three lines. Take your time.".to_owned(),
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

pub fn page_width(area: Rect) -> u16 {
    area.width.saturating_sub(2).min(72)
}

fn typing(f: &mut Frame, test: &Test, now: Instant) {
    let width = page_width(f.area());
    let x = (f.area().width - width) / 2;
    let y = (f.area().height - 13) / 2;
    let elapsed = test.elapsed(now);
    let seconds = elapsed.as_secs();
    let stats = format!(
        "{seconds}s   {:.0} wpm   {:.1}% acc",
        test.wpm(elapsed.max(std::time::Duration::from_secs(1))),
        test.accuracy()
    );
    let header = Rect::new(x, y, width, 1);
    f.render_widget("Clacktose".fg(GOLD).bold(), header);
    f.render_widget(Line::from(stats).right_aligned().bold(), header);
    let filled = width as usize * test.marks.len() / test.text.len();
    centre(
        f,
        y + 1,
        Line::from(vec![
            "━".repeat(filled).fg(GOLD),
            "─".repeat(width as usize - filled).fg(MUTED),
        ]),
    );

    let cursor = test.marks.len();
    let rows: Vec<_> = lines(&test.text, width as usize).collect();
    let mut visible = rows.as_slice();
    let mut index = 0;
    while visible.len() > PAGE_ROWS
        && cursor
            >= index
                + visible[..PAGE_ROWS]
                    .iter()
                    .map(|row| row.len())
                    .sum::<usize>()
    {
        index += visible[0].len();
        visible = &visible[1..];
    }
    for (row, line) in visible.iter().take(PAGE_ROWS).enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let cell = &mut f.buffer_mut()[(x + col as u16, y + 4 + row as u16 * 2)];
            cell.set_char(ch);
            match test.marks.get(index) {
                Some(true) => cell.set_fg(MINT),
                Some(false) => cell.set_style(Style::new().fg(CORAL).reversed()),
                None if index == cursor => {
                    cell.set_style(Style::new().fg(GOLD).underlined().bold())
                }
                None => cell,
            };
            index += 1;
        }
    }

    let help = if test.running() {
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
        "Page complete"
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
        "Enter try again   H history   Esc quit".fg(GOLD),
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
        centre(f, y + height / 2, "Finish a page to see your first score.");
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
    fn underline_follows_the_cursor_across_spaces_without_colour() {
        use ratatui::style::Modifier;

        let mut app = App::new(History::default(), false);
        app.page = Page::Typing;
        app.test.text = "a b".into();
        let now = Instant::now();
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(42, 13)).unwrap();
        for (x, ch) in [(1, 'x'), (2, ' '), (3, 'b')] {
            let frame = terminal.draw(|f| draw(f, &app, now, false)).unwrap();
            let cursor = &frame.buffer[(x, 4)];
            assert!(cursor.modifier.contains(Modifier::UNDERLINED));
            assert!(!cursor.modifier.contains(Modifier::REVERSED));
            app.test.type_char(ch, now);
        }
    }

    #[test]
    fn compact_results_show_expected_letter_and_rank_without_colour() {
        let mut app = App::new(History::default(), false);
        let now = Instant::now();
        app.page = Page::Typing;
        app.test.text = "f".into();
        app.test.type_char('x', now);
        app.history.finish(&app.test, now);
        app.page = Page::Results;
        let backend = ratatui::backend::TestBackend::new(42, 13);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        let frame = terminal.draw(|f| draw(f, &app, now, false)).unwrap();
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
