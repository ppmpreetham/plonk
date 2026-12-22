use std::{borrow::Cow, collections::BTreeMap};

use plonk_core::{Ask, Prompt};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{
    config::{DEFAULT_MODEL, SESSION_TITLE},
    error::ModelError,
    wire::{DataUrl, shown},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    Released,
    Next,
}

impl Dialect {
    pub const ALL: [Self; 2] = [Self::Released, Self::Next];
    pub const WAIT: &'static str = "api/experimental/session";
    pub const NEWEST: &'static str = "message?type=assistant&order=desc&limit=1";

    pub const fn sessions(self) -> &'static str {
        match self {
            Self::Released => "session",
            Self::Next => "api/session",
        }
    }

    pub const fn question(self) -> &'static str {
        match self {
            Self::Released => "message",
            Self::Next => "prompt",
        }
    }
}

fn pick(model: &str) -> Option<(&str, &str)> {
    (model != DEFAULT_MODEL)
        .then(|| model.split_once('/'))
        .flatten()
}

#[derive(Serialize)]
pub struct OldRule {
    permission: &'static str,
    pattern: &'static str,
    action: &'static str,
}

#[derive(Serialize)]
pub struct NewRule {
    action: &'static str,
    resource: &'static str,
    effect: &'static str,
}

#[derive(Serialize)]
pub struct Chosen<'a> {
    id: &'a str,
    #[serde(rename = "providerID")]
    provider: &'a str,
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum Session<'a> {
    Released {
        title: &'static str,
        permission: [OldRule; 1],
    },
    Next {
        title: &'static str,
        #[serde(skip_serializing_if = "Option::is_none")]
        model: Option<Chosen<'a>>,
        permissions: [NewRule; 1],
    },
}

impl<'a> Session<'a> {
    pub fn new(model: &'a str, dialect: Dialect) -> Self {
        match dialect {
            Dialect::Released => Self::Released {
                title: SESSION_TITLE,
                permission: [OldRule {
                    permission: "*",
                    pattern: "*",
                    action: "deny",
                }],
            },
            Dialect::Next => Self::Next {
                title: SESSION_TITLE,
                model: pick(model).map(|(provider, id)| Chosen { id, provider }),
                permissions: [NewRule {
                    action: "*",
                    resource: "*",
                    effect: "deny",
                }],
            },
        }
    }
}

#[derive(Serialize)]
pub struct Named<'a> {
    #[serde(rename = "providerID")]
    provider: &'a str,
    #[serde(rename = "modelID")]
    model: &'a str,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Part<'a> {
    Text {
        #[serde(serialize_with = "shown")]
        text: Prompt<'a>,
    },
    File {
        mime: &'static str,
        filename: &'static str,
        #[serde(serialize_with = "shown")]
        url: DataUrl<'a>,
    },
}

#[derive(Serialize)]
pub struct File<'a> {
    #[serde(serialize_with = "shown")]
    uri: DataUrl<'a>,
    name: &'static str,
}

const PICTURE: &str = "screen.jpg";

#[derive(Serialize)]
#[serde(untagged)]
pub enum Question<'a> {
    Released {
        #[serde(skip_serializing_if = "Option::is_none")]
        model: Option<Named<'a>>,
        parts: Vec<Part<'a>>,
    },
    Next {
        #[serde(serialize_with = "shown")]
        text: Prompt<'a>,
        #[serde(skip_serializing_if = "Option::is_none")]
        files: Option<[File<'a>; 1]>,
    },
}

impl<'a> Question<'a> {
    pub fn new(ask: &'a Ask<'a>, model: &'a str, sees: bool, dialect: Dialect) -> Self {
        let url = || DataUrl::new(ask.shot.jpeg);
        match dialect {
            Dialect::Released => Self::Released {
                model: pick(model).map(|(provider, model)| Named { provider, model }),
                parts: [Part::Text { text: Prompt(ask) }]
                    .into_iter()
                    .chain(sees.then(|| Part::File {
                        mime: "image/jpeg",
                        filename: PICTURE,
                        url: url(),
                    }))
                    .collect(),
            },
            Dialect::Next => Self::Next {
                text: Prompt(ask),
                files: sees.then(|| {
                    [File {
                        uri: url(),
                        name: PICTURE,
                    }]
                }),
            },
        }
    }
}

#[derive(Deserialize)]
struct Answer<'a> {
    #[serde(borrow, default)]
    id: Cow<'a, str>,
    #[serde(borrow, default)]
    text: Cow<'a, str>,
    #[serde(borrow, default)]
    data: Option<Inner<'a>>,
    #[serde(borrow, default)]
    parts: Vec<Piece<'a>>,
    #[serde(default)]
    info: Value,
}

#[derive(Deserialize)]
struct Inner<'a> {
    #[serde(borrow, default)]
    id: Cow<'a, str>,
    #[serde(borrow, default)]
    text: Cow<'a, str>,
}

#[derive(Deserialize)]
struct Piece<'a> {
    #[serde(borrow)]
    r#type: Cow<'a, str>,
    #[serde(borrow, default)]
    text: Cow<'a, str>,
}

pub fn opened(text: &str) -> Option<String> {
    let answer: Answer<'_> = serde_json::from_str(text).ok()?;
    let id = answer.data.map_or(answer.id, |inner| inner.id);
    (!id.is_empty()).then(|| id.into_owned())
}

pub fn read(text: &str, reply: &mut String) -> Result<(), ModelError> {
    let answer: Answer<'_> = serde_json::from_str(text)?;
    if let Some(why) = answer.info.get("error").filter(|why| !why.is_null()) {
        let why = why.pointer("/data/message").or_else(|| why.get("name"));
        return Err(ModelError::Refused(
            why.and_then(Value::as_str).unwrap_or_default().into(),
        ));
    }
    reply.push_str(&answer.text);
    reply.extend(answer.data.map(|inner| inner.text));
    reply.extend(
        answer
            .parts
            .iter()
            .filter(|piece| piece.r#type == "text")
            .map(|piece| piece.text.as_ref()),
    );
    Ok(())
}

#[derive(Deserialize)]
struct Page<'a> {
    #[serde(borrow, default)]
    data: Vec<Said<'a>>,
}

#[derive(Deserialize)]
struct Said<'a> {
    #[serde(borrow, default)]
    content: Vec<Piece<'a>>,
    #[serde(borrow, default)]
    error: Option<Failure<'a>>,
}

#[derive(Deserialize)]
struct Failure<'a> {
    #[serde(borrow, default)]
    message: Cow<'a, str>,
}

pub fn newest(text: &str, reply: &mut String) -> Result<(), ModelError> {
    let page: Page<'_> = serde_json::from_str(text)?;
    let said = page.data.first().ok_or(ModelError::Empty)?;
    if let Some(failure) = &said.error {
        return Err(ModelError::Refused(failure.message.as_ref().into()));
    }
    reply.extend(
        said.content
            .iter()
            .filter(|piece| piece.r#type == "text")
            .map(|piece| piece.text.as_ref()),
    );
    Ok(())
}

#[derive(Deserialize)]
struct Shelf<'a> {
    #[serde(borrow)]
    providers: Vec<Shop<'a>>,
}

#[derive(Deserialize)]
struct Shop<'a> {
    #[serde(borrow)]
    id: Cow<'a, str>,
    #[serde(borrow)]
    models: BTreeMap<Cow<'a, str>, Value>,
}

pub fn shelf(text: &str, each: &mut dyn FnMut(&str)) -> bool {
    let Ok(shelf) = serde_json::from_str::<Shelf<'_>>(text) else {
        return false;
    };
    let sees = |model: &Value| model.pointer("/capabilities/input/image") == Some(&true.into());
    for wanted in [true, false] {
        shelf
            .providers
            .iter()
            .flat_map(|shop| {
                shop.models
                    .iter()
                    .map(move |(id, model)| (&shop.id, id, model))
            })
            .filter(|(.., model)| sees(model) == wanted)
            .for_each(|(shop, id, _)| each(&format!("{shop}/{id}")));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::{Dialect, ModelError, Session, newest, opened, read, shelf};

    #[test]
    fn a_session_may_touch_nothing_in_either_dialect() {
        let body = |dialect| {
            serde_json::to_string(&Session::new("groq/meta/llama", dialect)).unwrap_or_default()
        };

        assert_eq!(
            body(Dialect::Released),
            r#"{"title":"plonk","permission":[{"permission":"*","pattern":"*","action":"deny"}]}"#
        );
        assert_eq!(
            body(Dialect::Next),
            r#"{"title":"plonk","model":{"id":"meta/llama","providerID":"groq"},"permissions":[{"action":"*","resource":"*","effect":"deny"}]}"#
        );
    }

    #[test]
    fn an_answer_is_read_in_either_dialect() {
        let text = |json| {
            let mut reply = String::new();
            read(json, &mut reply).map(|()| reply)
        };

        assert_eq!(opened(r#"{"id":"ses_1"}"#).as_deref(), Some("ses_1"));
        assert_eq!(
            opened(r#"{"data":{"id":"ses_2"}}"#).as_deref(),
            Some("ses_2")
        );
        assert_eq!(opened("<!doctype html>"), None);
        assert_eq!(
            text(r#"{"info":{"id":"m"},"parts":[{"type":"step-start"},{"type":"reasoning","text":"hm"},{"type":"text","text":"done"}]}"#).ok().as_deref(),
            Some("done")
        );
        assert_eq!(
            text(r#"{"data":{"text":"ok"}}"#).ok().as_deref(),
            Some("ok")
        );
        assert!(matches!(
            text(r#"{"info":{"error":{"name":"APIError","data":{"message":"no credit"}}},"parts":[]}"#),
            Err(ModelError::Refused(why)) if why == "no credit"
        ));
    }

    #[test]
    fn models_that_see_come_first() {
        let mut seen = Vec::new();

        let read = shelf(
            r#"{"providers":[{"id":"a","key":"secret","models":{"blind":{"capabilities":{"input":{"image":false}}},"eyes":{"capabilities":{"input":{"image":true}}}}}],"default":{}}"#,
            &mut |id| seen.push(id.to_owned()),
        );

        assert!(read);
        assert_eq!(seen, ["a/eyes", "a/blind"]);
        assert!(!shelf("<!doctype html>", &mut |_| ()));
    }

    #[test]
    fn the_newest_reply_gives_its_text_and_skips_its_reasoning() {
        let mut reply = String::new();

        let read = newest(
            r#"{"data":[{"type":"assistant","content":[{"type":"reasoning","text":"hm"},{"type":"text","text":"click 1 2"}],"finish":"stop"}],"cursor":{}}"#,
            &mut reply,
        );

        assert!(read.is_ok());
        assert_eq!(reply, "click 1 2");
    }

    #[test]
    fn a_failed_reply_is_a_refusal_and_no_reply_is_empty() {
        let mut reply = String::new();

        let refused = newest(
            r#"{"data":[{"content":[],"error":{"type":"provider.free-limit","message":"Free usage limit reached.","status":429}}]}"#,
            &mut reply,
        );
        let empty = newest(r#"{"data":[],"cursor":{}}"#, &mut reply);

        assert!(
            matches!(refused, Err(ModelError::Refused(why)) if why == "Free usage limit reached.")
        );
        assert!(matches!(empty, Err(ModelError::Empty)));
        assert_eq!(reply, "");
    }
}
