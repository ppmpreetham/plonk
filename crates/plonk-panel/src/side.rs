use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Role, StatefulInteractiveElement,
    Styled, Window,
    base::{ReducedMotion, Transition, transition},
    component::{ActiveTheme, Icon, IconName, Sizable, input::Input, v_flex},
    div, px,
};

use super::{
    config::{CONTROL_RADIUS, HOVER, NAV_GAP, NAV_HEIGHT, NAV_MOVE, SIDE_WIDTH, TEXT},
    look::glide,
    panel::Panel,
    section::Section,
};

impl Panel {
    fn entry(
        section: Section,
        lit: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (quiet, ink, under, ring) = (
            cx.theme().muted_foreground,
            cx.theme().sidebar_foreground,
            cx.theme().sidebar_accent,
            cx.theme().ring,
        );
        let colour = transition(
            (section.name(), "ink"),
            if lit { ink } else { quiet },
            Transition::new(HOVER).reduced_motion(ReducedMotion::Continue),
            window,
            cx,
        );
        div()
            .id(section.name())
            .h(px(NAV_HEIGHT))
            .px_3()
            .flex()
            .items_center()
            .gap_2p5()
            .rounded(px(CONTROL_RADIUS))
            .text_size(px(TEXT))
            .text_color(colour)
            .cursor_pointer()
            .border_1()
            .border_color(under.opacity(0.))
            .focusable()
            .tab_index(0)
            .role(Role::Tab)
            .aria_label(section.title())
            .aria_selected(lit)
            .focus_visible(|entry| entry.border_color(ring))
            .hover(|entry| entry.bg(under.opacity(0.55)).text_color(ink))
            .active(|entry| entry.bg(under))
            .on_click(cx.listener(move |panel, _, window, cx| panel.go(section, window, cx)))
            .child(Icon::empty().path(section.icon()).small())
            .child(section.title())
    }

    pub(super) fn side(
        &self,
        query: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let searching = !query.is_empty();
        let top = transition(
            "nav-mark",
            px((self.section as usize) as f32 * (NAV_HEIGHT + NAV_GAP)),
            Transition::new(NAV_MOVE).ease(glide()),
            window,
            cx,
        );
        let shown = transition(
            "nav-mark-shown",
            if searching { 0. } else { 1. },
            Transition::new(HOVER).reduced_motion(ReducedMotion::Continue),
            window,
            cx,
        );
        let entries = Section::ALL
            .iter()
            .map(|&section| {
                Self::entry(section, !searching && section == self.section, window, cx)
                    .into_any_element()
            })
            .collect::<Vec<_>>();
        let mark = div()
            .absolute()
            .top(top)
            .left_0()
            .right_0()
            .h(px(NAV_HEIGHT))
            .rounded(px(CONTROL_RADIUS))
            .bg(cx.theme().sidebar_accent.opacity(shown));
        v_flex()
            .w(px(SIDE_WIDTH))
            .flex_none()
            .h_full()
            .p_3()
            .gap_3()
            .bg(cx.theme().sidebar)
            .border_r_1()
            .border_color(cx.theme().sidebar_border)
            .child(
                Input::new(&self.search)
                    .small()
                    .prefix(Icon::new(IconName::Search).small())
                    .cleanable(true),
            )
            .child(
                div()
                    .relative()
                    .child(mark)
                    .child(v_flex().gap(px(NAV_GAP)).children(entries)),
            )
    }
}
