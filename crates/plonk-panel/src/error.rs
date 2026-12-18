use plonk_prefs::StartError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PanelError {
    #[error("{0}")]
    File(#[from] StartError),
    #[error("That key cannot be used")]
    Hotkey,
    #[error("Add ctrl, alt, shift or super")]
    Alone,
    #[error("Already used by the other one")]
    SameHotkey,
    #[error("Write a colour like #0a84ff")]
    Colour,
    #[error("Start with a provider, like openai or ollama/llava")]
    Provider,
    #[error("Paste a key first")]
    EmptyKey,
}
