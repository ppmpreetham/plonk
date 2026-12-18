use gpui::{
    AnimationExt, ClickEvent, Context, Div, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Render, SharedString, SpringAnimation, StatefulInteractiveElement, Styled,
    Window, div, prelude::FluentBuilder, px, rgba,
};

use super::{
    Notch, Page,
    parts::{dot, face, icon, meter, mood, pulsing, tool},
    shape::outline,
    shared,
};
use crate::theme::{bad, ink, muted};
use crate::{
    config::{
        ACTIVE, CLOSE_SPRING, CLOSED, HEARING, OPEN, OPEN_RADII, OPEN_SPRING, PAGE_SHIFT, RESTING,
        SETUP, help,
    },
    signal::Phase,
};

impl Notch {
    fn headline(&self) -> SharedString {
        match (self.phase, self.feed.last(), &self.live) {
            (Phase::Thinking, _, Some(live)) => shared(live),
            (Phase::Acting, Some(step), _) => shared(step),
            (Phase::Idle, ..) if self.hovered && !self.open => shared(&self.talk),
            _ => SharedString::default(),
        }
    }

    fn status_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let ((colour, pulses), busy) = (mood(self.phase), self.is_busy());
        let words = self.headline();
        let face = face(self.phase)
            .or_else(|| (!words.is_empty()).then_some("icons/mic.svg"))
            .map_or_else(
                || pulsing(dot(7.0, colour), pulses),
                |path| pulsing(icon(path, 15.0, colour), pulses),
            );
        div()
            .id("status")
            .flex_none()
            .h(px(CLOSED.1))
            .w_full()
            .px(px(OPEN_RADII.0 + 3.0))
            .flex()
            .items_center()
            .when(!busy, Styled::justify_center)
            .gap(px(8.0))
            .cursor_pointer()
            .on_click(cx.listener(|notch, _: &ClickEvent, window, cx| {
                if notch.open {
                    notch.set_open(false, window, cx);
                } else {
                    notch.ask(window, cx);
                }
            }))
            .child(face)
            .when(busy || !words.is_empty(), |row| {
                row.child(
                    div()
                        .min_w_0()
                        .when(busy, Styled::flex_1)
                        .truncate()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgba(if busy { ink() } else { muted() }))
                        .child(words),
                )
            })
            .when(self.phase == Phase::Listening, |row| {
                row.child(meter(&self.levels))
            })
            .when(self.recording, |row| {
                row.child(
                    div()
                        .id("film")
                        .flex_none()
                        .p(px(4.0))
                        .cursor_pointer()
                        .on_click(cx.listener(|notch, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            notch.stop_film(cx);
                        }))
                        .on_hover(Self::explains(help::FILM, cx))
                        .child(pulsing(dot(8.0, bad()), true)),
                )
            })
            .when(busy, |row| {
                row.child(
                    tool(
                        "stop",
                        "icons/square.svg",
                        false,
                        cx.listener(|notch, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            notch.stop(cx);
                        }),
                    )
                    .size(px(24.0)),
                )
            })
    }

    fn layer(&self, page: Page, content: Div) -> impl IntoElement + use<> {
        let (shown, side) = (
            self.page == page,
            match page {
                Page::Ask => -PAGE_SHIFT,
                Page::Settings => PAGE_SHIFT,
            },
        );
        content
            .absolute()
            .top_0()
            .size_full()
            .when(shown, InteractiveElement::occlude)
            .with_spring(
                ("page", page as usize),
                SpringAnimation::new(CLOSE_SPRING).to(shown),
                move |layer, phase| {
                    let shown = phase.0.clamp(0.0, 1.0);
                    layer.opacity(shown).left(px((1.0 - shown) * side))
                },
            )
    }

    fn body(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (ask, settings) = (
            self.layer(Page::Ask, self.ask_page(window, cx)),
            self.layer(Page::Settings, self.settings_page(window, cx)),
        );
        let body = div()
            .relative()
            .flex_1()
            .min_h_0()
            .w(px(OPEN.0 - 2.0 * OPEN_RADII.0))
            .overflow_hidden();
        match self.page {
            _ if self.is_hearing() => body.child(self.words()),
            Page::Ask => body.child(settings).child(ask),
            Page::Settings => body.child(ask).child(settings),
        }
    }
}

impl Render for Notch {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.drawn = self.drawn.wrapping_add(1);
        let companion = self.companion(window);
        let lively = self.hovered || self.recording || self.phase != Phase::Idle;
        let reach = CLOSED.1 + self.menu_reach(cx);
        let (width, height) = match (self.open, self.page, lively) {
            (true, Page::Settings, _) => (SETUP.0, SETUP.1.max(reach)),
            (true, Page::Ask, _) if self.is_quiet() => (OPEN.0, RESTING),
            (true, Page::Ask, _) => OPEN,
            (false, ..) if self.is_hearing() => HEARING,
            (false, _, true) => ACTIVE,
            (false, _, false) => CLOSED,
        };
        let spring = if self.open { OPEN_SPRING } else { CLOSE_SPRING };
        let notch = div()
            .id("notch")
            .relative()
            .overflow_hidden()
            .flex()
            .flex_col()
            .items_center()
            .on_hover(cx.listener(|notch, hovered: &bool, _, cx| {
                notch.front.note();
                notch.hovered = *hovered;
                cx.notify();
            }))
            .child(outline())
            .child(self.status_row(cx))
            .child(self.body(window, cx))
            .with_spring(
                "height",
                SpringAnimation::new(spring).to(px(height)),
                Styled::h,
            )
            .with_spring(
                "width",
                SpringAnimation::new(spring).to(px(width)),
                |notch, width| notch.map_element(|notch| notch.w(width)),
            );
        div()
            .size_full()
            .flex()
            .justify_center()
            .items_start()
            .child(notch)
            .children(companion)
    }
}
