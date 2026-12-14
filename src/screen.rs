use crate::typing::{Test, LIMIT};
use crossterm::{
    cursor::MoveTo,
    queue,
    style::{Print, Stylize},
    terminal::{Clear, ClearType},
};
use std::{
    io::{self, Write},
    time::Instant,
};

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

fn prompt(out: &mut impl Write, test: &Test, x: u16, y: u16, width: usize) -> io::Result<()> {
    let cursor = test.marks.len();
    let mut offset = 0;
    let mut previous = 0;
    for line in lines(&test.text, width) {
        if offset + line.len() > cursor {
            break;
        }
        previous = offset;
        offset += line.len();
    }

    let mut index = previous;
    for (row, line) in lines(&test.text[previous..], width).take(3).enumerate() {
        queue!(out, MoveTo(x, y + row as u16 * 2))?;
        for ch in line.chars() {
            let cell = match test.marks.get(index) {
                Some(true) => ch.green(),
                Some(false) => ch.red().underlined(),
                None if index == cursor => ch.cyan().reverse().bold(),
                None => ch.stylize(),
            };
            queue!(out, Print(cell))?;
            index += 1;
        }
    }
    Ok(())
}

pub fn fits((cols, rows): (u16, u16)) -> bool {
    cols >= 42 && rows >= 13
}

pub fn draw(out: &mut impl Write, test: &Test, now: Instant, size: (u16, u16)) -> io::Result<()> {
    let (cols, rows) = size;
    queue!(out, Clear(ClearType::All))?;
    if !fits(size) {
        let message = "Resize to 42 x 13";
        queue!(
            out,
            MoveTo(0, 0),
            Print(&message[..message.len().min(cols as usize)])
        )?;
        return out.flush();
    }

    let width = (cols - 2).min(72);
    let x = (cols - width) / 2;
    let y = (rows - 13) / 2;
    let elapsed = test.elapsed(now);
    let seconds = LIMIT.as_secs() - elapsed.as_secs();
    let done = elapsed == LIMIT;
    let stats = if done {
        "60 second test".to_owned()
    } else {
        format!(
            "{seconds}s   {:.0} wpm   {:.1}% acc",
            test.wpm(elapsed),
            test.accuracy()
        )
    };
    let filled = (u64::from(width) * seconds / LIMIT.as_secs()) as usize;
    queue!(
        out,
        MoveTo(x, y),
        Print("Clack".cyan().bold()),
        MoveTo(x + width - stats.len() as u16, y),
        Print(stats.bold()),
        MoveTo(x, y + 1),
        Print("─".repeat(filled).cyan()),
        Print("─".repeat(width as usize - filled).dark_grey()),
    )?;

    let centre = |s: &str, row| MoveTo(x + width.saturating_sub(s.len() as u16) / 2, y + row);
    if done {
        let speed = format!(
            "{:.1} wpm   {:.1}% accuracy",
            test.wpm(elapsed),
            test.accuracy()
        );
        let summary = format!(
            "Correct characters  {}    Errors  {}",
            test.correct(),
            test.mistakes
        );
        queue!(
            out,
            centre("Time's up", 4),
            Print("Time's up"),
            centre(&speed, 6),
            Print(speed.cyan().bold()),
            centre(&summary, 8),
            Print(summary),
        )?;
    } else {
        prompt(out, test, x, y + 4, width as usize)?;
    }

    let help = if done {
        "Enter  try again     Esc  quit"
    } else if test.running(now) {
        "Backspace undo   Tab restart   Esc quit"
    } else {
        "Type to start   Tab new text   Esc quit"
    };
    queue!(out, centre(help, 12), Print(help.dark_grey()))?;
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapping_keeps_the_space_at_the_end_of_each_line() {
        let words = "one two three four five ";
        let rows: Vec<_> = lines(words, 10).collect();
        assert_eq!(rows, ["one two ", "three ", "four five "]);
    }
}
