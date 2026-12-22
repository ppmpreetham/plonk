use std::{
    borrow::Cow,
    io::{BufRead, BufReader, Read},
};

use plonk_core::{Ask, Brain, Fault};
use serde::Serialize;
use ureq::{Agent, Body, http::Response};

use super::{
    cli,
    config::{DATA, DONE, ERROR_EXCERPT, TIMEOUT},
    error::{ModelError, explain, unreachable},
    opencode::{Dialect, Question, Session, newest, opened, read},
    provider::Wire,
    route::Route,
    service::locate,
    t3,
    wire::{AnthropicRequest, OpenAiRequest, Reply},
};

#[derive(Debug)]
struct Link<'a> {
    route: Route<'a>,
    url: String,
    headers: Option<[(&'static str, Cow<'static, str>); 2]>,
    blind: bool,
}

impl<'a> From<Route<'a>> for Link<'a> {
    fn from(route: Route<'a>) -> Self {
        let mut link = Self {
            route,
            url: String::new(),
            headers: None,
            blind: false,
        };
        link.locate();
        link
    }
}

impl Link<'_> {
    fn locate(&mut self) {
        let wire = self.route.provider.wire;
        let place = locate(&self.route.provider, self.route.key);
        self.url = format!("{}/{}", place.base, wire.ask_path());
        self.headers = place.key.map(|key| {
            wire.headers(&key)
                .map(|(name, value)| (name, Cow::Owned(value.into_owned())))
        });
    }
}

#[derive(Debug)]
pub struct Model<'a> {
    agent: Agent,
    links: Vec<Link<'a>>,
    body: Vec<u8>,
    scratch: Scratch,
}

#[derive(Debug, Default)]
struct Scratch {
    line: String,
    whole: String,
}

impl<'a> Model<'a> {
    pub fn new(routes: impl IntoIterator<Item = Route<'a>>) -> Self {
        Self {
            agent: Agent::config_builder()
                .timeout_global(Some(TIMEOUT))
                .http_status_as_error(false)
                .build()
                .into(),
            links: routes.into_iter().map(Link::from).collect(),
            body: Vec::new(),
            scratch: Scratch::default(),
        }
    }

    #[must_use]
    pub fn main(&self) -> Option<&Route<'a>> {
        self.links.first().map(|link| &link.route)
    }
}

fn take(json: &str, reply: &mut String) -> Result<(), ModelError> {
    let piece: Reply<'_> = serde_json::from_str(json)?;
    if let Some(why) = piece.refusal() {
        return Err(ModelError::Refused(why.into()));
    }
    reply.extend(piece.text());
    Ok(())
}

fn listen(
    from: impl Read,
    Scratch { line, whole }: &mut Scratch,
    reply: &mut String,
    heard: &mut dyn FnMut(&str),
) -> Result<(), ModelError> {
    let (mut from, mut streams) = (BufReader::new(from), false);
    whole.clear();
    loop {
        line.clear();
        if from.read_line(line)? == 0 {
            break;
        }
        match line.strip_prefix(DATA).map(str::trim) {
            Some(DONE) => break,
            Some(piece) => {
                streams = true;
                take(piece, reply)?;
                heard(reply);
            }
            None if streams => {}
            None => whole.push_str(line),
        }
    }
    if !streams && !whole.trim().is_empty() {
        take(whole, reply)?;
        heard(reply);
    }
    Ok(())
}

fn post(
    agent: &Agent,
    link: &Link<'_>,
    url: &str,
    body: &[u8],
) -> Result<Response<Body>, ModelError> {
    let response = link
        .headers
        .iter()
        .flatten()
        .fold(agent.post(url), |request, (name, value)| {
            request.header(*name, value.as_ref())
        })
        .content_type("application/json")
        .send(body)
        .map_err(|source| unreachable(&link.route.provider, source))?;
    checked(link, response)
}

fn get(agent: &Agent, link: &Link<'_>, url: &str) -> Result<Response<Body>, ModelError> {
    let response = link
        .headers
        .iter()
        .flatten()
        .fold(agent.get(url), |request, (name, value)| {
            request.header(*name, value.as_ref())
        })
        .call()
        .map_err(|source| unreachable(&link.route.provider, source))?;
    checked(link, response)
}

fn checked(link: &Link<'_>, mut response: Response<Body>) -> Result<Response<Body>, ModelError> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let mut excerpt = String::new();
    response
        .body_mut()
        .as_reader()
        .take(ERROR_EXCERPT)
        .read_to_string(&mut excerpt)?;
    Err(explain(&link.route.provider, status.as_u16(), &excerpt))
}

fn write(body: &mut Vec<u8>, request: &impl Serialize) -> Result<(), ModelError> {
    body.clear();
    Ok(serde_json::to_writer(body, request)?)
}

fn read_into(mut response: Response<Body>, whole: &mut String) -> Result<(), ModelError> {
    whole.clear();
    response.body_mut().as_reader().read_to_string(whole)?;
    Ok(())
}

fn open_session(
    agent: &Agent,
    link: &Link<'_>,
    (body, scratch): (&mut Vec<u8>, &mut Scratch),
) -> Result<(Dialect, String), ModelError> {
    let mut last = ModelError::Empty;
    for dialect in Dialect::ALL {
        let url = format!("{}{}", link.url, dialect.sessions());
        write(body, &Session::new(link.route.model, dialect))?;
        let made = post(agent, link, &url, body)
            .and_then(|made| read_into(made, &mut scratch.whole))
            .map(|()| opened(&scratch.whole));
        match made {
            Ok(Some(id)) => return Ok((dialect, format!("{url}/{id}"))),
            Ok(None) => {}
            Err(
                error @ ModelError::Status {
                    status: 404 | 405, ..
                },
            ) => last = error,
            Err(error) => return Err(error),
        }
    }
    Err(last)
}

fn close_session(agent: &Agent, link: &Link<'_>, session: &str) {
    let _ = link
        .headers
        .iter()
        .flatten()
        .fold(agent.delete(session), |request, (name, value)| {
            request.header(*name, value.as_ref())
        })
        .call();
}

fn ask_session(
    agent: &Agent,
    link: &mut Link<'_>,
    ask: &Ask<'_>,
    (body, scratch): (&mut Vec<u8>, &mut Scratch),
    reply: &mut String,
) -> Result<(), ModelError> {
    link.locate();
    let (dialect, session) = open_session(agent, link, (&mut *body, &mut *scratch))?;
    let url = format!("{session}/{}", dialect.question());
    let id = session.rsplit_once('/').map_or("", |(_, id)| id);
    let waited = format!("{}{}/{id}/wait", link.url, Dialect::WAIT);
    let latest = format!("{session}/{}", Dialect::NEWEST);
    let mut once = |sees: bool, reply: &mut String| -> Result<Result<(), ModelError>, ModelError> {
        write(body, &Question::new(ask, link.route.model, sees, dialect))?;
        if let Err(error) =
            post(agent, link, &url, body).and_then(|made| read_into(made, &mut scratch.whole))
        {
            return Ok(Err(error));
        }
        if dialect == Dialect::Released {
            return Ok(read(&scratch.whole, reply));
        }
        drop(post(agent, link, &waited, b"{}")?);
        read_into(get(agent, link, &latest)?, &mut scratch.whole)?;
        Ok(newest(&scratch.whole, reply))
    };
    let sees = !link.blind;
    let mut answered = once(sees, reply);
    if sees
        && matches!(
            answered,
            Ok(Err(ModelError::Status { .. } | ModelError::Refused(_)))
        )
    {
        reply.clear();
        answered = once(false, reply);
        link.blind = matches!(answered, Ok(Ok(())));
    }
    close_session(agent, link, &session);
    answered.and_then(|answer| answer)
}

fn ask_link(
    agent: &Agent,
    link: &mut Link<'_>,
    ask: &Ask<'_>,
    (body, scratch): (&mut Vec<u8>, &mut Scratch),
    reply: &mut String,
    heard: &mut dyn FnMut(&str),
) -> Result<(), ModelError> {
    reply.clear();
    let model = link.route.model;
    match link.route.provider.wire {
        Wire::OpenAi => write(body, &OpenAiRequest::new(model, ask))?,
        Wire::Anthropic => write(body, &AnthropicRequest::new(model, ask))?,
        Wire::OpenCode => {
            ask_session(agent, link, ask, (&mut *body, &mut *scratch), reply)?;
            heard(reply);
        }
        Wire::ClaudeCode | Wire::Codex => cli::ask(&link.route.provider, model, ask, reply, heard)?,
        Wire::T3 => {
            link.locate();
            let base = link.url.trim_end_matches('/');
            t3::ask(base, link.route.key, model, ask, reply)?;
            heard(reply);
        }
    }
    if matches!(link.route.provider.wire, Wire::OpenAi | Wire::Anthropic) {
        let mut response = post(agent, link, &link.url, body)?;
        listen(response.body_mut().as_reader(), scratch, reply, heard)?;
    }
    if reply.trim().is_empty() {
        Err(ModelError::Empty)
    } else {
        Ok(())
    }
}

impl Brain for Model<'_> {
    fn plan(
        &mut self,
        ask: &Ask<'_>,
        reply: &mut String,
        heard: &mut dyn FnMut(&str),
    ) -> Result<(), Fault> {
        let Self {
            agent,
            links,
            body,
            scratch,
        } = self;
        let mut last = ModelError::NoModel;
        links
            .iter_mut()
            .find_map(|link| {
                ask_link(agent, link, ask, (&mut *body, &mut *scratch), reply, heard)
                    .map_err(|error| last = error)
                    .ok()
            })
            .ok_or(last)
            .map_err(|error| Fault::Brain(error.into()))
    }
}
