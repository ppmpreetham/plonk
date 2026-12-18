use serde_json::Value;
use thiserror::Error;

use super::{
    config::REASON,
    provider::{Provider, Wire},
};

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ModelError {
    #[error("the request to {0} failed")]
    Http(String, #[source] ureq::Error),
    #[error("{0} did not answer: {1}")]
    Asleep(String, &'static str),
    #[error("{0} refused the key")]
    BadKey(String),
    #[error("sign in to {0} in the settings first")]
    SignIn(&'static str),
    #[error("`{0}` was not found; install it and sign in to it once")]
    NoTool(String),
    #[error("the reply could not be read")]
    Read(#[from] std::io::Error),
    #[error("{provider} answered {status}: {excerpt}")]
    Status {
        provider: String,
        status: u16,
        excerpt: String,
    },
    #[error("the reply is not valid json for this provider")]
    Json(#[from] serde_json::Error),
    #[error("the provider refused: {0}")]
    Refused(String),
    #[error("the model replied with no text")]
    Empty,
    #[error("`{0}` is not a known provider; write the model as provider/model")]
    UnknownProvider(String),
    #[error("this provider has no key yet: paste one in Settings, or set {0}")]
    NoKey(String),
    #[error("no model is set and no provider key is in the environment")]
    NoModel,
}

fn reason(text: &str) -> String {
    let parsed = serde_json::from_str::<Value>(text).unwrap_or_default();
    let body = parsed.get(0).unwrap_or(&parsed);
    ["/error/message", "/error", "/message"]
        .into_iter()
        .find_map(|path| body.pointer(path)?.as_str())
        .unwrap_or(text)
        .chars()
        .take(REASON)
        .collect()
}

pub fn explain(provider: &Provider<'_>, status: u16, text: &str) -> ModelError {
    let why = reason(text);
    if matches!(status, 401 | 403) || (status == 400 && why.contains("API key")) {
        return ModelError::BadKey(provider.id.into());
    }
    ModelError::Status {
        provider: provider.id.into(),
        status,
        excerpt: why,
    }
}

pub fn unreachable(provider: &Provider<'_>, source: ureq::Error) -> ModelError {
    if provider.wire == Wire::OpenCode && matches!(source, ureq::Error::Timeout(_)) {
        return ModelError::Asleep(
            provider.id.into(),
            "it took too long, so its model may be out of reach; try another model in OpenCode",
        );
    }
    let asleep = matches!(source, ureq::Error::ConnectionFailed | ureq::Error::Io(_));
    if provider.is_local() && asleep {
        let what = if provider.wire == Wire::OpenCode {
            "run `opencode serve --port 4096`"
        } else {
            "start it on this computer"
        };
        return ModelError::Asleep(provider.id.into(), what);
    }
    ModelError::Http(provider.id.into(), source)
}

#[cfg(test)]
mod tests {
    use super::{ModelError, explain};
    use crate::PROVIDERS;

    #[test]
    fn a_refusal_is_said_in_a_few_words() {
        let said = |status, text| explain(&PROVIDERS[0], status, text).to_string();

        assert_eq!(
            said(401, r#"{"error":{"message":"invalid x-api-key"}}"#),
            "anthropic refused the key"
        );
        assert_eq!(
            said(500, r#"{"error":{"message":"overloaded"}}"#),
            "anthropic answered 500: overloaded"
        );
        assert_eq!(
            said(429, r#"{"code":"x","error":"slow down"}"#),
            "anthropic answered 429: slow down"
        );
        assert!(matches!(
            explain(
                &PROVIDERS[0],
                400,
                r#"[{"error":{"message":"API key not valid"}}]"#
            ),
            ModelError::BadKey(_)
        ));
    }
}
