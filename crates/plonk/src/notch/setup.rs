use gpui::{
    App, ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, SharedString,
    Stateful, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px, rgba,
};
use plonk_model::Wire;

use super::{
    Notch, Page, Which,
    menu::Menu,
    pages::{note, row},
    parts::{chip, icon, tool},
    prefs::{KeyState, VoiceFile},
    shape::arrow,
    shared,
};
use crate::config::{KEY_HINTS, LABEL_WIDTH, MESSAGE, SETUP_ROW, T3_HINT, help};
use crate::theme::{accent, bad, faint, fill, focus, ink, muted};

pub(super) const ROW: (f32, f32) = SETUP_ROW;

fn named(path: &'static str) -> Div {
    row().h(px(ROW.0)).child(
        div()
            .flex_none()
            .w(px(LABEL_WIDTH))
            .flex()
            .justify_center()
            .child(icon(path, 15.0, faint())),
    )
}

impl Notch {
    pub(super) fn explains(
        words: &'static str,
        cx: &mut Context<Self>,
    ) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
        cx.listener(move |notch, over: &bool, _, cx| {
            if *over {
                notch.help = Some(words);
            } else if notch.help == Some(words) {
                notch.help = None;
            }
            cx.notify();
        })
    }

    fn select(
        &self,
        menu: Menu,
        label: &'static str,
        words: &'static str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let open = self.menu == Some(menu);
        div()
            .id(("select", menu as usize))
            .h(px(ROW.0))
            .px(px(11.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(rgba(if open { focus() } else { fill() }))
            .when(open, |select| select.bg(rgba(fill())))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .text_size(px(12.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgba(ink()))
            .cursor_pointer()
            .hover(|select| select.bg(rgba(fill())))
            .active(|select| select.opacity(0.8))
            .on_hover(Self::explains(words, cx))
            .on_click(cx.listener(move |notch, _: &ClickEvent, _, cx| {
                notch.drop_down(menu, cx);
                cx.notify();
            }))
            .when(!label.is_empty(), |select| {
                select.child(div().flex_1().min_w_0().truncate().child(label))
            })
            .child(arrow(("arrow", menu as usize), open))
    }

    fn model_row(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let provider = self.prefs.provider();
        named("icons/sparkles.svg")
            .child(
                self.select(Menu::Provider, provider.id, help::PROVIDER, cx)
                    .flex_none()
                    .w(px(112.0)),
            )
            .child(
                self.field(Which::Model, provider.model, window, cx)
                    .flex_1()
                    .min_w_0(),
            )
            .child(
                self.select(Menu::Model, "", help::MODEL, cx)
                    .flex_none()
                    .w(px(ROW.0))
                    .px(px(0.0))
                    .gap(px(0.0))
                    .justify_center(),
            )
    }

    fn voice_row(&self, cx: &mut Context<Self>) -> Div {
        let prefs = &self.prefs;
        let (label, fill): (SharedString, u32) = match &prefs.voice {
            VoiceFile::Fetching(percent) => (shared(percent), fill()),
            VoiceFile::Ready => ("Ready".into(), fill()),
            VoiceFile::Missing => (shared(&prefs.get), accent()),
        };
        named("icons/audio-lines.svg")
            .child(
                self.select(Menu::Engine, prefs.engine.title(), help::ENGINE, cx)
                    .flex_none()
                    .w(px(82.0)),
            )
            .child(
                self.select(Menu::Quality, prefs.quality.title(), help::QUALITY, cx)
                    .flex_none()
                    .w(px(92.0)),
            )
            .child(div().flex_1())
            .child(
                chip(
                    "fetch",
                    label,
                    fill,
                    cx.listener(|notch, _: &ClickEvent, window, cx| {
                        notch.fetch(window, cx);
                        cx.notify();
                    }),
                )
                .h(px(ROW.0))
                .on_hover(Self::explains(help::FETCH, cx)),
            )
    }

    fn message_row(&self) -> Div {
        let line = div()
            .flex_none()
            .h(px(MESSAGE))
            .pl(px(LABEL_WIDTH + 6.0))
            .flex()
            .items_center()
            .gap(px(6.0));
        match (self.help, &self.answer) {
            (Some(help), _) => line.child(note(help, muted())),
            (None, Some((said, true))) => line
                .child(icon("icons/circle-alert.svg", 13.0, bad()))
                .child(note(shared(said), ink())),
            (None, Some((said, false))) => line.child(note(shared(said), muted())),
            (None, None) => line,
        }
    }

    fn done_row(&self, cx: &mut Context<Self>) -> Div {
        row()
            .child(
                tool(
                    "speak",
                    "icons/volume-2.svg",
                    self.prefs.speak,
                    cx.listener(|notch, _: &ClickEvent, _, cx| {
                        notch.prefs.speak = !notch.prefs.speak;
                        cx.notify();
                    }),
                )
                .on_hover(Self::explains(help::SPEAK, cx)),
            )
            .child(
                tool(
                    "autostart",
                    "icons/power.svg",
                    self.prefs.autostart,
                    cx.listener(|notch, _: &ClickEvent, _, cx| {
                        notch.set_autostart(!notch.prefs.autostart);
                        cx.notify();
                    }),
                )
                .on_hover(Self::explains(help::AUTOSTART, cx)),
            )
            .child(
                tool(
                    "more",
                    "icons/sliders-horizontal.svg",
                    false,
                    cx.listener(|notch, _: &ClickEvent, window, cx| notch.more(window, cx)),
                )
                .on_hover(Self::explains(help::MORE, cx)),
            )
            .child(div().flex_1())
            .child(tool(
                "done",
                "icons/check.svg",
                true,
                cx.listener(|notch, _: &ClickEvent, window, cx| {
                    notch.go(Page::Ask, window, cx);
                }),
            ))
    }

    pub(super) fn settings_page(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let hint = match (self.prefs.provider().wire, self.prefs.key) {
            (Wire::T3, KeyState::Kept) => KEY_HINTS[KeyState::Kept as usize],
            (Wire::T3, _) => T3_HINT,
            (_, key) => KEY_HINTS[key as usize],
        };
        let key = self.field(Which::Key, hint, window, cx);
        Self::page()
            .relative()
            .gap(px(ROW.1))
            .child(self.model_row(window, cx))
            .child(named("icons/key-round.svg").child(key.flex_1().min_w_0()))
            .child(self.voice_row(cx))
            .child(div().flex_1())
            .child(self.message_row())
            .when(self.menu.is_none(), |page| page.child(self.done_row(cx)))
            .when(self.menu.is_some(), |page| page.child(Self::beside(cx)))
            .children(Menu::ALL.map(|menu| self.menu_layer(menu, cx)))
    }
}
