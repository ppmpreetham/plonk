use std::time::{Duration, Instant};

use pharynx::spans;

use super::{
    config::{PREVIEW_BUDGET, PREVIEW_EVERY, PREVIEW_FRESH, PREVIEW_REST, PREVIEW_WINDOW},
    engine::Ears,
    error::VoiceError,
};

#[derive(Debug, PartialEq, Eq)]
struct Pace {
    heard: usize,
    wait: Duration,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            heard: 0,
            wait: PREVIEW_EVERY,
        }
    }
}

impl Pace {
    const fn due(&self, samples: usize, since: Duration) -> bool {
        since.as_nanos() >= self.wait.as_nanos() && samples >= self.heard + PREVIEW_FRESH
    }

    const fn done(&mut self, samples: usize, cost: Option<Duration>) {
        self.heard = samples;
        self.wait = match cost {
            Some(cost) if cost.as_nanos() <= PREVIEW_BUDGET.as_nanos() => PREVIEW_EVERY,
            Some(_) => PREVIEW_REST,
            None => Duration::MAX,
        };
    }
}

#[derive(Debug)]
pub struct Preview {
    text: String,
    kept: usize,
    from: usize,
    pace: Pace,
    last: Instant,
}

impl Default for Preview {
    fn default() -> Self {
        Self {
            text: String::new(),
            kept: 0,
            from: 0,
            pace: Pace::default(),
            last: Instant::now(),
        }
    }
}

impl Preview {
    pub fn begin(&mut self) {
        self.text.clear();
        (self.kept, self.from) = (0, 0);
        (self.pace, self.last) = (Pace::default(), Instant::now());
    }

    pub fn hear(&mut self, ears: &mut dyn Ears, audio: &[f32]) -> Result<Option<&str>, VoiceError> {
        if !self.pace.due(audio.len(), self.last.elapsed()) {
            return Ok(None);
        }
        let start = Instant::now();
        let heard = self.pass(ears, audio);
        let cost = heard.is_ok().then(|| start.elapsed());
        self.pace.done(audio.len(), cost);
        self.last = Instant::now();
        heard.map(|()| Some(self.text.as_str()))
    }

    fn pass(&mut self, ears: &mut dyn Ears, audio: &[f32]) -> Result<(), VoiceError> {
        let (base, open) = (self.from, audio.get(self.from..).unwrap_or_default());
        spans(open, PREVIEW_WINDOW).try_for_each(|span| {
            self.text.truncate(self.kept);
            if self.kept > 0 {
                self.text.push(' ');
            }
            ears.hear(&open[span.start..span.end], &mut self.text)?;
            self.text.truncate(self.text.trim_end().len());
            if span.end < open.len() {
                (self.kept, self.from) = (self.text.len(), base + span.end);
            }
            Ok(())
        })
    }
}

#[must_use]
pub fn tail(text: &str, room: usize) -> &str {
    let Some(cut) = text.len().checked_sub(room).filter(|&cut| cut > 0) else {
        return text;
    };
    let rest = (cut..text.len())
        .find(|&at| text.is_char_boundary(at))
        .map_or("", |at| &text[at..]);
    rest.split_once(' ').map_or(rest, |(_, whole)| whole)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{
        super::{
            config::{
                PREVIEW_BUDGET, PREVIEW_EVERY, PREVIEW_FRESH, PREVIEW_REST, PREVIEW_WINDOW,
                SAMPLE_RATE,
            },
            engine::Ears,
            error::VoiceError,
        },
        Pace, Preview, tail,
    };

    struct Count(Vec<usize>);

    impl Ears for Count {
        fn hear(&mut self, audio: &[f32], text: &mut String) -> Result<(), VoiceError> {
            self.0.push(audio.len());
            text.push_str(&audio.len().to_string());
            Ok(())
        }
    }

    struct Deaf;

    impl Ears for Deaf {
        fn hear(&mut self, _: &[f32], _: &mut String) -> Result<(), VoiceError> {
            Err(VoiceError::NoMic)
        }
    }

    const SECOND: usize = SAMPLE_RATE as usize;

    fn speech(seconds: usize) -> Vec<f32> {
        (0..seconds * SECOND)
            .map(|at| if at / SECOND % 4 == 3 { 0.0 } else { 0.5 })
            .collect()
    }

    #[test]
    fn a_pass_waits_for_time_and_for_new_audio() {
        let mut pace = Pace::default();
        assert!(!pace.due(PREVIEW_FRESH, PREVIEW_EVERY / 2));
        assert!(!pace.due(PREVIEW_FRESH - 1, PREVIEW_EVERY));
        assert!(pace.due(PREVIEW_FRESH, PREVIEW_EVERY));
        pace.done(PREVIEW_FRESH, Some(PREVIEW_BUDGET));
        assert!(!pace.due(2 * PREVIEW_FRESH - 1, PREVIEW_EVERY));
        assert!(pace.due(2 * PREVIEW_FRESH, PREVIEW_EVERY));
    }

    #[test]
    fn a_slow_pass_is_followed_by_a_rest() {
        let mut pace = Pace::default();
        pace.done(0, Some(PREVIEW_BUDGET + Duration::from_nanos(1)));
        assert!(!pace.due(PREVIEW_FRESH, PREVIEW_REST / 2));
        assert!(pace.due(PREVIEW_FRESH, PREVIEW_REST));
        pace.done(PREVIEW_FRESH, None);
        assert!(!pace.due(usize::MAX, Duration::MAX / 2));
    }

    #[test]
    fn a_short_recording_is_heard_whole_each_pass() -> Result<(), VoiceError> {
        let (audio, mut ears, mut preview) = (speech(3), Count(Vec::new()), Preview::default());
        preview.pass(&mut ears, &audio[..SECOND])?;
        preview.pass(&mut ears, &audio)?;
        assert_eq!(ears.0, [SECOND, 3 * SECOND]);
        assert_eq!((preview.text.as_str(), preview.kept), ("48000", 0));
        Ok(())
    }

    #[test]
    fn a_long_recording_keeps_its_first_words_and_hears_only_the_end() -> Result<(), VoiceError> {
        let (audio, mut ears, mut preview) = (speech(30), Count(Vec::new()), Preview::default());
        let window = (PREVIEW_WINDOW * SAMPLE_RATE as f32) as usize;
        (1..=30).try_for_each(|seconds| preview.pass(&mut ears, &audio[..seconds * SECOND]))?;
        assert!(ears.0.iter().all(|&heard| heard <= window));
        let pieces = preview.text.split(' ').map(str::parse::<usize>);
        assert_eq!(pieces.sum::<Result<usize, _>>(), Ok(audio.len()));
        assert!(preview.from > audio.len() - window && preview.kept > 0);
        assert_eq!(preview.from / SECOND % 4, 3);
        Ok(())
    }

    #[test]
    fn a_new_recording_starts_empty() -> Result<(), VoiceError> {
        let (audio, mut ears, mut preview) = (speech(30), Count(Vec::new()), Preview::default());
        preview.pass(&mut ears, &audio)?;
        preview.begin();
        assert_eq!(
            (preview.text.as_str(), preview.kept, preview.from),
            ("", 0, 0)
        );
        Ok(())
    }

    #[test]
    fn a_failed_pass_is_the_last() {
        let (mut preview, audio) = (Preview::default(), speech(1));
        preview.last -= PREVIEW_EVERY;
        assert!(preview.hear(&mut Deaf, &audio).is_err());
        preview.last -= PREVIEW_REST;
        assert!(matches!(preview.hear(&mut Deaf, &speech(2)), Ok(None)));
    }

    #[test]
    fn the_tail_keeps_the_newest_whole_words() {
        assert_eq!(tail("open the door", 13), "open the door");
        assert_eq!(tail("open the door", 12), "the door");
        assert_eq!(tail("open the door", 5), "door");
        assert_eq!(tail("open the door", 4), "door");
        assert_eq!(tail("open the door", 2), "or");
        assert_eq!(tail("grüße", 2), "e");
        assert_eq!(tail("word", 0), "");
    }
}
