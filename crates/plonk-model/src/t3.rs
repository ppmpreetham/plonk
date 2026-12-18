use std::{
    collections::hash_map::RandomState,
    env,
    fmt::Write as _,
    fs,
    hash::{BuildHasher, Hasher},
    io::{BufRead, BufReader, Write as _},
    net::TcpListener,
    path::PathBuf,
    thread::sleep,
    time::{Duration, Instant, SystemTime},
};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use plonk_core::{Ask, Prompt};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use ureq::Agent;

use super::{
    config::{
        CLIENT_NAME, DEFAULT_MODEL, SESSION_TITLE, SIGN_IN_TIMEOUT, T3_HOME, T3_RUNTIME, T3_WAIT,
        T3_WAIT_MS,
    },
    error::ModelError,
    service::answers,
};

const SUPERVISED: &str = "approval-required";
const DONE: &str = "Signed in. You can close this tab and go back to plonk.";

#[derive(Deserialize)]
struct Runtime {
    origin: String,
}

pub fn origin() -> Option<String> {
    let home = env::var_os("T3CODE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(T3_HOME)))?;
    let runtime: Runtime =
        serde_json::from_str(&fs::read_to_string(home.join(T3_RUNTIME)).ok()?).ok()?;
    let base = runtime.origin.trim_end_matches('/');
    let host = base.strip_prefix("http://")?.rsplit_once(':')?.0;
    (["127.0.0.1", "localhost", "[::1]"].contains(&host) && answers(base)).then(|| base.into())
}

fn failed(source: ureq::Error) -> ModelError {
    ModelError::Http("T3 Code".into(), source)
}

fn agent() -> Agent {
    Agent::config_builder()
        .timeout_global(Some(T3_WAIT))
        .http_status_as_error(false)
        .build()
        .into()
}

fn body(mut response: ureq::http::Response<ureq::Body>) -> Result<String, ModelError> {
    let status = response.status();
    let text = response.body_mut().read_to_string().map_err(failed)?;
    if status == 401 {
        return Err(ModelError::SignIn("T3 Code"));
    }
    if status.is_success() {
        Ok(text)
    } else {
        Err(ModelError::Status {
            provider: "T3 Code".into(),
            status: status.as_u16(),
            excerpt: text.chars().take(200).collect(),
        })
    }
}

fn last_data(text: &str) -> &str {
    let trimmed = text.trim_start();
    if !trimmed.starts_with("event:") && !trimmed.starts_with("data:") {
        return text;
    }
    text.lines()
        .filter_map(|line| line.strip_prefix("data:"))
        .map(str::trim_start)
        .next_back()
        .unwrap_or(text)
}

struct Mcp<'a> {
    agent: Agent,
    base: &'a str,
    bearer: String,
    session: String,
    count: u32,
}

impl<'a> Mcp<'a> {
    fn open(base: &'a str, token: &str) -> Result<Self, ModelError> {
        let mut mcp = Self {
            agent: agent(),
            base,
            bearer: format!("Bearer {token}"),
            session: String::new(),
            count: 0,
        };
        let opened = mcp.send(&json!({
            "jsonrpc": "2.0",
            "id": 0,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": CLIENT_NAME, "version": env!("CARGO_PKG_VERSION")},
            },
        }))?;
        mcp.session = opened.0;
        mcp.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))?;
        Ok(mcp)
    }

    fn send(&self, message: &Value) -> Result<(String, String), ModelError> {
        let request = self
            .agent
            .post(format!("{}/mcp", self.base))
            .header("authorization", &self.bearer)
            .header("accept", "application/json, text/event-stream");
        let request = if self.session.is_empty() {
            request
        } else {
            request.header("mcp-session-id", &self.session)
        };
        let response = request
            .content_type("application/json")
            .send(message.to_string())
            .map_err(failed)?;
        let session = response
            .headers()
            .get("mcp-session-id")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        Ok((session, body(response)?))
    }

    fn call(&mut self, name: &str, arguments: &Value) -> Result<Value, ModelError> {
        self.count += 1;
        let (_, text) = self.send(&json!({
            "jsonrpc": "2.0",
            "id": self.count,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments},
        }))?;
        let mut answer: Value = serde_json::from_str(last_data(&text))?;
        if let Some(why) = answer.pointer("/error/message").and_then(Value::as_str) {
            return Err(ModelError::Refused(why.into()));
        }
        let result = answer
            .get_mut("result")
            .map(Value::take)
            .unwrap_or_default();
        if result.get("isError") == Some(&Value::Bool(true)) {
            let why = result.pointer("/content/0/text").and_then(Value::as_str);
            return Err(ModelError::Refused(why.unwrap_or(name).into()));
        }
        let mut result = result;
        let content = result
            .get_mut("structuredContent")
            .map(Value::take)
            .filter(|content| !content.is_null());
        Ok(content.unwrap_or(result))
    }

    fn upload(&mut self, jpeg: &[u8]) -> Result<Value, ModelError> {
        let shape = json!({
            "type": "image",
            "name": "screen.jpg",
            "mimeType": "image/jpeg",
            "sizeBytes": jpeg.len(),
        });
        let mut ready = self.call("t3_attachment_prepare_upload", &json!({"upload": shape}))?;
        let url = ready
            .get("uploadUrl")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| {
                let relative = ready.get("relativeUrl")?.as_str()?;
                Some(format!("{}{relative}", self.base))
            })
            .ok_or(ModelError::Empty)?;
        let sent = self
            .agent
            .post(url)
            .header("authorization", &self.bearer)
            .content_type("image/jpeg")
            .send(jpeg)
            .map_err(failed)?;
        body(sent)?;
        let mut attachment = shape;
        attachment["id"] = ready
            .get_mut("attachmentId")
            .map(Value::take)
            .unwrap_or_default();
        Ok(attachment)
    }
}

fn selection(model: &str) -> Value {
    match model.split_once('/') {
        Some((instance, model)) if model != DEFAULT_MODEL => {
            json!({"instanceId": instance, "model": model})
        }
        _ => Value::Null,
    }
}

fn settle(mcp: &mut Mcp<'_>, thread: &str) -> Result<(), ModelError> {
    let start = Instant::now();
    loop {
        let waited = mcp.call(
            "t3_thread_wait",
            &json!({"threadId": thread, "timeoutMs": T3_WAIT_MS}),
        )?;
        let status = waited.get("status").and_then(Value::as_str).unwrap_or("");
        let pending = waited.get("pendingRequestCount").and_then(Value::as_u64) > Some(0);
        if pending || status == "needs_input" {
            let _ = mcp.call("t3_thread_interrupt", &json!({"threadId": thread}));
            return Err(ModelError::Refused(
                "the agent asked to use a tool, which plonk does not allow".into(),
            ));
        }
        match status {
            "completed" => return Ok(()),
            "failed" | "interrupted" | "stopped" | "cancelled" => {
                return Err(ModelError::Refused(format!("the T3 Code run {status}")));
            }
            _ if start.elapsed() > T3_WAIT * 2 => return Err(ModelError::Empty),
            _ => {}
        }
    }
}

fn answer(mcp: &mut Mcp<'_>, thread: &str, reply: &mut String) -> Result<(), ModelError> {
    let read = mcp.call(
        "t3_thread_read",
        &json!({"threadId": thread, "limit": 5, "maxCharsPerItem": 20000}),
    )?;
    let said = read
        .get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| item.get("type").and_then(Value::as_str) == Some("assistant_message"))
        .filter_map(|item| item.get("text").and_then(Value::as_str))
        .next_back()
        .ok_or(ModelError::Empty)?;
    reply.push_str(said);
    Ok(())
}

pub fn ask(
    base: &str,
    token: Option<&str>,
    model: &str,
    ask: &Ask<'_>,
    reply: &mut String,
) -> Result<(), ModelError> {
    let token = token.ok_or(ModelError::SignIn("T3 Code"))?;
    let mut mcp = Mcp::open(base, token)?;
    let picture = mcp.upload(ask.shot.jpeg)?;
    let mut launch = json!({
        "scratch": true,
        "title": SESSION_TITLE,
        "message": Prompt(ask).to_string(),
        "runtimeMode": SUPERVISED,
        "attachments": [picture],
    });
    let chosen = selection(model);
    if !chosen.is_null() {
        launch["modelSelection"] = chosen;
    }
    let started = mcp.call("t3_thread_launch", &launch)?;
    let thread = started
        .get("threadId")
        .and_then(Value::as_str)
        .ok_or(ModelError::Empty)?
        .to_owned();
    let said = settle(&mut mcp, &thread).and_then(|()| answer(&mut mcp, &thread, reply));
    let _ = mcp.call(
        "t3_thread_organize",
        &json!({"threadId": thread, "action": "archive"}),
    );
    said
}

pub fn models(
    base: &str,
    token: Option<&str>,
    each: &mut dyn FnMut(&str),
) -> Result<(), ModelError> {
    let token = token.ok_or(ModelError::SignIn("T3 Code"))?;
    let mut mcp = Mcp::open(base, token)?;
    let offered = mcp.call("orchestrator_capabilities", &json!({}))?;
    offered
        .get("providers")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .for_each(|provider| {
            let instance = provider
                .get("providerInstanceId")
                .and_then(Value::as_str)
                .unwrap_or_default();
            provider
                .get("models")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|model| model.get("id").and_then(Value::as_str))
                .for_each(|model| each(&format!("{instance}/{model}")));
        });
    Ok(())
}

fn noise() -> String {
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    (0..4_u64).fold(String::new(), |mut out, part| {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u64(part);
        hasher.write_u128(now);
        let _ = write!(out, "{:016x}", hasher.finish());
        out
    })
}

fn escape(text: &str) -> String {
    text.bytes().fold(String::new(), |mut out, byte| {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
        out
    })
}

fn query<'q>(line: &'q str, name: &str) -> Option<&'q str> {
    line.split_whitespace()
        .nth(1)?
        .split_once('?')?
        .1
        .split('&')
        .find_map(|pair| pair.strip_prefix(name)?.strip_prefix('='))
}

fn callback(listener: &TcpListener, state: &str) -> Result<String, ModelError> {
    listener.set_nonblocking(true)?;
    let start = Instant::now();
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false)?;
                let mut line = String::new();
                BufReader::new(&stream).read_line(&mut line)?;
                let code = query(&line, "code").filter(|_| query(&line, "state") == Some(state));
                let words = if code.is_some() {
                    DONE
                } else {
                    "Sign-in was not finished."
                };
                let mut stream = stream;
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\ncontent-type: text/plain; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{words}",
                    words.len()
                )?;
                if let Some(code) = code {
                    return Ok(code.into());
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                if start.elapsed() > SIGN_IN_TIMEOUT {
                    return Err(ModelError::SignIn("T3 Code"));
                }
                sleep(Duration::from_millis(100));
            }
            Err(error) => return Err(error.into()),
        }
    }
}

#[derive(Deserialize)]
struct Registered {
    client_id: String,
}

#[derive(Deserialize)]
struct Issued {
    access_token: String,
}

pub fn sign_in(base: &str, show: &mut dyn FnMut(&str)) -> Result<String, ModelError> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let redirect = format!("http://{}/callback", listener.local_addr()?);
    let agent = agent();
    let registered = agent
        .post(format!("{base}/oauth/mcp/register"))
        .content_type("application/json")
        .send(
            json!({
                "client_name": CLIENT_NAME,
                "redirect_uris": [redirect],
                "token_endpoint_auth_method": "none",
            })
            .to_string(),
        )
        .map_err(failed)?;
    let client: Registered = serde_json::from_str(&body(registered)?)?;
    let (verifier, state) = (noise(), noise());
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let resource = format!("{base}/mcp");
    show(&format!(
        "{base}/oauth/mcp/authorize?response_type=code&client_id={}&redirect_uri={}&code_challenge={challenge}&code_challenge_method=S256&state={state}&resource={}",
        escape(&client.client_id),
        escape(&redirect),
        escape(&resource),
    ));
    let code = callback(&listener, &state)?;
    let issued = agent
        .post(format!("{base}/oauth/mcp/token"))
        .send_form([
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", redirect.as_str()),
            ("client_id", client.client_id.as_str()),
            ("code_verifier", verifier.as_str()),
            ("resource", resource.as_str()),
        ])
        .map_err(failed)?;
    let issued: Issued = serde_json::from_str(&body(issued)?)?;
    Ok(issued.access_token)
}

#[cfg(test)]
mod tests {
    use super::{escape, last_data, noise, query, selection};

    #[test]
    fn the_pieces_of_a_sign_in_are_read_and_written_safely() {
        let line = "GET /callback?code=a-b_c&state=s1&iss=http%3A%2F%2Fx HTTP/1.1\r\n";

        assert_eq!(query(line, "code"), Some("a-b_c"));
        assert_eq!(query(line, "state"), Some("s1"));
        assert_eq!(query(line, "nothing"), None);
        assert_eq!(
            escape("http://127.0.0.1:5/a b"),
            "http%3A%2F%2F127.0.0.1%3A5%2Fa%20b"
        );
        assert_eq!(noise().len(), 64);
        assert_ne!(noise(), noise());
    }

    #[test]
    fn an_answer_is_read_from_json_or_from_events() {
        assert_eq!(last_data(r#"{"a":1}"#), r#"{"a":1}"#);
        assert_eq!(
            last_data("event: message\ndata: {\"a\":2}\n\n"),
            "{\"a\":2}"
        );
        assert_eq!(
            selection("claudeAgent/claude-haiku-5-5").to_string(),
            r#"{"instanceId":"claudeAgent","model":"claude-haiku-5-5"}"#
        );
        assert!(selection("default").is_null());
    }
}
