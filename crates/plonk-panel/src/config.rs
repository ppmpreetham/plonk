use std::time::Duration;

pub const TITLE: &str = plonk_prefs::config::APP_NAME;
pub const WIDTH: f32 = 860.;
pub const HEIGHT: f32 = 600.;
pub const MIN_WIDTH: f32 = 600.;
pub const MIN_HEIGHT: f32 = 420.;
pub const SIDE_WIDTH: f32 = 196.;
pub const NAV_HEIGHT: f32 = 32.;
pub const NAV_GAP: f32 = 2.;
pub const PAGE_WIDTH: f32 = 680.;
pub const CONTROL_WIDTH: f32 = 232.;
pub const WORDS_WIDTH: f32 = 200.;
pub const SHORT_WIDTH: f32 = 168.;
pub const GROUP_RADIUS: f32 = 10.;
pub const CONTROL_RADIUS: f32 = 6.;
pub const TEXT: f32 = 14.;
pub const SMALL_TEXT: f32 = 12.5;
pub const HEADING: f32 = 22.;
pub const FONT_SIZE: f32 = 14.;

pub const GLIDE: [f32; 4] = [0.16, 1., 0.3, 1.];
pub const NAV_MOVE: Duration = Duration::from_millis(220);
pub const PAGE_ENTER: Duration = Duration::from_millis(200);
pub const PAGE_RISE: f32 = 6.;
pub const HOVER: Duration = Duration::from_millis(120);
pub const POLL: Duration = Duration::from_millis(80);

pub const LINGER: (u16, u16, u16) = (2, 30, 1);
pub const MEMORY: (u16, u16, u16) = (0, 8000, 500);

pub const RING: f32 = 220.;
pub const RING_INNER: f32 = 0.74;
pub const RING_SQUARE: f32 = 0.94;
pub const RING_PARTS: u16 = 120;

pub const README: &str = "https://github.com/ppmpreetham/plonk#readme";
pub const AUTOMATIC: &str = "Automatic";

pub const SWATCH_BACKDROP: [u32; 2] = [0x003a_3f4b, 0x0059_6273];
pub const SWATCH_WIDTH: f32 = 124.;
pub const SWATCH_HEIGHT: f32 = 68.;

pub const ACCENTS: [u32; 7] = [
    0x000a_84ff,
    0x005e_5ce6,
    0x00bf_5af2,
    0x00ff_375f,
    0x00ff_9f0a,
    0x0030_d158,
    0x0064_d2ff,
];
pub const DOT: f32 = 22.;
pub const LOGO: &str = "plonk/logo.png";
pub const LOGO_FILE: &[u8] = include_bytes!("../../../assets/icon.png");
pub const LOGO_SIDE: f32 = 64.;
