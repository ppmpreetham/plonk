use enigo::{Enigo, Mouse, Settings};

pub struct Pointer(Enigo);

impl Pointer {
    #[must_use]
    pub fn find() -> Option<Self> {
        Enigo::new(&Settings::default()).ok().map(Self)
    }

    #[must_use]
    pub fn at(&self) -> Option<(i32, i32)> {
        self.0.location().ok()
    }
}
