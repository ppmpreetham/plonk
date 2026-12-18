pub mod colour;
pub mod config;
mod fields;
mod home;
pub mod kit;
mod platform;
mod settings;
pub mod startup;
mod theme;

pub use fields::{Flag, Settings};
pub use home::home;
pub use settings::{Cursor, Keys, StartError, Talk, keep_memory, read};
pub use theme::{Finish, Look, Palette, SKINS, Skin, skin};
