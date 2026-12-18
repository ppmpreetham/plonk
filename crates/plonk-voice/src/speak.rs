#[cfg(feature = "speech")]
use tts::Tts;

use super::error::VoiceError;

#[cfg(feature = "speech")]
pub struct Voice(Tts);

#[cfg(not(feature = "speech"))]
#[derive(Debug)]
pub struct Voice(());

#[cfg(feature = "speech")]
impl Voice {
    pub fn new() -> Result<Self, VoiceError> {
        Ok(Self(Tts::default()?))
    }

    pub fn say(&mut self, text: &str) -> Result<(), VoiceError> {
        Ok(self.0.speak(text, true).map(drop)?)
    }

    #[must_use]
    pub fn is_speaking(&self) -> bool {
        self.0.is_speaking().unwrap_or(false)
    }

    pub fn hush(&mut self) -> Result<(), VoiceError> {
        Ok(self.0.stop().map(drop)?)
    }
}

#[cfg(not(feature = "speech"))]
impl Voice {
    pub const fn new() -> Result<Self, VoiceError> {
        Err(VoiceError::NoSpeech)
    }

    pub const fn say(&mut self, _text: &str) -> Result<(), VoiceError> {
        Ok(())
    }

    #[must_use]
    pub const fn is_speaking(&self) -> bool {
        false
    }

    pub const fn hush(&mut self) -> Result<(), VoiceError> {
        Ok(())
    }
}
