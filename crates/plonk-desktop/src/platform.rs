#[cfg(target_os = "linux")]
use std::{env, fs, path::PathBuf};
#[cfg(target_os = "windows")]
use std::{io::Error, os::windows::process::CommandExt};
use std::{io::Result, process::Command};

use arboard::Set;
#[cfg(target_os = "linux")]
use arboard::SetExtLinux;
#[cfg(target_os = "windows")]
use arboard::SetExtWindows;
use enigo::Key;

pub const OS: &str = if cfg!(target_os = "macos") {
    "macOS"
} else if cfg!(target_os = "windows") {
    "Windows"
} else {
    "Linux"
};

pub const PRIMARY: Key = if cfg!(target_os = "macos") {
    Key::Meta
} else {
    Key::Control
};

#[cfg(any(target_os = "windows", target_os = "linux"))]
pub fn unlisted(set: Set<'_>) -> Set<'_> {
    set.exclude_from_history()
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub const fn unlisted(set: Set<'_>) -> Set<'_> {
    set
}

#[cfg(target_os = "windows")]
const NO_WINDOW: u32 = 0x0800_0000;

#[cfg(target_os = "windows")]
pub fn list_apps() -> Result<String> {
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "[Console]::OutputEncoding=[Text.Encoding]::UTF8; \
             Get-StartApps | ForEach-Object { $_.Name + \"`t\" + $_.AppID }",
        ])
        .creation_flags(NO_WINDOW)
        .output()?;
    String::from_utf8(output.stdout).map_err(Error::other)
}

#[cfg(target_os = "windows")]
pub fn start_app(id: &str) -> Result<()> {
    Command::new("explorer")
        .arg(format!("shell:AppsFolder\\{id}"))
        .spawn()
        .map(drop)
}

#[cfg(target_os = "macos")]
pub fn list_apps() -> Result<String> {
    let output = Command::new("mdfind")
        .arg("kMDItemContentType == 'com.apple.application-bundle'")
        .output()?;
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|path| {
            let name = path.rsplit('/').next()?.strip_suffix(".app")?;
            Some(format!("{name}\t{path}\n"))
        })
        .collect())
}

#[cfg(target_os = "macos")]
pub fn start_app(id: &str) -> Result<()> {
    Command::new("open").arg("-a").arg(id).spawn().map(drop)
}

#[cfg(target_os = "linux")]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the same signature as on Windows and macOS, where listing apps can fail"
)]
pub fn list_apps() -> Result<String> {
    let user = env::home_dir().map(|home| home.join(".local/share"));
    let shared = env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    Ok(shared
        .split(':')
        .map(PathBuf::from)
        .chain(user)
        .filter_map(|folder| fs::read_dir(folder.join("applications")).ok())
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let text = fs::read_to_string(entry.path()).ok()?;
            let name = text.lines().find_map(|line| line.strip_prefix("Name="))?;
            let id = entry.file_name();
            Some(format!("{name}\t{}\n", id.to_str()?))
        })
        .collect())
}

#[cfg(target_os = "linux")]
pub fn start_app(id: &str) -> Result<()> {
    Command::new("gtk-launch").arg(id).spawn().map(drop)
}
