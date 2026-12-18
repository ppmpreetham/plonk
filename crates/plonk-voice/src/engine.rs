use std::path::Path;

use plonk_core::named;

use super::{
    config::{NEMO_ACCURATE, NEMO_FAST, Pack, WHISPER_ACCURATE, WHISPER_FAST},
    error::VoiceError,
    nemo,
};

named! {
    pub enum Engine {
        Nemo = "nemo", "NeMo", "English, quickest";
        Whisper = "whisper", "Whisper", "Many languages";
    }
}

named! {
    pub enum Quality {
        Fast = "fast", "Fast", "Small";
        Accurate = "accurate", "Accurate", "Fewer mistakes";
    }
}

impl Engine {
    #[must_use]
    pub const fn previews(self) -> bool {
        matches!(self, Self::Nemo)
    }

    #[must_use]
    pub const fn pack(self, quality: Quality) -> &'static Pack {
        match (self, quality) {
            (Self::Nemo, Quality::Fast) => &NEMO_FAST,
            (Self::Nemo, Quality::Accurate) => &NEMO_ACCURATE,
            (Self::Whisper, Quality::Fast) => &WHISPER_FAST,
            (Self::Whisper, Quality::Accurate) => &WHISPER_ACCURATE,
        }
    }
}

pub trait Ears {
    fn hear(&mut self, audio: &[f32], text: &mut String) -> Result<(), VoiceError>;
}

pub fn with_ears<R>(
    engine: Engine,
    model: &Path,
    serve: impl FnOnce(&mut dyn Ears) -> R,
) -> Result<R, VoiceError> {
    match engine {
        Engine::Nemo => nemo::with_ears(model, serve),
        #[cfg(feature = "whisper")]
        Engine::Whisper => super::whisper::with_ears(model, serve),
        #[cfg(not(feature = "whisper"))]
        Engine::Whisper => Err(VoiceError::NoWhisper),
    }
}
