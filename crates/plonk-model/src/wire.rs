use std::{
    borrow::Cow,
    fmt::{self, Display, Formatter},
    marker::PhantomData,
};

use base64::{display::Base64Display, engine::general_purpose::STANDARD};
use plonk_core::{Ask, Prompt};
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{IgnoredAny, SeqAccess, Visitor},
};

use super::config::MAX_TOKENS;

pub fn shown<T: Display, S: Serializer>(value: &T, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(value)
}

struct Jpeg<'a>(&'a [u8]);

impl Display for Jpeg<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Base64Display::new(self.0, &STANDARD).fmt(f)
    }
}

pub struct DataUrl<'a>(Jpeg<'a>);

impl<'a> DataUrl<'a> {
    pub const fn new(jpeg: &'a [u8]) -> Self {
        Self(Jpeg(jpeg))
    }
}

impl Display for DataUrl<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "data:image/jpeg;base64,{}", self.0)
    }
}

#[derive(Serialize)]
pub struct OpenAiRequest<'a> {
    model: &'a str,
    stream: bool,
    messages: [OpenAiMessage<'a>; 2],
}

#[derive(Serialize)]
#[serde(tag = "role", content = "content", rename_all = "lowercase")]
enum OpenAiMessage<'a> {
    System(#[serde(serialize_with = "shown")] plonk_core::System<'a>),
    User([OpenAiPart<'a>; 2]),
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum OpenAiPart<'a> {
    Text {
        #[serde(serialize_with = "shown")]
        text: &'a Ask<'a>,
    },
    ImageUrl {
        image_url: ImageUrl<'a>,
    },
}

#[derive(Serialize)]
struct ImageUrl<'a> {
    #[serde(serialize_with = "shown")]
    url: DataUrl<'a>,
}

impl<'a> OpenAiRequest<'a> {
    pub const fn new(model: &'a str, ask: &'a Ask<'a>) -> Self {
        Self {
            model,
            stream: true,
            messages: [
                OpenAiMessage::System(ask.system),
                OpenAiMessage::User([
                    OpenAiPart::Text { text: ask },
                    OpenAiPart::ImageUrl {
                        image_url: ImageUrl {
                            url: DataUrl::new(ask.shot.jpeg),
                        },
                    },
                ]),
            ],
        }
    }
}

#[derive(Serialize)]
pub struct AnthropicRequest<'a> {
    model: &'a str,
    stream: bool,
    max_tokens: u16,
    #[serde(serialize_with = "shown")]
    system: plonk_core::System<'a>,
    messages: [AnthropicMessage<'a>; 1],
}

#[derive(Serialize)]
struct AnthropicMessage<'a> {
    role: &'static str,
    content: [AnthropicPart<'a>; 2],
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum AnthropicPart<'a> {
    Image {
        source: AnthropicSource<'a>,
    },
    Text {
        #[serde(serialize_with = "shown")]
        text: &'a Ask<'a>,
    },
}

#[derive(Serialize)]
struct AnthropicSource<'a> {
    r#type: &'static str,
    media_type: &'static str,
    #[serde(serialize_with = "shown")]
    data: Jpeg<'a>,
}

impl<'a> AnthropicSource<'a> {
    const fn new(jpeg: &'a [u8]) -> Self {
        Self {
            r#type: "base64",
            media_type: "image/jpeg",
            data: Jpeg(jpeg),
        }
    }
}

impl<'a> AnthropicRequest<'a> {
    pub const fn new(model: &'a str, ask: &'a Ask<'a>) -> Self {
        Self {
            model,
            stream: true,
            max_tokens: MAX_TOKENS,
            system: ask.system,
            messages: [AnthropicMessage {
                role: "user",
                content: [
                    AnthropicPart::Image {
                        source: AnthropicSource::new(ask.shot.jpeg),
                    },
                    AnthropicPart::Text { text: ask },
                ],
            }],
        }
    }
}

#[derive(Serialize)]
pub struct ClaudeLine<'a> {
    r#type: &'static str,
    message: ClaudeMessage<'a>,
}

#[derive(Serialize)]
struct ClaudeMessage<'a> {
    role: &'static str,
    content: [ClaudePart<'a>; 2],
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum ClaudePart<'a> {
    Image {
        source: AnthropicSource<'a>,
    },
    Text {
        #[serde(serialize_with = "shown")]
        text: Prompt<'a>,
    },
}

impl<'a> ClaudeLine<'a> {
    pub const fn new(ask: &'a Ask<'a>) -> Self {
        Self {
            r#type: "user",
            message: ClaudeMessage {
                role: "user",
                content: [
                    ClaudePart::Image {
                        source: AnthropicSource::new(ask.shot.jpeg),
                    },
                    ClaudePart::Text { text: Prompt(ask) },
                ],
            },
        }
    }
}

#[derive(Debug)]
struct First<T>(Option<T>);

impl<T> Default for First<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for First<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Items<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for Items<T> {
            type Value = First<T>;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a list")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<First<T>, A::Error> {
                let first = items.next_element()?;
                while items.next_element::<IgnoredAny>()?.is_some() {}
                Ok(First(first))
            }
        }

        deserializer.deserialize_seq(Items(PhantomData))
    }
}

#[derive(Debug, Deserialize)]
pub struct Reply<'a> {
    #[serde(borrow, default)]
    choices: First<Choice<'a>>,
    #[serde(borrow, default)]
    content: Vec<Words<'a>>,
    #[serde(borrow, default)]
    delta: Option<Words<'a>>,
    #[serde(borrow, default)]
    error: Option<Refusal<'a>>,
}

#[derive(Debug, Deserialize)]
struct Choice<'a> {
    #[serde(borrow, default)]
    message: Option<Words<'a>>,
    #[serde(borrow, default)]
    delta: Option<Words<'a>>,
}

#[derive(Debug, Deserialize)]
struct Words<'a> {
    #[serde(borrow, default)]
    content: Option<Cow<'a, str>>,
    #[serde(borrow, default)]
    text: Option<Cow<'a, str>>,
}

#[derive(Debug, Deserialize)]
struct Refusal<'a> {
    #[serde(borrow, default)]
    message: Cow<'a, str>,
}

impl Reply<'_> {
    #[must_use]
    pub fn refusal(&self) -> Option<&str> {
        self.error.as_ref().map(|error| error.message.as_ref())
    }

    pub fn text(&self) -> impl Iterator<Item = &str> {
        let choice = self.choices.0.as_ref();
        [
            choice.and_then(|choice| choice.message.as_ref()),
            choice.and_then(|choice| choice.delta.as_ref()),
            self.delta.as_ref(),
        ]
        .into_iter()
        .flatten()
        .chain(&self.content)
        .flat_map(|words| [words.content.as_deref(), words.text.as_deref()])
        .flatten()
    }
}

#[cfg(test)]
mod tests {
    use plonk_core::{Ask, Shot, System};

    use super::{AnthropicRequest, OpenAiRequest, Reply};

    const ASK: Ask<'static> = Ask {
        system: System { os: "Linux" },
        goal: "say \"hi\"",
        log: "",
        memory: "",
        shot: Shot {
            jpeg: b"jpg",
            width: 4,
            height: 2,
            outline: "",
        },
    };

    fn text(json: &str) -> Option<String> {
        serde_json::from_str::<Reply<'_>>(json)
            .ok()
            .map(|reply| reply.text().collect())
    }

    #[test]
    fn an_openai_request_carries_the_prompt_and_the_image_as_a_data_url() {
        let body = serde_json::to_string(&OpenAiRequest::new("m", &ASK)).unwrap_or_default();

        assert!(body.starts_with(
            r#"{"model":"m","stream":true,"messages":[{"role":"system","content":"You are plonk"#
        ));
        assert!(body.contains(r#"{"type":"text","text":"Goal: say \"hi\"\n"#));
        assert!(body.ends_with(
            r#"{"type":"image_url","image_url":{"url":"data:image/jpeg;base64,anBn"}}]}]}"#
        ));
    }

    #[test]
    fn an_anthropic_request_puts_the_image_before_the_text() {
        let body = serde_json::to_string(&AnthropicRequest::new("m", &ASK)).unwrap_or_default();

        assert!(body.starts_with(
            r#"{"model":"m","stream":true,"max_tokens":1024,"system":"You are plonk"#
        ));
        assert!(body.contains(
            r#"{"role":"user","content":[{"type":"image","source":{"type":"base64","media_type":"image/jpeg","data":"anBn"}},{"type":"text","text":"Goal:"#
        ));
    }

    #[test]
    fn a_whole_reply_gives_its_text_and_skips_blocks_without_text() {
        assert_eq!(
            text(r#"{"id":"x","choices":[{"index":0,"message":{"role":"assistant","content":"click 1 2\ndone"}},{"index":1}]}"#).as_deref(),
            Some("click 1 2\ndone")
        );
        assert_eq!(
            text(r#"{"content":[{"type":"thinking","thinking":"hm"},{"type":"text","text":"done ok"}]}"#).as_deref(),
            Some("done ok")
        );
        assert_eq!(
            text(r#"{"choices":[{"message":{"content":null}}]}"#).as_deref(),
            Some("")
        );
    }

    #[test]
    fn a_streamed_piece_gives_its_text_on_both_wires() {
        assert_eq!(
            text(r#"{"choices":[{"delta":{"role":"assistant","content":"cli"}}]}"#).as_deref(),
            Some("cli")
        );
        assert_eq!(
            text(r#"{"choices":[],"usage":{"total_tokens":3}}"#).as_deref(),
            Some("")
        );
        assert_eq!(
            text(r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"ck"}}"#).as_deref(),
            Some("ck")
        );
        assert_eq!(
            text(r#"{"type":"message_delta","delta":{"stop_reason":"end_turn"}}"#).as_deref(),
            Some("")
        );
    }

    #[test]
    fn a_refusal_is_read_from_either_wire() {
        let refusal = |json| {
            serde_json::from_str::<Reply<'_>>(json)
                .ok()
                .and_then(|reply| reply.refusal().map(str::to_owned))
        };

        assert_eq!(
            refusal(r#"{"type":"error","error":{"type":"overloaded_error","message":"busy"}}"#)
                .as_deref(),
            Some("busy")
        );
        assert_eq!(refusal(r#"{"choices":[]}"#), None);
    }
}
