use gpui_kit::{
    App, Hsla,
    base::{ReduceMotionPreference, animation::cubic_bezier, set_reduce_motion_preference},
    component::{Colorize, Theme, ThemeMode},
    px, rgb,
};
use plonk_prefs::{
    Look, Palette,
    colour::{label, legible, sturdy},
    config::{BAD, GOOD},
};

use super::config::{CONTROL_RADIUS, FONT_SIZE, GLIDE, GROUP_RADIUS};

const SHIFT: f32 = 0.06;

pub fn glide() -> impl Fn(f32) -> f32 {
    let [x1, y1, x2, y2] = GLIDE;
    cubic_bezier(x1, y1, x2, y2)
}

pub fn hue(colour: u32) -> Hsla {
    rgb(colour).into()
}

pub fn ink_on(fill: u32) -> Hsla {
    hue(label(fill))
}

pub fn apply(look: &Look, cx: &mut App) {
    let mode = if look.palette.dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| paint(theme, &look.palette, sturdy(look.accent)));
    let motion = if look.calm {
        ReduceMotionPreference::Reduce
    } else {
        ReduceMotionPreference::System
    };
    set_reduce_motion_preference(motion, cx);
}

fn paint(theme: &mut Theme, palette: &Palette, solid: u32) {
    let accent = hue(solid);
    let [ground, side, card, line, field, hover, text, muted, menu] = [
        palette.ground,
        palette.side,
        palette.card,
        palette.line,
        palette.field,
        palette.hover,
        palette.text,
        palette.muted,
        palette.menu,
    ]
    .map(hue);
    theme.font_size = px(FONT_SIZE);
    theme.radius = px(CONTROL_RADIUS);
    theme.radius_lg = px(GROUP_RADIUS);
    theme.background = ground;
    theme.foreground = text;
    theme.muted = hover;
    theme.muted_foreground = muted;
    theme.border = line;
    theme.input = line;
    theme.group_box = card;
    theme.group_box_foreground = text;
    theme.popover = menu;
    theme.popover_foreground = text;
    theme.accent = hover;
    theme.accent_foreground = text;
    theme.secondary = field;
    theme.secondary_hover = hover;
    theme.secondary_active = line;
    theme.secondary_foreground = text;
    theme.colors.list = menu;
    theme.list_hover = hover;
    theme.list_active = accent.opacity(0.18);
    theme.list_active_border = accent;
    theme.sidebar = side;
    theme.sidebar_foreground = text;
    theme.sidebar_border = line;
    theme.sidebar_accent = hover;
    theme.sidebar_accent_foreground = text;
    theme.title_bar = side;
    theme.title_bar_border = line;
    theme.switch = muted.opacity(0.45);
    theme.switch_thumb = gpui_kit::white();
    theme.slider_bar = accent;
    theme.slider_thumb = gpui_kit::white();
    theme.progress_bar = accent;
    theme.caret = text;
    theme.selection = accent.opacity(0.35);
    theme.danger = hue(legible(BAD, palette.ground, 4.5));
    theme.success = hue(legible(GOOD, palette.ground, 4.5));
    theme.scrollbar = gpui_kit::transparent_black();
    theme.scrollbar_thumb = muted.opacity(0.35);
    theme.scrollbar_thumb_hover = muted.opacity(0.6);
    press(theme, accent, ink_on(solid));
}

fn press(theme: &mut Theme, accent: Hsla, ink: Hsla) {
    let (over, down) = (accent.lighten(SHIFT), accent.darken(SHIFT));
    theme.primary = accent;
    theme.primary_hover = over;
    theme.primary_active = down;
    theme.primary_foreground = ink;
    theme.button_primary = accent;
    theme.button_primary_hover = over;
    theme.button_primary_active = down;
    theme.button_primary_foreground = ink;
    theme.ring = accent;
    theme.link = accent;
    theme.link_hover = over;
    theme.link_active = down;
}
