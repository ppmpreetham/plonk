use std::{env, path::Path};

use plonk_prefs::{
    Keys, Settings,
    config::{KEYS_FILE, SETTINGS_FILE},
    read,
};

use super::error::PanelError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySource {
    File,
    Environment,
    Local,
    Missing,
}

pub fn split(spec: &str) -> (&str, &str) {
    spec.split_once('/').unwrap_or((spec, ""))
}

pub fn join(provider: &str, model: &str) -> Option<String> {
    let (provider, model) = (provider.trim(), model.trim());
    match (provider.is_empty(), model.is_empty()) {
        (true, _) => None,
        (false, true) => Some(provider.into()),
        (false, false) => Some(format!("{provider}/{model}")),
    }
}

pub fn load(home: &Path) -> Result<Settings<'static>, PanelError> {
    let text = read(home, SETTINGS_FILE)?;
    Ok(Settings::parse(&text, home)?.into_owned())
}

pub fn change(
    home: &Path,
    edit: impl FnOnce(&mut Settings<'static>),
) -> Result<Settings<'static>, PanelError> {
    let mut settings = load(home)?;
    edit(&mut settings);
    settings.save(home)?;
    Ok(settings)
}

pub fn keep_key(home: &Path, name: &str, key: &str) -> Result<(), PanelError> {
    let key = key.trim();
    if key.is_empty() {
        return Err(PanelError::EmptyKey);
    }
    let text = read(home, KEYS_FILE)?;
    let mut keys = Keys::parse(&text, home)?;
    keys.set(name, key);
    Ok(keys.save(home)?)
}

pub fn key(home: &Path, name: &str) -> Option<String> {
    let text = read(home, KEYS_FILE).unwrap_or_default();
    Keys::parse(&text, home)
        .ok()
        .and_then(|keys| keys.get(name).map(String::from))
        .or_else(|| env::var(name).ok())
        .filter(|key| !key.is_empty())
}

pub fn key_source(keys: &str, home: &Path, name: &str, local: bool) -> KeySource {
    let kept = Keys::parse(keys, home)
        .ok()
        .and_then(|keys| keys.get(name))
        .is_some_and(|key| !key.is_empty());
    if kept {
        KeySource::File
    } else if env::var(name).is_ok_and(|key| !key.is_empty()) {
        KeySource::Environment
    } else if local {
        KeySource::Local
    } else {
        KeySource::Missing
    }
}

#[cfg(test)]
mod tests {
    use std::{env, fs, path::PathBuf, process};

    use plonk_prefs::config::{KEYS_FILE, SETTINGS_FILE};

    use super::{KeySource, PanelError, change, join, keep_key, key_source, split};

    fn home(name: &str) -> PathBuf {
        let home = env::temp_dir().join(format!("plonk-panel-{}-{name}", process::id()));
        let _ = fs::remove_dir_all(&home);
        let _ = fs::create_dir_all(&home);
        home
    }

    #[test]
    fn a_spec_splits_at_the_first_slash_and_joins_back() {
        assert_eq!(split("groq/meta/llama"), ("groq", "meta/llama"));
        assert_eq!(split("ollama"), ("ollama", ""));
        assert_eq!(
            join("groq", " meta/llama ").as_deref(),
            Some("groq/meta/llama")
        );
        assert_eq!(join("ollama", "").as_deref(), Some("ollama"));
        assert_eq!(join("", "gpt"), None);
    }

    #[test]
    fn a_change_keeps_what_it_does_not_touch() {
        let home = home("change");
        let _ = fs::create_dir_all(&home);
        let _ = fs::write(
            home.join(SETTINGS_FILE),
            r#"{"voice_model":"C:\\m\\w.bin","voice":"whisper","speak":true}"#,
        );

        let changed = change(&home, |settings| {
            settings.theme = Some("paper".into());
            settings.speak = false;
        });
        let written = fs::read_to_string(home.join(SETTINGS_FILE)).unwrap_or_default();
        let _ = fs::remove_dir_all(&home);

        assert!(written.contains(r#""voice_model": "C:\\m\\w.bin""#));
        assert!(!written.contains("speak"));
        assert!(changed.is_ok_and(|settings| settings.theme() == "paper"));
    }

    #[test]
    fn a_file_that_is_not_valid_is_not_written_over() {
        let home = home("broken");
        let _ = fs::create_dir_all(&home);
        let _ = fs::write(home.join(SETTINGS_FILE), r#"{"modle":"x"}"#);

        let changed = change(&home, |settings| settings.speak = true);
        let written = fs::read_to_string(home.join(SETTINGS_FILE)).unwrap_or_default();
        let _ = fs::remove_dir_all(&home);

        assert!(matches!(changed, Err(PanelError::File(_))));
        assert_eq!(written, r#"{"modle":"x"}"#);
    }

    #[test]
    fn a_key_is_kept_beside_the_others_and_an_empty_one_is_refused() {
        let home = home("keys");
        let _ = fs::create_dir_all(&home);
        let _ = fs::write(home.join(KEYS_FILE), r#"{"A_PANEL_TEST_KEY":"one"}"#);

        let kept = keep_key(&home, "B_PANEL_TEST_KEY", " two ");
        let empty = keep_key(&home, "C_PANEL_TEST_KEY", "  ");
        let keys = fs::read_to_string(home.join(KEYS_FILE)).unwrap_or_default();
        let _ = fs::remove_dir_all(&home);

        assert!(kept.is_ok());
        assert!(matches!(empty, Err(PanelError::EmptyKey)));
        assert_eq!(
            [
                key_source(&keys, &home, "A_PANEL_TEST_KEY", false),
                key_source(&keys, &home, "B_PANEL_TEST_KEY", false),
                key_source(&keys, &home, "C_PANEL_TEST_KEY", false),
                key_source(&keys, &home, "C_PANEL_TEST_KEY", true),
            ],
            [
                KeySource::File,
                KeySource::File,
                KeySource::Missing,
                KeySource::Local
            ]
        );
    }
}
