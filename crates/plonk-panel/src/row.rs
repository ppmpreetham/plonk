use gpui_kit::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, SharedString, Styled,
    component::{ActiveTheme, Icon, IconName, Sizable, h_flex, v_flex},
    div,
    prelude::FluentBuilder,
    px, relative,
};

use super::{
    choice::copy,
    config::{GROUP_RADIUS, SMALL_TEXT, TEXT, WORDS_WIDTH},
};

pub struct Row {
    title: &'static str,
    note: SharedString,
    control: AnyElement,
    good: Option<SharedString>,
    fault: Option<SharedString>,
    below: Option<AnyElement>,
    lead: Option<AnyElement>,
}

pub struct Group {
    title: Option<&'static str>,
    rows: Vec<Row>,
}

fn quiet(text: SharedString, cx: &App) -> impl IntoElement + use<> {
    div()
        .text_size(px(SMALL_TEXT))
        .line_height(relative(1.4))
        .text_color(cx.theme().muted_foreground)
        .child(text)
}

impl FluentBuilder for Row {}

impl Row {
    pub fn new(
        title: &'static str,
        note: impl Into<SharedString>,
        control: impl IntoElement,
    ) -> Self {
        Self {
            title,
            note: note.into(),
            control: control.into_any_element(),
            good: None,
            fault: None,
            below: None,
            lead: None,
        }
    }

    pub fn good(mut self, good: Option<SharedString>) -> Self {
        self.good = good;
        self
    }

    pub fn fault(mut self, fault: Option<&SharedString>) -> Self {
        self.fault = fault.map(copy);
        self
    }

    pub fn lead(mut self, lead: impl IntoElement) -> Self {
        self.lead = Some(lead.into_any_element());
        self
    }

    pub fn below(mut self, below: impl IntoElement) -> Self {
        self.below = Some(below.into_any_element());
        self
    }

    fn has(&self, query: &str) -> bool {
        self.title.to_lowercase().contains(query) || self.note.to_lowercase().contains(query)
    }

    fn render(self, first: bool, cx: &App) -> impl IntoElement + use<> {
        let words = v_flex()
            .flex_1()
            .min_w(px(WORDS_WIDTH))
            .gap_0p5()
            .when_some(self.lead, ParentElement::child)
            .when(!self.title.is_empty(), |words| {
                words.child(
                    div()
                        .text_size(px(TEXT))
                        .font_weight(FontWeight::MEDIUM)
                        .child(self.title),
                )
            })
            .when_some(self.good, |words, good| {
                words.child(
                    h_flex()
                        .gap_1()
                        .text_size(px(SMALL_TEXT))
                        .line_height(relative(1.4))
                        .text_color(cx.theme().success)
                        .child(Icon::new(IconName::CircleCheck).xsmall())
                        .child(good),
                )
            })
            .when(!self.note.is_empty(), |words| {
                words.child(quiet(self.note, cx))
            })
            .when_some(self.fault, |words, fault| {
                words.child(
                    div()
                        .text_size(px(SMALL_TEXT))
                        .line_height(relative(1.4))
                        .text_color(cx.theme().danger)
                        .child(fault),
                )
            });
        v_flex()
            .px_4()
            .py_3()
            .gap_3()
            .when(!first, |row| {
                row.border_t_1().border_color(cx.theme().border)
            })
            .child(
                h_flex()
                    .flex_wrap()
                    .gap_x_4()
                    .gap_y_2()
                    .justify_between()
                    .child(words)
                    .child(div().flex_none().child(self.control)),
            )
            .when_some(self.below, ParentElement::child)
    }
}

impl Group {
    pub const fn new(rows: Vec<Row>) -> Self {
        Self { title: None, rows }
    }

    pub const fn title(mut self, title: &'static str) -> Self {
        self.title = Some(title);
        self
    }

    pub fn only(mut self, query: &str) -> Option<Self> {
        self.rows.retain(|row| row.has(query));
        (!self.rows.is_empty()).then_some(self)
    }

    pub fn render(self, cx: &App) -> impl IntoElement + use<> {
        let rows = self
            .rows
            .into_iter()
            .enumerate()
            .map(|(at, row)| row.render(at == 0, cx).into_any_element())
            .collect::<Vec<_>>();
        v_flex()
            .gap_2()
            .when_some(self.title, |group, title| {
                group.child(
                    div()
                        .px_1()
                        .text_size(px(SMALL_TEXT))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(cx.theme().muted_foreground)
                        .child(title),
                )
            })
            .child(
                v_flex()
                    .rounded(px(GROUP_RADIUS))
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().group_box)
                    .children(rows),
            )
    }
}
