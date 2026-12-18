use std::iter::once;

use futures::channel::mpsc::UnboundedSender;
use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{CheckmarkItem, StandardItem};
use ksni::{Icon, MenuItem, ToolTip};

use crate::config::{APP_NAME, TRAY, TRAY_ICON, TRAY_SIZE};
use crate::signal::{Flags, Item, Signal};

const WAIT_FOR_PANEL: bool = true;

pub struct Tray {
    handle: Handle<Menu>,
}

impl Tray {
    pub fn new(flags: Flags, out: UnboundedSender<Signal>) -> Option<Self> {
        Menu { flags, out }
            .assume_sni_available(WAIT_FOR_PANEL)
            .spawn()
            .ok()
            .map(|handle| Self { handle })
    }

    pub fn set(&mut self, flags: Flags) {
        let _ = self.handle.update(|menu| menu.flags = flags);
    }
}

struct Menu {
    flags: Flags,
    out: UnboundedSender<Signal>,
}

impl Menu {
    fn send(&self, item: Item) {
        let _ = self.out.unbounded_send(Signal::Tray(item));
    }
}

impl ksni::Tray for Menu {
    fn id(&self) -> String {
        APP_NAME.into()
    }

    fn title(&self) -> String {
        APP_NAME.into()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: APP_NAME.into(),
            ..ToolTip::default()
        }
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        vec![Icon {
            width: TRAY_SIZE,
            height: TRAY_SIZE,
            data: argb(TRAY_ICON),
        }]
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        self.send(Item::Open);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        TRAY.iter()
            .flat_map(|&(label, item)| {
                (item == Item::Quit)
                    .then_some(MenuItem::Separator)
                    .into_iter()
                    .chain(once(entry(self.flags, label, item)))
            })
            .collect()
    }
}

fn entry(flags: Flags, label: &str, item: Item) -> MenuItem<Menu> {
    let activate: Box<dyn Fn(&mut Menu) + Send> = Box::new(move |menu| menu.send(item));
    match flags.of(item) {
        Some(checked) => CheckmarkItem {
            label: label.into(),
            checked,
            activate,
            ..CheckmarkItem::default()
        }
        .into(),
        None => StandardItem {
            label: label.into(),
            activate,
            ..StandardItem::default()
        }
        .into(),
    }
}

fn argb(rgba: &[u8]) -> Vec<u8> {
    let (pixels, _) = rgba.as_chunks::<4>();
    pixels
        .iter()
        .flat_map(|&[red, green, blue, alpha]| [alpha, red, green, blue])
        .collect()
}

#[cfg(test)]
mod tests {
    use std::iter::once;

    use futures::{StreamExt, channel::mpsc::unbounded, executor::block_on};
    use ksni::{MenuItem, Tray};

    use super::{Flags, Item, Menu, Signal, TRAY, TRAY_ICON, argb};

    #[test]
    fn alpha_moves_to_the_front_of_every_pixel() {
        assert_eq!(argb(&[1, 2, 3, 4, 5, 6, 7, 8, 9]), [4, 1, 2, 3, 8, 5, 6, 7]);
        assert_eq!(argb(TRAY_ICON).len(), TRAY_ICON.len());
    }

    #[test]
    fn the_menu_shows_the_flags_and_every_click_sends_its_item() {
        let (out, signals) = unbounded();
        let flags = Flags {
            autostart: true,
            dry_run: true,
            ..Flags::default()
        };
        let mut menu = Menu { flags, out };
        let lines = menu.menu();
        let shape: String = lines
            .iter()
            .map(|line| match line {
                MenuItem::Standard(_) => 'p',
                MenuItem::Checkmark(item) if item.checked => 'x',
                MenuItem::Checkmark(_) => 'o',
                MenuItem::Separator => '-',
                MenuItem::SubMenu(_) | MenuItem::RadioGroup(_) => '?',
            })
            .collect();
        let expected: String = TRAY
            .iter()
            .flat_map(|&(_, item)| {
                let mark = match flags.of(item) {
                    Some(true) => 'x',
                    Some(false) => 'o',
                    None => 'p',
                };
                (item == Item::Quit)
                    .then_some('-')
                    .into_iter()
                    .chain(once(mark))
            })
            .collect();
        assert_eq!(shape, expected);
        for line in &lines {
            match line {
                MenuItem::Standard(item) => (item.activate)(&mut menu),
                MenuItem::Checkmark(item) => (item.activate)(&mut menu),
                MenuItem::Separator | MenuItem::SubMenu(_) | MenuItem::RadioGroup(_) => {}
            }
        }
        menu.activate(0, 0);
        drop((lines, menu));
        let sent: Vec<_> = block_on(signals.collect());
        let sent = sent.iter().map(|signal| {
            let Signal::Tray(item) = signal else {
                return None;
            };
            Some(*item)
        });
        let expected = TRAY.iter().map(|&(_, item)| item);
        assert!(sent.eq(expected.chain(once(Item::Open)).map(Some)));
    }
}
