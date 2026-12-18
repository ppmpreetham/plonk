use gpui_kit::{
    AnyElement, Context, IntoElement, ParentElement, SharedString, Styled,
    component::{
        Disableable, Icon, Sizable,
        button::{Button, ButtonVariants},
        h_flex,
        input::Input,
        select::Select,
    },
    prelude::FluentBuilder,
    px,
};
use plonk_model::Wire;

use super::{
    config::CONTROL_WIDTH,
    model::Listing,
    panel::Panel,
    row::{Group, Row},
    store::KeySource,
};

impl Panel {
    fn listed(&self, cx: &mut Context<Self>) -> AnyElement {
        if matches!(self.model.listing, Listing::Known) {
            return Select::new(&self.model.list)
                .w(px(CONTROL_WIDTH))
                .placeholder("Pick one")
                .search_placeholder("Search")
                .into_any_element();
        }
        let asking = matches!(self.model.listing, Listing::Asking);
        Button::new("list-models")
            .icon(Icon::empty().path("icons/list.svg").small())
            .label("Show models")
            .loading(asking)
            .disabled(self.provider().is_none() || asking)
            .on_click(cx.listener(|panel, _, window, cx| panel.list_models(window, cx)))
            .into_any_element()
    }

    fn key_row(&self, cx: &mut Context<Self>) -> Row {
        let (variable, source) = (
            self.provider().map_or("", |known| known.key_env),
            self.key_source(),
        );
        let good: Option<SharedString> = match source {
            Some(KeySource::File) => Some("Saved".into()),
            Some(KeySource::Environment) => Some(variable.into()),
            _ => None,
        };
        let note = match source {
            Some(KeySource::Local) => "Only if your server asks for one",
            Some(KeySource::Missing) => variable,
            _ => "",
        };
        if self.provider().is_some_and(|known| known.wire == Wire::T3) {
            let again = source == Some(KeySource::File);
            let button = Button::new("t3-sign-in")
                .primary()
                .icon(Icon::empty().path("icons/log-in.svg").small())
                .label(if again { "Sign in again" } else { "Sign in" })
                .loading(self.model.signing)
                .disabled(self.model.signing)
                .on_click(cx.listener(|panel, _, window, cx| panel.sign_in(window, cx)));
            return Row::new("T3 Code", "Approve plonk in T3, at Supervised", button)
                .good(again.then(|| "Signed in".into()))
                .fault(self.model.key_fault.as_ref());
        }
        let unset = source.is_none();
        let control = h_flex()
            .gap_2()
            .child(
                Input::new(&self.model.key)
                    .w(px(CONTROL_WIDTH))
                    .mask_toggle()
                    .disabled(unset),
            )
            .child(
                Button::new("keep-key")
                    .primary()
                    .icon(Icon::empty().path("icons/check.svg").small())
                    .disabled(unset)
                    .on_click(cx.listener(|panel, _, window, cx| panel.keep_key(window, cx))),
            );
        Row::new("Key", note, control)
            .good(good)
            .fault(self.model.key_fault.as_ref())
    }

    pub(super) fn model_groups(&self, cx: &mut Context<Self>) -> Vec<Group> {
        let fault = match &self.model.listing {
            Listing::Failed(why) => Some(why),
            _ => None,
        };
        let listed = self.listed(cx);
        let unset = self.provider().is_none();
        vec![
            Group::new(vec![
                Row::new(
                    "Provider",
                    "",
                    Select::new(&self.model.provider)
                        .w(px(CONTROL_WIDTH))
                        .search_placeholder("Search"),
                ),
                self.key_row(cx),
                Row::new(
                    "Model",
                    "",
                    Input::new(&self.model.model)
                        .w(px(CONTROL_WIDTH))
                        .disabled(unset),
                )
                .when(!unset, |row| {
                    row.below(h_flex().w_full().justify_end().child(listed))
                        .fault(fault)
                }),
            ]),
            Group::new(vec![
                Row::new(
                    "Backup",
                    "Asked when the first one fails",
                    Input::new(&self.model.fallback).w(px(CONTROL_WIDTH)),
                )
                .fault(self.model.fallback_fault.as_ref()),
            ]),
        ]
    }
}
