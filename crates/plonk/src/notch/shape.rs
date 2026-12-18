use gpui::{
    AnimationExt, Background, Bounds, ContentMask, ElementId, IntoElement, Path, PathBuilder,
    Pixels, SpringAnimation, Styled, Window, canvas, fill, linear_color_stop, linear_gradient,
    point, px, rgba, size,
};
use plonk_prefs::{Finish, colour::mix};

use crate::{
    config::{ACTIVE, CLOSED_RADII, GLASS, LCD_STEP, OPEN_RADII, RESTING, SHINE, SLIDE},
    theme::{accent, finish, ground, muted, veil},
};

const WHITE: u32 = 0x00ff_ffff;
const DOWN: f32 = 180.0;

fn lerp(from: f32, to: f32, at: f32) -> f32 {
    from + (to - from) * at
}

fn radii(area: &Bounds<Pixels>) -> (Pixels, Pixels) {
    let grown = ((f32::from(area.size.height) - ACTIVE.1) / (RESTING - ACTIVE.1)).clamp(0.0, 1.0);
    (
        px(lerp(CLOSED_RADII.0, OPEN_RADII.0, grown)),
        px(lerp(CLOSED_RADII.1, OPEN_RADII.1, grown)),
    )
}

fn trace(area: Bounds<Pixels>, mut path: PathBuilder) -> Option<Path> {
    let (top, bottom) = radii(&area);
    let (left, right, up, down) = (area.left(), area.right(), area.top(), area.bottom());
    path.move_to(point(left, up));
    path.curve_to(point(left + top, up + top), point(left + top, up));
    path.line_to(point(left + top, down - bottom));
    path.curve_to(point(left + top + bottom, down), point(left + top, down));
    path.line_to(point(right - top - bottom, down));
    path.curve_to(point(right - top, down - bottom), point(right - top, down));
    path.line_to(point(right - top, up + top));
    path.curve_to(point(right, up), point(right - top, up));
    path.close();
    path.build().ok()
}

fn fall(from: u32, to: u32) -> Background {
    linear_gradient(
        DOWN,
        linear_color_stop(rgba(from), 0.0),
        linear_color_stop(rgba(to), 1.0),
    )
}

fn pour(area: Bounds<Pixels>, colour: impl Into<Background>, window: &mut Window) {
    if let Some(path) = trace(area, PathBuilder::fill()) {
        window.paint_path(path, colour);
    }
}

fn edge(area: Bounds<Pixels>, width: f32, colour: u32, window: &mut Window) {
    if let Some(path) = trace(area, PathBuilder::stroke(px(width))) {
        window.paint_path(path, rgba(colour));
    }
}

fn band(area: Bounds<Pixels>, (from, to): (f32, f32), colour: Background, window: &mut Window) {
    let height = area.size.height;
    let bounds = Bounds::new(
        point(area.left(), area.top() + height * from),
        size(area.size.width, height * (to - from)),
    );
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        pour(area, colour, window);
    });
}

fn lines(area: Bounds<Pixels>, window: &mut Window) {
    let count = (f32::from(area.size.height) / LCD_STEP) as u16;
    let inset = radii(&area).0;
    (1..count).for_each(|line| {
        let at = point(
            area.left() + inset,
            area.top() + px(f32::from(line) * LCD_STEP),
        );
        let wide = size(area.size.width - inset * 2.0, px(1.0));
        window.paint_quad(fill(Bounds::new(at, wide), rgba(veil(0, 0x38))));
    });
}

fn paint(area: Bounds<Pixels>, window: &mut Window) {
    let base = ground();
    let lid = (SHINE / f32::from(area.size.height)).min(0.5);
    let shade = |towards, share| veil(mix(base, towards, share), 0xff);
    match finish() {
        Finish::Flat => pour(area, rgba(veil(base, 0xff)), window),
        Finish::Glass => {
            pour(area, rgba(veil(base, GLASS)), window);
            pour(area, fall(veil(WHITE, 0x3c), veil(WHITE, 0x06)), window);
            edge(area, 1.0, veil(WHITE, 0x48), window);
        }
        Finish::Gloss => {
            pour(area, fall(shade(0, 0.12), shade(WHITE, 0.2)), window);
            band(
                area,
                (0.0, lid),
                fall(veil(WHITE, 0x78), veil(WHITE, 0x1c)),
                window,
            );
            edge(area, 1.0, shade(0, 0.35), window);
        }
        Finish::Metal => {
            band(
                area,
                (0.0, lid),
                fall(shade(WHITE, 0.55), shade(0, 0.1)),
                window,
            );
            band(
                area,
                (lid, 1.0),
                fall(shade(WHITE, 0.15), shade(WHITE, 0.4)),
                window,
            );
            edge(area, 1.0, shade(0, 0.3), window);
        }
        Finish::Lcd => {
            pour(area, fall(shade(WHITE, 0.12), shade(0, 0.25)), window);
            lines(area, window);
            edge(area, 1.5, shade(WHITE, 0.28), window);
        }
        Finish::Neon => {
            pour(area, rgba(veil(base, 0xff)), window);
            let light = accent() >> 8;
            edge(area, 7.0, veil(light, 0x30), window);
            edge(area, 4.0, veil(light, 0x60), window);
            edge(area, 1.5, veil(light, 0xff), window);
        }
    }
}

pub fn outline() -> impl IntoElement {
    canvas(|_, _, _| (), |area, (), window, _| paint(area, window))
        .absolute()
        .size_full()
}

const ARROW: (f32, f32) = (8.0, 12.0);

fn paint_arrow(area: Bounds<Pixels>, window: &mut Window) {
    let turned = ((f32::from(area.size.height) - ARROW.0) / (ARROW.1 - ARROW.0)).clamp(0.0, 1.0);
    let (middle, half) = (area.center(), px(3.5));
    let dip = px(2.0 * (1.0 - 2.0 * turned));
    let mut path = PathBuilder::stroke(px(1.5));
    path.move_to(point(middle.x - half, middle.y - dip));
    path.line_to(point(middle.x, middle.y + dip));
    path.line_to(point(middle.x + half, middle.y - dip));
    if let Ok(path) = path.build() {
        window.paint_path(path, rgba(muted()));
    }
}

pub fn arrow(id: impl Into<ElementId>, open: bool) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |area, (), window, _| paint_arrow(area, window),
    )
    .flex_none()
    .w(px(9.0))
    .with_spring(
        id,
        SpringAnimation::new(SLIDE).to(px(if open { ARROW.1 } else { ARROW.0 })),
        Styled::h,
    )
}
