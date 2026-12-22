#![expect(
    clippy::expect_used,
    reason = "a test that cannot set up its server must stop"
)]

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    thread::{self, JoinHandle},
};

use plonk_core::{Ask, Brain, Shot, System};
use plonk_model::{Model, Provider, Route, Wire};

const ASK: Ask<'static> = Ask {
    system: System { os: "Linux" },
    goal: "open the settings",
    log: "",
    memory: "",
    shot: Shot {
        jpeg: b"jpg",
        width: 4,
        height: 2,
        outline: "",
    },
};

fn serve(replies: &'static [(&'static str, &'static str)]) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port on this computer");
    let base = format!(
        "http://{}/v1",
        listener.local_addr().expect("a bound address")
    );
    let server = thread::spawn(move || {
        replies
            .iter()
            .map(|(status, body)| {
                let (stream, _) = listener.accept().expect("a connection from the client");
                let mut reader = BufReader::new(stream);
                let mut head = String::new();
                while reader.read_line(&mut head).expect("a request line") > 2 {}
                let length = head
                    .lines()
                    .find_map(|line| line.to_ascii_lowercase().strip_prefix("content-length:")?.trim().parse().ok())
                    .unwrap_or(0);
                let mut body_in = vec![0; length];
                reader.read_exact(&mut body_in).expect("the request body");
                write!(
                    reader.get_mut(),
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                )
                .expect("the reply to be written");
                head + &String::from_utf8_lossy(&body_in)
            })
            .collect()
    });
    (base, server)
}

fn route<'a>(wire: Wire, base: &'a str, model: &'a str) -> Route<'a> {
    Route {
        provider: Provider {
            id: "local",
            wire,
            base,
            key_env: "",
            model,
        },
        model,
        key: Some("secret"),
    }
}

#[test]
fn an_openai_exchange_sends_the_key_and_reads_the_commands() {
    let (base, server) = serve(&[(
        "200 OK",
        r#"{"choices":[{"message":{"role":"assistant","content":"click 10 20\ndone"}}]}"#,
    )]);
    let mut reply = String::new();

    let planned =
        Model::new([route(Wire::OpenAi, &base, "vision-1")]).plan(&ASK, &mut reply, &mut |_| ());

    let requests = server.join().expect("the server thread");
    assert!(planned.is_ok());
    assert_eq!(reply, "click 10 20\ndone");
    assert!(requests[0].starts_with("POST /v1/chat/completions "));
    assert!(
        requests[0]
            .to_ascii_lowercase()
            .contains("authorization: bearer secret")
    );
    assert!(requests[0].contains(r#""model":"vision-1""#));
    assert!(requests[0].contains("data:image/jpeg;base64,anBn"));
}

#[test]
fn an_anthropic_exchange_uses_its_own_path_and_headers() {
    let (base, server) = serve(&[(
        "200 OK",
        r#"{"content":[{"type":"text","text":"done ok"}]}"#,
    )]);
    let mut reply = String::new();

    let planned =
        Model::new([route(Wire::Anthropic, &base, "claude")]).plan(&ASK, &mut reply, &mut |_| ());

    let requests = server.join().expect("the server thread");
    let head = requests[0].to_ascii_lowercase();
    assert!(planned.is_ok());
    assert_eq!(reply, "done ok");
    assert!(requests[0].starts_with("POST /v1/messages "));
    assert!(head.contains("x-api-key: secret") && head.contains("anthropic-version: 2023-06-01"));
}

#[test]
fn a_streamed_reply_is_heard_piece_by_piece_on_both_wires() {
    let (base, server) = serve(&[
        (
            "200 OK",
            "data: {\"choices\":[{\"delta\":{\"content\":\"click 1\"}}]}\n\n\
             data: {\"choices\":[{\"delta\":{\"content\":\" 2\"}}]}\n\n\
             data: [DONE]\n\n",
        ),
        (
            "200 OK",
            "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"content\":[]}}\n\n\
             event: content_block_delta\n\
             data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"done\"}}\n\n\
             event: content_block_delta\n\
             data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\" ok\"}}\n\n\
             event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n",
        ),
    ]);
    let (mut reply, mut heard) = (String::new(), Vec::new());

    let openai =
        Model::new([route(Wire::OpenAi, &base, "m")]).plan(&ASK, &mut reply, &mut |so_far| {
            heard.push(so_far.to_owned());
        });
    let anthropic =
        Model::new([route(Wire::Anthropic, &base, "m")]).plan(&ASK, &mut reply, &mut |so_far| {
            heard.push(so_far.to_owned());
        });

    let requests = server.join().expect("the server thread");
    assert!(openai.is_ok() && anthropic.is_ok());
    assert!(
        requests
            .iter()
            .all(|request| request.contains(r#""stream":true"#))
    );
    assert_eq!(
        heard,
        ["click 1", "click 1 2", "", "done", "done ok", "done ok"]
    );
}

#[test]
fn a_refusal_in_the_middle_of_a_stream_is_a_failure() {
    let (base, server) = serve(&[(
        "200 OK",
        "data: {\"type\":\"error\",\"error\":{\"message\":\"overloaded\"}}\n\n",
    )]);

    let planned = Model::new([route(Wire::Anthropic, &base, "m")]).plan(
        &ASK,
        &mut String::new(),
        &mut |_| (),
    );

    server.join().expect("the server thread");
    assert!(planned.is_err_and(|fault| {
        std::error::Error::source(&fault)
            .is_some_and(|cause| cause.to_string().contains("overloaded"))
    }));
}

#[test]
fn a_failed_main_model_falls_back_to_the_next() {
    let (base, server) = serve(&[
        (
            "500 Internal Server Error",
            r#"{"error":{"message":"overloaded"}}"#,
        ),
        (
            "200 OK",
            r#"{"choices":[{"message":{"content":"done from backup"}}]}"#,
        ),
    ]);
    let mut reply = String::new();

    let planned = Model::new([
        route(Wire::OpenAi, &base, "main"),
        route(Wire::OpenAi, &base, "backup"),
    ])
    .plan(&ASK, &mut reply, &mut |_| ());

    let requests = server.join().expect("the server thread");
    assert!(planned.is_ok());
    assert_eq!(reply, "done from backup");
    assert!(
        requests[0].contains(r#""model":"main""#) && requests[1].contains(r#""model":"backup""#)
    );
}

#[test]
fn an_error_status_is_reported_with_the_start_of_its_body() {
    let (base, server) = serve(&[("401 Unauthorized", r#"{"error":{"message":"bad key"}}"#)]);

    let planned =
        Model::new([route(Wire::OpenAi, &base, "m")]).plan(&ASK, &mut String::new(), &mut |_| ());

    server.join().expect("the server thread");
    let message = planned.err().map(|fault| {
        std::iter::successors(std::error::Error::source(&fault), |cause| cause.source())
            .map(ToString::to_string)
            .collect::<String>()
    });
    assert!(message.is_some_and(|text| text.contains("refused the key")));
}

#[test]
fn a_released_opencode_is_asked_in_a_session_that_is_removed() {
    let (base, server) = serve(&[
        ("200 OK", r#"{"id":"ses_1","title":"plonk"}"#),
        ("400 Bad Request", r#"{"message":"no image input"}"#),
        (
            "200 OK",
            r#"{"info":{"id":"m"},"parts":[{"type":"text","text":"click 1 2\ndone"}]}"#,
        ),
        ("200 OK", "true"),
    ]);
    let mut reply = String::new();

    let planned = Model::new([route(Wire::OpenCode, &base, "groq/llama")]).plan(
        &ASK,
        &mut reply,
        &mut |_| (),
    );

    let requests = server.join().expect("the server thread");
    assert!(planned.is_ok());
    assert_eq!(reply, "click 1 2\ndone");
    assert!(requests[0].starts_with("POST /v1/session "));
    assert!(requests[0].contains("Basic b3BlbmNvZGU6c2VjcmV0"));
    assert!(requests[1].starts_with("POST /v1/session/ses_1/message "));
    assert!(requests[1].contains("data:image/jpeg;base64,anBn"));
    assert!(requests[1].contains(r#""model":{"providerID":"groq","modelID":"llama"}"#));
    assert!(!requests[2].contains("data:image"));
    assert!(requests[3].starts_with("DELETE /v1/session/ses_1 "));
}

#[test]
fn a_reply_that_cannot_be_fetched_is_not_asked_again_without_the_picture() {
    let (base, server) = serve(&[
        ("405 Method Not Allowed", ""),
        ("200 OK", r#"{"data":{"id":"ses_3"}}"#),
        ("200 OK", r#"{"data":{"id":"msg_1","type":"user"}}"#),
        ("204 No Content", ""),
        ("503 Service Unavailable", r#"{"message":"busy"}"#),
        ("204 No Content", ""),
    ]);
    let mut reply = String::new();

    let planned =
        Model::new([route(Wire::OpenCode, &base, "default")]).plan(&ASK, &mut reply, &mut |_| ());

    let requests = server.join().expect("the server thread");
    assert!(planned.is_err());
    assert!(requests[4].starts_with("GET /v1/api/session/ses_3/message"));
    assert!(requests[5].starts_with("DELETE /v1/api/session/ses_3 "));
}

#[test]
fn a_newer_opencode_is_asked_in_its_own_words() {
    let (base, server) = serve(&[
        ("405 Method Not Allowed", ""),
        ("200 OK", r#"{"data":{"id":"ses_2"}}"#),
        ("200 OK", r#"{"data":{"id":"msg_1","type":"user"}}"#),
        ("204 No Content", ""),
        (
            "200 OK",
            r#"{"data":[{"type":"assistant","content":[{"type":"reasoning","text":"hm"},{"type":"text","text":"done"}]}]}"#,
        ),
        ("204 No Content", ""),
    ]);
    let mut reply = String::new();

    let planned =
        Model::new([route(Wire::OpenCode, &base, "default")]).plan(&ASK, &mut reply, &mut |_| ());

    let requests = server.join().expect("the server thread");
    assert!(planned.is_ok());
    assert_eq!(reply, "done");
    assert!(requests[2].starts_with("POST /v1/api/session/ses_2/prompt "));
    assert!(requests[2].contains(r#"{"text":"#));
    assert!(requests[3].starts_with("POST /v1/api/experimental/session/ses_2/wait "));
    assert!(
        requests[4]
            .starts_with("GET /v1/api/session/ses_2/message?type=assistant&order=desc&limit=1 ")
    );
    assert!(requests[5].starts_with("DELETE /v1/api/session/ses_2 "));
}
