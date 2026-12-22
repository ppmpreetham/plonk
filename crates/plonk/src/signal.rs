use std::{
    error::Error,
    fmt::{self, Display, Formatter, Write},
    iter::successors,
    sync::atomic::AtomicBool,
};

use arrayvec::ArrayString;
use plonk_core::{Caution, Mode};

use super::config::{GOAL, LINE};

pub type Line = ArrayString<LINE>;
pub type Goal = ArrayString<GOAL>;

pub static STOP: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    #[default]
    Idle,
    Listening,
    Transcribing,
    Looking,
    Thinking,
    Acting,
    Confirming,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Talk,
    Ask,
}

#[derive(Debug, Clone, Copy)]
pub enum Signal {
    Phase(Phase),
    Step(Line),
    Draft(Line),
    Said(Line),
    Confirm(Line, Line),
    Finished(Line),
    Failed(Line),
    Level(f32),
    Hearing(Goal),
    Heard(Goal),
    Ears(bool),
    Recording(bool),
    Update(Line),
    Latest,
    UpdateFailed(Line),
    Hotkey(Key, bool),
    Model(Line),
    NoModel(Line),
    Fetched(u8),
    Listed(Listing),
    Tray(Item),
}

#[derive(Debug, Clone, Copy)]
pub enum Listing {
    Model(Line),
    End,
    Failed(Line),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Open,
    Listen,
    Speak,
    DryRun,
    Autostart,
    Check,
    More,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one independent tick of the tray menu"
)]
pub struct Flags {
    pub listen: bool,
    pub autostart: bool,
    pub speak: bool,
    pub dry_run: bool,
}

impl Flags {
    pub const fn of(self, item: Item) -> Option<bool> {
        match item {
            Item::Listen => Some(self.listen),
            Item::Speak => Some(self.speak),
            Item::DryRun => Some(self.dry_run),
            Item::Autostart => Some(self.autostart),
            Item::Open | Item::Check | Item::More | Item::Quit => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Ask {
    pub goal: Goal,
    pub typed: bool,
    pub mode: Mode,
    pub caution: Caution,
}

#[derive(Debug, Clone, Copy)]
pub enum Job {
    Ask(Ask),
    Reload,
    Models(u8, Goal),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceCmd {
    Start,
    Open,
    Stop,
    Reload,
    Fetch,
    Say(Line),
    Hush,
}

struct Clip<const N: usize>(ArrayString<N>);

impl<const N: usize> Write for Clip<N> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let _ = text.chars().try_for_each(|c| self.0.try_push(c));
        Ok(())
    }
}

pub fn clip<const N: usize>(text: impl Display) -> ArrayString<N> {
    let mut clip = Clip(ArrayString::new());
    let _ = write!(clip, "{text}");
    clip.0
}

pub struct Chain<'e>(pub &'e (dyn Error + 'static));

impl Display for Chain<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)?;
        successors(self.0.source(), |cause| (*cause).source())
            .try_for_each(|cause| write!(f, ": {cause}"))
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use plonk_core::Fault;

    use super::{Chain, clip};

    #[test]
    fn a_long_text_is_cut_on_a_character_boundary() {
        assert_eq!(clip::<5>("añbñcñ").as_str(), "añb");
        assert_eq!(clip::<8>(format_args!("{}-{}", 12, "ab")).as_str(), "12-ab");
    }

    #[test]
    fn a_chain_shows_every_cause() {
        let fault = Fault::Hands(Box::new(io::Error::other("no display")));

        assert_eq!(
            Chain(&fault).to_string(),
            "cannot control the desktop: no display"
        );
    }
}
