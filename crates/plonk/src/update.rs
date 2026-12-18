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
    signal::{Signal, clip},
};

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

fn prepare(home: &Path, out: &UnboundedSender<Signal>) -> Option<()> {
    let config = settings::read(home, SETTINGS_FILE).ok()?;
    if !Settings::parse(&config, home).ok()?.update {
        return None;
    }
    let found = text(RELEASES).ok()?;
    let release: Release<'_> = serde_json::from_str(&found).ok()?;
    if !is_newer(release.tag_name) {
        return None;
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
            url: url(&|name| name.ends_with(ENDING))?,
            sums: Some(url(&|name| name == SUMS_FILE)?),
        };
        fetch(source, &to, &mut |_| ()).ok()?;
    }
    out.unbounded_send(Signal::Update(clip(version))).ok()
}

pub fn work(home: &Path, quit: &Receiver<()>, out: &UnboundedSender<Signal>) {
    loop {
        let _ = prepare(home, out);
        if quit.recv_timeout(CHECK_EVERY) != Err(RecvTimeoutError::Timeout) {
            return;
        }
    }
}

pub fn install(home: &Path, version: &str) -> io::Result<()> {
    let new = place(home, version);
    if cfg!(target_os = "windows") {
        return Command::new(new).spawn().map(drop);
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
