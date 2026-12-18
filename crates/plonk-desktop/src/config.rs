use std::time::Duration;

pub const GESTURE_PAUSE: Duration = Duration::from_millis(60);
pub const FOCUS_TRIES: u8 = 8;
pub const PASTE_PAUSE: Duration = Duration::from_millis(120);
pub const KEY_REPEAT: Duration = Duration::from_millis(35);
pub const GLIDE: Duration = Duration::from_millis(340);
pub const GLIDE_TICK: Duration = Duration::from_millis(8);

pub const FILM_RATE: f64 = 15.0;
pub const FILM_TICK: Duration = Duration::from_millis(66);
pub const MAX_FILM: Duration = Duration::from_secs(600);
pub const POINTER_RADIUS: i32 = 9;

pub const OUTLINE_CONTROLS: usize = 80;
pub const OUTLINE_NAME: usize = 40;
pub const OUTLINE_DEPTH: usize = 24;
pub const OUTLINE_NODES: usize = 1500;
pub const OUTLINE_BUDGET: Duration = Duration::from_millis(300);
