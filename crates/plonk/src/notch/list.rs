use gpui::{
    Animation, AnimationExt, AnyElement, BoxShadow, ClickEvent, Context, Div, InteractiveElement,
    IntoElement, ParentElement, SharedString, SpringAnimation, Stateful,
    StatefulInteractiveElement, Styled, div, ease_out_quint, point, prelude::FluentBuilder, px,
    rgba,
};

use super::{
    Notch,
    menu::{INSET, Menu},
    pages::note,
    prefs::Offer,
    shared,
};
use crate::{
    config::{
        CHOICE, LABEL_WIDTH, MENU_EDGE, MENU_IN, MENU_OUT, MENU_ROWS, OPEN, OPEN_RADII, PADDING,
        ROW_STAGGER, ROW_TIME, SLIDE,
    },
    theme::{accent_ink, bad, faint, fill, ink, is_calm, sheet},
};

fn choice(at: usize, name: SharedString, remark: SharedString, picked: bool) -> Stateful<Div> {
    div()
        .id(("choice", at))
        .flex_none()
        .h(px(CHOICE))
        .px(px(10.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .text_size(px(12.5))
        .text_color(rgba(if picked { accent_ink() } else { ink() }))
        .cursor_pointer()
        .child(div().flex_1().min_w_0().truncate().child(name))
        .child(
            div()
                .flex_none()
                .text_size(px(11.0))
                .text_color(rgba(faint()))
                .child(remark),
        )
}

fn settle(at: usize, line: Stateful<Div>) -> AnyElement {
    if is_calm() {
        return line.into_any_element();
    }
    let wait = ROW_STAGGER * u32::try_from(at.min(MENU_ROWS)).unwrap_or_default();
    let (whole, lead) = (ROW_TIME + wait, wait.as_secs_f32());
    line.with_animation(
        ("line", at),
        Animation::new(whole).with_easing(ease_out_quint()),
        move |line, at| {
            let shown =
                ((at * whole.as_secs_f32() - lead) / ROW_TIME.as_secs_f32()).clamp(0.0, 1.0);
            line.opacity(shown).relative().top(px((1.0 - shown) * 3.0))
        },
    )
    .into_any_element()
}

impl Notch {
    fn glow(&self, open: bool) -> impl IntoElement + use<> {
        let (at, shown) = (self.over.unwrap_or_default(), open && self.over.is_some());
        div()
            .absolute()
            .left(px(INSET))
            .right(px(INSET))
            .h(px(CHOICE))
            .rounded(px(8.0))
            .bg(rgba(fill()))
            .with_spring(
                "glow-at",
                SpringAnimation::new(SLIDE).to(px(INSET + at as f32 * CHOICE)),
                Styled::top,
            )
            .with_spring(
                "glow",
                SpringAnimation::new(SLIDE).to(shown),
                |glow, shown| glow.map_element(|glow| glow.opacity(shown.0.clamp(0.0, 1.0))),
            )
    }

    fn choices(&self, menu: Menu, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let asking = match (menu, &self.offer) {
            (Menu::Model, Offer::Asking) => Some(note("Asking the provider\u{2026}", faint())),
            (Menu::Model, Offer::Failed(why)) => Some(note(shared(why), bad())),
            _ => None,
        };
        self.lines(menu, cx)
            .into_iter()
            .enumerate()
            .map(|(at, (name, remark, picked))| {
                let line = choice(at, name, remark, picked)
                    .on_hover(cx.listener(move |notch, over: &bool, _, cx| {
                        if *over {
                            notch.over = Some(at);
                        } else if notch.over == Some(at) {
                            notch.over = None;
                        }
                        cx.notify();
                    }))
                    .on_click(cx.listener(move |notch, _: &ClickEvent, window, cx| {
                        notch.pick(menu, at, window, cx);
                        cx.notify();
                    }));
                settle(at, line)
            })
            .chain(asking.map(|words| {
                words
                    .flex_none()
                    .h(px(CHOICE))
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .into_any_element()
            }))
            .collect()
    }

    pub(super) fn menu_layer(
        &self,
        menu: Menu,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let open = self.menu == Some(menu);
        let (width, height) = (
            OPEN.0 - 2.0 * (OPEN_RADII.0 + PADDING) - LABEL_WIDTH - 6.0,
            self.menu_height(menu, cx),
        );
        let lines = if open {
            self.choices(menu, cx)
        } else {
            Vec::new()
        };
        let spring = match (is_calm(), open) {
            (true, _) => SLIDE,
            (false, true) => MENU_IN,
            (false, false) => MENU_OUT,
        };
        div()
            .id(("menu", menu as usize))
            .absolute()
            .top(px(menu.top()))
            .left(px(PADDING + LABEL_WIDTH + 6.0))
            .overflow_y_scroll()
            .when(open, InteractiveElement::occlude)
            .rounded(px(10.0))
            .bg(rgba(sheet()))
            .border_1()
            .border_color(rgba(fill()))
            .child(
                div()
                    .relative()
                    .p(px(INSET))
                    .flex()
                    .flex_col()
                    .child(self.glow(open))
                    .children(lines),
            )
            .with_spring(
                ("menu", menu as usize),
                SpringAnimation::new(spring).to(open),
                move |list, shown| {
                    let shown = shown.0.clamp(0.0, 1.0);
                    let soft = BoxShadow {
                        color: rgba(sheet()).into(),
                        offset: point(px(0.0), px(0.0)),
                        blur_radius: px(MENU_EDGE * (1.0 - shown)),
                        spread_radius: px(0.0),
                        inset: false,
                    };
                    list.opacity(shown)
                        .w(px(width * (0.94 + 0.06 * shown)))
                        .h(px(height * (0.82 + 0.18 * shown)))
                        .shadow(vec![soft])
                },
            )
    }

    pub(super) fn beside(cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .id("beside")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .on_click(cx.listener(|notch, _: &ClickEvent, _, cx| {
                notch.menu = None;
                cx.notify();
            }))
    }
}
