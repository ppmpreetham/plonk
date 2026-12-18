use std::{
    path::{Path, PathBuf},
    thread::sleep,
};

use arboard::{Clipboard, ImageData};
use image::RgbaImage;

use super::{config::PASTE_PAUSE, error::DeskError, platform::unlisted};

pub struct Clip(Clipboard);

pub enum Kept {
    Files(Vec<PathBuf>),
    Picture(ImageData<'static>),
    Text(String),
    Nothing,
}

impl Clip {
    pub fn open() -> Result<Self, DeskError> {
        Ok(Self(Clipboard::new()?))
    }

    fn keep(&mut self) -> Kept {
        let board = &mut self.0;
        if let Ok(files) = board.get().file_list()
            && !files.is_empty()
        {
            return Kept::Files(files);
        }
        board
            .get_text()
            .map(Kept::Text)
            .or_else(|_| board.get_image().map(Kept::Picture))
            .unwrap_or(Kept::Nothing)
    }

    pub fn lend(&mut self, text: &str) -> Result<Kept, DeskError> {
        let kept = self.keep();
        unlisted(self.0.set()).text(text)?;
        sleep(PASTE_PAUSE);
        Ok(kept)
    }

    pub fn give_back(&mut self, kept: Kept) {
        sleep(PASTE_PAUSE);
        let _ = match kept {
            Kept::Files(files) => self.0.set().file_list(&files),
            Kept::Picture(picture) => self.0.set_image(picture),
            Kept::Text(text) => self.0.set_text(text),
            Kept::Nothing => self.0.clear(),
        };
    }

    pub fn keep_picture(&mut self, picture: &RgbaImage) -> Result<(), DeskError> {
        Ok(self.0.set_image(ImageData {
            width: picture.width() as usize,
            height: picture.height() as usize,
            bytes: picture.as_raw().into(),
        })?)
    }

    pub fn keep_file(&mut self, file: &Path) -> Result<(), DeskError> {
        Ok(self.0.set().file_list(&[file])?)
    }
}
