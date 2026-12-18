mod apps;
mod capture;
mod clip;
pub mod config;
mod error;
mod hands;
mod outline;
mod platform;
mod pointer;
mod screen;
mod windows;

pub use error::DeskError;
pub use hands::{Desk, Manners};
pub use platform::OS;
pub use pointer::Pointer;
pub use screen::Screen;
