use global_hotkey::hotkey::HotKey;
use plonk_model::PROVIDERS;

use super::{error::PanelError, store::split};

fn is_function(written: &str) -> bool {
    written
        .trim()
        .strip_prefix(['f', 'F'])
        .is_some_and(|number| number.parse::<u8>().is_ok())
}

pub fn hotkey(written: &str, other: &str) -> Result<(), PanelError> {
    let key = written
        .trim()
        .parse::<HotKey>()
        .map_err(|_| PanelError::Hotkey)?;
    let alone = key.mods.is_empty() && !is_function(written);
    if alone {
        return Err(PanelError::Alone);
    }
    match other.trim().parse::<HotKey>() {
        Ok(other) if other.id() == key.id() => Err(PanelError::SameHotkey),
        _ => Ok(()),
    }
}

pub fn fallback(written: &str) -> Result<(), PanelError> {
    let id = split(written.trim()).0;
    if id.is_empty()
        || PROVIDERS
            .iter()
            .any(|provider| provider.id.eq_ignore_ascii_case(id))
    {
        Ok(())
    } else {
        Err(PanelError::Provider)
    }
}

#[cfg(test)]
mod tests {
    use super::{PanelError, fallback, hotkey};

    #[test]
    fn a_hotkey_must_be_readable_and_differ_from_the_other() {
        assert!(hotkey("ctrl+space", "ctrl+shift+space").is_ok());
        assert!(hotkey("alt+shift+KeyD", "").is_ok());
        assert!(matches!(hotkey("ctrl+", "f1"), Err(PanelError::Hotkey)));
        assert!(matches!(hotkey("", "f1"), Err(PanelError::Hotkey)));
        assert!(matches!(hotkey("a", "f1"), Err(PanelError::Alone)));
        assert!(hotkey("f9", "f1").is_ok());
        assert!(matches!(
            hotkey("shift+ctrl+space", "ctrl+shift+space"),
            Err(PanelError::SameHotkey)
        ));
    }

    #[test]
    fn a_fallback_is_empty_or_starts_with_a_known_provider() {
        assert!(fallback("").is_ok());
        assert!(fallback("ollama").is_ok());
        assert!(fallback("OpenAI/gpt-x").is_ok());
        assert!(matches!(fallback("nobody/gpt"), Err(PanelError::Provider)));
    }
}
