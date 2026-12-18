use std::fmt::{Arguments, Write};

use arrayvec::ArrayString;

use super::{
    action::Action,
    config::LOG_BYTES,
    error::Result,
    prompt::{Ask, Shot},
};

pub trait Eyes {
    fn look(&mut self) -> Result<Shot<'_>>;
}

pub trait Brain {
    fn plan(
        &mut self,
        ask: &Ask<'_>,
        reply: &mut String,
        heard: &mut dyn FnMut(&str),
    ) -> Result<()>;
}

pub trait Hands {
    fn act(&mut self, action: &Action<'_>) -> Result<()>;
}

pub trait Host {
    fn tell(&mut self, event: Event<'_>);
    fn allows(&mut self, action: &Action<'_>, why: &str) -> bool;
    fn stopped(&self) -> bool;
}

#[derive(Debug, Clone, Copy)]
pub enum Event<'a> {
    Looking(u8),
    Thinking,
    Draft(&'a str),
    Acting(Action<'a>),
    Would(Action<'a>),
    Refused(&'a str, &'a str),
    Said(&'a str),
    Asked(&'a str),
    Done(&'a str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Act,
    DryRun,
}

#[derive(Debug, Default)]
pub struct Log(ArrayString<LOG_BYTES>);

impl Log {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub(super) fn note(&mut self, line: Arguments<'_>) {
        let mark = self.0.len();
        if writeln!(self.0, "{line}").is_err() {
            self.0.truncate(mark);
            self.0.clear();
            let _ = writeln!(self.0, "(earlier steps are not shown)\n{line}");
        }
    }
}
