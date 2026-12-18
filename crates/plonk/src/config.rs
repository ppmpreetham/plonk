use std::time::Duration;

use gpui::SpringConfig;

use super::signal::Item;

pub use plonk_prefs::config::{
    APP_NAME, ASK_KEY, CAPTURES_FOLDER, KEYS_FILE, SETTINGS_FILE, TALK_KEY, UPDATES_FOLDER,
};

pub const LINE: usize = 160;
pub const GOAL: usize = 480;
pub const FEED: usize = 32;
pub const BARS: usize = 5;

pub const CONFIRM_TIMEOUT: Duration = Duration::from_secs(24);
pub const METER_TICK: Duration = Duration::from_millis(40);
pub const MAX_TICKS: u32 = 1500;
pub const REDRAW_WAIT: Duration = Duration::from_millis(120);
pub const SECOND_WAKE: Duration = Duration::from_secs(1);
pub const CLOSE_SETTLE: Duration = Duration::from_millis(520);

pub const TRAY: [(&str, Item); 8] = [
    ("Open", Item::Open),
    ("Keep listening", Item::Listen),
    ("Speak answers", Item::Speak),
    ("Dry run", Item::DryRun),
    ("Start at login", Item::Autostart),
    ("Check for updates", Item::Check),
    ("Settings\u{2026}", Item::More),
    ("Quit", Item::Quit),
];
pub const TRAY_ICON: &[u8] = include_bytes!("../../../assets/tray.rgba");
pub const TRAY_SIZE: i32 = 32;

pub const CLOSED: (f32, f32) = (128.0, 32.0);
pub const ACTIVE: (f32, f32) = (300.0, 34.0);
pub const HEARING: (f32, f32) = (360.0, 62.0);
pub const TYPE_TICK: Duration = Duration::from_millis(22);
pub const TYPE_STEP: usize = 2;
pub const FRESH_TIME: Duration = Duration::from_millis(320);
pub const GHOST: f32 = 3.5;
pub const OPEN: (f32, f32) = (420.0, 196.0);
pub const RESTING: f32 = 146.0;
pub const SETUP_ROW: (f32, f32) = (32.0, 8.0);
pub const MESSAGE: f32 = 28.0;
pub const SETUP: (f32, f32) = (
    OPEN.0,
    CLOSED.1 + 3.0 * SETUP_ROW.0 + MESSAGE + TOOL + 5.0 * SETUP_ROW.1 + PADDING,
);
pub const LABEL_WIDTH: f32 = 22.0;
pub const TOOL: f32 = 30.0;
pub const PAGE_SHIFT: f32 = 14.0;
pub const CHOICE: f32 = 28.0;
pub const MENU_ROWS: usize = 7;
pub const MENU_EDGE: f32 = 10.0;
pub const ROW_TIME: Duration = Duration::from_millis(180);
pub const ROW_STAGGER: Duration = Duration::from_millis(14);
pub const MODELS: usize = 400;
pub const WINDOW_SLACK: f32 = 12.0;
pub const CLOSED_RADII: (f32, f32) = (6.0, 14.0);
pub const OPEN_RADII: (f32, f32) = (19.0, 24.0);
pub const FIELD_INSET: f32 = 12.0;
pub const PADDING: f32 = 12.0;
pub const ROW_RADIUS: f32 = 12.0;

const fn spring(response: f32, damping_fraction: f32) -> SpringConfig {
    let frequency = std::f32::consts::TAU / response;
    SpringConfig::new(
        frequency * frequency,
        2.0 * damping_fraction * frequency,
        1.0,
    )
}

pub const OPEN_SPRING: SpringConfig = spring(0.42, 0.8);
pub const CLOSE_SPRING: SpringConfig = spring(0.45, 1.0);
pub const MENU_IN: SpringConfig = spring(0.24, 1.0);
pub const MENU_OUT: SpringConfig = spring(0.13, 1.0);
pub const SLIDE: SpringConfig = spring(0.2, 0.86);
pub const BAR_SPRING: SpringConfig = spring(0.18, 0.9);
pub const METER_GAIN: f32 = 8.0;
pub const STAGGER: f32 = 0.12;
pub const PULSE: Duration = Duration::from_millis(1200);

pub const EDGE: f32 = 2.0;

pub const GLASS: u8 = 0xe4;
pub const SHINE: f32 = 17.0;
pub const LCD_STEP: f32 = 3.0;

pub const TRAIL: usize = 22;
pub const SPARKS: usize = 16;
pub const COMPANION: f32 = 260.0;
pub const COMPANION_TICK: Duration = Duration::from_millis(16);
pub const COMPANION_REST: Duration = Duration::from_secs(4);

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const CHECKING: &str = "Checking for updates\u{2026}";
pub const LATEST: &str = concat!(
    "plonk ",
    env!("CARGO_PKG_VERSION"),
    " is the latest version."
);
pub const NO_UPDATER: &str = "the update checker is not running";
pub const RELEASES: &str = "https://api.github.com/repos/ppmpreetham/plonk/releases/latest";
pub const SUMS_FILE: &str = "SHA256SUMS";
pub const CHECK_EVERY: Duration = Duration::from_secs(12 * 60 * 60);

pub const KEY_HINTS: [&str; 3] = [
    "Paste a key",
    "Key saved",
    "Only if your server asks for one",
];
pub const T3_HINT: &str = "Sign in under all settings";
pub const WELCOME: &str = "Pick a provider, paste its key.";
pub const NO_MODEL: &str = "no model";
pub const NO_SPEECH_MODEL: &str = "Get a speech model in Settings first.";
pub const NO_AGENT: &str = "The agent is not running.";
pub const NO_VOICE: &str = "The voice worker is not running.";
pub const NO_AUTOSTART: &str = "The system did not allow it.";
pub const PLACEHOLDER: &str = "Ask anything";

pub mod help {
    pub const EARS: &str = "Keep listening";
    pub const ACTING: &str = "Acts for real";
    pub const DRY_RUN: &str = "Dry run: shows the steps, touches nothing";
    pub const FILM: &str = "Stop recording";
    pub const SETTINGS: &str = "Settings";
    pub const UPDATE: &str = "Install this version";
    pub const PROVIDER: &str = "Who answers";
    pub const MODEL: &str = "Models of this provider";
    pub const ENGINE: &str = "Hears you, on this computer";
    pub const QUALITY: &str = "Small and quick, or fewer mistakes";
    pub const FETCH: &str = "Downloaded once";
    pub const SPEAK: &str = "Speak answers";
    pub const AUTOSTART: &str = "Start at login";
    pub const MORE: &str = "All settings";
}
