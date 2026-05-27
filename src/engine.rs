// Moteur de frappe — logique pure, sans dépendance UI.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputResult {
    Correct,
    Wrong,
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharStatus {
    Correct,
    Current,
    Pending,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    pub mpm: f64,
    pub cpm: f64,
    pub accuracy: f64,
    pub errors: u32,
    pub per_key_errors: HashMap<char, u32>,
}

pub struct Engine {
    target: Vec<char>,
    pos: usize,
    errors: u32,
    per_key_errors: HashMap<char, u32>,
}

impl Engine {
    pub fn new(target: &str) -> Self {
        Engine {
            target: target.chars().collect(),
            pos: 0,
            errors: 0,
            per_key_errors: HashMap::new(),
        }
    }

    pub fn input(&mut self, c: char) -> InputResult {
        if self.pos >= self.target.len() {
            return InputResult::Finished;
        }
        let expected = self.target[self.pos];
        if c == expected {
            self.pos += 1;
            if self.pos == self.target.len() {
                InputResult::Finished
            } else {
                InputResult::Correct
            }
        } else {
            self.errors += 1;
            *self.per_key_errors.entry(expected).or_insert(0) += 1;
            InputResult::Wrong
        }
    }

    pub fn backspace(&mut self) {
        self.pos = self.pos.saturating_sub(1);
    }

    pub fn is_finished(&self) -> bool {
        self.pos >= self.target.len()
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    pub fn errors(&self) -> u32 {
        self.errors
    }

    pub fn per_key_errors(&self) -> &HashMap<char, u32> {
        &self.per_key_errors
    }

    pub fn target(&self) -> &[char] {
        &self.target
    }

    pub fn status_at(&self, i: usize) -> CharStatus {
        if i >= self.target.len() {
            return CharStatus::Pending;
        }
        if i < self.pos {
            CharStatus::Correct
        } else if i == self.pos {
            CharStatus::Current
        } else {
            CharStatus::Pending
        }
    }

    pub fn stats(&self, elapsed: std::time::Duration) -> Stats {
        let minutes = elapsed.as_secs_f64() / 60.0;
        let correct = self.pos as f64;
        let cpm = if minutes > 0.0 { correct / minutes } else { 0.0 };
        let mpm = cpm / 5.0;
        let total = self.pos as u64 + u64::from(self.errors);
        let accuracy = if total > 0 {
            (self.pos as f64 / total as f64) * 100.0
        } else {
            100.0
        };
        Stats {
            mpm,
            cpm,
            accuracy,
            errors: self.errors,
            per_key_errors: self.per_key_errors.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advances_on_correct_char() {
        let mut e = Engine::new("ab");
        assert_eq!(e.input('a'), InputResult::Correct);
        assert_eq!(e.position(), 1);
        assert_eq!(e.errors(), 0);
    }

    #[test]
    fn blocks_and_counts_error_on_wrong_char() {
        let mut e = Engine::new("ab");
        assert_eq!(e.input('z'), InputResult::Wrong);
        assert_eq!(e.position(), 0);
        assert_eq!(e.errors(), 1);
    }

    #[test]
    fn finished_on_last_correct_char() {
        let mut e = Engine::new("ab");
        e.input('a');
        assert_eq!(e.input('b'), InputResult::Finished);
        assert!(e.is_finished());
    }

    #[test]
    fn per_key_errors_track_expected_accent() {
        let mut e = Engine::new("café");
        e.input('c');
        e.input('a');
        e.input('f');
        assert_eq!(e.input('e'), InputResult::Wrong);
        assert_eq!(e.per_key_errors().get(&'é'), Some(&1));
        assert_eq!(e.input('é'), InputResult::Finished);
    }

    #[test]
    fn backspace_moves_cursor_back() {
        let mut e = Engine::new("ab");
        e.input('a');
        e.backspace();
        assert_eq!(e.position(), 0);
        e.backspace();
        assert_eq!(e.position(), 0);
    }

    #[test]
    fn status_reflects_position() {
        let mut e = Engine::new("ab");
        e.input('a');
        assert_eq!(e.status_at(0), CharStatus::Correct);
        assert_eq!(e.status_at(1), CharStatus::Current);
    }

    #[test]
    fn stats_perfect_run() {
        let mut e = Engine::new("abcde");
        for c in "abcde".chars() {
            e.input(c);
        }
        let s = e.stats(std::time::Duration::from_secs(60));
        assert_eq!(s.cpm, 5.0);
        assert_eq!(s.mpm, 1.0);
        assert_eq!(s.accuracy, 100.0);
        assert_eq!(s.errors, 0);
    }

    #[test]
    fn stats_accuracy_with_errors() {
        let mut e = Engine::new("ab");
        e.input('z');
        e.input('a');
        e.input('b');
        let s = e.stats(std::time::Duration::from_secs(60));
        assert!((s.accuracy - 66.6667).abs() < 0.01);
        assert_eq!(s.errors, 1);
    }

    #[test]
    fn stats_zero_elapsed_is_safe() {
        let e = Engine::new("ab");
        let s = e.stats(std::time::Duration::from_secs(0));
        assert_eq!(s.cpm, 0.0);
        assert_eq!(s.mpm, 0.0);
        assert_eq!(s.accuracy, 100.0);
    }

    #[test]
    fn input_after_finished_is_noop() {
        let mut e = Engine::new("a");
        assert_eq!(e.input('a'), InputResult::Finished);
        assert_eq!(e.input('x'), InputResult::Finished);
        assert_eq!(e.errors(), 0);
        assert_eq!(e.position(), 1);
    }

    #[test]
    fn empty_target_is_immediately_finished() {
        let mut e = Engine::new("");
        assert!(e.is_finished());
        assert_eq!(e.input('a'), InputResult::Finished);
        assert_eq!(e.target().len(), 0);
    }

    #[test]
    fn stats_errors_only_accuracy_is_zero() {
        let mut e = Engine::new("ab");
        e.input('z');
        e.input('y');
        let s = e.stats(std::time::Duration::from_secs(60));
        assert_eq!(s.accuracy, 0.0);
        assert_eq!(s.errors, 2);
        assert_eq!(s.cpm, 0.0);
    }
}
