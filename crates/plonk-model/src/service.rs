use std::{
    borrow::Cow,
    env, fs,
    net::{TcpStream, ToSocketAddrs},
    path::PathBuf,
};

use serde::Deserialize;

use super::{
    config::{KNOCK_TIMEOUT, SERVICE_FILE},
    provider::{Provider, Wire},
    t3,
};

#[derive(Deserialize)]
struct Service<'a> {
    #[serde(borrow)]
    url: Cow<'a, str>,
    #[serde(borrow, default)]
    password: Cow<'a, str>,
}

pub struct Place<'a> {
    pub base: Cow<'a, str>,
    pub key: Option<Cow<'a, str>>,
}

fn read(text: &str) -> Option<Place<'static>> {
    let service: Service<'_> = serde_json::from_str(text).ok()?;
    let base = service.url.trim_end_matches('/');
    let host = base.strip_prefix("http://")?.rsplit_once(':')?.0;
    ["127.0.0.1", "localhost", "[::1]"]
        .contains(&host)
        .then(|| Place {
            base: base.to_owned().into(),
            key: Some(service.password.as_ref())
                .filter(|password| !password.is_empty())
                .map(|password| password.to_owned().into()),
        })
}

pub fn answers(base: &str) -> bool {
    base.strip_prefix("http://")
        .and_then(|address| address.to_socket_addrs().ok())
        .is_some_and(|mut all| {
            all.any(|address| TcpStream::connect_timeout(&address, KNOCK_TIMEOUT).is_ok())
        })
}

fn file() -> Option<PathBuf> {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".local/state")))
        .map(|state| state.join(SERVICE_FILE))
}

pub fn locate<'a>(provider: &Provider<'a>, key: Option<&'a str>) -> Place<'a> {
    if provider.wire == Wire::T3 {
        return Place {
            base: t3::origin().map_or(Cow::Borrowed(provider.base), Cow::Owned),
            key: key.map(Cow::Borrowed),
        };
    }
    (provider.wire == Wire::OpenCode && provider.is_registered())
        .then(file)
        .flatten()
        .and_then(|file| read(&fs::read_to_string(file).ok()?))
        .filter(|place| answers(&place.base))
        .unwrap_or(Place {
            base: provider.base.into(),
            key: key.map(Cow::Borrowed),
        })
}

#[cfg(test)]
mod tests {
    use super::read;

    #[test]
    fn only_a_server_on_this_computer_is_taken_from_the_registration() {
        let place = read(r#"{"id":"a","url":"http://127.0.0.1:52180/","password":"pw","pid":4}"#);
        let found = place
            .as_ref()
            .map(|place| (&*place.base, place.key.as_deref()));

        assert_eq!(found, Some(("http://127.0.0.1:52180", Some("pw"))));
        assert!(read(r#"{"url":"http://evil.example:80","password":"pw"}"#).is_none());
        assert!(read(r#"{"url":"http://127.0.0.1.evil.example:80"}"#).is_none());
        assert!(read("{}").is_none());
    }
}
