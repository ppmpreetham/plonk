use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum VoiceError {
    #[error("no microphone was found; check the microphone permission")]
    NoMic,
    #[error("the microphone could not be opened")]
    Audio(#[from] cpal::Error),
    #[error("the microphone sample format {0} is not supported")]
    Format(cpal::SampleFormat),
    #[error("the speech model at {} could not be read", .0.display())]
    ModelFile(PathBuf, #[source] std::io::Error),
    #[error("the nemo engine failed")]
    Nemo(#[from] pharynx::Error),
    #[cfg(feature = "whisper")]
    #[error("the whisper engine failed")]
    Whisper(#[from] whisper_rs::WhisperError),
    #[error("this build has no whisper engine; build with the `whisper` feature or use nemo")]
    NoWhisper,
    #[cfg(feature = "speech")]
    #[error("the computer could not speak")]
    Speech(#[from] tts::Error),
    #[error("this build has no speech; build with the `speech` feature")]
    NoSpeech,
}
