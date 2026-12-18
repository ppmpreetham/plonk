use thiserror::Error;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum DeskError {
    #[error("screen capture failed; check the screen recording permission")]
    Capture(#[from] xcap::XCapError),
    #[error("no primary display was found")]
    NoDisplay,
    #[error("the screenshot could not be encoded")]
    Encode(#[from] image::ImageError),
    #[error("input control is not available; check the accessibility permission")]
    Connect(#[from] enigo::NewConError),
    #[error("the input event was not sent")]
    Input(#[from] enigo::InputError),
    #[error("the target could not be opened")]
    Open(#[from] std::io::Error),
    #[error("the clipboard is not available")]
    Clipboard(#[from] arboard::Error),
    #[error("no app named `{0}` was found")]
    NoApp(String),
    #[error("no window has `{0}` in its title")]
    NoWindow(String),
    #[error("the system kept `{0}` in the background")]
    NoFocus(String),
    #[error("{0} is needed for this; install it first")]
    NoTool(String),
    #[error("nothing is being recorded")]
    NotRecording,
    #[error("the recording stopped early")]
    Film,
    #[error("the video could not be encoded")]
    Codec(#[from] openh264::Error),
    #[error("the video could not be written")]
    Video(#[from] muxide::api::MuxerError),
}
