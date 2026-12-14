use crate::typing::Test;
use chrono::{Local, NaiveDateTime};
use std::time::Instant;
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::PathBuf,
};

pub struct Score {
    pub date: NaiveDateTime,
    pub wpm: f64,
    pub accuracy: f64,
    pub record: bool,
}

impl Score {
    pub fn rank(&self) -> &'static str {
        match self.wpm as u64 {
            0..20 => "Babybel",
            20..40 => "Brie",
            40..60 => "Gouda",
            60..80 => "Gruyere",
            80..100 => "Cheddar",
            _ => "Mature Cheddar",
        }
    }

    fn parse(line: &str) -> Option<Self> {
        let mut fields = line.split('\t');
        let date = fields.next()?.parse().ok()?;
        let wpm: f64 = fields.next()?.parse().ok()?;
        let accuracy = fields.next()?.parse().ok()?;
        if !wpm.is_finite()
            || wpm < 0.0
            || !(0.0..=100.0).contains(&accuracy)
            || fields.next().is_some()
        {
            return None;
        }
        Some(Self {
            date,
            wpm,
            accuracy,
            record: false,
        })
    }
}

#[derive(Default)]
pub struct History {
    pub scores: Vec<Score>,
    pub best: Option<f64>,
    pub warning: Option<&'static str>,
    path: Option<PathBuf>,
}

impl History {
    pub fn load(path: Option<PathBuf>) -> Self {
        let mut history = Self::default();
        let Some(path) = path else {
            history.warning = Some("History unavailable");
            return history;
        };
        match fs::read_to_string(&path) {
            Ok(contents) => {
                for line in contents.lines() {
                    if let Some(score) = Score::parse(line) {
                        history.push(score);
                    } else {
                        history.warning = Some("Skipped invalid history entries");
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(_) => {
                history.warning = Some("Cannot read history");
                return history;
            }
        }
        history.path = Some(path);
        history
    }

    fn push(&mut self, mut score: Score) {
        if self.best.is_none_or(|best| score.wpm > best) {
            score.record = true;
            self.best = Some(score.wpm);
        }
        self.scores.push(score);
    }

    pub fn finish(&mut self, test: &Test, now: Instant) {
        let score = Score {
            date: Local::now().naive_local(),
            wpm: (test.wpm(test.elapsed(now)) * 10.0).round() / 10.0,
            accuracy: test.accuracy(),
            record: false,
        };
        if self.append(&score).is_err() {
            self.warning = Some("This score will disappear when you quit");
        }
        self.push(score);
    }

    fn append(&self, score: &Score) -> io::Result<()> {
        let path = self
            .path
            .as_ref()
            .ok_or_else(|| io::Error::other("No data directory"))?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let line = format!(
            "{}\t{:.1}\t{:.1}\n",
            score.date.format("%Y-%m-%dT%H:%M:%S"),
            score.wpm,
            score.accuracy
        );
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?
            .write_all(line.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_survive_reload_and_ignore_ties() {
        let path = std::env::temp_dir().join(format!(
            "clacktose-{}-{}.tsv",
            std::process::id(),
            rand::random::<u64>()
        ));
        let mut history = History::load(Some(path.clone()));
        let mut test = Test::new(72);
        let now = Instant::now();
        for ch in test.text.clone().chars() {
            test.type_char(ch, now);
        }
        let elapsed = std::time::Duration::from_millis(test.text.len() as u64 * 120);
        history.finish(&test, now + elapsed * 2);
        history.finish(&test, now + elapsed * 2);
        history.finish(&test, now + elapsed);
        let saved = History::load(Some(path.clone()));
        fs::remove_file(path).unwrap();
        assert_eq!(saved.best, Some(100.0));
        assert!(!saved.scores[1].record);
        assert_eq!(saved.scores[2].rank(), "Mature Cheddar");
    }
}
