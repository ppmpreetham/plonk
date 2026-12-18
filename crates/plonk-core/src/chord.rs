use std::{
    fmt::{self, Display, Formatter},
    str::FromStr,
};

use super::error::Fault;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mod {
    Primary,
    Ctrl,
    Alt,
    Shift,
    Meta,
}

impl Mod {
    pub const ALL: [Self; 5] = [
        Self::Primary,
        Self::Ctrl,
        Self::Alt,
        Self::Shift,
        Self::Meta,
    ];

    const fn bit(self) -> u8 {
        1 << self as u8
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Mods(u8);

impl Mods {
    #[must_use]
    pub const fn has(self, m: Mod) -> bool {
        self.0 & m.bit() != 0
    }

    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn iter(self) -> impl DoubleEndedIterator<Item = Mod> {
        Mod::ALL.into_iter().filter(move |m| self.has(*m))
    }

    #[must_use]
    pub const fn with(self, m: Mod) -> Self {
        Self(self.0 | m.bit())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Enter,
    Tab,
    Escape,
    Space,
    Backspace,
    Delete,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    F(u8),
    Char(char),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chord {
    pub mods: Mods,
    pub key: Key,
}

impl Chord {
    #[must_use]
    pub const fn new(m: Mod, key: Key) -> Self {
        Self {
            mods: Mods(m.bit()),
            key,
        }
    }

    #[must_use]
    pub const fn plain(key: Key) -> Self {
        Self { mods: Mods(0), key }
    }
}

const MODS: [(&str, Mod); 11] = [
    ("primary", Mod::Primary),
    ("ctrl", Mod::Ctrl),
    ("control", Mod::Ctrl),
    ("alt", Mod::Alt),
    ("option", Mod::Alt),
    ("shift", Mod::Shift),
    ("meta", Mod::Meta),
    ("win", Mod::Meta),
    ("super", Mod::Meta),
    ("cmd", Mod::Meta),
    ("command", Mod::Meta),
];

const KEYS: [(&str, Key); 20] = [
    ("enter", Key::Enter),
    ("return", Key::Enter),
    ("tab", Key::Tab),
    ("esc", Key::Escape),
    ("escape", Key::Escape),
    ("space", Key::Space),
    ("backspace", Key::Backspace),
    ("delete", Key::Delete),
    ("del", Key::Delete),
    ("up", Key::Up),
    ("down", Key::Down),
    ("left", Key::Left),
    ("right", Key::Right),
    ("home", Key::Home),
    ("end", Key::End),
    ("pageup", Key::PageUp),
    ("pgup", Key::PageUp),
    ("pagedown", Key::PageDown),
    ("pgdn", Key::PageDown),
    ("plus", Key::Char('+')),
];

fn named<T: Copy>(table: &[(&str, T)], word: &str) -> Option<T> {
    table
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(word))
        .map(|(_, value)| *value)
}

fn function_key(word: &str) -> Option<Key> {
    word.strip_prefix(['f', 'F'])
        .and_then(|n| n.parse().ok())
        .filter(|n| (1..=12).contains(n))
        .map(Key::F)
}

fn single_char(word: &str) -> Option<Key> {
    let mut chars = word.chars();
    chars
        .next()
        .filter(|_| chars.next().is_none())
        .map(|c| Key::Char(c.to_ascii_lowercase()))
}

impl FromStr for Key {
    type Err = Fault;

    fn from_str(word: &str) -> Result<Self, Fault> {
        named(&KEYS, word)
            .or_else(|| function_key(word))
            .or_else(|| single_char(word))
            .ok_or(Fault::BadKey)
    }
}

impl FromStr for Mods {
    type Err = Fault;

    fn from_str(text: &str) -> Result<Self, Fault> {
        text.split('+')
            .map(str::trim)
            .filter(|word| !word.is_empty())
            .try_fold(Self::default(), |set, word| {
                named(&MODS, word).map(|m| set.with(m)).ok_or(Fault::BadKey)
            })
    }
}

impl FromStr for Chord {
    type Err = Fault;

    fn from_str(text: &str) -> Result<Self, Fault> {
        let (mods, key) = text.trim().rsplit_once('+').unwrap_or(("", text.trim()));
        Ok(Self {
            key: key.trim().parse()?,
            mods: mods.parse()?,
        })
    }
}

impl Display for Key {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match (KEYS.iter().find(|(_, key)| key == self), self) {
            (Some((name, _)), _) => f.write_str(name),
            (None, Self::F(n)) => write!(f, "f{n}"),
            (None, Self::Char(c)) => write!(f, "{c}"),
            (None, _) => Ok(()),
        }
    }
}

impl Display for Mods {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.iter()
            .filter_map(|m| MODS.iter().find(|(_, other)| *other == m))
            .try_for_each(|(name, _)| write!(f, "{name}+"))
    }
}

impl Display for Chord {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.mods.fmt(f)?;
        self.key.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::{Chord, Key, Mod};

    #[test]
    fn a_chord_reads_modifiers_in_any_case_and_order() {
        let chord: Chord = "Shift + CTRL+t".parse().unwrap_or(Chord::plain(Key::Tab));

        assert_eq!(chord.key, Key::Char('t'));
        assert!(chord.mods.has(Mod::Ctrl) && chord.mods.has(Mod::Shift));
        assert_eq!(chord.to_string(), "ctrl+shift+t");
    }

    #[test]
    fn an_unknown_key_name_is_refused() {
        assert!("ctrl+banana".parse::<Chord>().is_err());
        assert!("hyper+a".parse::<Chord>().is_err());
        assert!("f13".parse::<Chord>().is_err());
    }
}
