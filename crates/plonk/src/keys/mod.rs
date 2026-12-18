#[cfg(target_os = "linux")]
mod portal;

use std::sync::atomic::{AtomicU32, Ordering};

use futures::channel::mpsc::UnboundedSender;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, hotkey::HotKey};

use super::signal::{Key, Signal};

const TAKEN: &str = "Another program holds that hotkey.";

static TALK: AtomicU32 = AtomicU32::new(0);

#[derive(Default)]
pub struct Shortcuts {
    manager: Option<GlobalHotKeyManager>,
    held: Option<[HotKey; 2]>,
}

#[cfg(target_os = "linux")]
fn has_portal() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some()
}

impl Shortcuts {
    pub fn listen(
        triggers: [&str; 2],
        out: UnboundedSender<Signal>,
    ) -> (Self, Result<(), &'static str>) {
        let mut shortcuts = Self::default();
        #[cfg(target_os = "linux")]
        if has_portal() {
            return (shortcuts, portal::listen(triggers, out).map_err(|_| TAKEN));
        }
        GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
            let key = if event.id() == TALK.load(Ordering::Relaxed) {
                Key::Talk
            } else {
                Key::Ask
            };
            let down = event.state() == HotKeyState::Pressed;
            let _ = out.unbounded_send(Signal::Hotkey(key, down));
        }));
        shortcuts.manager = GlobalHotKeyManager::new().ok();
        let held = shortcuts.hold(triggers);
        (shortcuts, held)
    }

    pub fn hold(&mut self, triggers: [&str; 2]) -> Result<(), &'static str> {
        #[cfg(target_os = "linux")]
        if has_portal() {
            return Ok(());
        }
        let [Some(talk), Some(ask)] = triggers.map(|trigger| trigger.parse::<HotKey>().ok()) else {
            return Err(TAKEN);
        };
        let manager = self.manager.as_ref().ok_or(TAKEN)?;
        if self.held == Some([talk, ask]) {
            return Ok(());
        }
        let old = self.held.take();
        if let Some(old) = old {
            let _ = manager.unregister_all(&old);
        }
        let taken = manager.register_all(&[talk, ask]).is_err();
        let now = if taken {
            let _ = manager.unregister_all(&[talk, ask]);
            old.filter(|old| manager.register_all(old).is_ok())
        } else {
            Some([talk, ask])
        };
        if let Some([talk, _]) = now {
            TALK.store(talk.id(), Ordering::Relaxed);
        }
        self.held = now;
        if taken { Err(TAKEN) } else { Ok(()) }
    }
}

#[cfg(test)]
mod tests {
    use global_hotkey::{GlobalHotKeyManager, hotkey::HotKey};

    use super::Shortcuts;

    #[test]
    #[ignore = "takes real hotkeys of this computer"]
    fn new_hotkeys_replace_the_old_ones_at_once() {
        let mut shortcuts = Shortcuts {
            manager: GlobalHotKeyManager::new().ok(),
            held: None,
        };
        let other = GlobalHotKeyManager::new().ok();
        let free = |keys: &str| {
            keys.parse::<HotKey>().is_ok_and(|key| {
                other.as_ref().is_some_and(|other| {
                    other.register(key).is_ok() && other.unregister(key).is_ok()
                })
            })
        };

        assert!(shortcuts.hold(["ctrl+alt+f6", "ctrl+alt+f7"]).is_ok());
        assert!(!free("ctrl+alt+f6"));
        assert!(shortcuts.hold(["ctrl+alt+f10", "ctrl+alt+f7"]).is_ok());
        assert!(free("ctrl+alt+f6") && !free("ctrl+alt+f10"));
        assert!(shortcuts.hold(["ctrl+alt+f10", "ctrl+alt+f10"]).is_err());
        assert!(!free("ctrl+alt+f7") && !free("ctrl+alt+f10"));
    }
}
