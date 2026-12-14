use rand::seq::SliceRandom;
use std::time::{Duration, Instant};

pub const PAGE_ROWS: usize = 3;

pub fn lines(text: &str, width: usize) -> impl Iterator<Item = &str> {
    let mut remaining = text;
    std::iter::from_fn(move || {
        if remaining.is_empty() {
            return None;
        }
        if remaining.len() <= width {
            return Some(std::mem::take(&mut remaining));
        }
        let end = remaining[..width].rfind(' ').map_or(width, |i| i + 1);
        let (line, rest) = remaining.split_at(end);
        remaining = rest;
        Some(line)
    })
}

#[derive(Clone, Copy, Default)]
pub struct KeyStats {
    pub attempts: usize,
    pub misses: usize,
}

#[derive(Default)]
pub struct Test {
    pub text: String,
    pub marks: Vec<bool>,
    pub mistakes: usize,
    attempts: usize,
    letters: [KeyStats; 26],
    started: Option<Instant>,
}

impl Test {
    pub fn new(width: usize) -> Self {
        let mut words: Vec<_> = include_str!("words.txt").split_whitespace().collect();
        words.shuffle(&mut rand::thread_rng());
        let sample = words.join(" ");
        let length: usize = lines(&sample, width).take(PAGE_ROWS).map(str::len).sum();
        Self {
            text: sample[..length].trim_end().to_owned(),
            ..Self::default()
        }
    }

    pub fn elapsed(&self, now: Instant) -> Duration {
        self.started.map_or(Duration::ZERO, |start| now - start)
    }

    pub fn running(&self) -> bool {
        self.started.is_some() && !self.complete()
    }

    pub fn complete(&self) -> bool {
        self.marks.len() == self.text.len()
    }

    pub fn letter(&self, letter: u8) -> KeyStats {
        self.letters[(letter - b'a') as usize]
    }

    pub fn type_char(&mut self, ch: char, now: Instant) {
        if self.complete() {
            return;
        }
        self.started.get_or_insert(now);
        let expected = self.text.as_bytes()[self.marks.len()];
        let correct = ch == expected as char;
        if expected.is_ascii_lowercase() {
            let key = &mut self.letters[(expected - b'a') as usize];
            key.attempts += 1;
            key.misses += usize::from(!correct);
        }
        self.marks.push(correct);
        self.attempts += 1;
        if !correct {
            self.mistakes += 1;
        }
    }

    pub fn backspace(&mut self) {
        if self.running() {
            self.marks.pop();
        }
    }

    pub fn correct(&self) -> usize {
        self.marks.iter().filter(|&&hit| hit).count()
    }

    pub fn wpm(&self, elapsed: Duration) -> f64 {
        if elapsed.is_zero() {
            return 0.0;
        }
        let minutes = elapsed.as_secs_f64() / 60.0;
        self.correct() as f64 / 5.0 / minutes
    }

    pub fn accuracy(&self) -> f64 {
        100.0 - 100.0 * self.mistakes as f64 / self.attempts.max(1) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_ends_on_the_last_letter_even_after_a_minute() {
        let mut test = Test::new(72);
        let start = Instant::now();
        let later = start + Duration::from_secs(90);
        let sample = test.text.clone();
        for ch in sample[..sample.len() - 1].chars() {
            test.type_char(ch, start);
        }
        assert!(test.running());
        test.type_char(sample.chars().last().unwrap(), later);
        test.type_char('!', later);
        test.backspace();
        assert!(test.complete());
        assert_eq!(test.elapsed(later), Duration::from_secs(90));
        assert_eq!(test.accuracy(), 100.0);
    }

    #[test]
    fn corrections_restore_speed_but_keep_mistakes() {
        let mut test = Test::new(72);
        let now = Instant::now();
        test.type_char('!', now);
        assert_eq!(test.correct(), 0);
        test.backspace();
        test.type_char(test.text.as_bytes()[0] as char, now);
        assert_eq!(test.correct(), 1);
        assert_eq!(test.accuracy(), 50.0);
        let key = test.letter(test.text.as_bytes()[0]);
        assert_eq!((key.attempts, key.misses), (2, 1));
        test.backspace();
        assert_eq!(test.correct(), 0);
    }

    #[test]
    fn page_fills_three_rows_without_a_trailing_space() {
        for width in 40..=72 {
            let test = Test::new(width);
            assert_eq!(lines(&test.text, width).count(), PAGE_ROWS);
            assert!(!test.text.ends_with(' '));
        }
    }
}
