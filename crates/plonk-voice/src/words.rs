const NEAR: usize = 3;

fn distance(a: &str, b: &str) -> usize {
    let mut row = [0_usize; 33];
    let width = b.chars().take(32).count();
    (0..=width).for_each(|at| row[at] = at);
    a.chars().take(32).enumerate().for_each(|(line, left)| {
        let mut corner = row[0];
        row[0] = line + 1;
        b.chars().take(32).enumerate().for_each(|(at, right)| {
            let swap = corner + usize::from(!left.eq_ignore_ascii_case(&right));
            corner = row[at + 1];
            row[at + 1] = swap.min(corner + 1).min(row[at] + 1);
        });
    });
    row[width]
}

fn close(said: &str, word: &str) -> bool {
    let length = word.chars().count();
    length > NEAR && distance(said, word) <= length / NEAR
}

fn entries(words: &str) -> impl Iterator<Item = (Option<&str>, &str)> {
    words
        .split([',', '\n'])
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(|entry| {
            entry
                .split_once('=')
                .map_or((None, entry), |(heard, meant)| {
                    (Some(heard.trim()), meant.trim())
                })
        })
}

fn swap(text: &mut String, heard: &str, meant: &str) {
    let mut from = 0;
    while let Some(at) = text
        .get(from..)
        .and_then(|rest| rest.to_ascii_lowercase().find(&heard.to_ascii_lowercase()))
        .map(|at| at + from)
    {
        let end = at + heard.len();
        let edge = |byte: Option<&u8>| byte.is_none_or(|byte| !byte.is_ascii_alphanumeric());
        let bytes = text.as_bytes();
        let whole = edge(at.checked_sub(1).and_then(|at| bytes.get(at))) && edge(bytes.get(end));
        if whole {
            text.replace_range(at..end, meant);
        }
        from = if whole { at + meant.len() } else { end };
    }
}

fn snap(text: &mut String, word: &str) {
    let near = text
        .split_whitespace()
        .map(|said| said.trim_matches(|c: char| !c.is_alphanumeric()))
        .find(|said| *said != word && close(said, word))
        .map(String::from);
    if let Some(said) = near {
        swap(text, &said, word);
    }
}

pub fn correct(text: &mut String, words: &str) {
    entries(words).for_each(|(heard, meant)| match heard {
        Some(heard) if !heard.is_empty() => swap(text, heard, meant),
        _ => snap(text, meant),
    });
}

#[must_use]
pub fn after_wake<'t>(said: &'t str, wake: &str) -> Option<&'t str> {
    let wake = wake.trim();
    let said = said.trim();
    if wake.is_empty() {
        return Some(said);
    }
    let count = wake.split_whitespace().count();
    let skip = |text: &'t str, words: usize| {
        (0..words).fold(text, |rest, _| {
            rest.split_once(char::is_whitespace)
                .map_or("", |(_, rest)| rest.trim_start())
        })
    };
    (0..=1).find_map(|start| {
        let from = skip(said, start);
        let rest = skip(from, count);
        let head = from[..from.len() - rest.len()]
            .trim()
            .trim_matches(|c: char| !c.is_alphanumeric());
        (head.eq_ignore_ascii_case(wake) || close(head, wake))
            .then(|| rest.trim_start_matches(|c: char| !c.is_alphanumeric()))
    })
}

#[cfg(test)]
mod tests {
    use super::{after_wake, correct};

    fn corrected(text: &str, words: &str) -> String {
        let mut text = text.to_owned();
        correct(&mut text, words);
        text
    }

    #[test]
    fn a_written_pair_replaces_whole_words_only() {
        assert_eq!(
            corrected("open gee pee you eye and eyes", "gee pee you eye = GPUI"),
            "open GPUI and eyes"
        );
        assert_eq!(corrected("cat concat", "cat=dog"), "dog concat");
    }

    #[test]
    fn a_lone_word_pulls_in_what_sounds_almost_like_it() {
        assert_eq!(
            corrected("ask sirsha to call", "Seersha"),
            "ask Seersha to call"
        );
        assert_eq!(
            corrected("ask peter to call", "Seersha"),
            "ask peter to call"
        );
    }

    #[test]
    fn only_what_follows_the_wake_word_is_a_request() {
        assert_eq!(
            after_wake("hey plonk, open mail", "plonk"),
            Some("open mail")
        );
        assert_eq!(
            after_wake("Plunk scroll down", "plonk"),
            Some("scroll down")
        );
        assert_eq!(after_wake("we had lunch today", "plonk"), None);
        assert_eq!(after_wake("scroll down", ""), Some("scroll down"));
    }
}
