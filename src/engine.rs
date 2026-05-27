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
        if i < self.pos {
            CharStatus::Correct
        } else if i == self.pos {
            CharStatus::Current
        } else {
            CharStatus::Pending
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
}
