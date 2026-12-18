#[derive(Debug, Clone, Copy)]
pub struct Resampler {
    step: f32,
    phase: f32,
    previous: f32,
}

impl Resampler {
    pub const fn new(from: u32, to: u32) -> Self {
        Self {
            step: from as f32 / to as f32,
            phase: 1.0,
            previous: 0.0,
        }
    }

    pub fn feed(&mut self, sample: f32, mut emit: impl FnMut(f32)) {
        while self.phase < 1.0 {
            emit(self.previous + (sample - self.previous) * self.phase);
            self.phase += self.step;
        }
        self.phase -= 1.0;
        self.previous = sample;
    }
}

#[cfg(test)]
mod tests {
    use super::Resampler;

    fn count(from: u32, to: u32, input: usize) -> usize {
        let (mut resampler, mut emitted) = (Resampler::new(from, to), 0);
        (0..input).for_each(|_| resampler.feed(0.5, |_| emitted += 1));
        emitted
    }

    #[test]
    fn the_output_rate_follows_the_ratio_in_both_directions() {
        assert!(count(48_000, 16_000, 48_000).abs_diff(16_000) <= 2);
        assert!(count(16_000, 16_000, 1_000).abs_diff(1_000) <= 2);
        assert!(count(8_000, 16_000, 8_000).abs_diff(16_000) <= 2);
        assert!(count(44_100, 16_000, 44_100).abs_diff(16_000) <= 2);
    }

    #[test]
    fn a_ramp_stays_a_ramp() {
        let (mut resampler, mut out) = (Resampler::new(2, 1), Vec::new());
        for sample in [0.0, 1.0, 2.0, 3.0, 4.0, 5.0] {
            resampler.feed(sample, |value| out.push(value));
        }

        assert!(
            out.windows(2)
                .all(|pair| (pair[1] - pair[0] - 2.0).abs() < 1e-6)
        );
    }
}
