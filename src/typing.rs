use rand::seq::SliceRandom;
use std::time::{Duration, Instant};

pub const LIMIT: Duration = Duration::from_secs(60);

#[derive(Default)]
pub struct Test {
    pub text: String,
    pub marks: Vec<bool>,
    pub mistakes: usize,
    attempts: usize,
    started: Option<Instant>,
}

impl Test {
    pub fn new() -> Self {
        let mut test = Self::default();
        test.add_words();
        test
    }

    fn add_words(&mut self) {
        let mut words: Vec<_> = include_str!("words.txt").split_whitespace().collect();
        words.shuffle(&mut rand::thread_rng());
        for word in words {
            self.text.push_str(word);
            self.text.push(' ');
        }
    }

    pub fn elapsed(&self, now: Instant) -> Duration {
        self.started
            .map_or(Duration::ZERO, |start| (now - start).min(LIMIT))
    }

    pub fn running(&self, now: Instant) -> bool {
        self.started.is_some() && self.elapsed(now) < LIMIT
    }

    pub fn type_char(&mut self, ch: char, now: Instant) {
        if self.elapsed(now) == LIMIT {
            return;
        }
        self.started.get_or_insert(now);
        let correct = ch == self.text.as_bytes()[self.marks.len()] as char;
        self.marks.push(correct);
        self.attempts += 1;
        if !correct {
            self.mistakes += 1;
        }
        if self.text.len() - self.marks.len() < 512 {
            self.add_words();
        }
    }

    pub fn backspace(&mut self, now: Instant) {
        if self.running(now) {
            self.marks.pop();
        }
    }

    pub fn correct(&self) -> usize {
        self.marks.iter().filter(|&&hit| hit).count()
    }

    pub fn wpm(&self, elapsed: Duration) -> f64 {
        self.correct() as f64 / 5.0 * 60.0 / elapsed.as_secs_f64().max(1.0)
    }

    pub fn accuracy(&self) -> f64 {
        100.0 - 100.0 * self.mistakes as f64 / self.attempts.max(1) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_on_first_character_and_stops_at_deadline() {
        let mut test = Test::new();
        let start = Instant::now();
        test.backspace(start);
        assert!(!test.running(start));
        let sample = test.text[..250].to_owned();
        for ch in sample.chars() {
            test.type_char(ch, start);
        }
        let end = start + LIMIT;
        test.type_char('!', end);
        test.backspace(end);
        assert_eq!(test.elapsed(end + LIMIT), LIMIT);
        assert_eq!(test.wpm(LIMIT), 50.0);
        assert_eq!(test.accuracy(), 100.0);
    }

    #[test]
    fn corrections_restore_speed_but_keep_mistakes() {
        let mut test = Test::new();
        let now = Instant::now();
        test.type_char('!', now);
        assert_eq!(test.correct(), 0);
        test.backspace(now);
        test.type_char(test.text.as_bytes()[0] as char, now);
        assert_eq!(test.correct(), 1);
        assert_eq!(test.accuracy(), 50.0);
        test.backspace(now);
        assert_eq!(test.correct(), 0);
    }

    #[test]
    fn prompt_extends_without_changing_existing_text() {
        let mut test = Test::new();
        let now = Instant::now();
        let initial = test.text.clone();
        assert!(initial.bytes().all(|b| b == b' ' || b.is_ascii_lowercase()));
        for ch in initial.chars() {
            test.type_char(ch, now);
        }
        assert!(test.text.starts_with(&initial));
        assert!(test.text.len() > initial.len());
    }
}
