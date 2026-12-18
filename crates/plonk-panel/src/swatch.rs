use std::path::Path;

use gpui_kit::{
    AnyElement, Context, Hsla, InteractiveElement, IntoElement, ParentElement, Role, SharedString,
    StatefulInteractiveElement, Styled, Window,
    base::{ReducedMotion, Transition, transition},
    component::{ActiveTheme, h_flex, v_flex},
    div, px,
};
use plonk_prefs::{Palette, kit::themes};

use super::{
    appearance::hex,
    choice::copy,
    config::{DOT, GROUP_RADIUS, HOVER, SMALL_TEXT, SWATCH_BACKDROP, SWATCH_HEIGHT, SWATCH_WIDTH},
    look::hue,
    panel::Panel,
    picker::Tone,
};

const RING_GAP: f32 = 2.;

pub struct Swatch {
    pub id: SharedString,
    pub title: SharedString,
    pub palette: Palette,
    pub accent: u32,
    pub own: bool,
}

pub fn family(home: &Path, name: &str) -> Vec<Swatch> {
    themes(home, name)
        .into_iter()
        .map(|theme| Swatch {
            title: theme
                .id
                .split_once('/')
                .map_or("", |(_, title)| title)
                .to_owned()
                .into(),
            id: theme.id.into(),
            palette: theme.palette,
            accent: theme.accent.unwrap_or(theme.palette.text),
            own: false,
        })
        .collect()
}

fn ringed(
    id: SharedString,
    lit: bool,
    radius: f32,
    inside: impl IntoElement,
    window: &mut Window,
    cx: &mut Context<Panel>,
) -> gpui_kit::Div {
    let accent = cx.theme().primary;
    let colour: Hsla = transition(
        (id, "ring"),
        if lit { accent } else { accent.opacity(0.) },
        Transition::new(HOVER).reduced_motion(ReducedMotion::Continue),
        window,
        cx,
    );
    div()
        .p(px(RING_GAP))
        .border_2()
        .border_color(colour)
        .rounded(px(radius + RING_GAP + 2.))
        .child(inside.into_any_element())
}

fn picture(palette: &Palette, accent: u32, radius: f32) -> impl IntoElement + use<> {
    let notch = h_flex()
        .absolute()
        .top_0()
        .left(px(SWATCH_WIDTH * 0.2))
        .w(px(SWATCH_WIDTH * 0.6))
        .h(px(SWATCH_HEIGHT * 0.36))
        .px_2p5()
        .gap_1p5()
        .rounded_b(px(9.))
        .bg(hue(palette.notch))
        .child(div().size(px(6.)).rounded_full().bg(hue(accent)))
        .child(
            div()
                .h(px(3.))
                .flex_1()
                .rounded_full()
                .bg(hue(palette.text).opacity(0.8)),
        );
    div()
        .relative()
        .w(px(SWATCH_WIDTH))
        .h(px(SWATCH_HEIGHT))
        .rounded(px(radius))
        .overflow_hidden()
        .bg(gpui_kit::linear_gradient(
            160.,
            gpui_kit::linear_color_stop(hue(SWATCH_BACKDROP[0]), 0.),
            gpui_kit::linear_color_stop(hue(SWATCH_BACKDROP[1]), 1.),
        ))
        .child(notch)
}

impl Panel {
    pub(super) fn swatch(
        &self,
        swatch: &Swatch,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let lit = self.values.theme().eq_ignore_ascii_case(&swatch.id);
        let radius = GROUP_RADIUS - RING_GAP - 2.;
        let picture = picture(&swatch.palette, swatch.accent, radius);
        let (quiet, ink, under) = (
            cx.theme().muted_foreground,
            cx.theme().foreground,
            cx.theme().accent,
        );
        let (id, accent, own) = (copy(&swatch.id), swatch.accent, swatch.own);
        v_flex()
            .id(copy(&swatch.id))
            .w(px(SWATCH_WIDTH + 16.))
            .gap_1p5()
            .items_center()
            .cursor_pointer()
            .p_1()
            .rounded(px(GROUP_RADIUS))
            .focusable()
            .tab_index(0)
            .role(Role::RadioButton)
            .aria_label(copy(&swatch.title))
            .aria_selected(lit)
            .focus_visible(|card| card.bg(under))
            .text_size(px(SMALL_TEXT))
            .text_color(if lit { ink } else { quiet })
            .hover(|card| card.text_color(ink))
            .active(|card| card.opacity(0.85))
            .on_click(cx.listener(move |panel, _, window, cx| {
                panel.theme_chosen(&id, (!own).then_some(accent), window, cx);
            }))
            .child(ringed(copy(&swatch.id), lit, radius, picture, window, cx))
            .child(div().max_w_full().truncate().child(copy(&swatch.title)))
            .into_any_element()
    }

    pub(super) fn dot(
        &self,
        colour: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let lit = self.values.look(&self.home).accent == colour;
        let dot = div().size(px(DOT)).rounded_full().bg(hue(colour));
        let name = SharedString::from(hex(colour));
        ringed(copy(&name), lit, DOT / 2., dot, window, cx)
            .id(copy(&name))
            .cursor_pointer()
            .focusable()
            .tab_index(0)
            .role(Role::RadioButton)
            .aria_label(name)
            .aria_selected(lit)
            .hover(|dot| dot.opacity(0.85))
            .active(|dot| dot.opacity(0.7))
            .on_click(cx.listener(move |panel, _, window, cx| {
                panel.keep_tint(Tone::Accent, colour, window, cx);
            }))
            .into_any_element()
    }
}
