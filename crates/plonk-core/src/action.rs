use std::{
    fmt::{self, Display, Formatter},
    ops::RangeInclusive,
    str::{FromStr, SplitAsciiWhitespace},
};

use super::{
    chord::{Chord, Mods},
    config::{GRID, MAX_HOLD_MS, MAX_REPEAT, MAX_SCROLL, MAX_WAIT_MS},
    error::{Fault, Result},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: u16,
    pub y: u16,
}

impl Point {
    pub const CENTER: Self = Self {
        x: GRID / 2,
        y: GRID / 2,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Left,
    Double,
    Triple,
    Right,
    Middle,
}

macro_rules! verbs {
    ($($verb:ident = $usage:literal,)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Verb {
            $($verb,)*
        }

        impl Verb {
            pub const ALL: &'static [Self] = &[$(Self::$verb),*];

            #[must_use]
            pub const fn usage(self) -> &'static str {
                match self {
                    $(Self::$verb => $usage,)*
                }
            }
        }
    };
}

verbs! {
    Click = "click X Y [MODS] - left click",
    Double = "double X Y [MODS] - double click",
    Triple = "triple X Y [MODS] - triple click, selects a line or paragraph",
    Right = "right X Y [MODS] - right click",
    Middle = "middle X Y [MODS] - middle click",
    Hold = "hold X Y MS - press the left button and keep it down for MS",
    Move = "move X Y - move the pointer",
    Drag = "drag X1 Y1 X2 Y2 - press at the first point, release at the second",
    Scroll = "scroll X Y N - turn the wheel N notches at a point, positive is down",
    Sideways = "hscroll X Y N - scroll sideways, positive is right",
    Zoom = "zoom X Y N - zoom at a point, positive is in",
    Type = "type TEXT - type one line of text into the focused field",
    Key = "key CHORD - press a key, such as enter, esc, f5, primary+c, alt+tab",
    Press = "holdkey CHORD MS - keep a key down for MS",
    Repeat = "repeat CHORD N - press a key N times",
    Launch = "launch APP - start an app by its name",
    Focus = "focus TITLE - bring the window with TITLE in its title to the front",
    Minimize = "minimize TITLE - minimize a window",
    Close = "close TITLE - close a window",
    Open = "open TARGET - open a web address or a file path",
    Screenshot = "screenshot - save the screen as a picture and copy it, ready to paste",
    Record = "record on|off - start or stop a video of the screen, the video is copied at the end",
    Remember = "remember FACT - keep one short fact for later requests",
    Forget = "forget WORDS - drop what you remember that has these words, or everything",
    Wait = "wait MS - pause for the screen to settle",
    Say = "say TEXT - tell the user something and continue",
    Ask = "ask TEXT - ask the user a question and stop",
    Done = "done TEXT - stop, with one sentence on the result",
}

impl Verb {
    #[must_use]
    pub fn name(self) -> &'static str {
        self.usage().split(' ').next().unwrap_or_default()
    }
}

impl FromStr for Verb {
    type Err = Fault;

    fn from_str(word: &str) -> Result<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|verb| verb.name().eq_ignore_ascii_case(word))
            .ok_or(Fault::UnknownVerb)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action<'a> {
    Click(Button, Point, Mods),
    Hold(Point, u16),
    Move(Point),
    Drag(Point, Point),
    Scroll(Point, i16),
    Sideways(Point, i16),
    Zoom(Point, i16),
    Type(&'a str),
    Key(Chord),
    Press(Chord, u16),
    Repeat(Chord, u8),
    Launch(&'a str),
    Focus(&'a str),
    Minimize(&'a str),
    Close(&'a str),
    Open(&'a str),
    Screenshot,
    Record(bool),
    Remember(&'a str),
    Forget(&'a str),
    Wait(u16),
    Say(&'a str),
    Ask(&'a str),
    Done(&'a str),
}

impl Action<'_> {
    #[must_use]
    pub const fn verb(&self) -> Verb {
        match self {
            Self::Click(Button::Left, ..) => Verb::Click,
            Self::Click(Button::Double, ..) => Verb::Double,
            Self::Click(Button::Triple, ..) => Verb::Triple,
            Self::Click(Button::Right, ..) => Verb::Right,
            Self::Click(Button::Middle, ..) => Verb::Middle,
            Self::Hold(..) => Verb::Hold,
            Self::Move(_) => Verb::Move,
            Self::Drag(..) => Verb::Drag,
            Self::Scroll(..) => Verb::Scroll,
            Self::Sideways(..) => Verb::Sideways,
            Self::Zoom(..) => Verb::Zoom,
            Self::Type(_) => Verb::Type,
            Self::Key(_) => Verb::Key,
            Self::Press(..) => Verb::Press,
            Self::Repeat(..) => Verb::Repeat,
            Self::Launch(_) => Verb::Launch,
            Self::Focus(_) => Verb::Focus,
            Self::Minimize(_) => Verb::Minimize,
            Self::Close(_) => Verb::Close,
            Self::Open(_) => Verb::Open,
            Self::Screenshot => Verb::Screenshot,
            Self::Record(_) => Verb::Record,
            Self::Remember(_) => Verb::Remember,
            Self::Forget(_) => Verb::Forget,
            Self::Wait(_) => Verb::Wait,
            Self::Say(_) => Verb::Say,
            Self::Ask(_) => Verb::Ask,
            Self::Done(_) => Verb::Done,
        }
    }

    #[must_use]
    pub const fn receipt(&self) -> &'static str {
        match self {
            Self::Screenshot => "Copied. Paste it anywhere.",
            Self::Record(true) => "Recording.",
            Self::Record(false) => "Video copied. Paste it anywhere.",
            Self::Remember(_) => "I will remember that.",
            Self::Forget(_) => "Forgotten.",
            _ => "",
        }
    }
}

fn number<T: FromStr>(words: &mut SplitAsciiWhitespace<'_>) -> Result<T> {
    words
        .next()
        .and_then(|word| word.trim_end_matches(',').parse().ok())
        .ok_or(Fault::BadNumber)
}

fn point(words: &mut SplitAsciiWhitespace<'_>) -> Result<Point> {
    let (x, y) = (number(words)?, number(words)?);
    (x <= GRID && y <= GRID)
        .then_some(Point { x, y })
        .ok_or(Fault::OutOfRange)
}

fn within<T: PartialOrd>(value: T, range: &RangeInclusive<T>) -> Result<T> {
    range
        .contains(&value)
        .then_some(value)
        .ok_or(Fault::OutOfRange)
}

fn notches(words: &mut SplitAsciiWhitespace<'_>) -> Result<i16> {
    within(number(words)?, &(-MAX_SCROLL..=MAX_SCROLL))
}

fn click<'a>(button: Button, words: &mut SplitAsciiWhitespace<'_>) -> Result<Action<'a>> {
    Ok(Action::Click(
        button,
        point(words)?,
        words.next().map_or(Ok(Mods::default()), str::parse)?,
    ))
}

fn unquoted(rest: &str) -> &str {
    let rest = rest.trim();
    rest.strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .unwrap_or(rest)
}

fn text(rest: &str) -> Result<&str> {
    Some(unquoted(rest))
        .filter(|text| !text.is_empty())
        .ok_or(Fault::NoText)
}

fn counted<T: FromStr + PartialOrd>(rest: &str, range: &RangeInclusive<T>) -> Result<(Chord, T)> {
    let (chord, count) = rest
        .trim()
        .rsplit_once(char::is_whitespace)
        .ok_or(Fault::BadNumber)?;
    let count = count.parse().map_err(|_| Fault::BadNumber)?;
    Ok((unquoted(chord).parse()?, within(count, range)?))
}

impl<'a> TryFrom<&'a str> for Action<'a> {
    type Error = Fault;

    fn try_from(line: &'a str) -> Result<Self> {
        let line = line.trim();
        let (verb, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let words = &mut rest.split_ascii_whitespace();
        Ok(match verb.parse()? {
            Verb::Click => click(Button::Left, words)?,
            Verb::Double => click(Button::Double, words)?,
            Verb::Triple => click(Button::Triple, words)?,
            Verb::Right => click(Button::Right, words)?,
            Verb::Middle => click(Button::Middle, words)?,
            Verb::Hold => Self::Hold(point(words)?, within(number(words)?, &(0..=MAX_HOLD_MS))?),
            Verb::Move => Self::Move(point(words)?),
            Verb::Drag => Self::Drag(point(words)?, point(words)?),
            Verb::Scroll => Self::Scroll(point(words)?, notches(words)?),
            Verb::Sideways => Self::Sideways(point(words)?, notches(words)?),
            Verb::Zoom => Self::Zoom(point(words)?, notches(words)?),
            Verb::Type => Self::Type(text(rest)?),
            Verb::Key => Self::Key(unquoted(rest).parse()?),
            Verb::Press => {
                let (chord, ms) = counted(rest, &(0..=MAX_HOLD_MS))?;
                Self::Press(chord, ms)
            }
            Verb::Repeat => {
                let (chord, times) = counted(rest, &(1..=MAX_REPEAT))?;
                Self::Repeat(chord, times)
            }
            Verb::Launch => Self::Launch(text(rest)?),
            Verb::Focus => Self::Focus(text(rest)?),
            Verb::Minimize => Self::Minimize(text(rest)?),
            Verb::Close => Self::Close(text(rest)?),
            Verb::Open => Self::Open(text(rest)?),
            Verb::Screenshot => Self::Screenshot,
            Verb::Record => Self::Record(match unquoted(rest) {
                "on" => true,
                "off" => false,
                _ => return Err(Fault::OutOfRange),
            }),
            Verb::Remember => Self::Remember(text(rest)?),
            Verb::Forget => Self::Forget(text(rest)?),
            Verb::Wait => Self::Wait(within(number(words)?, &(0..=MAX_WAIT_MS))?),
            Verb::Say => Self::Say(text(rest)?),
            Verb::Ask => Self::Ask(text(rest)?),
            Verb::Done => Self::Done(unquoted(rest)),
        })
    }
}

impl Display for Point {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.x, self.y)
    }
}

impl Display for Action<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self.verb().name())?;
        match self {
            Self::Click(_, at, mods) if mods.is_empty() => write!(f, " {at}"),
            Self::Click(_, at, mods) => write!(f, " {at} {mods}"),
            Self::Move(at) => write!(f, " {at}"),
            Self::Drag(from, to) => write!(f, " {from} {to}"),
            Self::Hold(at, ms) => write!(f, " {at} {ms}"),
            Self::Scroll(at, n) | Self::Sideways(at, n) | Self::Zoom(at, n) => {
                write!(f, " {at} {n}")
            }
            Self::Key(chord) => write!(f, " {chord}"),
            Self::Press(chord, ms) => write!(f, " {chord} {ms}"),
            Self::Repeat(chord, times) => write!(f, " {chord} {times}"),
            Self::Wait(ms) => write!(f, " {ms}"),
            Self::Screenshot => Ok(()),
            Self::Record(on) => f.write_str(if *on { " on" } else { " off" }),
            Self::Type(text)
            | Self::Launch(text)
            | Self::Focus(text)
            | Self::Minimize(text)
            | Self::Close(text)
            | Self::Open(text)
            | Self::Remember(text)
            | Self::Forget(text)
            | Self::Say(text)
            | Self::Ask(text)
            | Self::Done(text) => write!(f, " {text}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Action, Button, Fault, Mods, Point, Verb};

    #[test]
    fn every_verb_reads_its_own_usage_word() {
        assert!(
            Verb::ALL
                .iter()
                .all(|verb| verb.name().parse().ok() == Some(*verb))
        );
    }

    #[test]
    fn a_line_writes_back_as_it_was_read() {
        for line in [
            "click 500 320",
            "drag 10 20 30 40",
            "scroll 500 500 -3",
            "type hello, world",
            "key ctrl+shift+t",
            "open https://example.com",
            "triple 4 5 ctrl+shift+",
            "hold 10 20 900",
            "hscroll 5 5 -2",
            "zoom 5 5 3",
            "holdkey ctrl+a 400",
            "repeat down 5",
            "launch Visual Studio Code",
            "remember tea, not coffee",
            "screenshot",
            "record off",
            "wait 250",
            "done the file is saved",
        ] {
            let written = Action::try_from(line).map(|action| action.to_string());

            assert_eq!(written.ok().as_deref(), Some(line));
        }
    }

    #[test]
    fn quotes_around_text_and_commas_after_numbers_are_dropped() {
        assert_eq!(
            Action::try_from("type \"hi there\"").ok(),
            Some(Action::Type("hi there"))
        );
        assert_eq!(
            Action::try_from("CLICK 12, 34").ok(),
            Some(Action::Click(
                Button::Left,
                Point { x: 12, y: 34 },
                Mods::default()
            ))
        );
    }

    #[test]
    fn a_bad_line_is_refused_with_its_reason() {
        assert!(matches!(
            Action::try_from("dance 1 2"),
            Err(Fault::UnknownVerb)
        ));
        assert!(matches!(Action::try_from("click 1"), Err(Fault::BadNumber)));
        assert!(matches!(
            Action::try_from("click 1001 5"),
            Err(Fault::OutOfRange)
        ));
        assert!(matches!(
            Action::try_from("wait 60000"),
            Err(Fault::OutOfRange)
        ));
        assert!(matches!(Action::try_from("type"), Err(Fault::NoText)));
        assert!(matches!(
            Action::try_from("key ctrl+nope"),
            Err(Fault::BadKey)
        ));
    }
}
