use gpui_kit::{
    Context, FontWeight, ParentElement, Styled, StyledImage,
    component::{
        ActiveTheme, Icon, Sizable,
        button::{Button, ButtonVariants},
        h_flex, v_flex,
    },
    div, img, px,
};

use super::{
    config::{HEADING, LOGO, LOGO_SIDE, README, SMALL_TEXT, TITLE},
    panel::Panel,
    row::{Group, Row},
};

impl Panel {
    pub(super) fn about_groups(cx: &mut Context<Self>) -> Vec<Group> {
        let face = h_flex()
            .gap_4()
            .child(
                img(LOGO)
                    .size(px(LOGO_SIDE))
                    .object_fit(gpui_kit::ObjectFit::Contain),
            )
            .child(
                v_flex()
                    .child(
                        div()
                            .text_size(px(HEADING))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(TITLE),
                    )
                    .child(
                        div()
                            .text_size(px(SMALL_TEXT))
                            .text_color(cx.theme().muted_foreground)
                            .child(env!("CARGO_PKG_VERSION")),
                    ),
            );
        let links = h_flex()
            .gap_2()
            .child(
                Button::new("open-folder")
                    .icon(Icon::empty().path("icons/folder-open.svg").small())
                    .label("Files")
                    .on_click(cx.listener(|panel, _, _, cx| panel.show_file("", cx))),
            )
            .child(
                Button::new("check-updates")
                    .icon(Icon::empty().path("icons/download.svg").small())
                    .label("Check for updates")
                    .on_click(cx.listener(|panel, _, _, cx| panel.check_updates(cx))),
            )
            .child(
                Button::new("open-readme")
                    .ghost()
                    .icon(Icon::empty().path("icons/book-open.svg").small())
                    .label("Guide")
                    .on_click(|_, _, cx| cx.open_url(README)),
            );
        vec![Group::new(vec![Row::new("", "", links).lead(face)])]
    }
}
