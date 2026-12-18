use super::{
    config::{CUSTOM, CUSTOM_BASE_ENV},
    error::ModelError,
    provider::{PROVIDERS, Provider, Wire},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route<'a> {
    pub provider: Provider<'a>,
    pub model: &'a str,
    pub key: Option<&'a str>,
}

impl<'a> Route<'a> {
    pub fn parse(spec: &'a str, env: impl Fn(&str) -> Option<&'a str>) -> Result<Self, ModelError> {
        let (id, model) = spec.split_once('/').unwrap_or((spec, ""));
        let provider = PROVIDERS
            .iter()
            .find(|provider| provider.id.eq_ignore_ascii_case(id))
            .copied()
            .or_else(|| {
                env(CUSTOM_BASE_ENV)
                    .filter(|_| id.eq_ignore_ascii_case(CUSTOM))
                    .map(|base| Provider {
                        id: CUSTOM,
                        wire: Wire::OpenAi,
                        base: base.trim_end_matches('/'),
                        key_env: "PLONK_API_KEY",
                        model: "local-model",
                    })
            })
            .ok_or_else(|| ModelError::UnknownProvider(spec.into()))?;
        let key = env(provider.key_env).filter(|key| !key.is_empty());
        match (key, provider.is_local() || provider.id == CUSTOM) {
            (None, false) => Err(ModelError::NoKey(provider.key_env.into())),
            _ => Ok(Self {
                provider,
                model: if model.is_empty() {
                    provider.model
                } else {
                    model
                },
                key,
            }),
        }
    }
}

pub fn detect<'a>(env: impl Fn(&str) -> Option<&'a str>) -> Result<Route<'a>, ModelError> {
    PROVIDERS
        .iter()
        .filter(|provider| !provider.is_local())
        .find_map(|provider| {
            env(provider.key_env)
                .filter(|key| !key.is_empty())
                .map(|key| Route {
                    provider: *provider,
                    model: provider.model,
                    key: Some(key),
                })
        })
        .ok_or(ModelError::NoModel)
}

#[cfg(test)]
mod tests {
    use super::{ModelError, PROVIDERS, Route, detect};

    fn env(name: &str) -> Option<&'static str> {
        [
            ("GROQ_API_KEY", "gsk"),
            ("PLONK_BASE_URL", "http://10.0.0.2:9000/v1/"),
        ]
        .into_iter()
        .find_map(|(known, value)| (known == name).then_some(value))
    }

    #[test]
    fn provider_ids_are_unique_and_bases_have_no_trailing_slash() {
        assert!(PROVIDERS.iter().enumerate().all(|(at, provider)| {
            !provider.base.ends_with('/')
                && PROVIDERS[..at].iter().all(|other| other.id != provider.id)
        }));
    }

    #[test]
    fn a_spec_names_a_provider_and_optionally_a_model() {
        let named = Route::parse("groq/meta/llama-vision", env).ok();
        let bare = Route::parse("groq", env).ok();

        assert_eq!(named.map(|route| route.model), Some("meta/llama-vision"));
        assert_eq!(bare.map(|route| route.model), Some("qwen/qwen3.8-27b"));
    }

    #[test]
    fn a_hosted_provider_without_a_key_is_refused_by_its_variable_name() {
        assert!(matches!(
            Route::parse("openai/gpt", env),
            Err(ModelError::NoKey(name)) if name == "OPENAI_API_KEY"
        ));
    }

    #[test]
    fn a_local_or_custom_server_needs_no_key() {
        let local = Route::parse("ollama/llava", env).ok();
        let custom = Route::parse("custom/my-model", env).ok();

        assert_eq!(local.map(|route| route.key), Some(None));
        assert_eq!(
            custom.map(|route| route.provider.base),
            Some("http://10.0.0.2:9000/v1")
        );
    }

    #[test]
    fn detection_picks_the_first_provider_with_a_key() {
        assert_eq!(
            detect(env).ok().map(|route| route.provider.id),
            Some("groq")
        );
        assert!(matches!(detect(|_| None), Err(ModelError::NoModel)));
    }
}
