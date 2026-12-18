#[cfg(target_os = "linux")]
mod linux;

#[cfg(not(target_os = "linux"))]
use arrayvec::ArrayVec;
#[cfg(not(target_os = "linux"))]
use futures::channel::mpsc::UnboundedSender;
#[cfg(not(target_os = "linux"))]
use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder,
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem},
};

#[cfg(target_os = "linux")]
pub use linux::Tray;

#[cfg(not(target_os = "linux"))]
use super::{
    config::{APP_NAME, TRAY, TRAY_ICON, TRAY_SIZE},
    signal::{Flags, Item, Signal},
};

#[cfg(not(target_os = "linux"))]
pub struct Tray {
    _icon: TrayIcon,
    checks: ArrayVec<(Item, CheckMenuItem), { TRAY.len() }>,
}

#[cfg(not(target_os = "linux"))]
impl Tray {
    pub fn new(flags: Flags, out: UnboundedSender<Signal>) -> Option<Self> {
        let menu = Menu::new();
        let mut checks = ArrayVec::new();
        TRAY.into_iter()
            .try_for_each(|(label, item)| {
                if let Some(on) = flags.of(item) {
                    let check = CheckMenuItem::with_id(label, label, true, on, None);
                    menu.append(&check)?;
                    checks.push((item, check));
                    Ok(())
                } else {
                    menu.append(&MenuItem::with_id(label, label, true, None))
                }
            })
            .ok()?;
        let choose: Box<dyn Fn(MenuEvent) + Send + Sync> = Box::new(move |event| {
            if let Some((_, item)) = TRAY.iter().find(|(label, _)| event.id().as_ref() == *label) {
                let _ = out.unbounded_send(Signal::Tray(*item));
            }
        });
        MenuEvent::set_event_handler(Some(choose.into()));
        let side = TRAY_SIZE.unsigned_abs();
        TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(true)
            .with_icon(Icon::from_rgba(TRAY_ICON.into(), side, side).ok()?)
            .with_tooltip(APP_NAME)
            .build()
            .ok()
            .map(|icon| Self {
                _icon: icon,
                checks,
            })
    }

    pub fn set(&mut self, flags: Flags) {
        self.checks.iter().for_each(|(item, check)| {
            check.set_checked(flags.of(*item).unwrap_or_default());
        });
    }
}
