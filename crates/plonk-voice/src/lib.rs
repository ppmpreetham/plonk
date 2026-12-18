pub mod config;
mod engine;
mod error;
mod gate;
mod mic;
mod nemo;
mod preview;
mod resample;
mod speak;
#[cfg(feature = "whisper")]
mod whisper;
mod words;

pub use engine::{Ears, Engine, Quality, with_ears};
pub use error::VoiceError;
pub use gate::{Gate, Heard};
pub use mic::{Idle, Live, Mic};
pub use preview::{Preview, tail};
pub use speak::Voice;
pub use words::{after_wake, correct};
