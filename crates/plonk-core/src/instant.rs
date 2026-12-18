use super::{
    action::{Action, Point},
    chord::{Chord, Key, Mod},
    config::SPOKEN_SCROLL,
};

const FILLERS: [&str; 4] = ["please ", "can you ", "could you ", "hey plonk "];

const STOP_WORDS: [&str; 5] = ["stop", "cancel", "halt", "never mind", "nevermind"];

const GOODBYES: [&str; 3] = ["stop listening", "stop the mic", "go to sleep"];

const fn press(m: Mod, key: Key) -> Action<'static> {
    Action::Key(Chord::new(m, key))
}

const PHRASES: [(&str, Action<'static>); 27] = [
    ("take a screenshot", Action::Screenshot),
    ("start recording", Action::Record(true)),
    ("record the screen", Action::Record(true)),
    ("stop recording", Action::Record(false)),
    ("forget everything", Action::Forget("everything")),
    ("scroll down", Action::Scroll(Point::CENTER, SPOKEN_SCROLL)),
    ("scroll up", Action::Scroll(Point::CENTER, -SPOKEN_SCROLL)),
    ("page down", Action::Key(Chord::plain(Key::PageDown))),
    ("page up", Action::Key(Chord::plain(Key::PageUp))),
    ("new tab", press(Mod::Primary, Key::Char('t'))),
    ("close tab", press(Mod::Primary, Key::Char('w'))),
    ("next tab", press(Mod::Ctrl, Key::Tab)),
    ("go back", press(Mod::Alt, Key::Left)),
    ("go forward", press(Mod::Alt, Key::Right)),
    ("refresh", press(Mod::Primary, Key::Char('r'))),
    ("reload", press(Mod::Primary, Key::Char('r'))),
    ("address bar", press(Mod::Primary, Key::Char('l'))),
    ("find", press(Mod::Primary, Key::Char('f'))),
    ("copy", press(Mod::Primary, Key::Char('c'))),
    ("paste", press(Mod::Primary, Key::Char('v'))),
    ("cut", press(Mod::Primary, Key::Char('x'))),
    ("undo", press(Mod::Primary, Key::Char('z'))),
    ("redo", press(Mod::Primary, Key::Char('y'))),
    ("save", press(Mod::Primary, Key::Char('s'))),
    ("select all", press(Mod::Primary, Key::Char('a'))),
    ("zoom in", press(Mod::Primary, Key::Char('+'))),
    ("zoom out", press(Mod::Primary, Key::Char('-'))),
];

fn plain(said: &str) -> &str {
    let said = said.trim().trim_end_matches(['.', '!', '?']);
    FILLERS
        .iter()
        .find_map(|filler| {
            said.get(..filler.len())
                .filter(|head| head.eq_ignore_ascii_case(filler))
                .map(|_| &said[filler.len()..])
        })
        .unwrap_or(said)
}

#[must_use]
pub fn instant(said: &str) -> Option<Action<'_>> {
    let said = plain(said);
    PHRASES
        .iter()
        .find(|(phrase, _)| phrase.eq_ignore_ascii_case(said))
        .map(|(_, action)| *action)
        .or_else(|| Action::try_from(said).ok())
        .and_then(|action| match action {
            Action::Say(_) | Action::Ask(_) | Action::Done(_) => None,
            Action::Open(name) if !name.contains(['.', ':', '/', '\\', ' ']) => {
                Some(Action::Launch(name))
            }
            Action::Open(target)
            | Action::Launch(target)
            | Action::Focus(target)
            | Action::Minimize(target)
            | Action::Close(target)
                if target.contains(char::is_whitespace) =>
            {
                None
            }
            action => Some(action),
        })
}

#[must_use]
pub fn is_stop(said: &str) -> bool {
    STOP_WORDS
        .iter()
        .any(|word| word.eq_ignore_ascii_case(plain(said)))
}

#[must_use]
pub fn is_goodbye(said: &str) -> bool {
    GOODBYES
        .iter()
        .any(|word| word.eq_ignore_ascii_case(plain(said)))
}

#[cfg(test)]
mod tests {
    use super::{Action, Point, instant, is_stop};

    #[test]
    fn a_spoken_phrase_becomes_its_action() {
        assert!(matches!(
            instant("Please scroll down."),
            Some(Action::Scroll(Point::CENTER, 5))
        ));
        assert!(matches!(instant("New tab"), Some(Action::Key(_))));
    }

    #[test]
    fn a_command_line_runs_as_written() {
        assert_eq!(instant("type hello"), Some(Action::Type("hello")));
        assert_eq!(
            instant("open https://example.com"),
            Some(Action::Open("https://example.com"))
        );
    }

    #[test]
    fn a_bare_app_name_is_launched() {
        assert_eq!(instant("open notepad"), Some(Action::Launch("notepad")));
        assert_eq!(instant("close the window"), None);
    }

    #[test]
    fn a_sentence_is_left_for_the_model() {
        assert_eq!(instant("open my last invoice and email it"), None);
        assert_eq!(instant("done"), None);
        assert_eq!(instant("find the cheapest flight"), None);
    }

    #[test]
    fn only_a_bare_stop_word_stops() {
        assert!(is_stop("Stop!"));
        assert!(!is_stop("stop the music"));
    }
}
