use std::borrow::Cow;

use serde::{Deserialize, Serialize};

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde calls this with a reference"
)]
const fn off(flag: &bool) -> bool {
    !*flag
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde calls this with a reference"
)]
const fn on(flag: &bool) -> bool {
    *flag
}

macro_rules! settings {
    (
        texts { $($text:ident,)* }
        numbers { $($number:ident,)* }
        flags { $($flag:ident $field:ident = $usual:literal $start:ident, $title:literal, $note:literal;)* }
    ) => {
        #[derive(Debug, Deserialize, Serialize)]
        #[serde(default, deny_unknown_fields)]
        pub struct Settings<'a> {
            $(
                #[serde(borrow, skip_serializing_if = "Option::is_none")]
                pub $text: Option<Cow<'a, str>>,
            )*
            $(
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $number: Option<u16>,
            )*
            $(
                #[serde(skip_serializing_if = $usual)]
                pub $field: bool,
            )*
        }

        impl Default for Settings<'_> {
            fn default() -> Self {
                Self {
                    $($text: None,)*
                    $($number: None,)*
                    $($field: $start(&true),)*
                }
            }
        }

        impl Settings<'_> {
            #[must_use]
            pub fn into_owned(self) -> Settings<'static> {
                Settings {
                    $($text: self.$text.map(|text| Cow::Owned(text.into_owned())),)*
                    $($number: self.$number,)*
                    $($field: self.$field,)*
                }
            }

            #[must_use]
            pub const fn is_on(&self, flag: Flag) -> bool {
                match flag {
                    $(Flag::$flag => self.$field,)*
                }
            }

            pub const fn turn(&mut self, flag: Flag, on: bool) {
                match flag {
                    $(Flag::$flag => self.$field = on,)*
                }
            }
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Flag {
            $($flag,)*
        }

        impl Flag {
            #[must_use]
            pub const fn title(self) -> &'static str {
                match self {
                    $(Self::$flag => $title,)*
                }
            }

            #[must_use]
            pub const fn note(self) -> &'static str {
                match self {
                    $(Self::$flag => $note,)*
                }
            }
        }

        pub const FIELDS: &str = concat!(
            "the settings are ",
            $(stringify!($text), ", ",)*
            $(stringify!($number), ", ",)*
            $(stringify!($field), ", ",)*
            "and the keys file maps a variable name to a key"
        );
    };
}

settings! {
    texts {
        model,
        fallback,
        voice,
        voice_quality,
        voice_model,
        talk,
        talk_key,
        ask_key,
        wake_word,
        words,
        caution,
        theme,
        ground,
        accent,
        finish,
        cursor,
    }
    numbers {
        linger,
        memory,
    }
    flags {
        ShowSpeech show_speech = "on" on, "Live words", "See what you say as you say it";
        Speak speak = "off" off, "Speak answers", "";
        Paste paste = "on" on, "Paste text", "Faster than typing. Your clipboard comes back.";
        DryRun dry_run = "off" off, "Dry run", "Shows the steps, touches nothing";
        TextBlur text_blur = "off" off, "Blur in", "New words come into focus";
        TextTyping text_typing = "off" off, "Type out", "New words appear letter by letter";
        ReduceMotion reduce_motion = "off" off, "Reduce motion", "";
        Update update = "on" on, "Update by itself", "Fetches new versions, asks before it installs";
    }
}
