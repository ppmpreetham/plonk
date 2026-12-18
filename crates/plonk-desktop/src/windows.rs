#[cfg(target_os = "windows")]
use std::thread::sleep;
#[cfg(not(target_os = "windows"))]
use std::{io, process::Command};

use enigo::Enigo;
#[cfg(target_os = "windows")]
use enigo::{Direction, Key, Keyboard};
#[cfg(target_os = "windows")]
use winsafe::{EnumWindows, HWND, co::SW};

#[cfg(target_os = "windows")]
use super::config::{FOCUS_TRIES, GESTURE_PAUSE};
use super::error::DeskError;

#[cfg(target_os = "windows")]
fn is_named(window: &HWND, wanted: &str) -> bool {
    window
        .GetWindowText()
        .is_ok_and(|title| title.to_lowercase().contains(wanted))
}

#[cfg(target_os = "windows")]
fn comes_front(wanted: &str) -> bool {
    (0..FOCUS_TRIES).any(|_| {
        let there = HWND::GetForegroundWindow().is_some_and(|front| is_named(&front, wanted));
        if !there {
            sleep(GESTURE_PAUSE);
        }
        there
    })
}

#[cfg(target_os = "windows")]
fn find(title: &str) -> Result<HWND, DeskError> {
    let wanted = title.to_lowercase();
    let mut found = None;
    EnumWindows(|window| {
        let fits = window.IsWindowVisible() && is_named(&window, &wanted);
        if fits {
            found = Some(window);
        }
        !fits
    })
    .ok();
    found.ok_or_else(|| DeskError::NoWindow(title.into()))
}

#[cfg(target_os = "windows")]
pub fn focus(title: &str, keys: &mut Enigo) -> Result<(), DeskError> {
    let window = find(title)?;
    if window.IsIconic() {
        window.ShowWindow(SW::RESTORE);
    }
    let wanted = title.to_lowercase();
    if window.SetForegroundWindow() && comes_front(&wanted) {
        return Ok(());
    }
    keys.key(Key::Alt, Direction::Press)?;
    window.SetForegroundWindow();
    keys.key(Key::Alt, Direction::Release)?;
    comes_front(&wanted)
        .then_some(())
        .ok_or_else(|| DeskError::NoFocus(title.into()))
}

#[cfg(target_os = "windows")]
pub fn minimize(title: &str) -> Result<(), DeskError> {
    find(title)?.ShowWindow(SW::MINIMIZE);
    Ok(())
}

#[cfg(target_os = "macos")]
const RAISE: &str = r#"on run {wanted}
tell application "System Events"
repeat with p in (processes whose visible is true)
if (name of p contains wanted) then
set frontmost of p to true
return
end if
repeat with w in windows of p
if (name of w contains wanted) then
perform action "AXRaise" of w
set frontmost of p to true
return
end if
end repeat
end repeat
end tell
error "no such window"
end run"#;

#[cfg(target_os = "macos")]
const LOWER: &str = r#"on run {wanted}
tell application "System Events"
repeat with p in (processes whose visible is true)
repeat with w in windows of p
if (name of p contains wanted) or (name of w contains wanted) then
set value of attribute "AXMinimized" of w to true
return
end if
end repeat
end repeat
end tell
error "no such window"
end run"#;

#[cfg(not(target_os = "windows"))]
fn tell(title: &str, program: &str, args: &[&str]) -> Result<(), DeskError> {
    let output = Command::new(program).args(args).output();
    match output {
        Ok(output) if output.status.success() => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Err(DeskError::NoTool(program.into()))
        }
        _ => Err(DeskError::NoWindow(title.into())),
    }
}

#[cfg(target_os = "macos")]
pub fn focus(title: &str, _: &mut Enigo) -> Result<(), DeskError> {
    tell(title, "osascript", &["-e", RAISE, title])
}

#[cfg(target_os = "macos")]
pub fn minimize(title: &str) -> Result<(), DeskError> {
    tell(title, "osascript", &["-e", LOWER, title])
}

#[cfg(target_os = "linux")]
pub fn focus(title: &str, _: &mut Enigo) -> Result<(), DeskError> {
    tell(title, "wmctrl", &["-a", title])
}

#[cfg(target_os = "linux")]
pub fn minimize(title: &str) -> Result<(), DeskError> {
    tell(
        title,
        "xdotool",
        &["search", "--onlyvisible", "--name", title, "windowminimize"],
    )
}
