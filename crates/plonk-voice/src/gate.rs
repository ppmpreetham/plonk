use super::config::{FLOOR_RISE, SILENCE_TICKS, SPEECH_LEVEL, SPEECH_OVER_FLOOR, SPEECH_TICKS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heard {
    Quiet,
    Talking,
    Over,
}

#[derive(Debug)]
pub struct Gate {
    floor: f32,
    voiced: u32,
    silent: u32,
}

impl Default for Gate {
    fn default() -> Self {
        Self {
            floor: SPEECH_LEVEL,
            voiced: 0,
            silent: 0,
        }
    }
}

impl Gate {
    pub const fn rest(&mut self) {
        (self.voiced, self.silent) = (0, 0);
    }

    pub fn hear(&mut self, level: f32) -> Heard {
        let loud = level > SPEECH_LEVEL.max(self.floor * SPEECH_OVER_FLOOR);
        self.floor = (self.floor * FLOOR_RISE).min(level.max(f32::EPSILON));
        let talking = self.voiced >= SPEECH_TICKS;
        (self.voiced, self.silent) = match (loud, talking) {
            (true, _) => (self.voiced + 1, 0),
            (false, true) => (self.voiced, self.silent + 1),
            (false, false) => (0, 0),
        };
        match (self.voiced >= SPEECH_TICKS, self.silent >= SILENCE_TICKS) {
            (false, _) => Heard::Quiet,
            (true, false) => Heard::Talking,
            (true, true) => {
                self.rest();
                Heard::Over
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Gate, Heard, SILENCE_TICKS, SPEECH_TICKS};

    fn feed(gate: &mut Gate, level: f32, ticks: u32) -> Heard {
        (0..ticks).fold(Heard::Quiet, |_, _| gate.hear(level))
    }

    #[test]
    fn a_request_starts_with_speech_and_ends_with_silence() {
        let mut gate = Gate::default();

        assert_eq!(feed(&mut gate, 0.002, 30), Heard::Quiet);
        assert_eq!(feed(&mut gate, 0.1, SPEECH_TICKS), Heard::Talking);
        assert_eq!(feed(&mut gate, 0.002, SILENCE_TICKS - 1), Heard::Talking);
        assert_eq!(gate.hear(0.002), Heard::Over);
        assert_eq!(gate.hear(0.002), Heard::Quiet);
    }

    #[test]
    fn a_click_is_not_speech() {
        let mut gate = Gate::default();

        assert_eq!(feed(&mut gate, 0.3, SPEECH_TICKS - 1), Heard::Quiet);
        assert_eq!(feed(&mut gate, 0.001, SILENCE_TICKS * 2), Heard::Quiet);
    }

    #[test]
    fn a_steady_hum_becomes_the_floor() {
        let mut gate = Gate::default();
        feed(&mut gate, 0.03, 400);

        assert_eq!(feed(&mut gate, 0.03, 10), Heard::Quiet);
        assert_eq!(feed(&mut gate, 0.2, SPEECH_TICKS), Heard::Talking);
    }
}
