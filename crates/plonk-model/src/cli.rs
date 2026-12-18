use std::{
    borrow::Cow,
    env, fs,
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{self, Child, Command, Stdio},
    sync::mpsc::channel,
    thread,
};

use plonk_core::{Ask, Prompt, find_program, quietly};
use serde::Deserialize;

use super::{
    config::{CLAUDE_MODELS, DEFAULT_MODEL, ERROR_EXCERPT, TIMEOUT},
    error::ModelError,
    provider::{Provider, Wire},
    wire::{ClaudeLine, Reply},
};

const CLAUDE: [&str; 16] = [
    "-p",
    "--input-format",
    "stream-json",
    "--output-format",
    "stream-json",
    "--include-partial-messages",
    "--verbose",
    "--no-session-persistence",
    "--strict-mcp-config",
    "--disable-slash-commands",
    "--tools",
    "",
    "--setting-sources",
    "",
    "--system-prompt",
    "Answer with commands only, as the user message explains.",
];

const CODEX: [&str; 13] = [
    "exec",
    "--json",
    "--ephemeral",
    "--skip-git-repo-check",
    "--ignore-user-config",
    "--ignore-rules",
    "--disable",
    "shell_tool",
    "-s",
    "read-only",
    "-c",
    "model_reasoning_effort=low",
    "-i",
];

#[derive(Deserialize)]
struct ClaudeSaid<'a> {
    #[serde(borrow, default)]
    event: Option<Reply<'a>>,
    #[serde(default)]
    is_error: bool,
    #[serde(borrow, default)]
    result: Option<Cow<'a, str>>,
}

#[derive(Deserialize)]
struct CodexSaid<'a> {
    r#type: &'a str,
    #[serde(borrow, default)]
    item: Option<Item<'a>>,
    #[serde(borrow, default)]
    error: Option<Trouble<'a>>,
    #[serde(borrow, default)]
    message: Option<Cow<'a, str>>,
}

#[derive(Deserialize)]
struct Item<'a> {
    r#type: &'a str,
    #[serde(borrow, default)]
    text: Cow<'a, str>,
}

#[derive(Deserialize)]
struct Trouble<'a> {
    #[serde(borrow)]
    message: Cow<'a, str>,
}

#[derive(Deserialize)]
struct Catalog<'a> {
    #[serde(borrow)]
    models: Vec<Listed<'a>>,
}

#[derive(Deserialize)]
struct Listed<'a> {
    #[serde(borrow)]
    slug: Cow<'a, str>,
    #[serde(borrow, default)]
    visibility: Cow<'a, str>,
}

struct Picture(PathBuf);

impl Picture {
    fn keep(jpeg: &[u8]) -> Result<Self, ModelError> {
        let path = env::temp_dir().join(format!("plonk-screen-{}.jpg", process::id()));
        fs::write(&path, jpeg)?;
        Ok(Self(path))
    }
}

impl Drop for Picture {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn start(provider: &Provider<'_>) -> Result<Command, ModelError> {
    let program =
        find_program(provider.base).ok_or_else(|| ModelError::NoTool(provider.base.into()))?;
    let mut command = quietly(&program);
    command.current_dir(env::temp_dir());
    Ok(command)
}

fn end(child: &mut Child) {
    if cfg!(target_os = "windows") {
        let _ = quietly(Path::new("taskkill"))
            .args(["/T", "/F", "/PID"])
            .arg(child.id().to_string())
            .output();
    }
    let _ = child.kill();
}

fn converse(
    mut command: Command,
    write: impl FnOnce(&mut dyn Write) -> Result<(), ModelError>,
    each: &mut dyn FnMut(&str) -> Result<(), ModelError>,
) -> Result<(), ModelError> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let (stdin, stdout, stderr) = (child.stdin.take(), child.stdout.take(), child.stderr.take());
    let (over, waits) = channel::<()>();
    let (said, why) = thread::scope(|scope| {
        let guarded = &mut child;
        scope.spawn(move || {
            if waits.recv_timeout(TIMEOUT) == Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
                end(guarded);
            }
        });
        let why = scope.spawn(move || {
            let mut why = String::new();
            if let Some(mut stderr) = stderr {
                let _ = stderr.read_to_string(&mut why);
            }
            why
        });
        let said = (|| {
            if let Some(mut stdin) = stdin {
                write(&mut stdin)?;
            }
            stdout
                .map(BufReader::new)
                .into_iter()
                .flat_map(BufRead::lines)
                .try_for_each(|line| each(&line?))
        })();
        drop(over);
        (said, why.join().unwrap_or_default())
    });
    let status = child.wait()?;
    said?;
    if status.success() {
        return Ok(());
    }
    let start = why.len().saturating_sub(ERROR_EXCERPT as usize);
    let tail = (start..why.len())
        .find(|&at| why.is_char_boundary(at))
        .map_or("", |at| why[at..].trim());
    Err(ModelError::Refused(if tail.is_empty() {
        status.to_string()
    } else {
        tail.into()
    }))
}

fn heard_claude(
    line: &str,
    reply: &mut String,
    heard: &mut dyn FnMut(&str),
) -> Result<(), ModelError> {
    let said: ClaudeSaid<'_> = serde_json::from_str(line)?;
    if said.is_error {
        return Err(ModelError::Refused(
            said.result.unwrap_or_default().into_owned(),
        ));
    }
    if let Some(piece) = said.event {
        let before = reply.len();
        reply.extend(piece.text());
        if reply.len() > before {
            heard(reply);
        }
    }
    Ok(())
}

fn heard_codex(
    line: &str,
    reply: &mut String,
    heard: &mut dyn FnMut(&str),
) -> Result<(), ModelError> {
    let Ok(said) = serde_json::from_str::<CodexSaid<'_>>(line) else {
        return Ok(());
    };
    if said.r#type == "turn.failed" {
        let why = said.error.map(|error| error.message).or(said.message);
        return Err(ModelError::Refused(why.unwrap_or_default().into_owned()));
    }
    if let Some(item) = said.item.filter(|item| item.r#type == "agent_message") {
        if !reply.is_empty() {
            reply.push('\n');
        }
        reply.push_str(&item.text);
        heard(reply);
    }
    Ok(())
}

pub fn ask(
    provider: &Provider<'_>,
    model: &str,
    ask: &Ask<'_>,
    reply: &mut String,
    heard: &mut dyn FnMut(&str),
) -> Result<(), ModelError> {
    let mut command = start(provider)?;
    let chosen = [model].into_iter().filter(|model| *model != DEFAULT_MODEL);
    if provider.wire == Wire::ClaudeCode {
        command.args(CLAUDE);
        chosen.for_each(|model| {
            command.args(["--model", model]);
        });
        let write = |to: &mut dyn Write| {
            serde_json::to_writer(&mut *to, &ClaudeLine::new(ask))?;
            Ok(to.write_all(b"\n")?)
        };
        return converse(command, write, &mut |line| heard_claude(line, reply, heard));
    }
    let picture = Picture::keep(ask.shot.jpeg)?;
    command.args(CODEX).arg(&picture.0);
    chosen.for_each(|model| {
        command.args(["-m", model]);
    });
    command.arg("-");
    let write = |to: &mut dyn Write| Ok(write!(to, "{}", Prompt(ask))?);
    converse(command, write, &mut |line| heard_codex(line, reply, heard))
}

pub fn models(provider: &Provider<'_>, each: &mut dyn FnMut(&str)) -> Result<(), ModelError> {
    let mut command = start(provider)?;
    if provider.wire == Wire::ClaudeCode {
        CLAUDE_MODELS.into_iter().for_each(each);
        return Ok(());
    }
    let output = command.args(["debug", "models"]).output()?;
    let text = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str::<Catalog<'_>>(&text)?
        .models
        .iter()
        .filter(|model| model.visibility == "list")
        .for_each(|model| each(&model.slug));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{ModelError, heard_claude, heard_codex};

    #[test]
    fn claude_code_is_heard_piece_by_piece() {
        let (mut reply, mut count) = (String::new(), 0);
        for line in [
            r#"{"type":"system","subtype":"init","tools":[]}"#,
            r#"{"type":"stream_event","event":{"type":"message_start","message":{"content":[]}}}"#,
            r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"click 1"}}}"#,
            r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":" 2"}}}"#,
            r#"{"type":"assistant","message":{"content":[{"type":"text","text":"click 1 2"}]}}"#,
            r#"{"type":"result","is_error":false,"result":"click 1 2"}"#,
        ] {
            assert!(heard_claude(line, &mut reply, &mut |_| count += 1).is_ok());
        }

        assert_eq!((reply.as_str(), count), ("click 1 2", 2));
        assert!(matches!(
            heard_claude(
                r#"{"type":"result","is_error":true,"result":"Please run /login"}"#,
                &mut reply,
                &mut |_| ()
            ),
            Err(ModelError::Refused(why)) if why == "Please run /login"
        ));
    }

    #[test]
    fn codex_gives_its_message_or_says_why_not() {
        let mut reply = String::new();
        for line in [
            r#"{"type":"thread.started","thread_id":"x"}"#,
            r#"{"type":"item.completed","item":{"id":"0","type":"reasoning","text":"hm"}}"#,
            r#"{"type":"item.completed","item":{"id":"1","type":"agent_message","text":"done ok"}}"#,
        ] {
            assert!(heard_codex(line, &mut reply, &mut |_| ()).is_ok());
        }

        assert_eq!(reply, "done ok");
        assert!(matches!(
            heard_codex(
                r#"{"type":"turn.failed","error":{"message":"usage limit"}}"#,
                &mut reply,
                &mut |_| ()
            ),
            Err(ModelError::Refused(why)) if why == "usage limit"
        ));
    }
}
