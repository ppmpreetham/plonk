use gpui_kit::{
    App, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, Window,
    component::{
        IndexPath, h_flex,
        searchable_list::SearchableListItem,
        select::{SearchableVec, SelectEvent, SelectState},
        tooltip::Tooltip,
    },
    prelude::FluentBuilder,
};
use plonk_core::Named;

pub type Choices = SelectState<SearchableVec<Choice>>;
pub type Chosen = SelectEvent<SearchableVec<Choice>>;

pub struct Choice {
    value: SharedString,
    title: SharedString,
    note: SharedString,
}

#[expect(
    clippy::disallowed_methods,
    reason = "a shared string is handed to gpui-kit by value; the text itself is not copied"
)]
pub fn copy(text: &SharedString) -> SharedString {
    text.clone()
}

impl Clone for Choice {
    fn clone(&self) -> Self {
        Self {
            value: copy(&self.value),
            title: copy(&self.title),
            note: copy(&self.note),
        }
    }
}

impl Choice {
    pub fn new(
        value: impl Into<SharedString>,
        title: impl Into<SharedString>,
        note: impl Into<SharedString>,
    ) -> Self {
        Self {
            value: value.into(),
            title: title.into(),
            note: note.into(),
        }
    }

    pub fn searchable(list: Vec<Self>) -> SearchableVec<Self> {
        SearchableVec::new(list)
    }
}

pub fn named<T: Named>() -> Vec<Choice> {
    T::ALL
        .iter()
        .map(|item| Choice::new(item.name(), item.title(), item.note()))
        .collect()
}

pub fn index<T: Named>(now: T) -> IndexPath {
    IndexPath::new(
        T::ALL
            .iter()
            .position(|item| *item == now)
            .unwrap_or_default(),
    )
}

pub fn names(list: &[&'static str]) -> Vec<Choice> {
    list.iter()
        .map(|name| Choice::new(*name, *name, ""))
        .collect()
}

pub fn place(list: &[&str], name: &str) -> Option<IndexPath> {
    list.iter()
        .position(|known| *known == name)
        .map(IndexPath::new)
}

impl SearchableListItem for Choice {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        copy(&self.title)
    }

    fn value(&self) -> &Self::Value {
        &self.value
    }

    fn render(&self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let note = copy(&self.note);
        h_flex()
            .id(copy(&self.value))
            .flex_1()
            .min_w_0()
            .child(copy(&self.title))
            .when(!note.is_empty(), |item| {
                item.tooltip(move |window, cx| Tooltip::new(copy(&note)).build(window, cx))
            })
    }

    fn matches(&self, query: &str) -> bool {
        let query = query.to_lowercase();
        self.title.to_lowercase().contains(&query) || self.note.to_lowercase().contains(&query)
    }
}
