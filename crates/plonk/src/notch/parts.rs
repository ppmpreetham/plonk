use gpui::{
    Animation, AnimationExt, AnyElement, App, ClickEvent, Div, FontWeight, InteractiveElement,
    IntoElement, ParentElement, SharedString, SpringAnimation, Stateful,
    StatefulInteractiveElement, Styled, Svg, Window, div, pulsating_between, px, rgba, svg,
};
use plonk_core::Caution;

use crate::theme::{accent, faint, fill, good, ink, ink_on, warn};
use crate::{
    config::{BAR_SPRING, BARS, CLOSE_SPRING, METER_GAIN, OPEN_SPRING, PULSE, STAGGER, TOOL},
    signal::Phase,
};

pub(super) const fn face(phase: Phase) -> Option<&'static str> {
    match phase {
        Phase::Idle => None,
        Phase::Listening => Some("icons/mic.svg"),
        Phase::Transcribing => Some("icons/audio-lines.svg"),
        Phase::Looking => Some("icons/eye.svg"),
        Phase::Thinking => Some("icons/sparkles.svg"),
        Phase::Acting => Some("icons/mouse-pointer-2.svg"),
        Phase::Confirming => Some("icons/hand.svg"),
    }
}

pub(super) fn mood(phase: Phase) -> (u32, bool) {
    match phase {
        Phase::Idle => (faint(), false),
        Phase::Listening => (accent(), false),
        Phase::Transcribing => (accent(), true),
        Phase::Looking | Phase::Thinking => (good(), true),
        Phase::Acting => (good(), false),
        Phase::Confirming => (warn(), true),
    }
}

pub(super) const fn guard_icon(caution: Caution) -> &'static str {
    match caution {
        Caution::Risky => "icons/shield.svg",
        Caution::Always => "icons/shield-check.svg",
        Caution::Never => "icons/shield-off.svg",
    }
}

pub(super) fn icon(path: &'static str, side: f32, colour: u32) -> Svg {
    svg()
        .flex_none()
        .path(path)
        .size(px(side))
        .text_color(rgba(colour))
}

pub(super) fn pulsing(inside: impl IntoElement, pulses: bool) -> AnyElement {
    let inside = div().flex_none().child(inside);
    if pulses {
        inside
            .with_animation(
                "pulse",
                Animation::new(PULSE)
                    .repeat()
                    .with_easing(pulsating_between(0.35, 1.0)),
                Styled::opacity,
            )
            .into_any_element()
    } else {
        inside.into_any_element()
    }
}

pub(super) fn dot(side: f32, colour: u32) -> Div {
    div()
        .flex_none()
        .size(px(side))
        .rounded_full()
        .bg(rgba(colour))
}

pub(super) fn meter(levels: &[f32; BARS]) -> impl IntoElement {
    div()
        .flex_none()
        .h(px(16.0))
        .flex()
        .items_center()
        .gap(px(2.0))
        .children(levels.iter().enumerate().map(|(at, level)| {
            div().w(px(2.5)).rounded_full().bg(rgba(ink())).with_spring(
                ("bar", at),
                SpringAnimation::new(BAR_SPRING).to(px(3.0 + 13.0 * (level * METER_GAIN).min(1.0))),
                Styled::h,
            )
        }))
}

fn press(
    id: &'static str,
    colour: u32,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .h(px(TOOL))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .bg(rgba(colour))
        .cursor_pointer()
        .hover(|press| press.opacity(0.82))
        .active(|press| press.opacity(0.6))
        .on_click(on_click)
}

pub(super) fn tool(
    id: &'static str,
    path: &'static str,
    lit: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let colour = if lit { accent() } else { fill() };
    press(id, colour, on_click)
        .w(px(TOOL))
        .child(icon(path, 15.0, ink_on(colour)))
}

pub(super) fn chip(
    id: &'static str,
    label: impl Into<SharedString>,
    colour: u32,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    press(id, colour, on_click)
        .px(px(12.0))
        .text_size(px(11.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgba(ink_on(colour)))
        .child(label.into())
}

pub(super) fn reveal(at: u8, open: bool, row: Div) -> impl IntoElement {
    row.with_spring(
        ("row", usize::from(at)),
        SpringAnimation::new(if open { OPEN_SPRING } else { CLOSE_SPRING }).to(open),
        move |row, phase| {
            let shown =
                ((phase.0 - f32::from(at) * STAGGER) / (1.0 - 2.0 * STAGGER)).clamp(0.0, 1.0);
            row.opacity(shown).relative().top(px((shown - 1.0) * 6.0))
        },
    )
}
