use std::env;

use auto_launch::{AutoLaunch, AutoLaunchBuilder};

use super::config::APP_NAME;

fn entry() -> Option<AutoLaunch> {
    let program = env::current_exe().ok()?;
    AutoLaunchBuilder::new()
        .set_app_name(APP_NAME)
        .set_app_path(program.to_str()?)
        .build()
        .ok()
}

#[must_use]
pub fn is_on() -> bool {
    entry().is_some_and(|entry| entry.is_enabled().unwrap_or(false))
}

#[must_use]
pub fn set(on: bool) -> bool {
    entry().is_some_and(|entry| {
        if on {
            entry.enable().is_ok()
        } else {
            entry.disable().is_ok()
        }
    })
}
