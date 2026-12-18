use std::path::Path;

use pharynx::{Image, Model, Options, Session, Text};

use super::{engine::Ears, error::VoiceError};

struct Nemo<'m, 'a> {
    session: Session<'m, 'a>,
    bytes: Vec<u8>,
}

impl Ears for Nemo<'_, '_> {
    fn hear(&mut self, audio: &[f32], text: &mut String) -> Result<(), VoiceError> {
        self.bytes.clear();
        let mut out = Text::new(&mut self.bytes);
        self.session.transcribe(audio, &mut out)?;
        out.flush().map_err(pharynx::Error::from)?;
        text.push_str(String::from_utf8_lossy(&self.bytes).trim());
        Ok(())
    }
}

pub fn with_ears<R>(model: &Path, serve: impl FnOnce(&mut dyn Ears) -> R) -> Result<R, VoiceError> {
    let image = Image::read(model)
        .map_err(|source| VoiceError::ModelFile(model.into(), source))?
        .unpack_int4()?;
    let model = Model::parse(&image, Options::default())?;
    Ok(serve(&mut Nemo {
        session: model.session(),
        bytes: Vec::new(),
    }))
}
