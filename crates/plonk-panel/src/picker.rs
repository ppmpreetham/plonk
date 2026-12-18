use gpui_kit::{
    Bounds, Context, DispatchPhase, Entity, Hsla, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, PathBuilder, Pixels, Point, Styled, Window, black,
    canvas, div, fill, linear_color_stop, linear_gradient, outline, point, px, size, white,
};
use plonk_prefs::colour::{from_hsv, to_hsv};

use super::{
    config::{RING, RING_INNER, RING_PARTS, RING_SQUARE},
    look::hue,
    panel::Panel,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Accent,
    Ground,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Grab {
    Ring,
    Square,
}

#[derive(Debug, Clone, Copy)]
pub struct Picker {
    pub tone: Tone,
    hsv: [f32; 3],
    grab: Option<Grab>,
}

#[derive(Debug, Clone, Copy)]
struct Shape {
    centre: Point<Pixels>,
    outer: f32,
    inner: f32,
    side: f32,
}

impl Shape {
    fn of(area: Bounds<Pixels>) -> Self {
        let outer = RING / 2.0 - 0.5;
        let inner = outer * RING_INNER;
        Self {
            centre: area.center(),
            outer,
            inner,
            side: inner * std::f32::consts::SQRT_2 * RING_SQUARE,
        }
    }

    fn square(&self) -> Bounds<Pixels> {
        Bounds::centered_at(self.centre, size(px(self.side), px(self.side)))
    }

    fn grab(&self, at: Point<Pixels>) -> Option<Grab> {
        let far = (f32::from(at.x - self.centre.x)).hypot(f32::from(at.y - self.centre.y));
        if self.square().contains(&at) {
            Some(Grab::Square)
        } else {
            (self.inner..=self.outer)
                .contains(&far)
                .then_some(Grab::Ring)
        }
    }

    fn on_ring(&self, turn: f32, radius: f32) -> Point<Pixels> {
        let angle = turn * std::f32::consts::TAU;
        point(
            self.centre.x - px(radius * angle.sin()),
            self.centre.y - px(radius * angle.cos()),
        )
    }
}

impl Picker {
    pub fn new(tone: Tone, colour: u32) -> Self {
        Self {
            tone,
            hsv: to_hsv(colour),
            grab: None,
        }
    }

    pub fn colour(&self) -> u32 {
        from_hsv(self.hsv)
    }

    fn drag(&mut self, shape: &Shape, at: Point<Pixels>) {
        let (x, y) = (
            f32::from(at.x - shape.centre.x),
            f32::from(at.y - shape.centre.y),
        );
        match self.grab {
            Some(Grab::Ring) => {
                self.hsv[0] =
                    (-x).atan2(-y).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
            }
            Some(Grab::Square) => {
                self.hsv[1] = (x / shape.side + 0.5).clamp(0.0, 1.0);
                self.hsv[2] = (0.5 - y / shape.side).clamp(0.0, 1.0);
            }
            None => {}
        }
    }
}

fn knob(at: Point<Pixels>, radius: f32, colour: Hsla, window: &mut Window) {
    let area = |radius: f32| Bounds::centered_at(at, size(px(radius * 2.0), px(radius * 2.0)));
    window.paint_quad(fill(area(radius), colour).corner_radii(px(radius)));
    for (radius, width, colour) in [
        (radius + 1.0, 1.0, black().opacity(0.35)),
        (radius, 2.5, white()),
    ] {
        window.paint_quad(
            outline(area(radius), colour, gpui_kit::BorderStyle::Solid)
                .corner_radii(px(radius))
                .border_widths(px(width)),
        );
    }
}

fn paint(picker: &Picker, shape: &Shape, window: &mut Window) {
    (0..RING_PARTS).for_each(|part| {
        let turn = |part: u16| f32::from(part) / f32::from(RING_PARTS);
        let (from, to) = (turn(part), turn(part + 1) + 0.002);
        let mut path = PathBuilder::fill();
        path.move_to(shape.on_ring(from, shape.outer));
        path.line_to(shape.on_ring(to, shape.outer));
        path.line_to(shape.on_ring(to, shape.inner));
        path.line_to(shape.on_ring(from, shape.inner));
        path.close();
        if let Ok(path) = path.build() {
            window.paint_path(path, hue(from_hsv([from, 1.0, 1.0])));
        }
    });
    let [turn, full, bright] = picker.hsv;
    let (square, pure) = (shape.square(), hue(from_hsv([turn, 1.0, 1.0])));
    let sheets = [
        pure.into(),
        linear_gradient(
            90.0,
            linear_color_stop(white(), 0.0),
            linear_color_stop(white().opacity(0.0), 1.0),
        ),
        linear_gradient(
            180.0,
            linear_color_stop(black().opacity(0.0), 0.0),
            linear_color_stop(black(), 1.0),
        ),
    ];
    for sheet in sheets {
        let sheet: gpui_kit::Background = sheet;
        window.paint_quad(fill(square, sheet).corner_radii(px(4.0)));
    }
    let middle = f32::midpoint(shape.outer, shape.inner);
    let thick = (shape.outer - shape.inner) * 0.42;
    knob(shape.on_ring(turn, middle), thick, pure, window);
    let at = point(
        square.left() + square.size.width * full,
        square.top() + square.size.height * (1.0 - bright),
    );
    knob(at, 7.0, hue(picker.colour()), window);
}

fn watch(panel: &Entity<Panel>, shape: Shape, window: &mut Window) {
    let down = panel.downgrade();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
        if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
            let _ = down.update(cx, |panel, cx| panel.grabbed(&shape, event.position, cx));
        }
    });
    let moved = panel.downgrade();
    window.on_mouse_event(move |event: &MouseMoveEvent, _, _, cx| {
        let _ = moved.update(cx, |panel, cx| panel.dragged(&shape, event.position, cx));
    });
    let up = panel.downgrade();
    window.on_mouse_event(move |_: &MouseUpEvent, _, window, cx| {
        let _ = up.update(cx, |panel, cx| panel.dropped(window, cx));
    });
}

impl Panel {
    fn picked(&mut self, shape: &Shape, at: Point<Pixels>, cx: &mut Context<Self>) {
        if let Some(picker) = &mut self.appearance.picker {
            picker.drag(shape, at);
            let (tone, colour) = (picker.tone, picker.colour());
            self.tint(tone, colour);
            self.dress(cx);
            cx.notify();
        }
    }

    fn grabbed(&mut self, shape: &Shape, at: Point<Pixels>, cx: &mut Context<Self>) {
        if let Some(grab) = shape.grab(at)
            && let Some(picker) = &mut self.appearance.picker
        {
            picker.grab = Some(grab);
            cx.stop_propagation();
            self.picked(shape, at, cx);
        }
    }

    fn dragged(&mut self, shape: &Shape, at: Point<Pixels>, cx: &mut Context<Self>) {
        if self
            .appearance
            .picker
            .is_some_and(|picker| picker.grab.is_some())
        {
            self.picked(shape, at, cx);
        }
    }

    fn dropped(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(picker) = &mut self.appearance.picker
            && picker.grab.take().is_some()
        {
            let (tone, colour) = (picker.tone, picker.colour());
            self.keep_tint(tone, colour, window, cx);
        }
    }

    pub(super) fn ring(picker: Picker, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let panel = cx.entity();
        div().size(px(RING)).child(
            canvas(
                |_, _, _| (),
                move |area, (), window, _| {
                    let shape = Shape::of(area);
                    paint(&picker, &shape, window);
                    watch(&panel, shape, window);
                },
            )
            .size_full(),
        )
    }
}
