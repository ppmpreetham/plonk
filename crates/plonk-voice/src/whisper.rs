use std::path::Path;

use whisper_rs::{
    FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState,
};

use super::{engine::Ears, error::VoiceError};

struct Whisper {
    state: WhisperState,
}

impl Ears for Whisper {
    fn hear(&mut self, audio: &[f32], text: &mut String) -> Result<(), VoiceError> {
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_special(false);
        params.set_print_timestamps(false);
        params.set_language(Some("auto"));
        self.state.full(params, audio)?;
        self.state
            .as_iter()
            .try_for_each(|segment| segment.to_str_lossy().map(|words| text.push_str(&words)))?;
        Ok(())
    }
}

pub fn with_ears<R>(model: &Path, serve: impl FnOnce(&mut dyn Ears) -> R) -> Result<R, VoiceError> {
    let context = WhisperContext::new_with_params(model, WhisperContextParameters::default())?;
    Ok(serve(&mut Whisper {
        state: context.create_state()?,
    }))
}
