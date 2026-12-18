use gpui::{App, Context, KeyDownEvent, SharedString, Window};
use gpui_kit::component::input::InputEvent;

use super::{Notch, Page, Which};
use crate::signal::clip;

impl Notch {
    pub(super) fn typed(&self, which: Which, cx: &App) -> SharedString {
        self.fields[which as usize].read(cx).value()
    }

    pub(super) fn put(
        &self,
        which: Which,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.fields[which as usize].update(cx, |field, cx| {
            field.set_value(SharedString::new(text), window, cx);
        });
    }

    pub(super) fn focus(&self, which: Which, window: &mut Window, cx: &mut Context<Self>) {
        self.fields[which as usize].update(cx, |field, cx| field.focus(window, cx));
    }

    pub(super) fn on_input(
        &mut self,
        which: Which,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match (event, which) {
            (InputEvent::PressEnter { .. }, Which::Ask) => {
                let goal = clip(self.typed(Which::Ask, cx).trim());
                if !goal.is_empty() {
                    self.put(Which::Ask, "", window, cx);
                    self.submit(goal, true, self.mode, cx);
                    self.set_open(false, window, cx);
                }
            }
            (InputEvent::PressEnter { .. }, Which::Model) => self.focus(Which::Key, window, cx),
            (InputEvent::PressEnter { .. }, Which::Key) => self.go(Page::Ask, window, cx),
            _ => {}
        }
        cx.notify();
    }

    pub(super) fn on_key(
        &mut self,
        which: Which,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match (event.keystroke.key.as_str(), which) {
            ("escape", _) if self.menu.is_some() => self.menu = None,
            ("escape", Which::Ask) => self.set_open(false, window, cx),
            ("escape", _) => self.go(Page::Ask, window, cx),
            ("tab", Which::Model) => self.focus(Which::Key, window, cx),
            ("tab", Which::Key) => self.focus(Which::Model, window, cx),
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}
