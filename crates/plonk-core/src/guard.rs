use super::{
    action::Action,
    chord::{Chord, Key, Mod},
    shell::judge_text,
};

named! {
    pub enum Caution {
        Risky = "risky", "When risky", "Asks before it deletes, sends, runs or closes";
        Always = "always", "Always", "Asks before every action";
        Never = "never", "Never", "Never asks; blocked stays blocked";
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Confirm(&'static str),
    Deny(&'static str),
}

const OPEN_SCHEMES: [&str; 3] = ["https://", "http://", "mailto:"];

fn judge_chord(chord: Chord) -> Verdict {
    let held = |m| chord.mods.has(m);
    let command = held(Mod::Primary) || held(Mod::Ctrl) || held(Mod::Meta);
    match chord.key {
        Key::Delete => Verdict::Confirm("this key deletes"),
        Key::Backspace if command => Verdict::Confirm("this shortcut deletes"),
        Key::Enter if command => Verdict::Confirm("this shortcut sends or submits"),
        Key::F(4) if held(Mod::Alt) => Verdict::Confirm("this shortcut closes the app"),
        Key::Char('q') if command => Verdict::Confirm("this shortcut quits the app"),
        Key::Char('l') if held(Mod::Meta) => Verdict::Deny("this shortcut locks the computer"),
        _ => Verdict::Allow,
    }
}

fn judge_open(target: &str) -> Verdict {
    if OPEN_SCHEMES.iter().any(|scheme| {
        target
            .get(..scheme.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(scheme))
    }) {
        Verdict::Allow
    } else {
        Verdict::Confirm("this opens a file or a program")
    }
}

#[must_use]
pub fn judge(action: &Action<'_>, caution: Caution) -> Verdict {
    let fixed = match action {
        Action::Type(text) => judge_text(text),
        Action::Open(target) => judge_open(target),
        Action::Close(_) => Verdict::Confirm("this closes a window"),
        Action::Key(chord) | Action::Press(chord, _) | Action::Repeat(chord, _) => {
            judge_chord(*chord)
        }
        _ => Verdict::Allow,
    };
    let harmless = matches!(
        action,
        Action::Move(_)
            | Action::Wait(_)
            | Action::Say(_)
            | Action::Ask(_)
            | Action::Done(_)
            | Action::Remember(_)
            | Action::Forget(_)
    );
    match (fixed, caution) {
        (Verdict::Allow, Caution::Always) if !harmless => {
            Verdict::Confirm("you asked to approve every step")
        }
        (Verdict::Confirm(_), Caution::Never) => Verdict::Allow,
        (verdict, _) => verdict,
    }
}

#[cfg(test)]
mod tests {
    use super::{Action, Caution, Verdict, judge};

    fn verdict(line: &str, caution: Caution) -> Option<Verdict> {
        Action::try_from(line)
            .ok()
            .map(|action| judge(&action, caution))
    }

    #[test]
    fn a_destructive_command_is_denied_at_every_caution() {
        for caution in [Caution::Risky, Caution::Always, Caution::Never] {
            assert!(matches!(
                verdict("type sudo RM -RF /", caution),
                Some(Verdict::Deny(_))
            ));
        }
    }

    #[test]
    fn a_risky_key_asks_unless_the_user_said_never() {
        assert!(matches!(
            verdict("key shift+delete", Caution::Risky),
            Some(Verdict::Confirm(_))
        ));
        assert!(matches!(
            verdict("key ctrl+enter", Caution::Risky),
            Some(Verdict::Confirm(_))
        ));
        assert_eq!(verdict("key alt+f4", Caution::Never), Some(Verdict::Allow));
        assert_eq!(verdict("key ctrl+c", Caution::Risky), Some(Verdict::Allow));
    }

    #[test]
    fn only_a_web_address_opens_without_a_question() {
        assert_eq!(
            verdict("open HTTPS://example.com", Caution::Risky),
            Some(Verdict::Allow)
        );
        assert!(matches!(
            verdict("open C:\\tool.exe", Caution::Risky),
            Some(Verdict::Confirm(_))
        ));
        assert!(matches!(
            verdict("open file:///etc/passwd", Caution::Risky),
            Some(Verdict::Confirm(_))
        ));
    }

    #[test]
    fn always_asks_before_a_click_and_not_before_a_pause() {
        assert!(matches!(
            verdict("click 1 1", Caution::Always),
            Some(Verdict::Confirm(_))
        ));
        assert_eq!(verdict("wait 100", Caution::Always), Some(Verdict::Allow));
    }
}
