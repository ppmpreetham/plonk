#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

#[cfg(target_os = "windows")]
const NO_WINDOW: u32 = 0x0800_0000;

const ENDINGS: &[&str] = if cfg!(target_os = "windows") {
    &[".exe", ".cmd"]
} else {
    &[""]
};

const PLACES: [&str; 4] = [
    ".local/bin",
    ".t3/bin",
    "AppData/Roaming/npm",
    ".npm-global/bin",
];

const SHARED: [&str; 2] = ["/opt/homebrew/bin", "/usr/local/bin"];

#[must_use]
pub fn find_program(name: &str) -> Option<PathBuf> {
    let home = env::home_dir();
    let paths = env::var_os("PATH").unwrap_or_default();
    env::split_paths(&paths)
        .chain(
            PLACES
                .iter()
                .filter_map(|place| Some(home.as_ref()?.join(place))),
        )
        .chain(SHARED.iter().map(PathBuf::from))
        .flat_map(|folder| {
            ENDINGS
                .iter()
                .map(move |ending| folder.join(format!("{name}{ending}")))
        })
        .find(|file| file.is_file())
}

#[must_use]
pub fn quietly(program: &Path) -> Command {
    #[cfg_attr(
        not(target_os = "windows"),
        expect(unused_mut, reason = "set on Windows")
    )]
    let mut command = Command::new(program);
    #[cfg(target_os = "windows")]
    command.creation_flags(NO_WINDOW);
    command
}
