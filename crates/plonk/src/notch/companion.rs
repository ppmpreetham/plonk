use std::time::{Duration, Instant};

use arrayvec::ArrayVec;
use gpui::{
    AnyElement, Bounds, Context, IntoElement, ParentElement, Pixels, Point, Styled, Window, canvas,
    deferred, div, fill, outline as ring, point, px, rgba, size,
};
use plonk_desktop::Pointer;
use plonk_prefs::Cursor;

use super::Notch;
use crate::{
    config::{COMPANION, COMPANION_REST, COMPANION_TICK, SPARKS, TRAIL},
    theme::{accent, veil},
};

#[derive(Default)]
pub(super) struct Companion {
    pub kind: Cursor,
    pointer: Option<Pointer>,
    trail: ArrayVec<Point<Pixels>, TRAIL>,
    until: Option<Instant>,
    born: Option<Instant>,
}

fn tint(strength: f32) -> gpui::Rgba {
    let alpha = (strength.clamp(0.0, 1.0) * 255.0) as u8;
    rgba(veil(accent() >> 8, alpha))
}

fn dab(at: Point<Pixels>, radius: f32, strength: f32, window: &mut Window) {
    let side = px(radius * 2.0);
    let area = Bounds::centered_at(at, size(side, side));
    window.paint_quad(fill(area, tint(strength)).corner_radii(px(radius)));
}

fn comet(trail: &[Point<Pixels>], window: &mut Window) {
    trail.iter().enumerate().for_each(|(at, spot)| {
        let share = (at + 1) as f32 / trail.len() as f32;
        dab(*spot, 1.5 + 5.5 * share, 0.5 * share * share, window);
    });
}

fn ripple(at: Point<Pixels>, age: f32, window: &mut Window) {
    (0..3_u8).for_each(|wave| {
        let grown = (age * 0.8 + f32::from(wave) / 3.0).fract();
        let radius = 6.0 + 34.0 * grown;
        let area = Bounds::centered_at(at, size(px(radius * 2.0), px(radius * 2.0)));
        window.paint_quad(
            ring(area, tint(0.7 * (1.0 - grown)), gpui::BorderStyle::Solid)
                .corner_radii(px(radius))
                .border_widths(px(2.0)),
        );
    });
}

fn glow(at: Point<Pixels>, age: f32, window: &mut Window) {
    let breath = 1.0 + 0.12 * (age * 3.0).sin();
    (1..=9_u8).for_each(|layer| dab(at, f32::from(layer) * 4.6 * breath, 0.07, window));
}

fn sparks(trail: &[Point<Pixels>], age: f32, window: &mut Window) {
    let Some(last) = trail.last() else {
        return;
    };
    (0..SPARKS).for_each(|spark| {
        let seed = spark as f32 * 2.399;
        let life = (age * 1.1 + seed * 0.37).fract();
        let from = trail
            .get((spark * trail.len()) / SPARKS)
            .copied()
            .unwrap_or(*last);
        let at = point(
            from.x + px(seed.cos() * 26.0 * life),
            from.y + px(seed.sin() * 14.0 * life + 46.0 * life * life),
        );
        dab(at, 2.6 * (1.0 - life) + 0.4, 0.95 * (1.0 - life), window);
    });
}

impl Notch {
    pub(super) fn parade(&mut self, cx: &mut Context<Self>) {
        self.companion.until = Some(Instant::now() + COMPANION_REST);
        self.follow_pointer(cx);
    }

    pub(super) fn follow_pointer(&mut self, cx: &mut Context<Self>) {
        let companion = &mut self.companion;
        if companion.kind == Cursor::Off || companion.born.is_some() {
            return;
        }
        if companion.pointer.is_none() {
            companion.pointer = Pointer::find();
        }
        companion.born = Some(Instant::now());
        cx.spawn(async move |this, cx| {
            while this
                .update(cx, |notch, cx| {
                    cx.notify();
                    notch.keeps_following()
                })
                .unwrap_or(false)
            {
                cx.background_executor().timer(COMPANION_TICK).await;
            }
        })
        .detach();
    }

    fn keeps_following(&mut self) -> bool {
        let busy = self.is_busy();
        let companion = &mut self.companion;
        let now = Instant::now();
        if busy {
            companion.until = Some(now + Duration::from_millis(500));
        }
        let goes = companion.kind != Cursor::Off && companion.until.is_some_and(|end| end > now);
        if !goes {
            (companion.born, companion.until) = (None, None);
            companion.trail.clear();
        }
        goes
    }

    pub(super) fn companion(&mut self, window: &Window) -> Option<AnyElement> {
        let companion = &mut self.companion;
        let age = companion.born?.elapsed().as_secs_f32();
        let (x, y) = companion.pointer.as_ref()?.at()?;
        let (scale, origin) = (window.scale_factor(), window.bounds().origin);
        let now = point(px(x as f32 / scale), px(y as f32 / scale)) - origin;
        if companion.trail.is_full() {
            companion.trail.remove(0);
        }
        companion.trail.push(now);
        let half = px(COMPANION / 2.0);
        let (trail, kind) = (
            ArrayVec::<_, TRAIL>::from_iter(companion.trail.iter().copied()),
            companion.kind,
        );
        let show = canvas(
            |_, _, _| (),
            move |area, (), window, _| {
                let shift = area.center() - now;
                let trail: ArrayVec<Point<Pixels>, TRAIL> =
                    trail.iter().map(|spot| *spot + shift).collect();
                match kind {
                    Cursor::Off => {}
                    Cursor::Comet => comet(&trail, window),
                    Cursor::Ripple => ripple(area.center(), age, window),
                    Cursor::Glow => glow(area.center(), age, window),
                    Cursor::Sparks => sparks(&trail, age, window),
                }
            },
        )
        .size_full();
        Some(
            deferred(
                div()
                    .absolute()
                    .left(now.x - half)
                    .top(now.y - half)
                    .size(half * 2.0)
                    .child(show),
            )
            .beyond_window()
            .into_any_element(),
        )
    }
}
