use gpui::{
    ClickEvent, Context, Div, Focusable, InteractiveElement, KeyDownEvent, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
    rgba,
};
use gpui_kit::component::input::Input;
use plonk_core::Mode;

use super::{
    Notch, Page, Which,
    parts::{chip, guard_icon, icon, reveal, tool},
    shared,
};
use crate::config::{FIELD_INSET, PADDING, PLACEHOLDER, ROW_RADIUS, help};
use crate::theme::{accent, bad, faint, fill, focus, ground, ink, muted, veil, warn};

pub(super) fn row() -> Div {
    div()
        .flex_none()
        .h(px(30.0))
        .flex()
        .items_center()
        .gap(px(6.0))
}

pub(super) fn note(words: impl Into<SharedString>, colour: u32) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .text_size(px(11.0))
        .line_height(px(14.0))
        .line_clamp(2)
        .text_color(rgba(colour))
        .child(words.into())
}

impl Notch {
    pub(super) fn field(
        &self,
        which: Which,
        hint: &'static str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let state = &self.fields[which as usize];
        let (focused, empty) = {
            let field = state.read(cx);
            (
                field.focus_handle(cx).is_focused(window),
                field.value().is_empty(),
            )
        };
        div()
            .relative()
            .h(px(32.0))
            .rounded(px(ROW_RADIUS))
            .bg(rgba(if focused { focus() } else { fill() }))
            .flex()
            .items_center()
            .overflow_hidden()
            .text_size(px(13.0))
            .text_color(rgba(ink()))
            .capture_key_down(cx.listener(move |notch, event: &KeyDownEvent, window, cx| {
                notch.on_key(which, event, window, cx);
            }))
            .when(empty, |field| {
                field.child(
                    div()
                        .absolute()
                        .left(px(FIELD_INSET))
                        .right(px(FIELD_INSET))
                        .truncate()
                        .text_color(rgba(faint()))
                        .child(hint),
                )
            })
            .child(Input::new(state).appearance(false).h_full())
    }

    pub(super) fn is_quiet(&self) -> bool {
        self.feed.is_empty()
            && self.answer.is_none()
            && self.live.is_none()
            && self.confirm.is_none()
    }

    fn feed_rows(&self) -> Div {
        let quiet = self.is_quiet();
        let help = self.help.filter(|_| self.page == Page::Ask);
        let line = |words: &SharedString, colour| {
            div()
                .flex_none()
                .text_size(px(11.5))
                .text_color(rgba(colour))
                .truncate()
                .child(shared(words))
        };
        let feed = div()
            .id("feed")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.feed_scroll)
            .flex()
            .flex_col()
            .gap(px(2.0))
            .children(self.feed.iter().map(|step| line(step, muted())))
            .when_some(self.live.as_ref(), |rows, live| {
                rows.child(line(live, faint()))
            })
            .when_some(self.answer.as_ref(), |rows, (said, failed)| {
                rows.child(
                    div()
                        .flex_none()
                        .w_full()
                        .flex()
                        .items_start()
                        .gap(px(6.0))
                        .text_size(px(13.0))
                        .line_height(px(17.0))
                        .text_color(rgba(ink()))
                        .when(*failed, |row| {
                            row.child(icon("icons/circle-alert.svg", 15.0, bad()))
                        })
                        .child(div().min_w_0().flex_1().child(shared(said))),
                )
            })
            .when(quiet, |rows| {
                rows.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_size(px(12.0))
                        .text_color(rgba(faint()))
                        .child(icon("icons/mic.svg", 13.0, faint()))
                        .child(shared(&self.talk)),
                )
            });
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(feed)
            .when_some(help, |area, help| {
                area.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .pt(px(4.0))
                        .bg(rgba(veil(ground(), 0xff)))
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .text_color(rgba(muted()))
                        .child(help),
                )
            })
    }

    fn confirm_row(what: &SharedString, why: &SharedString, cx: &mut Context<Self>) -> Div {
        let line = |words, size, colour| {
            div()
                .text_size(px(size))
                .text_color(rgba(colour))
                .truncate()
                .child(shared(words))
        };
        row()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(line(why, 11.0, warn()))
                    .child(line(what, 12.0, ink())),
            )
            .child(tool(
                "deny",
                "icons/x.svg",
                false,
                cx.listener(|notch, _: &ClickEvent, _, cx| notch.decide(false, cx)),
            ))
            .child(tool(
                "allow",
                "icons/check.svg",
                true,
                cx.listener(|notch, _: &ClickEvent, _, cx| notch.decide(true, cx)),
            ))
    }

    fn foot_row(&self, cx: &mut Context<Self>) -> Div {
        let (dry, guard) = (self.mode == Mode::DryRun, self.caution);
        let left = row()
            .gap(px(5.0))
            .child(
                tool(
                    "ears",
                    "icons/mic.svg",
                    self.listening,
                    cx.listener(|notch, _: &ClickEvent, _, cx| {
                        notch.toggle_ears();
                        cx.notify();
                    }),
                )
                .on_hover(Self::explains(help::EARS, cx)),
            )
            .child(
                tool(
                    "mode",
                    if dry {
                        "icons/eye.svg"
                    } else {
                        "icons/mouse-pointer-click.svg"
                    },
                    dry,
                    cx.listener(|notch, _: &ClickEvent, window, cx| {
                        notch.help = None;
                        notch.flip_mode(window, cx);
                        cx.notify();
                    }),
                )
                .on_hover(Self::explains(
                    if dry { help::DRY_RUN } else { help::ACTING },
                    cx,
                )),
            )
            .child(
                tool(
                    "caution",
                    guard_icon(guard),
                    false,
                    cx.listener(|notch, _: &ClickEvent, window, cx| {
                        notch.caution = notch.caution.next();
                        notch.help = None;
                        notch.apply(window, cx);
                        cx.notify();
                    }),
                )
                .on_hover(Self::explains(guard.note(), cx)),
            );
        row()
            .child(left)
            .child(div().flex_1())
            .when_some(self.update.as_ref(), |row, version| {
                row.child(
                    chip(
                        "update",
                        shared(version),
                        accent(),
                        cx.listener(|notch, _: &ClickEvent, _, cx| notch.install(cx)),
                    )
                    .on_hover(Self::explains(help::UPDATE, cx)),
                )
            })
            .child(
                tool(
                    "settings",
                    "icons/settings.svg",
                    false,
                    cx.listener(|notch, _: &ClickEvent, window, cx| {
                        notch.go(Page::Settings, window, cx);
                    }),
                )
                .on_hover(Self::explains(help::SETTINGS, cx)),
            )
    }

    pub(super) fn page() -> Div {
        div()
            .px(px(PADDING))
            .pb(px(PADDING))
            .flex()
            .flex_col()
            .gap(px(8.0))
    }

    pub(super) fn ask_page(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let foot = match &self.confirm {
            Some([what, why]) => Self::confirm_row(what, why, cx),
            None => self.foot_row(cx),
        };
        let ask = div().child(self.field(Which::Ask, PLACEHOLDER, window, cx));
        Self::page()
            .child(reveal(0, self.open, ask))
            .child(reveal(1, self.open, self.feed_rows()))
            .child(reveal(2, self.open, foot))
    }
}
