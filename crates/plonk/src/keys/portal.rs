use std::{
    fmt::{self, Display, Formatter},
    future::ready,
    io,
    iter::{once, repeat},
    pin::pin,
    thread,
};

use arrayvec::{ArrayString, ArrayVec};
use ashpd::desktop::global_shortcuts::{BindShortcutsOptions, GlobalShortcuts, NewShortcut};
use ashpd::{Error, desktop::CreateSessionOptions};
use futures::{StreamExt, channel::mpsc::UnboundedSender, executor::block_on, stream::select};

use crate::signal::{Key, Line, Signal, clip};

const TRIGGER: usize = 48;
const THREAD: &str = "plonk-portal";
const SHORTCUTS: [(Key, &str, &str); 2] = [
    (Key::Talk, "talk", "Hold to talk to plonk"),
    (Key::Ask, "ask", "Open plonk to type"),
];
const NO_PORTAL: &str = "this desktop has no global shortcuts portal";
const REFUSED: &str = "the desktop refused the global shortcuts";
const BROKEN: &str = "global shortcuts failed";
const NAMES: [(&str, &str); 11] = [
    ("CTRL", "ctrl control cmdorctrl cmdorcontrol"),
    ("CTRL", "commandorctrl commandorcontrol"),
    ("ALT", "alt option"),
    ("SHIFT", "shift"),
    ("LOGO", "super meta cmd command"),
    ("space", "space"),
    ("Return", "enter"),
    ("Tab", "tab"),
    ("Escape", "escape esc"),
    ("BackSpace", "backspace"),
    ("Delete", "delete"),
];
const PREFIXES: [&str; 2] = ["key", "digit"];

pub fn listen(triggers: [&str; 2], out: UnboundedSender<Signal>) -> io::Result<()> {
    let triggers = triggers.map(|keys| clip::<TRIGGER>(Xdg(keys)));
    thread::Builder::new()
        .name(THREAD.into())
        .spawn(move || {
            if let Err(error) = block_on(forward(&triggers, &out)) {
                let _ = out.unbounded_send(Signal::Failed(reason(&error)));
            }
        })
        .map(drop)
}

async fn forward(
    triggers: &[ArrayString<TRIGGER>; 2],
    out: &UnboundedSender<Signal>,
) -> Result<(), Error> {
    let portal = GlobalShortcuts::new().await?;
    let session = portal
        .create_session(CreateSessionOptions::default())
        .await?;
    let pressed = portal.receive_activated().await?;
    let released = portal.receive_deactivated().await?;
    let mut closed = pin!(session.receive_closed().await?);
    let shortcuts: ArrayVec<NewShortcut, 2> = SHORTCUTS
        .iter()
        .zip(triggers)
        .map(|((_, id, help), trigger)| {
            NewShortcut::new(*id, *help).preferred_trigger(trigger.as_str())
        })
        .collect();
    portal
        .bind_shortcuts(&session, &shortcuts, None, BindShortcutsOptions::default())
        .await?
        .response()?;
    select(
        pressed.map(|event| signal(event.shortcut_id(), true)),
        released.map(|event| signal(event.shortcut_id(), false)),
    )
    .take_until(closed.next())
    .filter_map(ready)
    .for_each(|signal| {
        let _ = out.unbounded_send(signal);
        ready(())
    })
    .await;
    Ok(())
}

fn signal(id: &str, down: bool) -> Option<Signal> {
    SHORTCUTS
        .iter()
        .find(|(_, ours, _)| *ours == id)
        .map(|(key, ..)| Signal::Hotkey(*key, down))
}

fn reason(error: &Error) -> Line {
    match error {
        Error::PortalNotFound(_) => clip(NO_PORTAL),
        Error::Response(_) => clip(REFUSED),
        other => clip(format_args!("{BROKEN}: {other}")),
    }
}

struct Xdg<'k>(&'k str);

impl Display for Xdg<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0
            .split('+')
            .map(str::trim)
            .zip(once("").chain(repeat("+")))
            .try_for_each(|(word, plus)| f.write_str(plus).and_then(|()| write_word(f, word)))
    }
}

fn write_word(f: &mut Formatter<'_>, word: &str) -> fmt::Result {
    let known =
        |(_, ours): &&(&str, &str)| ours.split(' ').any(|our| our.eq_ignore_ascii_case(word));
    let key = PREFIXES
        .iter()
        .find_map(|prefix| after(word, prefix))
        .unwrap_or(word);
    match (NAMES.iter().find(known), key.len()) {
        (Some((theirs, _)), _) => f.write_str(theirs),
        (None, 1) => write!(f, "{}", key.to_ascii_lowercase()),
        _ => f.write_str(word),
    }
}

fn after<'w>(word: &'w str, prefix: &str) -> Option<&'w str> {
    word.split_at_checked(prefix.len())
        .filter(|(head, _)| head.eq_ignore_ascii_case(prefix))
        .map(|(_, rest)| rest)
}

#[cfg(test)]
mod tests {
    use super::{Key, Signal, TRIGGER, Xdg, clip, signal};

    #[test]
    fn keys_are_spelled_the_xdg_way() {
        let xdg = |keys| clip::<TRIGGER>(Xdg(keys)).to_string();

        assert_eq!(xdg("ctrl+space"), "CTRL+space");
        assert_eq!(xdg("ctrl+shift+space"), "CTRL+SHIFT+space");
        assert_eq!(xdg("alt+shift+KeyD"), "ALT+SHIFT+d");
        assert_eq!(xdg("Super + Digit4"), "LOGO+4");
        assert_eq!(xdg("CmdOrCtrl+Q"), "CTRL+q");
        assert_eq!(xdg("ctrl+keypad"), "CTRL+keypad");
    }

    #[test]
    fn only_our_ids_become_messages() {
        let ask = signal("ask", false);

        assert!(matches!(ask, Some(Signal::Hotkey(Key::Ask, false))));
        assert!(signal("other", true).is_none());
    }
}
