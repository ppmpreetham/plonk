use std::{env, fs, path::PathBuf};

use super::{
    config::{HOME_ENV, HOME_FOLDER, OLD_HOME_FOLDER, SETTINGS_FILE},
    settings::StartError,
};

const RENAMED: [(&str, &str); 1] = [("\"hide_speech\": true", "\"show_speech\": false")];

pub fn home() -> Result<PathBuf, StartError> {
    if let Some(folder) = env::var_os(HOME_ENV) {
        return Ok(folder.into());
    }
    let user = env::home_dir().ok_or(StartError::NoHome)?;
    let (home, old) = (user.join(HOME_FOLDER), user.join(OLD_HOME_FOLDER));
    if home.exists() || !old.is_dir() {
        return Ok(home);
    }
    if fs::rename(&old, &home).is_err() {
        return Ok(old);
    }
    let config = home.join(SETTINGS_FILE);
    if let Ok(text) = fs::read_to_string(&config) {
        let text = RENAMED
            .iter()
            .fold(text, |text, (was, is)| text.replace(was, is));
        fs::write(&config, text).map_err(|error| StartError::Write(config, error))?;
    }
    Ok(home)
}
