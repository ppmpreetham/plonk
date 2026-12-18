use std::{borrow::Cow, collections::BTreeMap};

use serde::Deserialize;
use ureq::Agent;

use super::{
    cli,
    config::{CATALOGUE, CATALOGUE_BYTES, LIST_TIMEOUT},
    error::{ModelError, explain, unreachable},
    opencode::shelf,
    provider::{Provider, Wire},
    service::{Place, locate},
    t3,
};

const NEXT_LIST: &str = "api/model";

#[derive(Deserialize)]
struct Listing<'a> {
    #[serde(borrow)]
    data: Vec<Entry<'a>>,
}

#[derive(Deserialize)]
struct Entry<'a> {
    #[serde(borrow)]
    id: Cow<'a, str>,
    #[serde(borrow, default, rename = "providerID")]
    provider: Cow<'a, str>,
    #[serde(default)]
    enabled: Option<bool>,
}

#[derive(Deserialize)]
struct Shop<'a> {
    #[serde(borrow)]
    models: BTreeMap<Cow<'a, str>, Offer<'a>>,
}

#[derive(Deserialize)]
struct Offer<'a> {
    #[serde(borrow, default)]
    modalities: Senses<'a>,
}

#[derive(Default, Deserialize)]
struct Senses<'a> {
    #[serde(borrow, default)]
    input: Vec<Cow<'a, str>>,
    #[serde(borrow, default)]
    output: Vec<Cow<'a, str>>,
}

fn ids(text: &str, each: &mut dyn FnMut(&str)) -> Result<(), ModelError> {
    serde_json::from_str::<Listing<'_>>(text)?
        .data
        .iter()
        .filter(|entry| entry.enabled != Some(false))
        .for_each(|entry| match entry.provider.as_ref() {
            "" => each(entry.id.trim_start_matches("models/")),
            provider => each(&format!("{provider}/{}", entry.id)),
        });
    Ok(())
}

fn offers(text: &str, shop: &str, each: &mut dyn FnMut(&str)) -> Result<(), ModelError> {
    let shops: BTreeMap<Cow<'_, str>, Shop<'_>> = serde_json::from_str(text)?;
    shops
        .get(shop)
        .ok_or(ModelError::Empty)?
        .models
        .iter()
        .filter(|(_, offer)| {
            offer.modalities.input.iter().any(|sense| sense == "image")
                && offer.modalities.output.iter().all(|sense| sense == "text")
        })
        .for_each(|(id, _)| each(id));
    Ok(())
}

fn agent() -> Agent {
    Agent::config_builder()
        .timeout_global(Some(LIST_TIMEOUT))
        .http_status_as_error(false)
        .build()
        .into()
}

fn catalogue(provider: &Provider<'_>, each: &mut dyn FnMut(&str)) -> Result<(), ModelError> {
    let text = agent()
        .get(CATALOGUE)
        .call()
        .and_then(|mut response| {
            response
                .body_mut()
                .with_config()
                .limit(CATALOGUE_BYTES)
                .read_to_string()
        })
        .map_err(|source| ModelError::Http("models.dev".into(), source))?;
    offers(&text, provider.shop(), each)
}

fn read(provider: &Provider<'_>, place: &Place<'_>, path: &str) -> Result<String, ModelError> {
    let failed = |source| unreachable(provider, source);
    let mut response = place
        .key
        .iter()
        .flat_map(|key| provider.wire.headers(key))
        .fold(
            agent().get(format!("{}/{path}", place.base)),
            |request, (name, value)| request.header(name, value.as_ref()),
        )
        .call()
        .map_err(failed)?;
    let status = response.status();
    let text = response.body_mut().read_to_string().map_err(failed)?;
    if status.is_success() || status == 404 && provider.wire == Wire::OpenCode {
        Ok(text)
    } else {
        Err(explain(provider, status.as_u16(), &text))
    }
}

pub fn models(
    provider: &Provider<'_>,
    key: Option<&str>,
    each: &mut dyn FnMut(&str),
) -> Result<(), ModelError> {
    if provider.is_program() {
        return cli::models(provider, each);
    }
    let place = locate(provider, key.filter(|key| !key.is_empty()));
    if provider.wire == Wire::T3 {
        return t3::models(&place.base, place.key.as_deref(), each);
    }
    if place.key.is_none() && !provider.is_local() {
        return catalogue(provider, each);
    }
    let text = read(provider, &place, provider.wire.list_path())?;
    if provider.wire != Wire::OpenCode {
        return ids(&text, each);
    }
    if shelf(&text, each) {
        return Ok(());
    }
    ids(&read(provider, &place, NEXT_LIST)?, each)
}

#[cfg(test)]
mod tests {
    use super::{ids, offers};

    #[test]
    fn the_ids_of_a_list_are_given_in_order() {
        let mut seen = Vec::new();

        let read = ids(
            r#"{"object":"list","data":[{"id":"gpt-a","owned_by":"x"},{"id":"models/gemini-b"}]}"#,
            &mut |id| seen.push(id.to_owned()),
        );

        assert!(read.is_ok());
        assert_eq!(seen, ["gpt-a", "gemini-b"]);
    }

    #[test]
    fn an_opencode_list_names_the_provider_and_leaves_out_what_is_off() {
        let mut seen = Vec::new();

        let read = ids(
            r#"{"location":{"directory":"/x"},"data":[{"id":"big-pickle","modelID":"big-pickle","providerID":"opencode","enabled":true},{"id":"old","providerID":"groq","enabled":false}]}"#,
            &mut |id| seen.push(id.to_owned()),
        );

        assert!(read.is_ok());
        assert_eq!(seen, ["opencode/big-pickle"]);
    }

    #[test]
    fn the_catalogue_gives_only_models_that_see_and_write() {
        let mut seen = Vec::new();

        let read = offers(
            r#"{"xai":{"id":"xai","models":{"grok":{"modalities":{"input":["text","image"],"output":["text"]}},"grok-text":{"modalities":{"input":["text"],"output":["text"]}},"grok-imagine":{"modalities":{"input":["text","image"],"output":["image"]}}}}}"#,
            "xai",
            &mut |id| seen.push(id.to_owned()),
        );

        assert!(read.is_ok());
        assert_eq!(seen, ["grok"]);
    }

    #[test]
    fn an_answer_that_is_no_list_is_refused() {
        assert!(ids(r#"{"error":"no"}"#, &mut |_| ()).is_err());
    }
}
