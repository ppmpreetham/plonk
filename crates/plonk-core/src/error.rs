use std::error::Error;

use thiserror::Error;

pub type BoxError = Box<dyn Error + Send + Sync>;

pub type Result<T, E = Fault> = std::result::Result<T, E>;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Fault {
    #[error("cannot see the screen")]
    Eyes(#[source] BoxError),
    #[error("the model did not answer")]
    Brain(#[source] BoxError),
    #[error("cannot control the desktop")]
    Hands(#[source] BoxError),
    #[error("stopped, you took control")]
    Stopped,
    #[error("stopped after {0} rounds without finishing")]
    TooLong(u8),
    #[error("unknown command")]
    UnknownVerb,
    #[error("missing or malformed number")]
    BadNumber,
    #[error("number out of range")]
    OutOfRange,
    #[error("missing text")]
    NoText,
    #[error("unknown key")]
    BadKey,
    #[error("use one of: {0}")]
    Unknown(&'static str),
}
