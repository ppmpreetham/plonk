use std::fmt::Write;

use gpui_kit::{
    AnyElement, Context, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, Modifiers,
    ModifiersChangedEvent, ParentElement, SharedString, StatefulInteractiveElement, Styled, Window,
    component::{ActiveTheme, h_flex},
    div,
    prelude::FluentBuilder,
    px,
};

use super::{
    check::hotkey,
    config::{CONTROL_RADIUS, SHORT_WIDTH, SMALL_TEXT},
    panel::Panel,
    row::{Group, Row},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Talk,
    Ask,
}

pub struct HotkeysPart {
    focus: FocusHandle,
    catching: Option<Which>,
    held: String,
    pub faults: [Option<SharedString>; 2],
}

impl HotkeysPart {
    pub fn new(cx: &mut Context<Panel>) -> Self {
        Self {
            focus: cx.focus_handle(),
            catching: None,
            held: String::new(),
            faults: [None, None],
        }
    }
}

fn spell(held: &mut String, mods: Modifiers, key: &str) {
    held.clear();
    [
        (mods.control, "ctrl"),
        (mods.alt, "alt"),
        (mods.shift, "shift"),
        (mods.platform, "super"),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .for_each(|(_, name)| {
        let _ = write!(held, "{name}+");
    });
    held.push_str(key);
}

impl Panel {
    fn hotkey(&self, which: Which) -> &str {
        match which {
            Which::Talk => self.values.talk_key(),
            Which::Ask => self.values.ask_key(),
        }
    }

    pub(super) fn catch(&mut self, which: Which, window: &mut Window, cx: &mut Context<Self>) {
        self.hotkeys.catching = Some(which);
        self.hotkeys.held.clear();
        self.hotkeys.faults[which as usize] = None;
        window.focus(&self.hotkeys.focus, cx);
        cx.notify();
    }

    fn key_pressed(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(which) = self.hotkeys.catching else {
            return;
        };
        cx.stop_propagation();
        let stroke = &event.keystroke;
        if stroke.key == "escape" && !stroke.modifiers.modified() {
            self.hotkeys.catching = None;
            cx.notify();
            return;
        }
        spell(&mut self.hotkeys.held, stroke.modifiers, &stroke.key);
        let other = match which {
            Which::Talk => Which::Ask,
            Which::Ask => Which::Talk,
        };
        match hotkey(&self.hotkeys.held, self.hotkey(other)) {
            Ok(()) => {
                self.hotkeys.catching = None;
                let held = std::mem::take(&mut self.hotkeys.held);
                self.write(cx, |settings| match which {
                    Which::Talk => settings.talk_key = Some(held.into()),
                    Which::Ask => settings.ask_key = Some(held.into()),
                });
            }
            Err(error) => {
                self.hotkeys.faults[which as usize] = Some(error.to_string().into());
                cx.notify();
            }
        }
    }

    fn mods_changed(
        &mut self,
        event: &ModifiersChangedEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.hotkeys.catching.is_some() {
            spell(&mut self.hotkeys.held, event.modifiers, "");
            cx.notify();
        }
    }

    fn caps(words: &str, cx: &Context<Self>) -> Vec<AnyElement> {
        words
            .split('+')
            .filter(|word| !word.is_empty())
            .map(|word| {
                div()
                    .px_1p5()
                    .py_0p5()
                    .rounded(px(4.))
                    .border_1()
                    .border_b_2()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().secondary)
                    .text_size(px(SMALL_TEXT))
                    .child(SharedString::new(word))
                    .into_any_element()
            })
            .collect()
    }

    fn catcher(&self, which: Which, cx: &mut Context<Self>) -> AnyElement {
        let live = self.hotkeys.catching == Some(which);
        let words = if live {
            self.hotkeys.held.as_str()
        } else {
            self.hotkey(which)
        };
        let caps = if live && words.is_empty() {
            vec![
                div()
                    .text_color(cx.theme().muted_foreground)
                    .text_size(px(SMALL_TEXT))
                    .child("Press keys\u{2026}")
                    .into_any_element(),
            ]
        } else {
            Self::caps(words, cx)
        };
        let edge = if live {
            cx.theme().ring
        } else {
            cx.theme().border
        };
        let under = cx.theme().accent;
        h_flex()
            .id(("hotkey", which as usize))
            .w(px(SHORT_WIDTH))
            .h(px(34.))
            .px_2()
            .gap_1()
            .justify_start()
            .rounded(px(CONTROL_RADIUS))
            .border_1()
            .border_color(edge)
            .cursor_pointer()
            .hover(move |catcher| catcher.bg(under))
            .on_click(cx.listener(move |panel, _, window, cx| panel.catch(which, window, cx)))
            .when(live, |catcher| {
                catcher
                    .track_focus(&self.hotkeys.focus)
                    .capture_key_down(cx.listener(Self::key_pressed))
                    .on_modifiers_changed(cx.listener(Self::mods_changed))
            })
            .children(caps)
            .into_any_element()
    }

    pub(super) fn hotkey_groups(&self, cx: &mut Context<Self>) -> Vec<Group> {
        let [talk, ask] = [Which::Talk, Which::Ask].map(|which| self.catcher(which, cx));
        vec![Group::new(vec![
            Row::new("Talk", "", talk).fault(self.hotkeys.faults[0].as_ref()),
            Row::new("Type", "", ask).fault(self.hotkeys.faults[1].as_ref()),
        ])]
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::Modifiers;

    use super::{hotkey, spell};

    #[test]
    fn pressed_keys_are_spelled_so_that_they_can_be_read_again() {
        let mut held = String::new();
        let mods = Modifiers {
            control: true,
            shift: true,
            ..Modifiers::default()
        };

        for key in ["space", "d", "5", "f5", "up", "enter", ",", "-", "=", "/"] {
            spell(&mut held, mods, key);
            assert!(hotkey(&held, "f1").is_ok(), "{held}");
        }
        assert_eq!(held, "ctrl+shift+/");
    }
}
