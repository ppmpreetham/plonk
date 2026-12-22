use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::{Receiver, RecvTimeoutError},
};

use futures::channel::mpsc::UnboundedSender;
use plonk_fetch::{Source, fetch, text};
use serde::Deserialize;

use super::{
    config::{CHECK_EVERY, RELEASES, SETTINGS_FILE, SUMS_FILE, UPDATES_FOLDER, VERSION},
    settings::{self, Settings},
    signal::{Line, Signal, clip},
};

const UNREACHABLE: &str = "could not reach GitHub to check for updates";
const UNREADABLE: &str = "GitHub sent an update answer plonk cannot read";
const NO_DOWNLOAD: &str = "the new version has no download for this computer";
const DOWNLOAD_FAILED: &str = "the update could not be downloaded";

const QUIET_INSTALL: [&str; 2] = ["/S", "/R"];

const ENDING: &str = if cfg!(target_os = "windows") {
    "-setup.exe"
} else if cfg!(target_os = "macos") {
    ".dmg"
} else {
    ".AppImage"
};

#[derive(Deserialize)]
struct Release<'a> {
    tag_name: &'a str,
    #[serde(borrow)]
    assets: Vec<Asset<'a>>,
}

#[derive(Deserialize)]
struct Asset<'a> {
    name: &'a str,
    browser_download_url: &'a str,
}

fn parts(version: &str) -> Option<[u32; 3]> {
    let mut numbers = version
        .trim_start_matches('v')
        .splitn(3, '.')
        .map(str::parse);
    Some([
        numbers.next()?.ok()?,
        numbers.next()?.ok()?,
        numbers.next()?.ok()?,
    ])
}

fn is_newer(tag: &str) -> bool {
    parts(tag)
        .zip(parts(VERSION))
        .is_some_and(|(theirs, ours)| theirs > ours)
}

fn place(home: &Path, version: &str) -> PathBuf {
    home.join(UPDATES_FOLDER)
        .join(format!("plonk-{version}{ENDING}"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wake {
    Check,
}

fn wanted(home: &Path) -> bool {
    settings::read(home, SETTINGS_FILE)
        .ok()
        .and_then(|config| {
            Settings::parse(&config, home)
                .ok()
                .map(|settings| settings.update)
        })
        .unwrap_or(false)
}

fn prepare(home: &Path, asked: bool) -> Result<Option<Line>, &'static str> {
    if !asked && !wanted(home) {
        return Ok(None);
    }
    let found = text(RELEASES).map_err(|_| UNREACHABLE)?;
    let release: Release<'_> = serde_json::from_str(&found).map_err(|_| UNREADABLE)?;
    if !is_newer(release.tag_name) {
        return Ok(None);
    }
    let url = |fits: &dyn Fn(&str) -> bool| {
        release
            .assets
            .iter()
            .find(|asset| fits(asset.name))
            .map(|asset| asset.browser_download_url)
    };
    let version = release.tag_name.trim_start_matches('v');
    let to = place(home, version);
    if !to.is_file() {
        let source = Source {
            url: url(&|name| name.ends_with(ENDING)).ok_or(NO_DOWNLOAD)?,
            sums: Some(url(&|name| name == SUMS_FILE).ok_or(NO_DOWNLOAD)?),
        };
        fetch(source, &to, &mut |_| ()).map_err(|_| DOWNLOAD_FAILED)?;
    }
    Ok(Some(clip(version)))
}

pub fn work(home: &Path, wake: &Receiver<Wake>, out: &UnboundedSender<Signal>) {
    let mut asked = false;
    loop {
        let signal = match prepare(home, asked) {
            Ok(Some(version)) => Some(Signal::Update(version)),
            Ok(None) if asked => Some(Signal::Latest),
            Err(why) if asked => Some(Signal::UpdateFailed(clip(why))),
            Ok(None) | Err(_) => None,
        };
        if let Some(signal) = signal {
            let _ = out.unbounded_send(signal);
        }
        asked = match wake.recv_timeout(CHECK_EVERY) {
            Ok(Wake::Check) => true,
            Err(RecvTimeoutError::Timeout) => false,
            Err(RecvTimeoutError::Disconnected) => return,
        };
    }
}

pub fn install(home: &Path, version: &str) -> io::Result<()> {
    let new = place(home, version);
    if cfg!(target_os = "windows") {
        return Command::new(new).args(QUIET_INSTALL).spawn().map(drop);
    }
    if cfg!(target_os = "macos") {
        return Command::new("open").arg(new).spawn().map(drop);
    }
    let Some(own) = env::var_os("APPIMAGE").map(PathBuf::from) else {
        let folder = home.join(UPDATES_FOLDER);
        return Command::new("xdg-open").arg(folder).spawn().map(drop);
    };
    let next = own.with_extension("new");
    fs::copy(&new, &next)?;
    fs::set_permissions(&next, fs::metadata(&own)?.permissions())?;
    fs::rename(&next, &own)?;
    Command::new(own).spawn().map(drop)
}

#[cfg(test)]
mod tests {
    use super::{is_newer, parts};

    #[test]
    fn versions_are_compared_by_number() {
        assert_eq!(parts("v1.10.2"), Some([1, 10, 2]));
        assert!(is_newer("v99.0.0"));
        assert!(!is_newer("v0.0.9"));
        assert!(!is_newer(super::VERSION));
        assert!(!is_newer("nightly"));
    }
}
