const EVERYTHING: &str = "everything";

#[derive(Debug, Default)]
pub struct Memory {
    text: String,
    limit: usize,
    changed: bool,
}

impl Memory {
    #[must_use]
    pub fn new(text: String, limit: usize) -> Self {
        let mut memory = Self {
            text,
            limit,
            changed: false,
        };
        memory.trim();
        memory
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    #[must_use]
    pub const fn is_changed(&self) -> bool {
        self.changed
    }

    fn trim(&mut self) {
        while self.text.len() > self.limit {
            let cut = self.text.find('\n').map_or(self.text.len(), |at| at + 1);
            self.text.drain(..cut);
        }
    }

    pub fn remember(&mut self, fact: &str) {
        if fact.len() < self.limit && !self.text.lines().any(|line| line == fact) {
            self.text.push_str(fact);
            self.text.push('\n');
            self.changed = true;
            self.trim();
        }
    }

    pub fn forget(&mut self, about: &str) {
        let about = about.to_lowercase();
        let mut from = 0;
        while let Some(length) = self.text[from..].find('\n').map(|at| at + 1) {
            let line = &self.text[from..from + length];
            if about == EVERYTHING || line.to_lowercase().contains(&about) {
                self.text.drain(from..from + length);
                self.changed = true;
            } else {
                from += length;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Memory;

    #[test]
    fn the_oldest_fact_leaves_when_the_room_is_used_up() {
        let mut memory = Memory::new(String::new(), 24);
        for fact in ["name is Ann", "likes tea", "works late"] {
            memory.remember(fact);
        }

        assert_eq!(memory.as_str(), "likes tea\nworks late\n");
    }

    #[test]
    fn a_fact_is_kept_once_and_forgotten_by_a_word_in_it() {
        let mut memory = Memory::new("likes Tea\n".into(), 100);
        memory.remember("likes Tea");
        memory.remember("lives in Pune");
        memory.forget("tea");

        assert_eq!(memory.as_str(), "lives in Pune\n");
        memory.forget("everything");
        assert_eq!(memory.as_str(), "");
    }
}
